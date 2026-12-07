//! Time-zone abbreviations ("CET", "PDT", "GMT") as timelib knows them, and
//! the zone token a date string may carry ("2017-07-12 10:00 CEST",
//! "… (CEST)", "… GMT+2", "10:00 Europe/London").

/// timelib's `timelib_timezone_lookup` (php 8.5.7 ext/date/lib/timezonemap.h),
/// first row per abbreviation — what `abbr_search` returns:
/// (abbreviation, is_dst, total UTC offset in seconds).
static ABBRS: &[(&str, u8, i32)] = &[
    ("acdt", 1, 37800), ("acst", 0, 34200), ("addt", 1, -7200), ("adt", 1, -10800),
    ("aedt", 1, 39600), ("aest", 0, 36000), ("ahdt", 1, -32400), ("ahst", 0, -36000),
    ("akdt", 1, -28800), ("akst", 0, -32400), ("amt", 0, -13840), ("apt", 1, -10800),
    ("ast", 0, -14400), ("awdt", 1, 32400), ("awst", 0, 28800), ("awt", 1, -10800),
    ("bdst", 1, 7200), ("bdt", 1, -36000), ("bmt", 0, -14309), ("bst", 1, 3600),
    ("cast", 0, 34200), ("cat", 0, 7200), ("cddt", 1, -14400), ("cdt", 1, -18000),
    ("cemt", 1, 10800), ("cest", 1, 7200), ("cet", 0, 3600), ("chst", 0, 36000),
    ("cmt", 0, -15408), ("cpt", 1, -18000), ("cst", 0, -21600), ("cwt", 1, -18000),
    ("dmt", 0, -1521), ("eat", 0, 10800), ("eddt", 1, -10800), ("edt", 1, -14400),
    ("eest", 1, 10800), ("eet", 0, 7200), ("emt", 0, -26248), ("ept", 1, -14400),
    ("est", 0, -18000), ("ewt", 1, -14400), ("ffmt", 0, -14660), ("fmt", 0, -4056),
    ("gdt", 1, 39600), ("gmt", 0, 0), ("gst", 0, 36000), ("hdt", 1, -34200),
    ("hkst", 1, 32400), ("hkt", 0, 28800), ("hmt", 0, -19776), ("hpt", 1, -34200),
    ("hst", 0, -36000), ("hwt", 1, -34200), ("iddt", 1, 14400), ("idt", 1, 10800),
    ("imt", 0, 25025), ("ist", 0, 7200), ("jdt", 1, 36000), ("jmt", 0, 8440),
    ("jst", 0, 32400), ("kdt", 1, 36000), ("kmt", 0, 5736), ("kst", 0, 30600),
    ("lst", 1, 9394), ("mddt", 1, -18000), ("mdst", 1, 16279), ("mdt", 1, -21600),
    ("mest", 1, 7200), ("met", 0, 3600), ("mmt", 0, 9017), ("mpt", 1, -21600),
    ("msd", 1, 14400), ("msk", 0, 10800), ("mst", 0, -25200), ("mwt", 1, -21600),
    ("nddt", 1, -5400), ("ndt", 1, -9052), ("npt", 1, -9000), ("nst", 0, -12600),
    ("nwt", 1, -9000), ("nzdt", 1, 46800), ("nzmt", 0, 41400), ("nzst", 0, 43200),
    ("pddt", 1, -21600), ("pdt", 1, -25200), ("pkst", 1, 21600), ("pkt", 0, 18000),
    ("plmt", 0, 25590), ("pmt", 0, -13236), ("ppmt", 0, -17340), ("ppt", 1, -25200),
    ("pst", 0, -28800), ("pwt", 1, -25200), ("qmt", 0, -18840), ("rmt", 0, 5794),
    ("sast", 0, 7200), ("sdmt", 0, -16800), ("sjmt", 0, -20173), ("smt", 0, -13884),
    ("sst", 0, -39600), ("tbmt", 0, 10751), ("tmt", 0, 12344), ("uct", 0, 0), ("utc", 0, 0),
    ("wast", 1, 7200), ("wat", 0, 3600), ("wemt", 1, 7200), ("west", 1, 3600), ("wet", 0, 0),
    ("wib", 0, 25200), ("wit", 0, 32400), ("wita", 0, 28800), ("wmt", 0, 5040),
    ("yddt", 1, -25200), ("ydt", 1, -28800), ("ypt", 1, -28800), ("yst", 0, -32400),
    ("ywt", 1, -28800),
];

/// An abbreviation zone: `(offset, is_dst)` for a case-insensitive name.
/// "utc"/"gmt" come first, as in `abbr_search`.
pub(crate) fn abbr(name: &str) -> Option<(i64, bool)> {
    let l = name.to_ascii_lowercase();
    if l == "utc" || l == "gmt" {
        return Some((0, false));
    }
    let i = ABBRS.binary_search_by(|(a, _, _)| a.cmp(&l.as_str())).ok()?;
    Some((ABBRS[i].2 as i64, ABBRS[i].1 != 0))
}

/// `T` and `I` of a fixed zone labelled `label`: an abbreviation shows
/// itself ("CEST", dst from the table; "Z" stays "Z"), an offset the
/// "GMT±HHMM" pseudo abbreviation.
pub(crate) fn fixed_abbrev(off: i64, label: &str) -> (String, bool) {
    if label.bytes().all(|b| b.is_ascii_alphabetic()) {
        return (label.to_string(), abbr(label).is_some_and(|(_, d)| d));
    }
    let sign = if off < 0 { '-' } else { '+' };
    (format!("GMT{sign}{:02}{:02}", off.abs() / 3600, off.abs() % 3600 / 60), false)
}

/// Split the zone token off `s`: the last whitespace-separated token, or
/// one followed only by a relative tail ("2017-07-12 Europe/Paris +1 day").
/// Returns the string without it and the zone label to resolve: an
/// identifier as written, an abbreviation upper-cased, "GMT±H[H][[:]MM]" as
/// "±HH:MM". `is_zone` says whether an identifier exists.
pub(crate) fn split_zone(s: &str, is_zone: impl Fn(&str) -> bool) -> Option<(String, String)> {
    let toks: Vec<&str> = s.split_ascii_whitespace().collect();
    for i in (1..toks.len()).rev() {
        let t = toks[i].trim_start_matches('(').trim_end_matches(')');
        let label = if let Some(rest) = t.strip_prefix("GMT").filter(|r| r.starts_with(['+', '-'])) {
            gmt_offset(rest)?
        } else if t.contains('/') && is_zone(t) {
            t.to_string()
        } else if t.len() >= 3 && abbr(t).is_some() {
            t.to_ascii_uppercase()
        } else {
            continue;
        };
        let mut rest = toks[..i].to_vec();
        rest.extend_from_slice(&toks[i + 1..]);
        return Some((rest.join(" "), label));
    }
    None
}

/// "+2", "-0330", "+05:30" → "±HH:MM".
fn gmt_offset(r: &str) -> Option<String> {
    let (sign, d) = r.split_at(1);
    let d = d.replace(':', "");
    if d.is_empty() || d.len() > 4 || !d.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (h, m) = if d.len() <= 2 { (d.as_str(), "00") } else { d.split_at(d.len() - 2) };
    Some(format!("{sign}{:02}:{m}", h.parse::<u8>().ok()?))
}
