use std::time::Duration;

use clash_royale_api::{ApiErrorKind, Client, Error, Paging};
use serde_json::json;
use wiremock::matchers::{header, method, path, query_param, query_param_is_missing};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn client(server: &MockServer) -> Client {
    Client::builder()
        .token("test-token")
        .base_url(server.uri())
        .max_retries(1)
        .retry_backoff(Duration::from_millis(1))
        .max_retry_delay(Duration::from_millis(5))
        .build()
        .unwrap()
}

#[tokio::test]
async fn player_request_normalizes_tag_and_sends_auth() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/players/%23LPP289"))
        .and(header("authorization", "Bearer test-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "tag": "#LPP289",
            "name": "André",
            "trophies": 9000,
            "futureField": "kept"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let api = client(&server);
    let player = api.players().get("lpp289").await.unwrap();

    assert_eq!(player.name.as_deref(), Some("André"));
    assert_eq!(player.trophies, Some(9000));
    assert_eq!(player.extra.get("futureField"), Some(&json!("kept")));
    server.verify().await;
}

#[tokio::test]
async fn cards_all_returns_every_card_including_support_cards() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/cards"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [{ "id": 26000000, "name": "Knight" }],
            "supportItems": [{ "id": 159000000, "name": "Tower Princess" }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let api = client(&server);
    let cards = api.cards().all().await.unwrap();

    assert_eq!(cards.len(), 1);
    assert_eq!(cards.support_items.as_ref().map(Vec::len), Some(1));
    assert_eq!(
        cards.items.as_ref().unwrap()[0]
            .name
            .as_ref()
            .unwrap()
            .as_str(),
        Some("Knight")
    );
}

#[tokio::test]
async fn retries_throttled_requests_before_succeeding() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/cards"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("retry-after", "0")
                .set_body_json(json!({ "reason": "rateLimit" })),
        )
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/cards"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "items": [] })))
        .expect(1)
        .mount(&server)
        .await;

    let api = client(&server);
    let cards = api.cards().all().await.unwrap();
    assert!(cards.is_empty());
}

#[tokio::test]
async fn maps_api_errors_to_actionable_structured_errors() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/cards"))
        .respond_with(ResponseTemplate::new(403).set_body_json(json!({
            "reason": "accessDenied",
            "message": "Invalid authorization"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let api = client(&server);
    let error = api.cards().all().await.unwrap_err();

    assert!(matches!(error, Error::Api(_)));
    assert_eq!(error.status(), Some(403));
    assert_eq!(error.kind(), Some(ApiErrorKind::Authentication));
    assert!(error.to_string().contains("whitelisted"));
}

#[tokio::test]
async fn paged_responses_can_fetch_the_next_page_and_collect_everything() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/clans/%232PP/members"))
        .and(query_param("limit", "1"))
        .and(query_param_is_missing("after"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [{ "name": "First" }],
            "paging": { "cursors": { "after": "cursor-1" } }
        })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/clans/%232PP/members"))
        .and(query_param("after", "cursor-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [{ "name": "Second" }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let api = client(&server);
    let page = api
        .clans()
        .members("2PP", Paging::new().limit(1))
        .await
        .unwrap();

    assert!(page.has_more());
    assert_eq!(page.len(), 1);

    let all = page.all().await.unwrap();
    let names: Vec<_> = all
        .iter()
        .filter_map(|member| member.name.clone())
        .collect();
    assert_eq!(names, ["First", "Second"]);
}

#[tokio::test]
async fn invalid_tags_fail_before_making_a_request() {
    let server = MockServer::start().await;
    let api = client(&server);

    let error = api.players().get("not a tag!").await.unwrap_err();

    assert!(matches!(error, Error::InvalidTag { .. }));
    assert_eq!(error.status(), None);
    server.verify().await;
}

#[tokio::test]
async fn base_url_without_trailing_slash_keeps_its_path() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/cards"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "items": [] })))
        .expect(1)
        .mount(&server)
        .await;

    let api = Client::builder()
        .token("test-token")
        .base_url(format!("{}/v1", server.uri()))
        .build()
        .unwrap();

    let cards = api.cards().all().await.unwrap();
    assert!(cards.is_empty());
    server.verify().await;
}

#[tokio::test]
async fn raw_rejects_absolute_urls_and_path_traversal() {
    let server = MockServer::start().await;
    let api = client(&server);

    for path in [
        "https://evil.example/steal",
        "//evil.example/steal",
        "../players",
        "..%2fplayers",
        "..\\players",
        "cards?injected=1",
    ] {
        let error = api.raw().get(path).await.unwrap_err();
        assert!(
            matches!(error, Error::Config(_)),
            "{path:?} should be rejected, got {error}"
        );
    }

    server.verify().await;
}

#[tokio::test]
async fn all_stops_when_the_api_repeats_a_cursor() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/clans/%232PP/members"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [{ "name": "Again" }],
            "paging": { "cursors": { "after": "same-cursor" } }
        })))
        .expect(2)
        .mount(&server)
        .await;

    let api = client(&server);
    let page = tokio::time::timeout(
        Duration::from_secs(2),
        api.clans().members("2PP", Paging::new().limit(1)),
    )
    .await
    .expect("the first page arrives")
    .unwrap();

    let all = tokio::time::timeout(Duration::from_secs(2), page.all())
        .await
        .expect("all() must not loop forever")
        .unwrap();

    assert_eq!(all.len(), 2);
    server.verify().await;
}
