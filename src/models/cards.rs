//! Card models.

use serde::{Deserialize, Serialize};

use super::common::{Extras, IconUrls, Localized};

/// A card in the game: troop, spell, or building.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Card {
    /// Card id.
    pub id: Option<u64>,
    /// Card name.
    pub name: Option<Localized>,
    /// Rarity (`COMMON`, `RARE`, `EPIC`, `LEGENDARY`, `CHAMPION`).
    pub rarity: Option<String>,
    /// Maximum level for this card.
    pub max_level: Option<u32>,
    /// Elixir cost.
    pub elixir_cost: Option<u32>,
    /// Maximum evolution level.
    pub max_evolution_level: Option<u32>,
    /// Card icon URLs.
    pub icon_urls: Option<IconUrls>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

/// Every card in the game, main deck and support cards included.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CardList {
    /// Standard cards.
    pub items: Option<Vec<Card>>,
    /// Support cards (tower troops, etc.).
    pub support_items: Option<Vec<Card>>,
    /// Any additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Extras,
}

impl CardList {
    /// Iterate over the standard cards, treating a missing list as empty.
    pub fn iter(&self) -> std::slice::Iter<'_, Card> {
        self.items.as_deref().unwrap_or_default().iter()
    }

    /// Iterate over standard cards **and** support cards.
    ///
    /// Use this when you need every card in the game; [`Self::iter`] only
    /// yields the regular deck cards.
    pub fn iter_all(&self) -> impl Iterator<Item = &Card> {
        self.iter()
            .chain(self.support_items.as_deref().unwrap_or_default())
    }

    /// Number of standard cards.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.as_ref().map_or(0, Vec::len)
    }

    /// Number of standard cards plus support cards.
    #[must_use]
    pub fn len_all(&self) -> usize {
        self.len() + self.support_items.as_ref().map_or(0, Vec::len)
    }

    /// Whether the response contained no standard cards.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<'a> IntoIterator for &'a CardList {
    type Item = &'a Card;
    type IntoIter = std::slice::Iter<'a, Card>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn iter_all_includes_support_cards() {
        let list: CardList = serde_json::from_value(json!({
            "items": [{ "name": "Knight" }],
            "supportItems": [{ "name": "Tower Princess" }]
        }))
        .unwrap();

        assert_eq!(list.len(), 1);
        assert_eq!(list.len_all(), 2);

        let names = list
            .iter_all()
            .filter_map(|card| card.name.as_ref().and_then(Localized::as_str))
            .collect::<Vec<_>>();
        assert_eq!(names, ["Knight", "Tower Princess"]);
    }
}
