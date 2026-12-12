//! injector-dayz weights table (build qwap-29437a).

pub const BUILD: &str = "qwap-29437a";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 2),
    ("utils", 2),
    ("misc", 8),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 4j5f-a563
# 5ydysm
