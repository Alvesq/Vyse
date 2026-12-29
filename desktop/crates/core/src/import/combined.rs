//! Build a single review job from public playlist metadata and existing YouTube tracks.
use super::*;

#[derive(Default, Clone)]
pub struct Combined {
    tracks: Vec<SourceTrack>,
    direct: HashMap<String, SongItem>,
}
impl Combined {
    fn add(&mut self, s: SongItem) {
        if s.video_id.is_empty() {
            return;
        }
        let id = format!("yt:{}", s.video_id);
        self.tracks.push(SourceTrack {
            id: Some(id.clone()),
            title: s.title.clone(),
            artists: vec![s.artists.clone()],
            album: s.album.clone(),
            ..Default::default()
        });
        self.direct.insert(id, s);
    }
    fn job(self, gen: u64, name: String) -> Job {
        let list = SourceList {
            kind: ListKind::Playlist,
            name,
            owner: None,
            cover: None,
            url: None,
            tracks: self.tracks,
            skipped: 0,
            truncated: false,
        };
        let mut job = Job::new(gen, vec![list]);
        for (key, song) in self.direct {
            if let Some(&index) = job.index.get(&key) {
                job.resolve(index, (Tier::Matched, Some(song), vec![]));
            }
        }
        job.picked = vec![0];
        job
    }
}

fn apple_tracks(html: &str) -> Result<Vec<SourceTrack>, String> {
    let raw = html
        .split_once("id=\"serialized-server-data\"")
        .and_then(|(_, s)| s.split_once('>'))
        .and_then(|(_, s)| s.split_once("</script>"))
        .ok_or("apple_private")?
        .0;
    let root: serde_json::Value = serde_json::from_str(raw).map_err(|_| "apple_private")?;
    let sections =
        root.pointer("/data/0/data/sections").and_then(|v| v.as_array()).ok_or("apple_private")?;
    let mut tracks = Vec::new();
    let mut count = None;
    for section in sections {
        match section["itemKind"].as_str() {
            Some("containerDetailHeaderLockup") => {
                count = section["items"][0]["trackCount"].as_u64()
            }
            Some("trackLockup") => {
                for song in section["items"].as_array().into_iter().flatten() {
                    let title = song["title"].as_str().ok_or("apple_incomplete")?;
                    let artist = song["artistName"].as_str().ok_or("apple_incomplete")?;
                    tracks.push(SourceTrack {
                        title: title.to_owned(),
                        artists: vec![artist.to_owned()],
                        duration_ms: song["duration"].as_u64(),
                        album: song
                            .pointer("/tertiaryLinks/0/title")
                            .and_then(|a| a.as_str())
                            .map(str::to_owned),
                        explicit: song["showExplicitBadge"].as_bool(),
                        ..Default::default()
                    });
                }
            }
            _ => {}
        }
    }
    if tracks.is_empty() {
        return Err("apple_private".into());
    }
    if count.is_some_and(|n| n > tracks.len() as u64) {
        return Err("apple_incomplete".into());
    }
    Ok(tracks)
}
async fn apple(link: &str) -> Result<Vec<SourceTrack>, String> {
    let mut url = reqwest::Url::parse(link).map_err(|_| "apple_link")?;
    if url.scheme() != "https"
        || url.host_str() != Some("music.apple.com")
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || !url.path().contains("/playlist/")
    {
        return Err("apple_link".into());
    }
    url.set_query(None);
    url.set_fragment(None);
    let mut r = crate::http::client()
        .get(url)
        .timeout(Duration::from_secs(25))
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|_| "apple_private")?;
    let mut data = vec![];
    while let Some(chunk) = r.chunk().await.map_err(|_| "apple_private")? {
        if data.len() + chunk.len() > 24_000_000 {
            return Err("apple_incomplete".into());
        }
        data.extend_from_slice(&chunk);
    }
    apple_tracks(std::str::from_utf8(&data).map_err(|_| "apple_private")?)
}

pub async fn prepare(
    state: &AppState,
    links: [String; 3],
    songs: Vec<SongItem>,
) -> Result<Combined, String> {
    let mut combined = Combined::default();
    for song in songs {
        combined.add(song);
    }
    let [sp, yt, am] = links;
    if !sp.is_empty() {
        let Some((LinkKind::Playlist, id)) = spotify::parse_link(&sp) else {
            return Err("not_spotify".into());
        };
        let src = spotify::read_link(LinkKind::Playlist, &id).await?;
        if src.truncated || src.skipped > 0 {
            return Err("spotify_incomplete".into());
        }
        if src.tracks.is_empty() {
            return Err("spotify_empty".into());
        }
        combined.tracks.extend(src.tracks);
    }
    if !yt.is_empty() {
        let target = crate::ytlink::parse(&yt).filter(|t| t.kind == "playlist").ok_or("yt_link")?;
        let client = metadata_client(state)?;
        let page = state.it.playlist(client, &target.id, None).await.map_err(|_| "yt_link")?;
        if page.items.is_empty() {
            return Err("yt_link".into());
        }
        for song in page.items {
            combined.add(song);
        }
        let mut token = page.continuation;
        let mut visited = HashSet::new();
        while let Some(next) = token {
            if !visited.insert(next.clone()) {
                return Err("yt_incomplete".into());
            }
            let page =
                state.it.playlist_continuation(client, &next).await.map_err(|_| "yt_incomplete")?;
            token = page.continuation;
            for song in page.items {
                combined.add(song);
            }
        }
    }
    if !am.is_empty() {
        combined.tracks.extend(apple(&am).await?);
    }
    if combined.tracks.is_empty() {
        return Err("nothing_read".into());
    }
    Ok(combined)
}

pub fn start(state: &Arc<AppState>, name: String, combined: Combined) -> Result<Snapshot, String> {
    if let Some(until) = cooldown(state) {
        return Err(Halt::Cooldown(until).code());
    }
    let mut g = IMPORT.lock().unwrap();
    if g.job.as_ref().is_some_and(|j| j.running() || j.phase == Phase::Review) {
        return Err("busy".into());
    }
    g.gen += 1;
    let gen = g.gen;
    let job = combined.job(gen, name);
    let result = job.snapshot();
    g.job = Some(job);
    drop(g);
    crate::rt::spawn(run_matching(Arc::clone(state), gen));
    Ok(result)
}

#[test]
fn combines_direct_and_external_matches_once() {
    let mut c = Combined::default();
    let song =
        SongItem { video_id: "test1234567".into(), title: "One".into(), ..Default::default() };
    c.add(song.clone());
    c.add(song.clone());
    c.tracks.push(SourceTrack { title: "One".into(), ..Default::default() });
    let mut job = c.job(1, "Mixed".into());
    assert_eq!(job.rows.len(), 2);
    assert_eq!(job.rows[0].tier, Tier::Matched);
    job.resolve(1, (Tier::Matched, Some(song), vec![]));
    assert_eq!(songs_for(&job, &job.lists[0].keys).0.len(), 1);
    assert!(job.lists[0].url.is_none());
}
#[test]
fn apple_reports_partial_catalog_pages() {
    let html = r#"<script id="serialized-server-data">{"data":[{"data":{"sections":[{"itemKind":"containerDetailHeaderLockup","items":[{"trackCount":1}]},{"itemKind":"trackLockup","items":[{"title":"Demo","artistName":"Artist","duration":155000}]}]}}]}</script>"#;
    assert_eq!(apple_tracks(html).unwrap()[0].duration_ms, Some(155000));
    assert!(apple_tracks(&html.replace("Count\":1", "Count\":2")).is_err());
}
