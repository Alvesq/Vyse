//! In-memory search hints. Keep track identity distinct from normalized display text.
use innertube::{BrowseItem, Rating, SongItem};
use std::collections::HashMap;
use std::sync::RwLock;
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

fn normalized(s: &str) -> String {
    s.nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

struct Track {
    song: SongItem,
    name: String,
    by: String,
    weight: u32,
}

#[derive(Default)]
struct Index {
    tracks: HashMap<String, Track>,
    artists: HashMap<String, u32>,
}
impl Index {
    fn add(&mut self, song: &SongItem, weight: u32) {
        if song.video_id.is_empty()
            || song.is_upload
            || song.is_video
            || crate::local::is_local_song(&song.video_id)
        {
            return;
        }
        let track = self.tracks.entry(song.video_id.clone()).or_insert_with(|| Track {
            name: normalized(&song.title),
            by: normalized(&song.artists),
            song: song.clone(),
            weight: 0,
        });
        track.weight = track.weight.saturating_add(weight);
        if !track.by.is_empty() {
            let w = self.artists.entry(track.by.clone()).or_default();
            *w = w.saturating_add(weight);
        }
    }
}

#[derive(Default)]
struct Data {
    channel: String,
    local: Index,
    remote: Index,
    likes: Index,
    community: Index,
    ratings: HashMap<String, Rating>,
}
impl Data {
    fn sources(&self) -> [&Index; 4] {
        [&self.local, &self.remote, &self.likes, &self.community]
    }

    fn score(&self, query: &str, title: &str, artist: &str, id: &str) -> u32 {
        if query.is_empty() || self.ratings.get(id) == Some(&Rating::Dislike) {
            return 0;
        }
        let relevance = if title.starts_with(query) {
            3
        } else if title.split(' ').any(|word| word.starts_with(query)) {
            2
        } else if query.split_whitespace().all(|q| title.contains(q) || artist.contains(q)) {
            1
        } else {
            return 0;
        };
        let mut listens = 0;
        let mut by = 0;
        for ix in self.sources() {
            listens += ix.tracks.get(id).map_or(0, |s| s.weight.min(200));
            by += ix.artists.get(artist).copied().unwrap_or(0).min(500);
        }
        if listens + by == 0 {
            return 0;
        }
        relevance * 1000 + (u32::from(title == query) * 20) + listens.min(50) * 5 + by.min(150)
    }
    fn cards(&self, q: &str, item: &BrowseItem) -> u32 {
        if item.kind != "song" {
            return 0;
        }
        let title = normalized(&item.title);
        item.subtitle
            .as_deref()
            .unwrap_or_default()
            .split('•')
            .map(|by| self.score(q, &title, &normalized(by), &item.id))
            .max()
            .unwrap_or(0)
    }
}

#[derive(Default)]
pub struct Taste(RwLock<Data>);
impl Taste {
    pub fn reset(&self, channel: &str) {
        let mut data = self.0.write().unwrap();
        if data.channel != channel {
            let community = std::mem::take(&mut data.community);
            *data = Data { channel: channel.to_owned(), community, ..Default::default() };
        }
    }
    pub fn channel(&self) -> String {
        self.0.read().unwrap().channel.clone()
    }
    pub fn community_likes(&self, songs: &[SongItem]) {
        let mut index = Index::default();
        for s in songs.iter().take(500) {
            index.add(s, 5);
        }
        self.0.write().unwrap().community = index;
    }
    /// Apply confirmed changes immediately, even if a slower Home request
    /// started before the user clicked the heart.
    pub fn rate(&self, channel: &str, song: &SongItem, rating: Rating) {
        let mut d = self.0.write().unwrap();
        if d.channel != channel {
            return;
        }
        d.ratings.insert(song.video_id.clone(), rating);
        if let Some(old) = d.likes.tracks.remove(&song.video_id) {
            if let Some(weight) = d.likes.artists.get_mut(&old.by) {
                *weight = weight.saturating_sub(old.weight);
            }
        }
        if rating == Rating::Like {
            d.likes.add(song, 5);
        }
    }
    pub fn clear_local(&self) {
        self.0.write().unwrap().local = Index::default();
    }
    pub(crate) fn heard(&self, song: &SongItem) {
        self.0.write().unwrap().local.add(song, 1);
    }
    pub fn refresh(
        &self,
        channel: &str,
        plays: Vec<(String, i64, i64)>,
        history: &[SongItem],
        likes: &[SongItem],
    ) {
        let mut local = Index::default();
        let mut remote = Index::default();
        for (raw, count, _) in plays.into_iter().take(3000) {
            if let Ok(song) = serde_json::from_str(&raw) {
                local.add(&song, count.clamp(1, 100) as u32);
            }
        }
        for s in history.iter().take(300) {
            remote.add(s, 2);
        }
        let mut d = self.0.write().unwrap();
        if d.channel != channel {
            return;
        }
        d.local = local;
        if !history.is_empty() {
            d.remote = remote;
        }
        if !likes.is_empty() {
            let mut index = Index::default();
            for song in likes.iter().take(500) {
                if !d.ratings.contains_key(&song.video_id) {
                    index.add(song, 5);
                }
            }
            for (id, rating) in &d.ratings {
                if *rating == Rating::Like {
                    if let Some(track) = d.likes.tracks.get(id) {
                        index.add(&track.song, 5);
                    }
                }
            }
            d.likes = index;
        }
    }
    pub fn matches(&self, query: &str) -> Vec<SongItem> {
        let q = normalized(query);
        if q.chars().count() < 2 {
            return vec![];
        }
        let d = self.0.read().unwrap();
        let mut found = Vec::new();
        for t in d.sources().into_iter().flat_map(|ix| ix.tracks.values()) {
            if !t.name.contains(&q) && !q.contains(' ') {
                continue;
            }
            let score = d.score(&q, &t.name, &t.by, &t.song.video_id);
            if score > 0 {
                found.push((score, &t.song));
            }
        }
        found.sort_by(|(a, x), (b, y)| b.cmp(a).then_with(|| x.video_id.cmp(&y.video_id)));
        let mut seen = std::collections::HashSet::new();
        found.retain(|(_, s)| seen.insert(&s.video_id));
        found.into_iter().take(3).map(|(_, s)| s.clone()).collect()
    }
    pub fn rank_songs(&self, query: &str, songs: &mut [SongItem]) {
        let d = self.0.read().unwrap();
        let q = normalized(query);
        songs.sort_by_cached_key(|s| {
            std::cmp::Reverse(d.score(
                &q,
                &normalized(&s.title),
                &normalized(&s.artists),
                &s.video_id,
            ))
        });
    }
    pub fn rank_cards(&self, query: &str, items: &mut [BrowseItem]) {
        let d = self.0.read().unwrap();
        let q = normalized(query);
        items.sort_by_cached_key(|s| std::cmp::Reverse(d.cards(&q, s)));
    }
    pub fn familiar(&self, query: &str, item: &BrowseItem) -> bool {
        self.0.read().unwrap().cards(&normalized(query), item) > 0
    }
    pub fn ready(&self) -> bool {
        let d = self.0.read().unwrap();
        d.sources().iter().any(|ix| !ix.tracks.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn song(id: &str, name: &str, by: &str) -> SongItem {
        SongItem {
            video_id: id.into(),
            title: name.into(),
            artists: by.into(),
            ..Default::default()
        }
    }
    #[test]
    fn title_prefix_and_artist_affinity() {
        let taste = Taste::default();
        let mut list = [
            song("1", "Midnight Sun", "Artist"),
            song("2", "Midnight Fiction", "ILLIT"),
            song("3", "Not related", "ILLIT"),
        ];
        taste.heard(&list[2]);
        taste.rank_songs("MIDNIGHT", &mut list);
        assert_eq!(list[0].video_id, "2");
        taste.heard(&list[0]);
        assert_eq!(taste.matches("midnight")[0].video_id, "2");
        assert!(taste.matches("midnight sun").is_empty());
        taste.clear_local();
        assert!(taste.matches("midnight").is_empty());
    }
    #[test]
    fn changes_are_applied_only_to_their_account() {
        let t = Taste::default();
        let track = song("xyz", "Midnight Fiction", "ILLIT");
        t.reset("active");
        t.rate("other", &track, Rating::Like);
        assert!(!t.ready());
        t.rate("active", &track, Rating::Like);
        assert!(t.ready());
        t.rate("active", &track, Rating::Indifferent);
        let songs = [track.clone()];
        t.refresh("active", vec![], &[], &songs);
        assert!(t.matches("midnight").is_empty());
        t.community_likes(&songs);
        assert_eq!(t.matches("midnight").len(), 1);
        t.community_likes(&[]);
        assert!(!t.ready());
        t.heard(&track);
        t.rate("active", &track, Rating::Dislike);
        assert!(t.matches("midnight").is_empty());
    }
    #[test]
    fn likes_and_history_are_scoped_and_deduplicated() {
        let t = Taste::default();
        t.reset("a");
        let songs = [song("4", "Água e sol", "Ana")];
        t.refresh("a", vec![], &songs, &songs);
        assert_eq!(t.matches("agua").len(), 1);
        t.reset("b");
        t.refresh("a", vec![], &songs, &songs);
        assert!(t.matches("água").is_empty());
    }
}
