//! Same service for a private installation on disk and the optional shared hub.
use argon2::{password_hash::SaltString, Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use rand::{rngs::OsRng, RngCore};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Serialize, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case")]
pub enum Request {
    Register { name: String, password: String },
    Login { name: String, password: String },
    Profile,
    Like { id: String, track: Option<serde_json::Value> },
    Post { text: String },
    Chat,
    Logout,
}

#[derive(Serialize, Deserialize, Default)]
pub struct Reply {
    pub token: Option<String>,
    pub name: String,
    pub likes: Option<Vec<serde_json::Value>>,
    pub chat: Vec<(String, String)>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub enum Error {
    Invalid,
    Taken,
    Denied,
    Offline,
}
impl From<rusqlite::Error> for Error {
    fn from(_: rusqlite::Error) -> Self {
        Self::Offline
    }
}

pub fn run(db: &Connection, token: &str, req: Request) -> Result<Reply, Error> {
    db.busy_timeout(std::time::Duration::from_secs(3))?;
    db.execute_batch("
        CREATE TABLE IF NOT EXISTS profiles(name TEXT PRIMARY KEY COLLATE NOCASE, hash TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS sessions(id BLOB PRIMARY KEY, owner TEXT, expires INTEGER);
        CREATE TABLE IF NOT EXISTS likes(owner TEXT, id TEXT, track TEXT, PRIMARY KEY(owner,id));
        CREATE TABLE IF NOT EXISTS chat(seq INTEGER PRIMARY KEY, owner TEXT, body TEXT);
    ")?;
    let mut response = Reply::default();
    let signup = matches!(req, Request::Register { .. });
    let digest = Sha256::digest(token.as_bytes());
    let name = match &req {
        Request::Register { name, password } | Request::Login { name, password } => {
            let name = name.trim().to_ascii_lowercase();
            if !(3..=28).contains(&name.len())
                || !name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
                || !(10..=256).contains(&password.len())
            {
                return Err(Error::Invalid);
            }
            if signup {
                let hash = Argon2::default()
                    .hash_password(password.as_bytes(), &SaltString::generate(&mut OsRng))
                    .map_err(|_| Error::Offline)?
                    .to_string();
                if db
                    .execute("INSERT OR IGNORE INTO profiles VALUES(?1,?2)", params![name, hash])?
                    == 0
                {
                    return Err(Error::Taken);
                }
            } else {
                let hash: String = db
                    .query_row("SELECT hash FROM profiles WHERE name=?1", [&name], |r| r.get(0))
                    .optional()?
                    .ok_or(Error::Denied)?;
                let parsed = PasswordHash::new(&hash).map_err(|_| Error::Denied)?;
                Argon2::default()
                    .verify_password(password.as_bytes(), &parsed)
                    .map_err(|_| Error::Denied)?;
            }
            let mut data = [0u8; 32];
            OsRng.fill_bytes(&mut data);
            let key: String = data.iter().map(|x| format!("{x:02x}")).collect();
            db.execute("DELETE FROM sessions WHERE expires<=unixepoch()", [])?;
            db.execute(
                "INSERT INTO sessions VALUES(?1,?2,unixepoch()+86400)",
                params![Sha256::digest(key.as_bytes()).to_vec(), name],
            )?;
            response.token = Some(key);
            name
        }
        _ => db
            .query_row(
                "SELECT owner FROM sessions WHERE id=?1 AND expires>unixepoch()",
                [&digest[..]],
                |r| r.get(0),
            )
            .optional()?
            .ok_or(Error::Denied)?,
    };
    match &req {
        Request::Like { id, track } => {
            if id.is_empty() || id.len() > 256 {
                return Err(Error::Invalid);
            }
            if let Some(track) = track {
                let json = track.to_string();
                if json.len() > 32768 {
                    return Err(Error::Invalid);
                }
                db.execute(
                    "INSERT OR REPLACE INTO likes VALUES(?1,?2,?3)",
                    params![name, id, json],
                )?;
            } else {
                db.execute("DELETE FROM likes WHERE owner=?1 AND id=?2", params![name, id])?;
            }
        }
        Request::Post { text } => {
            let body = text.trim();
            if body.is_empty() || body.chars().count() > 500 || body.chars().any(char::is_control) {
                return Err(Error::Invalid);
            }
            db.execute("INSERT INTO chat(owner,body) VALUES(?1,?2)", params![name, body])?;
            db.execute("DELETE FROM chat WHERE seq <= (SELECT max(seq) FROM chat)-500", [])?;
        }
        Request::Logout => {
            db.execute("DELETE FROM sessions WHERE id=?1", [&digest[..]])?;
            return Ok(response);
        }
        _ => {}
    }
    response.name = name;
    if !matches!(req, Request::Chat | Request::Post { .. }) {
        let mut q = db.prepare("SELECT track FROM likes WHERE owner=?1 ORDER BY rowid DESC")?;
        let rows = q.query_map([&response.name], |r| r.get::<_, String>(0))?;
        response.likes = Some(rows.filter_map(|s| serde_json::from_str(&s.ok()?).ok()).collect());
    }
    if !matches!(req, Request::Like { .. }) {
        let mut q = db.prepare("SELECT owner,body FROM chat ORDER BY seq DESC LIMIT 50")?;
        response.chat =
            q.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<_, _>>()?;
    }
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn login_likes_chat_and_revocation() {
        let db = Connection::open_in_memory().unwrap();
        let request = |name: &str| Request::Register {
            name: name.into(),
            password: "test-fixture-123".into(),
        };
        let a = run(&db, "", request("alice")).unwrap().token.unwrap();
        assert!(matches!(run(&db, "", Request::Chat), Err(Error::Denied)));
        run(&db, &a, Request::Post { text: "hello".into() }).unwrap();
        let like =
            Request::Like { id: "x".into(), track: Some(serde_json::json!({"videoId":"x"})) };
        assert_eq!(run(&db, &a, like).unwrap().likes.unwrap().len(), 1);
        let b = run(&db, "", request("bob")).unwrap();
        assert!(b.likes.unwrap().is_empty());
        assert_eq!(b.chat[0].0, "alice");
        run(&db, &a, Request::Logout).unwrap();
        assert!(matches!(run(&db, &a, Request::Profile), Err(Error::Denied)));
        let back = run(
            &db,
            "",
            Request::Login { name: "alice".into(), password: "test-fixture-123".into() },
        )
        .unwrap();
        assert_eq!(back.likes.unwrap().len(), 1);
    }
}
