//! The Vyse account and YouTube have independent sessions and transports.
pub use vyse_community::{Error, Reply, Request};

pub async fn request(dir: std::path::PathBuf, token: String, req: Request) -> Result<Reply, Error> {
    if let Ok(url) = std::env::var("VYSE_COMMUNITY_URL") {
        if !url.starts_with("https://") && url != "http://127.0.0.1:7356" {
            return Err(Error::Offline);
        }
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(std::time::Duration::from_secs(12))
            .build()
            .map_err(|_| Error::Offline)?;
        let bytes = client
            .post(format!("{}/v1/community", url.trim_end_matches('/')))
            .bearer_auth(token)
            .header("Content-Type", "application/json")
            .body(serde_json::to_vec(&req).map_err(|_| Error::Invalid)?)
            .send()
            .await
            .map_err(|_| Error::Offline)?
            .error_for_status()
            .map_err(|_| Error::Offline)?
            .bytes()
            .await
            .map_err(|_| Error::Offline)?;
        return serde_json::from_slice(&bytes).map_err(|_| Error::Offline)?;
    }
    tokio::task::spawn_blocking(move || {
        let db = rusqlite::Connection::open(dir.join("community.sqlite"))?;
        vyse_community::run(&db, &token, req)
    })
    .await
    .map_err(|_| Error::Offline)?
}
