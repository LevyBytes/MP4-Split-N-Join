//! How sizes, times, frame numbers and ages read in the window.

use super::*;

/// `8.2 GB`, `500 MB`, `12 KB`.
pub(crate) fn size_text(bytes: u64) -> String {
    let b = bytes as f64;
    if b >= 1e9 {
        t!("size-gb", size = format!("{:.1}", b / 1e9))
    } else if b >= 1e6 {
        t!("size-mb", size = format!("{:.0}", b / 1e6))
    } else {
        t!("size-kb", size = format!("{:.0}", (b / 1e3).max(1.0)))
    }
}

/// `14:48`, `1:12:44`: a length to the second, for the tabs.
pub(crate) fn clock(t: Tick) -> String {
    let s = t.seconds().round().max(0.0) as i64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

/// The space between groups of digits: a no-break space, which Unicode's bidi algorithm (UAX #9,
/// rule W4) counts as part of the number, where a plain space would let the groups of `2 139`
/// swap places in Arabic (rule N1) and read `139 2`.
const GROUP: char = '\u{a0}';

/// `47 962`: digits in groups of three, kept together as one number in either direction.
pub(crate) fn grouped(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(GROUP);
        }
        out.push(c);
    }
    out
}

pub(super) fn ago(secs: u64) -> String {
    match secs {
        0..60 => t!("ago-now"),
        60..3600 => t!("ago-minutes", count = secs / 60),
        3600..86_400 => t!("ago-hours", count = secs / 3600),
        86_400..172_800 => t!("ago-yesterday"),
        _ => t!("ago-days", count = secs / 86_400),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_read_as_people_say_them() {
        assert_eq!(size_text(8_200_000_000), "8.2 GB");
        assert_eq!(size_text(498_000_000), "498 MB");
        assert_eq!(size_text(12_000), "12 KB");
    }

    #[test]
    fn frame_numbers_group_by_three() {
        assert_eq!(grouped(7), "7");
        assert_eq!(grouped(47_962), "47\u{a0}962");
        assert_eq!(grouped(1_234_567), "1\u{a0}234\u{a0}567");
    }

    /// The order a reader sees, as egui lays out a right-to-left line (the same unicode-bidi).
    fn seen_right_to_left(text: &str) -> String {
        let info = unicode_bidi::BidiInfo::new(text, Some(unicode_bidi::Level::rtl()));
        let para = &info.paragraphs[0];
        info.reorder_line(para, para.range.clone()).into_owned()
    }

    #[test]
    fn grouped_numbers_keep_their_order_in_arabic() {
        let seen = seen_right_to_left(&format!("الإطار {}", grouped(2_139)));
        assert!(seen.starts_with("2\u{a0}139 "), "{seen:?}");
        let seen = seen_right_to_left(&format!("الإطارات: {}", grouped(1_234_567)));
        assert!(seen.starts_with("1\u{a0}234\u{a0}567 "), "{seen:?}");
        // the cause: with a plain space the groups swap places, as the Play screenshots showed
        assert!(seen_right_to_left("الإطار 2 139").starts_with("139 2 "));
    }

    #[test]
    fn tab_lengths_read_to_the_second() {
        let s = |x: f64| Tick::from_seconds_f64(x);
        assert_eq!(clock(s(887.918)), "14:48");
        assert_eq!(clock(s(4364.0)), "1:12:44");
    }
}
