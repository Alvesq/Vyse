//! Silent development fixture for visually checking the player without
//! signing in, changing the real queue or opening an audio stream.
use crate::model::{NowLyrics, Playback, Queue};
use gpui::{App, Entity};
use innertube::SongItem;
use std::{path::PathBuf, sync::Arc};
use vyse_core::lyrics::{LyricLine, Lyrics};

pub(super) fn seed(
    playback: &Entity<Playback>,
    queue: &Entity<Queue>,
    lyrics: &Entity<NowLyrics>,
    cover: PathBuf,
    cx: &mut App,
) {
    if !cover.is_absolute() || !cover.is_file() || playback.read(cx).now.is_some() {
        return;
    }
    let song = SongItem {
        video_id: "LOCAL:vyse-preview".into(),
        title: "Primeira luz".into(),
        artists: "Estúdio Vyse".into(),
        duration: Some("3:42".into()),
        thumbnail: Some(cover.to_string_lossy().into_owned()),
        ..Default::default()
    };
    let lines = [
        "Ainda é cedo na cidade",
        "Há um silêncio azul no chão",
        "Na varanda, um fio de sol",
        "Atravessa o vidro da janela",
        "Deixa um desenho sobre a mesa",
        "E a manhã começa aqui",
        "Onde a noite esqueceu a lua",
        "Onde a luz aprende a ficar",
    ]
    .into_iter()
    .enumerate()
    .map(|(i, text)| LyricLine {
        time_ms: Some(20_000 + i as u64 * 5_000),
        text: text.into(),
        ..Default::default()
    })
    .collect();
    lyrics.update(cx, |l, _| {
        l.id = song.video_id.clone();
        l.lyrics = Some(Arc::new(Lyrics {
            source: "Vyse".into(),
            synced: true,
            lines,
            ..Default::default()
        }));
    });
    queue.update(cx, |q, _| {
        q.items = vec![song.clone()];
        q.current = 0;
    });
    playback.update(cx, |pb, _| {
        pb.now = Some(song);
        pb.position = 36.;
        pb.duration = 222.;
    });
}
