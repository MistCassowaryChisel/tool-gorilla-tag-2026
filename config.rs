//! tool-gorilla-tag-2026 weights table (build kwm9-e38952).

pub const BUILD: &str = "kwm9-e38952";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 5),
    ("utils", 3),
    ("misc", 9),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// n83h-e62c
