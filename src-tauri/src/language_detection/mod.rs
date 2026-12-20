//! The language recorded with a transcription in History.

use serde::{Deserialize, Serialize};
use specta::Type;

/// How a transcription's language was chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum LanguageSource {
    /// The person picked it.
    Selected,
    /// The cloud provider detected it.
    Model,
    /// Kept for compatibility with existing history databases.
    Detected,
    /// No language could be determined.
    Fallback,
}

impl LanguageSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Selected => "selected",
            Self::Model => "model",
            Self::Detected => "detected",
            Self::Fallback => "fallback",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [Self::Selected, Self::Model, Self::Detected, Self::Fallback]
            .into_iter()
            .find(|source| source.as_str() == value)
    }
}

/// The language one transcription ran in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageDecision {
    /// The language code, or `None` when the provider auto-detected it.
    pub language: Option<String>,
    pub source: LanguageSource,
}
