//! Strongly typed Clash Royale tags.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::{Error, Result};

/// The only characters that can legally appear inside a Clash Royale tag.
pub const TAG_ALPHABET: &str = "0289PYLQGRJCUV";

const INVALID_TAG_HINT: &str =
    "A Clash Royale tag looks like #2PP and only uses these characters: 0289PYLQGRJCUV.";

/// A validated Clash Royale tag.
///
/// The tag is stored without `#`, uppercased. Parsing accepts every shape users
/// copy from the game or websites: `2PP`, `#2PP`, `%232PP`, ` 2pp `.
///
/// ```
/// use clash_royale_api::Tag;
///
/// let tag: Tag = "#2PP".parse().unwrap();
/// assert_eq!(tag.as_str(), "2PP");
/// assert_eq!(tag.to_string(), "#2PP");
/// assert_eq!(tag.path_segment(), "%232PP");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Tag(String);

impl Tag {
    /// Parse and normalize a tag.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidTag`] when the tag is empty or contains
    /// characters that can never appear in a real tag.
    pub fn parse(raw: impl AsRef<str>) -> Result<Self> {
        let raw = raw.as_ref();
        let cleaned = raw
            .trim()
            .replace(' ', "")
            .replace("%23", "#")
            .replace('#', "")
            .to_uppercase();

        if cleaned.is_empty()
            || cleaned
                .chars()
                .any(|character| !TAG_ALPHABET.contains(character))
        {
            return Err(Error::InvalidTag {
                tag: raw.to_owned(),
                hint: INVALID_TAG_HINT,
            });
        }

        Ok(Self(cleaned))
    }

    /// The normalized tag, without `#`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The tag as a URL path segment: `#2PP` becomes `%232PP`.
    #[must_use]
    pub fn path_segment(&self) -> String {
        format!("%23{}", self.0)
    }
}

impl AsRef<str> for Tag {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for Tag {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "#{}", self.0)
    }
}

impl FromStr for Tag {
    type Err = Error;

    fn from_str(raw: &str) -> Result<Self> {
        Self::parse(raw)
    }
}

impl TryFrom<&str> for Tag {
    type Error = Error;

    fn try_from(raw: &str) -> Result<Self> {
        Self::parse(raw)
    }
}

impl TryFrom<String> for Tag {
    type Error = Error;

    fn try_from(raw: String) -> Result<Self> {
        Self::parse(raw)
    }
}

impl Serialize for Tag {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Tag {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_every_shape() {
        for raw in ["2PP", "#2PP", "%232PP", " 2pp ", "2P P"] {
            let tag = Tag::parse(raw).unwrap();
            assert_eq!(tag.as_str(), "2PP");
        }
    }

    #[test]
    fn encodes_the_hash_for_urls() {
        let tag = Tag::parse("2PP").unwrap();
        assert_eq!(tag.path_segment(), "%232PP");
    }

    #[test]
    fn rejects_impossible_tags() {
        for raw in ["", "   ", "#", "hello", "#2PP!", "ABC"] {
            assert!(matches!(Tag::parse(raw), Err(Error::InvalidTag { .. })));
        }
    }

    #[test]
    fn serializes_as_the_display_form() {
        let tag = Tag::parse("2PP").unwrap();
        assert_eq!(serde_json::to_string(&tag).unwrap(), "\"#2PP\"");
    }
}
