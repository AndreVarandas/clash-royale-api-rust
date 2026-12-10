//! Small models shared across the API.

use std::collections::BTreeMap;
use std::fmt;
use std::ops::Deref;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Fields returned by the API that this crate does not model yet.
///
/// They are preserved on every model and serialized back at the same level, so
/// an agent can always inspect the complete payload:
///
/// ```
/// # use serde_json::json;
/// # use clash_royale_api::models::Player;
/// let player: Player = serde_json::from_value(json!({
///     "name": "André",
///     "brandNewField": 42
/// })).unwrap();
/// assert_eq!(player.extra.get("brandNewField"), Some(&json!(42)));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Extras(BTreeMap<String, Value>);

impl Extras {
    /// Look up an unknown field by its original camelCase name.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.0.get(key)
    }

    /// Whether the API sent no fields beyond the modeled ones.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl Deref for Extras {
    type Target = BTreeMap<String, Value>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl IntoIterator for Extras {
    type Item = (String, Value);
    type IntoIter = std::collections::btree_map::IntoIter<String, Value>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

/// A value that the API returns either as plain text or as a map of
/// translations.
///
/// ```
/// # use clash_royale_api::models::Localized;
/// let plain: Localized = serde_json::from_str("\"Knight\"").unwrap();
/// assert_eq!(plain.as_str(), Some("Knight"));
///
/// let translated: Localized =
///     serde_json::from_str(r#"{"en":"Knight","pt":"Cavaleiro"}"#).unwrap();
/// assert_eq!(translated.prefer("pt"), Some("Cavaleiro"));
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Localized {
    /// A single, already-localized string.
    Text(String),
    /// Translations keyed by language code.
    Translations(BTreeMap<String, String>),
}

impl Localized {
    /// The first non-empty value, preferring the requested language first.
    #[must_use]
    pub fn prefer(&self, language: &str) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text.as_str()).filter(|text| !text.is_empty()),
            Self::Translations(translations) => translations
                .get(language)
                .filter(|text| !text.is_empty())
                .or_else(|| translations.values().find(|text| !text.is_empty()))
                .map(String::as_str),
        }
    }

    /// The first non-empty value, regardless of language.
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text.as_str()).filter(|text| !text.is_empty()),
            Self::Translations(translations) => translations
                .values()
                .find(|text| !text.is_empty())
                .map(String::as_str),
        }
    }
}

impl fmt::Display for Localized {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str().unwrap_or_default())
    }
}

/// Badge image URLs, keyed by size.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BadgeUrls {
    /// Small badge image.
    pub small: Option<String>,
    /// Medium badge image.
    pub medium: Option<String>,
    /// Large badge image.
    pub large: Option<String>,
    /// Any additional sizes returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// Icon image URLs, keyed by size.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct IconUrls {
    /// Small icon image.
    pub small: Option<String>,
    /// Medium icon image.
    pub medium: Option<String>,
    /// Large icon image.
    pub large: Option<String>,
    /// Any additional sizes returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// The arena a player or clan is currently in.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Arena {
    /// Arena id.
    pub id: Option<u64>,
    /// Arena name. The API sometimes sends a plain string and sometimes a
    /// localized object.
    pub name: Option<Localized>,
    /// Arena name as a plain string, when the API sends it that way.
    pub raw_name: Option<String>,
    /// Arena icon URLs.
    pub icon_urls: Option<IconUrls>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A game mode (ladder, 2v2, river race, ...).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct GameMode {
    /// Game mode id.
    pub id: Option<u64>,
    /// Game mode name.
    pub name: Option<String>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A location: a country or region used for local leaderboards.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Location {
    /// Location id.
    pub id: Option<u64>,
    /// Location name.
    pub name: Option<String>,
    /// Whether this is a country.
    pub is_country: Option<bool>,
    /// ISO country code, when this is a country.
    pub country_code: Option<String>,
    /// Name translated into several languages.
    pub localized_name: Option<Localized>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// A Path of Legend / league season.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LeagueSeason {
    /// Season id used by the season endpoints.
    pub id: Option<String>,
    /// Unique id, present on `seasonsV2`.
    pub unique_id: Option<String>,
    /// Season end time, present on `seasonsV2`.
    pub end_time: Option<String>,
    /// Season code, present on `seasonsV2`.
    pub code: Option<String>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn localized_accepts_strings_and_maps() {
        let plain: Localized = serde_json::from_value(json!("Knight")).unwrap();
        assert_eq!(plain.as_str(), Some("Knight"));

        let translated: Localized =
            serde_json::from_value(json!({ "en": "Knight", "pt": "Cavaleiro" })).unwrap();
        assert_eq!(translated.prefer("pt"), Some("Cavaleiro"));
        assert_eq!(translated.prefer("fr"), Some("Knight"));
    }

    #[test]
    fn extras_keep_unknown_fields() {
        let player: crate::models::Player = serde_json::from_value(json!({
            "name": "André",
            "futureField": { "nested": true }
        }))
        .unwrap();
        assert_eq!(
            player.extra.get("futureField"),
            Some(&json!({ "nested": true }))
        );
        assert_eq!(
            serde_json::to_value(&player).unwrap()["futureField"],
            json!({ "nested": true })
        );
    }
}
