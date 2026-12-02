//! Sound while playing: the file's first audio track through
//! the default output device. The device's progress is the playback clock, so the picture follows
//! the sound.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};
use filmcraft_media::SharedSource;
use filmcraft_time::Tick;

/// Decoded sound kept ready, in seconds.
const BUFFERED: f64 = 0.3;
/// Frames decoded per request.
const CHUNK: usize = 1024;

struct Shared {
    /// Interleaved samples at the device's rate and channel count.
    ring: Mutex<VecDeque<f32>>,
    /// Frames handed to the device, and when the last were.
    played: Mutex<(u64, Option<Instant>)>,
    stop: AtomicBool,
}

pub struct Sound {
    _stream: cpal::Stream,
    shared: Arc<Shared>,
    feeder: Option<JoinHandle<()>>,
    start: Tick,
    rate: u32,
    /// A position never goes back (the device reports in bursts).
    last: AtomicU64,
}

impl Sound {
    /// Play `source`'s first audio track from `from`; `None` when it has none or there is no
    /// output device (the caller then times playback itself).
    pub fn start(source: &SharedSource, from: Tick) -> Option<Sound> {
        if !source.info().has_audio() {
            return None;
        }
        let device = cpal::default_host().default_output_device()?;
        let supported = device.default_output_config().ok()?;
        let config = supported.config();
        let rate = config.sample_rate.0;
        let channels = usize::from(config.channels).max(1);
        let shared = Arc::new(Shared { ring: Mutex::new(VecDeque::new()), played: Mutex::new((0, None)), stop: AtomicBool::new(false) });
        let stream = match supported.sample_format() {
            SampleFormat::F32 => build::<f32>(&device, &config, channels, shared.clone()),
            SampleFormat::I16 => build::<i16>(&device, &config, channels, shared.clone()),
            SampleFormat::U16 => build::<u16>(&device, &config, channels, shared.clone()),
            SampleFormat::I32 => build::<i32>(&device, &config, channels, shared.clone()),
            _ => None,
        }?;
        stream.play().ok()?;
        let feeder = {
            let (source, shared) = (source.clone(), shared.clone());
            std::thread::Builder::new().name("audio".into()).spawn(move || feed(&source, &shared, from, rate, channels)).ok()
        };
        Some(Sound { _stream: stream, shared, feeder, start: from, rate, last: AtomicU64::new(0) })
    }

    /// Where playback is: the start plus what the device has played.
    pub fn position(&self) -> Tick {
        let (frames, at) = *self.shared.played.lock().unwrap_or_else(PoisonError::into_inner);
        // between callbacks the device keeps playing: count on, by at most one burst
        let since = at.map_or(0.0, |t| t.elapsed().as_secs_f64().min(0.03));
        let now = frames + (since * f64::from(self.rate)) as u64;
        let now = self.last.fetch_max(now, Ordering::Relaxed).max(now);
        self.start + Tick::from_units(now as i64, i64::from(self.rate))
    }
}

impl Drop for Sound {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        if let Some(f) = self.feeder.take() {
            let _ = f.join();
        }
    }
}

fn build<T: SizedSample + FromSample<f32> + Send + 'static>(device: &cpal::Device, config: &cpal::StreamConfig, channels: usize, shared: Arc<Shared>) -> Option<cpal::Stream> {
    device
        .build_output_stream(
            config,
            move |out: &mut [T], _| {
                let mut ring = shared.ring.lock().unwrap_or_else(PoisonError::into_inner);
                let n = out.len().min(ring.len());
                let n = n - n % channels;
                for (o, s) in out.iter_mut().zip(ring.drain(..n)) {
                    *o = T::from_sample(s);
                }
                drop(ring);
                for o in &mut out[n..] {
                    *o = T::from_sample(0.0f32);
                }
                // only sound counts: while nothing is decoded yet the clock waits
                if n > 0 {
                    let mut p = shared.played.lock().unwrap_or_else(PoisonError::into_inner);
                    p.0 += (n / channels) as u64;
                    p.1 = Some(Instant::now());
                }
            },
            |_| {},
            None,
        )
        .ok()
}

/// Decode ahead into the ring until stopped.
fn feed(source: &SharedSource, shared: &Shared, from: Tick, rate: u32, channels: usize) {
    let mut pos = from.to_units_floor(i64::from(rate));
    let keep = (BUFFERED * f64::from(rate)) as usize * channels;
    let mut out = Vec::with_capacity(CHUNK * channels);
    while !shared.stop.load(Ordering::Relaxed) {
        if shared.ring.lock().map_or(0, |r| r.len()) >= keep {
            std::thread::sleep(Duration::from_millis(5));
            continue;
        }
        out.clear();
        match source.audio(pos, CHUNK, rate) {
            Ok(buf) if buf.frames() > 0 && buf.channel_count() > 0 => {
                for i in 0..buf.frames() {
                    for c in 0..channels {
                        // mono to every speaker; otherwise channel for channel
                        let s = match buf.channel_count() {
                            1 => buf.channels[0][i],
                            n if c < n => buf.channels[c][i],
                            _ => 0.0,
                        };
                        out.push(s);
                    }
                }
                pos += buf.frames() as i64;
            }
            // past the end, or an undecodable packet: keep time with silence
            _ => {
                out.resize(CHUNK * channels, 0.0);
                pos += CHUNK as i64;
            }
        }
        shared.ring.lock().unwrap_or_else(PoisonError::into_inner).extend(out.iter().copied());
    }
}
