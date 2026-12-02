//! Time text: `M:SS.mmm` for recordings under an hour and `H:MM:SS.mmm` from an hour up, the same
//! way everywhere for one file. Typed text is accepted as `[[H:]M:]S[.fff]` either way.

use filmcraft_time::Tick;

/// Whether a file of this length shows hours.
pub fn shows_hours(duration: Tick) -> bool {
    duration >= Tick::from_units(3600, 1)
}

/// `H:MM:SS.mmm` when `hours`, otherwise `M:SS.mmm` (minutes keep counting past 59); rounded to
/// the millisecond.
pub fn format(t: Tick, hours: bool) -> String {
    let ms = t.max(Tick::ZERO).to_rational_round(1, 1000);
    let s = ms / 1000;
    if hours { format!("{}:{:02}:{:02}.{:03}", s / 3600, (s / 60) % 60, s % 60, ms % 1000) } else { format!("{}:{:02}.{:03}", s / 60, s % 60, ms % 1000) }
}

/// Parse `[[H:]M:]S[.fff]`; `None` when the text is not a time.
pub fn parse(text: &str) -> Option<Tick> {
    let text = text.trim();
    let parts: Vec<&str> = text.split(':').collect();
    if parts.len() > 3 {
        return None;
    }
    let (seconds, rest) = parts.split_last()?;
    let digits = |s: &str| !s.is_empty() && s.len() <= 9 && s.bytes().all(|b| b.is_ascii_digit());
    let mut total: i64 = 0;
    for p in rest {
        if !digits(p) {
            return None;
        }
        total = total * 60 + p.parse::<i64>().ok()?;
    }
    let (whole, frac) = match seconds.split_once('.') {
        Some((w, f)) => {
            if f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            // nanoseconds are plenty; further digits are dropped
            (w, &f[..f.len().min(9)])
        }
        None => (*seconds, ""),
    };
    if !digits(whole) {
        return None;
    }
    total = total * 60 + whole.parse::<i64>().ok()?;
    let fraction = if frac.is_empty() { Tick::ZERO } else { Tick::from_rational(frac.parse().ok()?, 1, 10i64.pow(frac.len() as u32)) };
    Some(Tick::from_units(total, 1) + fraction)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsed_text_formats_back_to_the_same_time() {
        for (text, long, short) in [("1:02:03.5", "1:02:03.500", "62:03.500"), ("2:05", "0:02:05.000", "2:05.000"), ("7.25", "0:00:07.250", "0:07.250"), ("0:00:00.016", "0:00:00.016", "0:00.016")] {
            let t = parse(text).unwrap();
            assert_eq!(format(t, true), long, "{text}");
            assert_eq!(format(t, false), short, "{text}");
            assert_eq!(parse(short), Some(t), "{short} reads back");
        }
    }

    #[test]
    fn hours_show_from_an_hour_up() {
        assert!(!shows_hours(Tick::from_units(3599, 1) + Tick::from_rational(999, 1, 1000)));
        assert!(shows_hours(Tick::from_units(3600, 1)));
    }

    #[test]
    fn text_that_is_not_a_time_is_refused() {
        for text in ["", "abc", "1:", ":5", "1.2.3", "1:2:3:4", "5.", "-3", "1:x"] {
            assert_eq!(parse(text), None, "{text:?}");
        }
    }
}
