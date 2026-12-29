//! Rank the personalized home shelves in place. Never reorder curated
//! playlists, mix queues, charts or search results.
use crate::state::AppState;
use innertube::{models::browse::Section, SongItem};
use std::collections::HashMap;
use std::sync::Arc;

pub async fn personalize(st: &Arc<AppState>, shelves: &mut [Section]) {
    let owner = st.db.link_channel();
    let snapshot = st.account_snapshot();
    let channel =
        snapshot["channelId"].as_str().or_else(|| snapshot["email"].as_str()).unwrap_or("");
    if snapshot["signedIn"] != true {
        return;
    }
    let Ok(client) = crate::pages::metadata_client(st) else { return };
    let collect = async {
        tokio::join!(
            st.it.history(client),
            st.it.playlist(client, crate::writes::LIKED_MUSIC_ID, None)
        )
    };
    // The standard signed feed is still useful when a source is unavailable.
    let (played, liked) =
        match tokio::time::timeout(std::time::Duration::from_secs(4), collect).await {
            Ok((history, likes)) => (
                history
                    .unwrap_or_default()
                    .into_iter()
                    .flat_map(|group| group.items)
                    .collect::<Vec<_>>(),
                likes.into_iter().flat_map(|page| page.items).collect::<Vec<_>>(),
            ),
            // A slow upstream should not prevent the two devices from using their local data.
            Err(_) => (Vec::new(), Vec::new()),
        };
    use crate::devicelink::sync::{Pick, Preference};
    if owner != st.db.link_channel() {
        return;
    }
    let local = st.db.search_plays();
    let heard = local
        .iter()
        .take(120)
        .filter_map(|(raw, _, _)| serde_json::from_str::<SongItem>(raw).ok())
        .collect::<Vec<_>>();
    st.taste.refresh(channel, local, &played, &liked);
    let picks = shelves.iter().find(|s| s.kind == Some("quick_picks")).map(|s| {
        s.items
            .iter()
            .filter(|i| i.kind == "song" && !i.is_upload)
            .take(24)
            .map(|i| Pick { id: i.id.clone(), artist: by(i) })
            .collect()
    });
    let votes = liked
        .iter()
        .filter(|s| !s.is_upload)
        .take(100)
        .map(|s| Preference {
            id: s.video_id.clone(),
            artist: s.artists.clone(),
            value: 1,
            at_ms: 0,
        })
        .collect();
    let taste = st.link.publish_taste(&owner, votes, picks);
    rank(shelves, heard.into_iter().chain(played), liked.into_iter());
    for shelf in shelves.iter_mut().filter(|s| s.kind == Some("quick_picks")) {
        shelf.items.sort_by_cached_key(|item| {
            let artist = by(item);
            let mut score = 0;
            let mut affinity = 0;
            for v in &taste.ratings {
                if v.id == item.id {
                    score += i32::from(v.value) * 30;
                }
                if !artist.is_empty() && v.artist.to_lowercase() == artist {
                    affinity += i32::from(v.value) * 3;
                }
            }
            for p in &taste.picks {
                if p.id == item.id {
                    score += 8;
                }
                if !artist.is_empty() && p.artist.to_lowercase() == artist {
                    affinity += 1;
                }
            }
            std::cmp::Reverse(score + affinity.clamp(-12, 12))
        });
    }
}

fn by(item: &innertube::BrowseItem) -> String {
    item.subtitle.as_deref().unwrap_or("").split('•').next().unwrap_or("").trim().to_lowercase()
}

fn rank(
    shelves: &mut [Section],
    history: impl Iterator<Item = SongItem>,
    likes: impl Iterator<Item = SongItem>,
) {
    let mut artists = HashMap::<String, f32>::new();
    let mut tracks = HashMap::<String, f32>::new();
    for (weight, song) in history
        .take(100)
        .enumerate()
        .map(|(i, s)| (2.0 / (1. + i as f32 / 16.), s))
        .chain(likes.take(150).map(|s| (3.0, s)))
    {
        if !song.artists.is_empty() {
            *artists.entry(song.artists.to_lowercase()).or_default() += weight;
        }
        *tracks.entry(song.video_id).or_default() += weight;
    }
    for shelf in shelves {
        if shelf.kind == Some("ranked") || !shelf.items.iter().all(|item| item.kind == "song") {
            continue;
        }
        // Favor familiar artists and give unseen songs a small discovery boost.
        let score = |item: &innertube::BrowseItem| {
            let by = item
                .subtitle
                .as_deref()
                .unwrap_or("")
                .split('•')
                .next()
                .unwrap_or("")
                .trim()
                .to_lowercase();
            let affinity = artists.get(&by).copied().unwrap_or_default().sqrt();
            let familiar = tracks.get(&item.id).copied();
            affinity + familiar.map_or(if affinity > 0. { 1.25 } else { 0. }, |w| w.min(4.) * 0.25)
        };
        shelf.items.sort_by_cached_key(|item| std::cmp::Reverse((score(item) * 100.) as i32));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn discovery_favors_artists_without_reordering_charts() {
        let song = SongItem { video_id: "known".into(), artists: "A".into(), ..Default::default() };
        let row: Section = serde_json::from_value(json!({
            "title":"mix", "items":[
                {"kind":"song","id":"other","title":"1","subtitle":"B"},
                {"kind":"song","id":"known","title":"2","subtitle":"A"},
                {"kind":"song","id":"new","title":"3","subtitle":"A • Album"}
            ]
        }))
        .unwrap();
        let mut shelves = [row.clone(), Section { kind: Some("ranked"), ..row }];
        rank(&mut shelves, std::iter::empty(), std::iter::once(song));
        assert_eq!(shelves[0].items[0].id, "new");
        assert_eq!(shelves[0].items[1].id, "known");
        assert_eq!(shelves[1].items[0].id, "other");
    }
}
