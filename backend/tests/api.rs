use axum::{body::Body, http::Request};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

async fn get(uri: &str) -> (u16, Value) {
    let res = luckyhomenumber::api::router()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status().as_u16();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn check_returns_reading() {
    let (status, body) = get("/api/check?address=1488%2F186").await;
    assert_eq!(status, 200);
    assert_eq!(body["address"], "1488/186");
    assert_eq!(body["number"], 9);
    assert_eq!(body["verdict"], "good");
    assert!(body["message"]
        .as_str()
        .unwrap()
        .starts_with("Your address number 1488/186 is good"));
}

#[tokio::test]
async fn check_bad_number() {
    let (status, body) = get("/api/check?address=12").await;
    assert_eq!(status, 200);
    assert_eq!(body["number"], 3);
    assert_eq!(body["verdict"], "bad");
}

#[tokio::test]
async fn missing_address_is_400() {
    let (status, body) = get("/api/check").await;
    assert_eq!(status, 400);
    assert_eq!(
        body["error"],
        "You have to specify your home address e.g. 1314/123"
    );
    let (status, _) = get("/api/check?address=%20%20").await;
    assert_eq!(status, 400);
}

#[tokio::test]
async fn too_long_is_400() {
    let long = "1".repeat(201);
    let (status, _) = get(&format!("/api/check?address={long}")).await;
    assert_eq!(status, 400);
}

#[tokio::test]
async fn health() {
    let res = luckyhomenumber::api::router()
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status().as_u16(), 200);
}
