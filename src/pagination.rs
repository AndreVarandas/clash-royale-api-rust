//! Pagination primitives.
//!
//! Endpoints that can return many results answer with a [`Page`]. Iterate its
//! items, fetch the next page explicitly, or collect the whole result set:
//!
//! ```no_run
//! use clash_royale_api::{Client, Paging};
//!
//! # async fn example() -> clash_royale_api::Result<()> {
//! let api = Client::from_env()?;
//! let page = api.clans().members("2PP", Paging::new().limit(10)).await?;
//! for member in &page.items {
//!     println!("{}", member.name.clone().unwrap_or_default());
//! }
//! let everyone = page.all().await?;
//! # Ok(())
//! # }
//! ```

use std::ops::Deref;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::Result;
use crate::transport::SharedTransport;

/// Options accepted by paginated endpoints.
///
/// ```
/// use clash_royale_api::Paging;
///
/// let paging = Paging::new().limit(25);
/// assert_eq!(paging.limit, Some(25));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Paging {
    /// Maximum number of items to return in this page.
    pub limit: Option<u32>,
    /// Opaque cursor for the next page.
    pub after: Option<String>,
    /// Opaque cursor for the previous page.
    pub before: Option<String>,
}

impl Paging {
    /// No options: the API chooses the page size.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the page size.
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Ask for the page after this cursor.
    #[must_use]
    pub fn after(mut self, cursor: impl Into<String>) -> Self {
        self.after = Some(cursor.into());
        self
    }

    /// Ask for the page before this cursor.
    #[must_use]
    pub fn before(mut self, cursor: impl Into<String>) -> Self {
        self.before = Some(cursor.into());
        self
    }
}

/// The cursors returned by the API with a page.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cursors {
    /// Cursor for the next page, when one exists.
    pub after: Option<String>,
    /// Cursor for the previous page, when one exists.
    pub before: Option<String>,
}

/// One page of results.
#[derive(Debug, Clone)]
pub struct Page<T> {
    /// The items on this page.
    pub items: Vec<T>,
    /// The cursors returned by the API, if any.
    pub cursors: Option<Cursors>,
    /// The original response body, untouched.
    pub raw: Value,
    next: Option<NextPage>,
}

impl<T> Page<T> {
    pub(crate) fn new(
        items: Vec<T>,
        cursors: Option<Cursors>,
        raw: Value,
        next: Option<NextPage>,
    ) -> Self {
        Self {
            items,
            cursors,
            raw,
            next,
        }
    }

    /// Number of items on this page.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether this page is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Iterate over this page's items.
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.items.iter()
    }

    /// Take the items, discarding pagination metadata.
    #[must_use]
    pub fn into_items(self) -> Vec<T> {
        self.items
    }
}

impl<T: DeserializeOwned> Page<T> {
    /// Whether there are more pages after this one.
    #[must_use]
    pub fn has_more(&self) -> bool {
        self.next.is_some()
    }

    /// Fetch the next page, or `None` when this was the last one.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or decoding fails.
    pub async fn next_page(&self) -> Result<Option<Self>> {
        match &self.next {
            Some(next) => Ok(Some(next.fetch().await?)),
            None => Ok(None),
        }
    }

    /// Fetch every remaining page and return all items in order.
    ///
    /// Stops if the API repeats a cursor, so a misbehaving server cannot make
    /// this loop forever.
    ///
    /// # Errors
    ///
    /// Returns an error when any request or decoding fails.
    pub async fn all(mut self) -> Result<Vec<T>> {
        let mut last_cursor = self
            .cursors
            .as_ref()
            .and_then(|cursors| cursors.after.clone());

        while let Some(page) = self.next_page().await? {
            let next_cursor = page
                .cursors
                .as_ref()
                .and_then(|cursors| cursors.after.clone());
            let repeated_cursor = next_cursor.is_some() && next_cursor == last_cursor;
            last_cursor = next_cursor;

            let Self {
                items,
                cursors,
                raw,
                next,
            } = page;
            self.items.extend(items);
            self.cursors = cursors;
            self.raw = raw;
            self.next = next;

            if repeated_cursor {
                break;
            }
        }
        Ok(self.items)
    }
}

impl<T> Deref for Page<T> {
    type Target = [T];

    fn deref(&self) -> &Self::Target {
        &self.items
    }
}

impl<T> IntoIterator for Page<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

impl<'a, T> IntoIterator for &'a Page<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

impl<T> From<Page<T>> for Vec<T> {
    fn from(page: Page<T>) -> Self {
        page.items
    }
}

/// Serializes as the original API response body.
///
/// This preserves the API's exact shape (including `paging` and any fields this
/// crate does not model), so a web handler can return a page directly:
///
/// ```no_run
/// # async fn handler() -> Result<axum::Json<clash_royale_api::Page<clash_royale_api::ClanMember>>, Box<dyn std::error::Error>> {
/// # let api = clash_royale_api::Client::from_env()?;
/// let page = api
///     .clans()
///     .members("2PP", clash_royale_api::Paging::new())
///     .await?;
/// Ok(axum::Json(page))
/// # }
/// ```
///
/// If you mutate the public `items` field, serialize `items` yourself; this
/// implementation always reflects `raw`.
impl<T> Serialize for Page<T> {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.raw.serialize(serializer)
    }
}

#[derive(Debug, Clone)]
pub(crate) struct NextPage {
    transport: SharedTransport,
    path: String,
    params: Vec<(String, String)>,
    items_key: &'static str,
}

impl NextPage {
    pub(crate) fn new(
        transport: SharedTransport,
        path: String,
        params: Vec<(String, String)>,
        items_key: &'static str,
    ) -> Self {
        Self {
            transport,
            path,
            params,
            items_key,
        }
    }

    async fn fetch<T: DeserializeOwned>(&self) -> Result<Page<T>> {
        crate::resources::fetch_page(
            &self.transport,
            &self.path,
            self.params.clone(),
            self.items_key,
        )
        .await
    }
}

/// Extract paging cursors from the response shapes the API is known to use.
pub(crate) fn cursors_from_raw(raw: &Value) -> Option<Cursors> {
    let object = raw.as_object()?;

    let cursors = object
        .get("paging")
        .and_then(|paging| paging.get("cursors"))
        .or_else(|| object.get("cursors"))
        .or_else(|| object.get("paging"))
        .unwrap_or(raw);

    let after = cursors
        .get("after")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);
    let before = cursors
        .get("before")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);

    if after.is_none() && before.is_none() {
        return None;
    }

    Some(Cursors { after, before })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_documented_cursor_shape() {
        let raw = json!({
            "items": [],
            "paging": { "cursors": { "after": "abc" } }
        });
        let cursors = cursors_from_raw(&raw).unwrap();
        assert_eq!(cursors.after.as_deref(), Some("abc"));
        assert_eq!(cursors.before, None);
    }

    #[test]
    fn reads_flat_cursor_shapes() {
        let raw = json!({ "items": [], "after": "next" });
        assert_eq!(
            cursors_from_raw(&raw).unwrap().after.as_deref(),
            Some("next")
        );

        let raw = json!({ "items": [], "paging": { "before": "prev" } });
        assert_eq!(
            cursors_from_raw(&raw).unwrap().before.as_deref(),
            Some("prev")
        );
    }

    #[test]
    fn no_cursors_means_no_paging() {
        assert!(cursors_from_raw(&json!({ "items": [] })).is_none());
        assert!(cursors_from_raw(&json!([])).is_none());
    }

    #[test]
    fn paging_is_a_builder() {
        let paging = Paging::new().limit(5).after("a").before("b");
        assert_eq!(paging.limit, Some(5));
        assert_eq!(paging.after.as_deref(), Some("a"));
        assert_eq!(paging.before.as_deref(), Some("b"));
    }

    #[test]
    fn page_serializes_as_the_original_response() {
        let raw = json!({
            "items": [1, 2],
            "paging": { "cursors": { "after": "next" } },
            "futureField": "kept"
        });
        let page: Page<u32> = Page::new(vec![1, 2], None, raw.clone(), None);

        assert_eq!(serde_json::to_value(&page).unwrap(), raw);
    }
}
