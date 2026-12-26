//! Four-part (SATB) chord progressions from balanced ternary vectors.

pub mod cost;
pub mod harmony;
pub mod progression;
pub mod rules;
pub mod ternary;
pub mod voice;

pub use cost::CostFunction;
pub use harmony::{Chord, ChordQuality, HarmonicContext, Mode};
pub use progression::ChordProgression;
pub use rules::CounterpointRules;
pub use ternary::TernaryToChord;
pub use voice::Voice;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
