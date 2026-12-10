//! End-to-end tests for the `clash-royale` binary.
//!
//! The binary only exists with the `cli` feature, so these tests are skipped
//! unless it is enabled:
//!
//! ```bash
//! cargo test --features cli --test cli
//! ```

#![cfg(feature = "cli")]

use std::process::Stdio;

use serde_json::Value;
use tokio::process::Command;
use wiremock::matchers::{header, method, path, query_param, query_param_is_missing};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn command(server: &MockServer) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_clash-royale"));
    command
        .env("CLASH_ROYALE_API_TOKEN", "test-token")
        .arg("--base-url")
        .arg(server.uri())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

async fn run(mut command: Command) -> (Option<i32>, String, String) {
    let output = command.output().await.expect("the binary runs");
    (
        output.status.code(),
        String::from_utf8(output.stdout).expect("stdout is UTF-8"),
        String::from_utf8(output.stderr).expect("stderr is UTF-8"),
    )
}

#[tokio::test]
async fn catalog_needs_no_token_and_prints_json_when_piped() {
    let mut command = Command::new(env!("CARGO_BIN_EXE_clash-royale"));
    command
        .env_remove("CLASH_ROYALE_API_TOKEN")
        .env_remove("CLASH_ROYALE_TOKEN_API")
        .args(["catalog", "--json"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let (code, stdout, stderr) = run(command).await;
    assert_eq!(code, Some(0), "stderr: {stderr}");

    let endpoints: Value = serde_json::from_str(&stdout).expect("catalog is JSON");
    let endpoints = endpoints.as_array().expect("catalog is an array");
    assert!(!endpoints.is_empty());
    assert!(endpoints
        .iter()
        .any(|endpoint| endpoint["command"] == "cards.all"));
}

#[tokio::test]
async fn cards_are_printed_as_json() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/cards"))
        .and(header("authorization", "Bearer test-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "items": [{ "id": 26000000, "name": "Knight" }],
            "supportItems": [{ "id": 159000000, "name": "Tower Princess" }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let mut command = command(&server);
    command.args(["cards", "--json"]);

    let (code, stdout, stderr) = run(command).await;
    assert_eq!(code, Some(0), "stderr: {stderr}");

    let cards: Value = serde_json::from_str(&stdout).expect("cards is JSON");
    assert_eq!(cards["items"][0]["name"], "Knight");
    assert_eq!(cards["supportItems"][0]["name"], "Tower Princess");

    server.verify().await;
}

#[tokio::test]
async fn members_all_streams_one_object_per_line() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/clans/%232PP/members"))
        .and(query_param("limit", "1"))
        .and(query_param_is_missing("after"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "items": [{ "name": "First", "tag": "#A" }],
            "paging": { "cursors": { "after": "cursor-1" } }
        })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/clans/%232PP/members"))
        .and(query_param("after", "cursor-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "items": [{ "name": "Second", "tag": "#B" }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let mut command = command(&server);
    command.args(["members", "2PP", "--all", "--limit", "1", "--jsonl"]);

    let (code, stdout, stderr) = run(command).await;
    assert_eq!(code, Some(0), "stderr: {stderr}");

    let names = stdout
        .lines()
        .map(|line| {
            let member: Value = serde_json::from_str(line).expect("each line is JSON");
            member["name"]
                .as_str()
                .expect("name is a string")
                .to_owned()
        })
        .collect::<Vec<_>>();
    assert_eq!(names, ["First", "Second"]);

    server.verify().await;
}

#[tokio::test]
async fn api_errors_are_json_and_use_a_stable_exit_code() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/players/%23LPP289"))
        .respond_with(ResponseTemplate::new(404).set_body_json(serde_json::json!({
            "reason": "notFound",
            "message": "Player not found"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let mut command = command(&server);
    command.args(["player", "LPP289", "--json"]);

    let (code, stdout, stderr) = run(command).await;
    assert_eq!(code, Some(3));
    assert!(stdout.is_empty());

    let payload: Value = serde_json::from_str(stderr.trim()).expect("errors are JSON");
    assert_eq!(payload["error"]["kind"], "not_found");
    assert_eq!(payload["error"]["status"], 404);
    assert_eq!(payload["error"]["reason"], "notFound");

    server.verify().await;
}

#[tokio::test]
async fn missing_token_fails_before_any_request() {
    let mut command = Command::new(env!("CARGO_BIN_EXE_clash-royale"));
    command
        .env_remove("CLASH_ROYALE_API_TOKEN")
        .env_remove("CLASH_ROYALE_TOKEN_API")
        .args(["cards", "--json"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let (code, stdout, stderr) = run(command).await;
    assert_eq!(code, Some(2));
    assert!(stdout.is_empty());

    let payload: Value = serde_json::from_str(stderr.trim()).expect("errors are JSON");
    assert_eq!(payload["error"]["kind"], "missing_token");
}
