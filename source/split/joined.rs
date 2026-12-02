//! Joining parts into one video without re-encoding: their samples copied in order, and parts at
//! another frame rate retimed to the chosen rate.

use super::*;

/// One part of a join: `input` from `start` to `end` (`None`: to the end of the file).
#[derive(Clone, Debug)]
pub struct Clip {
    pub input: PathBuf,
    pub start: Tick,
    pub end: Option<Tick>,
}

/// One sample of the joined file: where it comes from, the duration written, and when it is
/// needed (to interleave the tracks).
pub(super) struct Placed {
    input: usize,
    track: usize,
    sample: usize,
    duration: u32,
    at: Tick,
    /// Its composition offset in the joined file (raised, see [`entry_gap`], and scaled when its
    /// part is retimed).
    offset: i64,
    /// A silent frame written in its place (a retimed part's sound).
    silent: Option<&'static [u8]>,
}

/// How far the first picture part `p` shows is after the decode time of the first sample, in
/// decode order, that it shows. ffmpeg puts that sample at the start of the part's edit list entry
/// (its decode time there), where the edit list puts the first picture: the two agree only when
/// this gap is the same in every part. A part that starts on a B-frame has a smaller one.
pub(super) fn entry_gap(s: &[Sample], p: &TrackPlan) -> i64 {
    let shown_from = s[p.first].dts + p.media_time;
    let stop = shown_from + p.duration;
    (p.first..=p.last).find(|&n| s[n].pts >= shown_from && s[n].pts < stop).map_or(0, |n| shown_from - s[n].dts)
}

/// The joined video's rate when it retimes parts: its video timescale, one frame in it, and its
/// sample description; and for each piece, the factor (`num / den`) its video times are scaled by.
pub(super) struct Retime {
    timescale: u32,
    entry: filmcraft_isobmff::SampleEntry,
    scales: Vec<(i128, i128)>,
    /// By piece: whether it plays at another rate than recorded (its sound is left out).
    retimed: Vec<bool>,
}

/// AAC-LC samples a frame holds.
pub(super) const AAC_FRAME: i64 = 1024;

/// One silent AAC-LC frame for `entry`'s channels (mono or stereo), when its units are its sample
/// rate: an element with no spectral data (`max_sfb` 0) and the end element, ISO/IEC 14496-3
/// 4.4.2. `None` for other sound, whose time is then left empty.
pub(super) fn silent_aac(entry: &filmcraft_isobmff::SampleEntry, timescale: u32) -> Option<&'static [u8]> {
    let CodecConfig::Aac(c) = &entry.codec else { return None };
    if c.object_type != 2 || entry.audio.as_ref().is_none_or(|a| (a.sample_rate - f64::from(timescale)).abs() > 0.5) {
        return None;
    }
    match c.channel_config {
        // single channel element: id, tag, gain, ics_info, three absent flags; then the end id
        1 => Some(&[0x00, 0x00, 0x00, 0x07]),
        // channel pair element without a common window: two such channels; then the end id
        2 => Some(&[0x20, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0e]),
        _ => None,
    }
}

/// One frame of `file`'s video as recorded (the mean sample duration), and its total and count.
pub(super) fn recorded_frame(file: &Mp4File, t: &TrackTime) -> (Tick, i64, i64) {
    let s = &file.tracks[t.index].samples;
    let total: i64 = s.iter().map(|x| i64::from(x.duration)).sum();
    let count = i64::try_from(s.len()).unwrap_or(i64::MAX).max(1);
    (Tick::from_rational(total, 1, i64::from(t.timescale) * count), total, count)
}

/// Write `clips` one after another into `out`. Every file must have the same tracks in the same
/// formats (the window checks that first; this refuses otherwise). On failure or cancel the
/// unfinished file is deleted.
pub fn join(clips: &[Clip], out: &Path, progress: &Progress) -> Result<(), SplitError> {
    join_at(clips, out, None, progress)
}

/// [`join`], with the joined video playing one frame every `frame` when that is set: H.264 parts
/// recorded at another rate are retimed, keeping every frame, and their sound is left out.
pub fn join_at(clips: &[Clip], out: &Path, frame: Option<Tick>, progress: &Progress) -> Result<(), SplitError> {
    if clips.is_empty() {
        return Err(failed(t!("error-nothing-to-join")));
    }
    let mut inputs: Vec<Input> = Vec::new();
    let mut which = Vec::with_capacity(clips.len());
    for c in clips {
        let i = match inputs.iter().position(|x| x.path == c.input) {
            Some(i) => i,
            None => {
                let src = File::open(&c.input).map_err(|e| failed(format!("{}: {e}", c.input.display())))?;
                let file = filmcraft_isobmff::open(&src).map_err(|e| failed(format!("{}: {e}", c.input.display())))?;
                let tracks = track_times(&file);
                inputs.push(Input { path: c.input.clone(), src, file, tracks });
                inputs.len() - 1
            }
        };
        which.push(i);
    }
    let out_id = std::fs::canonicalize(out).ok();
    if let Some(x) = inputs.iter().find(|x| out_id.is_some() && std::fs::canonicalize(&x.path).ok() == out_id) {
        return Err(failed(format!("{} is one of the videos being joined.", x.path.display())));
    }
    let first = &inputs[0];
    if first.tracks.is_empty() {
        return Err(failed(t!("error-file-nothing-to-copy", file = first.path.display().to_string())));
    }
    let entry = |x: &Input, t: &TrackTime| x.file.tracks[t.index].entries.first().cloned();
    for x in &inputs[1..] {
        let same = x.tracks.len() == first.tracks.len()
            && x.tracks.iter().zip(&first.tracks).all(|(a, b)| {
                let (Some(ea), Some(eb)) = (entry(x, a), entry(first, b)) else { return false };
                // retimed video may differ in its rate (and so its units); the sound may not
                let retimed_video = frame.is_some() && a.kind == TrackKind::Video;
                a.kind == b.kind && (if retimed_video { same_entry_but_rate(&ea, &eb) } else { a.timescale == b.timescale && same_entry(&ea, &eb) })
            });
        if !same {
            return Err(failed(format!("{} does not have the same tracks and formats as {}; joining them would need re-encoding.", x.path.display(), first.path.display())));
        }
    }
    // each clip's pieces (more than one when it crosses a seam of a joined video), in order
    let mut plans: Vec<Vec<Option<TrackPlan>>> = Vec::new();
    let mut from = Vec::new();
    for (c, &w) in clips.iter().zip(&which) {
        let ps = plan_pieces(&inputs[w].file, c.start, c.end);
        if ps.is_empty() {
            return Err(failed(format!("{}: a part is empty.", c.input.display())));
        }
        // a part recorded at another rate than the joined one: its pictures only
        let video = inputs[w].tracks.iter().position(|t| t.kind == TrackKind::Video);
        let retimed = frame.zip(video).is_some_and(|(f, v)| !same_rate(recorded_frame(&inputs[w].file, &inputs[w].tracks[v]).0, f));
        from.extend(std::iter::repeat_n(w, ps.len()));
        plans.extend(ps.into_iter().map(|p| if retimed { p.into_iter().zip(&inputs[w].tracks).map(|(x, t)| x.filter(|_| t.kind == TrackKind::Video)).collect() } else { p }));
    }
    let which = from;
    let retime = match frame {
        Some(f) => Some(retime_for(&inputs, &which, f)?),
        None => None,
    };
    let total: u64 = plans.iter().zip(&which).map(|(p, &w)| p.iter().flatten().map(|t| t.bytes(&inputs[w].file)).sum::<u64>()).sum();
    progress.total.store(total, Ordering::Relaxed);
    progress.done.store(0, Ordering::Relaxed);
    if let Ok(mut current) = progress.current.lock() {
        *current = out.to_path_buf();
    }
    let brand = if first.file.is_quicktime { Brand::Mov } else { Brand::Mp4 };
    let file = OpenOptions::new().read(true).write(true).create(true).truncate(true).open(out).map_err(|e| failed(format!("{}: {e}", out.display())))?;
    let result = write_join_at(&inputs, &which, &plans, retime.as_ref(), BufFile::new(file), brand, progress);
    if result.is_err() {
        let _ = std::fs::remove_file(out);
    }
    result.map_err(|e| match e {
        SplitError::Failed(m) => SplitError::Failed(format!("{}: {m}", out.display())),
        e => e,
    })
}

/// How the joined video plays one frame every `frame`: its units, its header, and each piece's
/// scale from its own units (whole frames of its own rate) to the joined ones.
pub(super) fn retime_for(inputs: &[Input], which: &[usize], frame: Tick) -> Result<Retime, SplitError> {
    let first = &inputs[0];
    let Some(v) = first.tracks.iter().find(|t| t.kind == TrackKind::Video) else { return Err(failed(t!("error-no-video-to-retime"))) };
    let (num, den) = rate_of(frame);
    // the first video's units when a frame is a whole number of them, else the rate's own
    let base = i64::from(v.timescale);
    let (timescale, unit) = if (base * i64::from(den)) % i64::from(num) == 0 {
        (v.timescale, base * i64::from(den) / i64::from(num))
    } else {
        let m = 10_000u32.div_ceil(num).max(1);
        (num * m, i64::from(den) * i64::from(m))
    };
    let entry = &first.file.tracks[v.index].entries[0];
    let size = entry.video.as_ref().map_or((0, 0), |p| (u32::from(p.width), u32::from(p.height)));
    let fps = f64::from(num) / f64::from(den);
    let level = inputs.iter().filter_map(|x| x.tracks.iter().find(|t| t.kind == TrackKind::Video).and_then(|t| x.file.tracks[t.index].entries.first()).and_then(crate::h264::level)).max().unwrap_or(0).max(crate::h264::level_for(size.0, size.1, fps));
    let Some(entry) = crate::h264::retimed(entry, level, num, den) else { return Err(failed(t!("mismatch-rate"))) };
    let mut scales = Vec::with_capacity(which.len());
    let mut retimed = Vec::with_capacity(which.len());
    for &w in which {
        let x = &inputs[w];
        let t = x.tracks.iter().find(|t| t.kind == TrackKind::Video).copied().unwrap_or(*v);
        // one recorded frame (total / count units) becomes `unit` joined units
        let (recorded, total, count) = recorded_frame(&x.file, &t);
        scales.push((i128::from(unit) * i128::from(count), i128::from(total.max(1))));
        retimed.push(!same_rate(recorded, frame));
    }
    Ok(Retime { timescale, entry, scales, retimed })
}

/// `x × num / den`, rounded to the nearest unit.
pub(super) fn scaled(x: i64, (num, den): (i128, i128)) -> i64 {
    let n = i128::from(x) * num;
    i64::try_from((2 * n + den).div_euclid(2 * den)).unwrap_or(i64::MAX)
}

pub(super) fn write_join<W: Read + Write + Seek>(inputs: &[Input], which: &[usize], plans: &[Vec<Option<TrackPlan>>], out: W, brand: Brand, progress: &Progress) -> Result<(), SplitError> {
    write_join_at(inputs, which, plans, None, out, brand, progress)
}

#[allow(clippy::too_many_lines)]
pub(super) fn write_join_at<W: Read + Write + Seek>(inputs: &[Input], which: &[usize], plans: &[Vec<Option<TrackPlan>>], retime: Option<&Retime>, out: W, brand: Brand, progress: &Progress) -> Result<(), SplitError> {
    let first = &inputs[0];
    let tracks = &first.tracks;
    let video = tracks.iter().position(|t| t.kind == TrackKind::Video);
    // each track's units in the joined file (retimed video: the joined rate's), and piece `i`'s
    // scale from its own units to them
    let units = |k: usize| if tracks[k].kind == TrackKind::Video { retime.map_or(tracks[k].timescale, |r| r.timescale) } else { tracks[k].timescale };
    let scale = |k: usize, i: usize| if tracks[k].kind == TrackKind::Video { retime.map_or((1, 1), |r| r.scales[i]) } else { (1, 1) };
    // movie time in the video's units, so the edits are as exact as the frames
    let movie_ts = video.map_or(tracks[0].timescale, units);
    let to_movie = |d: i64, ts: u32| u64::try_from(Tick::from_rational(d, 1, i64::from(ts)).to_rational_round(1, i64::from(movie_ts))).unwrap_or(0);
    let shown_k = |k: usize, i: usize, p: &TrackPlan| to_movie(scaled(p.lead + p.duration, scale(k, i)), units(k));
    // each part plays as long as its picture (or, without video, its longest track): every track
    // fills exactly that much of the movie, so the next part starts in step on all of them
    let lengths: Vec<u64> = plans.iter().enumerate().map(|(i, ps)| video.and_then(|k| ps[k].as_ref().map(|p| shown_k(k, i, p))).unwrap_or_else(|| ps.iter().enumerate().filter_map(|(k, p)| p.as_ref().map(|p| shown_k(k, i, p))).max().unwrap_or(0))).collect();
    let mut starts = Vec::with_capacity(lengths.len());
    lengths.iter().fold(0u64, |sum, &l| {
        starts.push(Tick::from_rational(i64::try_from(sum).unwrap_or(i64::MAX), 1, i64::from(movie_ts)));
        sum + l
    });
    let mut opts = WriterOptions::new(brand);
    opts.movie_timescale = movie_ts;
    let mut w = Mp4Writer::new(out, opts).map_err(failed)?;
    let mut ids = Vec::with_capacity(tracks.len());
    let mut copies: Vec<Placed> = Vec::new();
    for (k, t) in tracks.iter().enumerate() {
        let st = &first.file.tracks[t.index];
        let mut cfg = match retime.filter(|_| t.kind == TrackKind::Video) {
            Some(r) => TrackConfig::new(r.entry.clone(), r.timescale),
            None => TrackConfig::new(st.entries[0].clone(), st.timescale),
        };
        if !st.language.is_empty() {
            cfg.language.clone_from(&st.language);
        }
        if !st.handler_name.is_empty() {
            cfg.handler_name = Some(st.handler_name.clone());
        }
        cfg.roll_distance = matches!(st.codec(), Some(CodecConfig::Aac(_))).then_some(-1);
        let empty = |d: u64| Edit { segment_duration: d, media_time: -1, media_rate: RATE_1 };
        let silence = retime.and_then(|_| silent_aac(&st.entries[0], st.timescale)).filter(|_| t.kind == TrackKind::Audio);
        // each video part's composition offsets go up by what brings its entry gap to the widest
        let gaps: Vec<i64> = plans.iter().zip(which).enumerate().map(|(i, (ps, &w))| ps[k].as_ref().filter(|_| t.kind == TrackKind::Video).map_or(0, |p| scaled(entry_gap(&inputs[w].file.tracks[p.time.index].samples, p), scale(k, i)))).collect();
        let widest = gaps.iter().copied().max().unwrap_or(0);
        // decode time written so far in this track (its units)
        let mut media: i64 = 0;
        let mut last_at = Tick::ZERO;
        for (i, ps) in plans.iter().enumerate() {
            let len = lengths[i];
            let Some(p) = &ps[k] else {
                // a retimed part's sound: silence as long as it plays
                if let Some(frame) = silence.filter(|_| len > 0 && retime.is_some_and(|r| r.retimed[i])) {
                    let rate = i64::from(t.timescale);
                    let units = Tick::from_rational(i64::try_from(len).unwrap_or(i64::MAX), 1, i64::from(movie_ts)).to_rational_round(1, rate);
                    cfg.edits.push(Edit { segment_duration: len, media_time: media, media_rate: RATE_1 });
                    for c in 0..(units + AAC_FRAME - 1) / AAC_FRAME {
                        let at = (starts[i] + Tick::from_rational(c * AAC_FRAME, 1, rate)).max(last_at);
                        last_at = at;
                        copies.push(Placed { input: which[i], track: k, sample: 0, duration: AAC_FRAME as u32, at, offset: 0, silent: Some(frame) });
                    }
                    media += (units + AAC_FRAME - 1) / AAC_FRAME * AAC_FRAME;
                } else if len > 0 {
                    cfg.edits.push(empty(len));
                }
                continue;
            };
            let x = &inputs[which[i]];
            let s = &x.file.tracks[p.time.index].samples;
            if s[p.first..=p.last].iter().any(|s| s.description_index > 1) {
                return Err(failed(t!("error-format-changes-in-a-part")));
            }
            // this piece's times in the joined units (scaled when it is retimed)
            let (sc, ts) = (scale(k, i), units(k));
            let raise = if t.kind == TrackKind::Video { widest - gaps[i] } else { 0 };
            let lead = to_movie(scaled(p.lead, sc), ts).min(len);
            if lead > 0 {
                cfg.edits.push(empty(lead));
            }
            let play = to_movie(scaled(p.duration, sc), ts).max(1).min(len - lead);
            if play > 0 {
                cfg.edits.push(Edit { segment_duration: play, media_time: media + scaled(p.media_time, sc) + raise, media_rate: RATE_1 });
            }
            if len > lead + play {
                cfg.edits.push(empty(len - lead - play));
            }
            // the decode time this part takes: its samples' durations, the last one stretched so
            // that every picture of this part comes before the next part's first
            let base = s[p.first].dts;
            let at_of = |n: usize| scaled(s[n].dts - base, sc);
            let end = scaled(s[p.last].dts + i64::from(s[p.last].duration) - base, sc);
            let span = end;
            let reach = s[p.first..=p.last].iter().map(|x| scaled(x.pts.saturating_add(i64::from(x.duration)) - base, sc)).max().unwrap_or(span) + raise;
            let pad = (reach - span).max(0);
            for (n, sample) in s.iter().enumerate().take(p.last + 1).skip(p.first) {
                let next = if n == p.last { end + pad } else { at_of(n + 1) };
                let duration = u32::try_from((next - at_of(n)).max(0)).unwrap_or(u32::MAX);
                // the composition offset in the joined units, raised (see `entry_gap`)
                let offset = scaled(sample.pts - base, sc) - at_of(n) + raise;
                let at = (starts[i] + Tick::from_rational(at_of(n) - scaled(p.media_time, sc) + scaled(p.lead, sc), 1, i64::from(ts))).max(last_at);
                last_at = at;
                copies.push(Placed { input: which[i], track: k, sample: n, duration, at, offset, silent: None });
            }
            media += span + pad;
        }
        ids.push(w.add_track(cfg).map_err(failed)?);
    }
    // interleave the tracks by when their samples are needed; each track keeps its own order
    let mut order: Vec<usize> = (0..copies.len()).collect();
    order.sort_by_key(|&n| (copies[n].at, copies[n].track, n));
    let mut buf = Vec::new();
    for n in order {
        if progress.cancel.load(Ordering::Relaxed) {
            return Err(SplitError::Cancelled);
        }
        let c = &copies[n];
        if let Some(data) = c.silent {
            w.write_sample(ids[c.track], WriteSample { data, duration: c.duration, composition_offset: 0, is_sync: true }).map_err(failed)?;
            continue;
        }
        let x = &inputs[c.input];
        let s = x.file.tracks[x.tracks[c.track].index].samples[c.sample];
        buf.resize(s.size as usize, 0);
        x.src.read_at(s.offset, &mut buf).map_err(failed)?;
        let composition_offset = i32::try_from(c.offset).map_err(|_| failed(t!("error-offset")))?;
        w.write_sample(ids[c.track], WriteSample { data: &buf, duration: c.duration, composition_offset, is_sync: s.is_sync }).map_err(failed)?;
        progress.done.fetch_add(u64::from(s.size), Ordering::Relaxed);
    }
    let mut out = w.finish_faststart().map_err(failed)?;
    out.flush().map_err(failed)?;
    Ok(())
}
