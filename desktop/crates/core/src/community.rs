//! The Vyse account and YouTube have independent sessions and transports.
pub use vyse_community::{Error, Reply, Request};

pub async fn request(dir: std::path::PathBuf, token: String, req: Request) -> Result<Reply, Error> {
    tokio::task::spawn_blocking(move || {
        let db = rusqlite::Connection::open(dir.join("community.sqlite"))?;
        vyse_community::run(&db, &token, req)
    })
    .await
    .map_err(|_| Error::Offline)?
}
