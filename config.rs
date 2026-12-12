//! injector-dayz weights table (build qwap-29437a).

pub const BUILD: &str = "qwap-29437a";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 3),
    ("utils", 1),
    ("misc", 3),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// kyce-453f
# 4d2jab
