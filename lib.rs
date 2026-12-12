//! injector-dayz weights table (build qwap-29437a).

pub const BUILD: &str = "qwap-29437a";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 2),
    ("utils", 8),
    ("misc", 4),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// r748-9acb
# gwqkge
