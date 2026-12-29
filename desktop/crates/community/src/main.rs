//! Deploy behind a TLS reverse proxy. Only expose the loopback port to that proxy.
use axum::{extract::DefaultBodyLimit, http::HeaderMap, routing::post, Json, Router};
use std::sync::Arc;
use vyse_community::{Error, Reply, Request};
fn service(path: std::path::PathBuf) -> Router {
    let permits = Arc::new(tokio::sync::Semaphore::new(4));
    Router::new()
        .route(
            "/v1/community",
            post(move |headers: HeaderMap, Json(req): Json<Request>| async move {
                let token = headers
                    .get("authorization")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.strip_prefix("Bearer "))
                    .unwrap_or_default()
                    .to_owned();
                let Ok(permit) = permits.try_acquire_owned() else {
                    return Json(Err(Error::Offline));
                };
                let result = tokio::task::spawn_blocking(move || -> Result<Reply, Error> {
                    let _permit = permit;
                    let db = rusqlite::Connection::open(path)?;
                    vyse_community::run(&db, &token, req)
                })
                .await
                .unwrap_or(Err(Error::Offline));
                Json(result)
            }),
        )
        .layer(DefaultBodyLimit::max(65536))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = service("vyse-community.sqlite".into());
    axum::serve(tokio::net::TcpListener::bind("127.0.0.1:7356").await?, app).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{to_bytes, Body},
        http::Request as Http,
    };
    use tower::ServiceExt;

    // Exercise the HTTP codec and authorization header without a server,
    // network access, real credentials or access to any user's database.
    async fn rpc(app: &Router, token: &str, req: Request) -> Result<Reply, Error> {
        let req = Http::post("/v1/community")
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {token}"))
            .body(Body::from(serde_json::to_vec(&req).unwrap()))
            .unwrap();
        let answer = app.clone().oneshot(req).await.unwrap();
        assert_eq!(answer.status(), 200);
        let bytes = to_bytes(answer.into_body(), 65536).await.unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    async fn router_roundtrip_uses_bearer_and_isolates_profiles() {
        let dir = tempfile::tempdir().unwrap();
        let app = service(dir.path().join("fixture.sqlite"));
        let register = |name: &str| Request::Register {
            name: name.into(),
            password: "fixture-only-123".into(),
        };
        let a = rpc(&app, "", register("fixture_a")).await.unwrap().token.unwrap();
        let b = rpc(&app, "", register("fixture_b")).await.unwrap().token.unwrap();
        rpc(&app, &a, Request::Post { text: "test".into() }).await.unwrap();
        assert_eq!(rpc(&app, &b, Request::Chat).await.unwrap().chat[0].1, "test");
        let like =
            Request::Like { id: "x".into(), track: Some(serde_json::json!({"video_id":"x"})) };
        assert_eq!(rpc(&app, &a, like).await.unwrap().likes.unwrap().len(), 1);
        assert!(rpc(&app, &b, Request::Profile).await.unwrap().likes.unwrap().is_empty());
        rpc(&app, &a, Request::Logout).await.unwrap();
        assert!(matches!(rpc(&app, &a, Request::Profile).await, Err(Error::Denied)));
    }
}
