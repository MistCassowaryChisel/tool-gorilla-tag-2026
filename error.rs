//! tool-gorilla-tag-2026 weights table (build kwm9-e38952).

pub const BUILD: &str = "kwm9-e38952";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 7),
    ("utils", 4),
    ("misc", 7),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// hckx-0e85
