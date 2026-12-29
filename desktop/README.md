> **Vyse** é uma adaptação independente do [Limusic para desktop](https://github.com/SimoHypers/limusic), de [SimoHypers](https://github.com/SimoHypers) e colaboradores. O texto abaixo inclui a documentação herdada do projeto original.

<div align="center">

<img src="./assets/icons/128x128@2x.png" alt="Vyse" width="104">

# Vyse

Rust · GPUI · InnerTube

</div>

[Guia da versão Windows e das contas](VYSE.md)

Desktop music client based on the [original project](https://github.com/SimoHypers/limusic)
at revision ca6876eb, version 2.0.1. This fork ships its own interface, identity, local
profile store and optional community server. Upstream releases and support channels refer
to the original software. See [LICENSE](LICENSE) and [third-party notices](THIRD-PARTY-NOTICES.md).

## Features

<table>
<tr>
<td width="50%" valign="top">

**Listening**

- Ad-free, straight from YouTube's API
- Gapless, with loudness normalization
- Radio and automix keep the queue going
- Music videos, live radio and podcasts
- Tempo, pitch and reverb, with presets
- An equalizer, with corrections for 6,000 headphones
- Your own local files too

</td>
<td width="50%" valign="top">

**Lyrics**

- Synced, word by word where the source has it
- Duets, background vocals and translations
- Nine sources, in the order you choose
- [Vyse Lyrics](https://limusic.app/lyrics/): sync a song yourself in the editor
- Karaoke takes the vocals out, on your computer

</td>
</tr>
<tr>
<td valign="top">

**Your library**

- Sign in, with several accounts at once
- Playlists, likes, saved albums and artists, uploads
- Create, edit and reorder playlists
- History in YouTube Music's own day buckets
- Listening stats, counted on your device
- Search that previews as you type

</td>
<td valign="top">

**Together**

- Listen Together rooms with friends
- Link [Vyse for Android](https://github.com/SimoHypers/limusic-android) and move the music between them
- Last.fm and ListenBrainz scrobbling
- Discord Rich Presence

</td>
</tr>
<tr>
<td valign="top">

**On your desktop**

- Mini player and fullscreen theater mode
- Tray icon, optional start on login
- Media keys and now playing on every OS
- `Ctrl+K` to search, `Ctrl+H` for every shortcut
- Self-updating builds

</td>
<td valign="top">

**Make it yours**

- Accent palettes, custom colors and fonts
- Adaptive colors from the playing cover
- Material You, from your accent or the playing cover
- Twenty-seven languages, more on [Weblate](https://hosted.weblate.org/projects/limusic/)

</td>
</tr>
</table>

---

## Scrobbling & Discord

Last.fm lives in the title bar, next to the window controls, and ListenBrainz connects from
Settings ▸ Scrobbling. Both get the same cleaned-up track (the tab's preview shows what each
play counts as).

- **Last.fm**: click the Last.fm mark, approve Vyse in the browser tab that
  opens, and you're connected for good. Tracks scrobble at the halfway point (or
  four minutes, whichever comes first), which is Last.fm's own rule. Click again
  to see the account or disconnect.
- **ListenBrainz**: open the Scrobbling settings, paste the user token from
  [listenbrainz.org/settings](https://listenbrainz.org/settings/) and connect.
  Plays submit as `playing_now` on start and one `single` listen at the same
  halfway-or-four-minutes point. A new MetaBrainz account has to verify its email first, or
  ListenBrainz turns every listen away (the Scrobbling tab says so).
- **Discord**: click the Discord mark to toggle Rich Presence. Green dot means
  it's live. The card shows the track, artist, album art, and a progress bar, and
  it disappears when you pause.

Last.fm needs your own API credentials, and they are not in the repo. Get a key at
[last.fm/api/account/create](https://www.last.fm/api/account/create). Vyse looks for the
pair in three places and takes the first that has both:

1. `VYSE_LASTFM_API_KEY` and `VYSE_LASTFM_API_SECRET` in the environment.
2. A `lastfm.keys` file in the app's config directory, holding the same two names, one per
   line. That is `~/.config/com.vyse.desktop/lastfm.keys` on Linux,
   `~/Library/Application Support/com.vyse.desktop/lastfm.keys` on macOS, and
   `%APPDATA%\com.vyse.desktop\lastfm.keys` on Windows.
3. `crates/core/lastfm.keys` at build time, which is how official release builds carry them.

Building from source? Either write the file in `crates/core/` before building, and the values
are compiled in, or skip the rebuild by putting the same file in the config directory
afterwards. Without any of them everything else still builds and runs, and the Last.fm
button says where it looked for the file. The values are read at startup, so a file added while
the app is open is picked up on the next launch. Distribution packages should ship the
generic binary and let each user supply the file or the variables.

---

## Lyrics

Open the panel with the microphone button in the player bar, next to the queue
button. It takes the same side of the window as the queue, so opening one closes
the other.

Nine sources are asked in order: [Vyse Lyrics](https://limusic.app/lyrics/), Unison,
LyricsPlus, [Lrc.Red](https://lrc.red), [LRCLIB](https://lrclib.net), YouTube Music's own lyrics,
then Netease, QQ Music and Kugou. Synced lyrics from any of them beat plain
text from one higher up, and plain text is the fallback when nobody has a
synced version. Matching is keyed on the track's exact length, because popular
songs exist as several cuts and the wrong one drifts a few seconds out. Results
are cached locally, so replaying a track is instant.

The first four have per-word timings, which is what lets a line highlight word
by word as it's sung. Reorder the sources or switch any of them off in
**Settings ▸ Playback ▸ Lyrics sources**, and turn on **Prefer word-by-word
lyrics** there to have word timings win over line timings from a source above.
To pick another source for one song, click the source name under the lyrics.
Netease additionally supplies translations, shown under each line where it has
them.

Note that YouTube Music's lyrics are licensed per region and are missing
entirely in some countries. Where that's the case, the other sources do all the
work.

### Vyse Lyrics and the lyric editor

[Vyse Lyrics](https://limusic.app/lyrics/) is the project's own lyrics service, filed by video, so a lyric
is timed to the exact upload you're playing. It is filled by the people who use
the app.

To add a song, click the source name under its lyrics and pick **Sync these
lyrics**, or use **Settings ▸ Contributing ▸ Open the lyric editor**. Start from
the lyrics another source already found, paste the text (pasted LRC or TTML
keeps its timings), or open a TTML or LRC file. Then the song plays one line at
a time, on a loop and slowed down if you like, and you tap a key as each word
starts. Duets get a singer per line, each singer can be given a name that shows
above their part, and background vocals can be marked word by word. A preview
shows the result at full speed before you send it.

No account is needed: your first lyric makes an anonymous one. Link Discord or
GitHub in **Settings ▸ Contributing** to put your name on your lyrics. Depending
on the account, a lyric goes live at once or after a reviewer approves it.
Everyone can vote on a lyric or report it from the source picker, and the
lyrics credit their authors under the last line. Contributors earn points on
the [leaderboard](https://limusic.app/lyrics/).

---

## Karaoke

Karaoke takes the vocals out of a song right on your computer, using AI models
from [Ultimate Vocal Remover](https://github.com/Anjok07/ultimatevocalremovergui).
Nothing is uploaded. It is still marked experimental while it's being tuned.

Turn it on with the switch under the lyrics. The first time, Vyse asks
before downloading a model (Light, Balanced or Best, swappable later in
**Settings ▸ Playback ▸ Karaoke**) and the runtime that runs it. After that the
playing song and the next two are prepared in the background, and the vocals
drop out the moment a song is ready, right where you are in it. Prepared songs
are kept on disk up to a size you choose, so they play straight away next time.

Light and Balanced keep up with playback on a processor; Best is meant for a
graphics card. The **Processor** setting picks one: on Windows Auto uses the
graphics card through DirectML, on Linux it's an opt-in through Vulkan (Intel,
AMD and NVIDIA), and on Apple Silicon an opt-in through CoreML. Songs over 15
minutes keep their vocals, and karaoke is off while a proxy is set.

---

## Listen Together

Synced listening with friends. Everyone streams their own audio from YouTube;
the room only relays play/pause, seeks, track changes and the queue. Rooms have
join codes and the host approves every join and every track suggestion.

Rooms run on the project's server by default. To host your own relay:

```bash
cargo run -p sync-server        # plain WebSocket on 0.0.0.0:8080
```

Front it with something that terminates TLS (Tailscale Funnel, Cloudflare
Tunnel), then paste the `wss://` URL into the Listen Together panel in the app.

---

## Building from Source

See [the Windows guide](VYSE.md) and [the native project](native/README.md).

## How It Works, Briefly

- A pure Rust crate speaks YouTube's InnerTube API, impersonating several
  official client identities and falling back between them when one fails.
- YouTube's stream URLs are protected by obfuscated JavaScript (the signature
  cipher and the `n` parameter) and by BotGuard attestation. Vyse runs that
  JavaScript in V8, with no page and no browser around it.
- Audio goes through libmpv: gapless transitions, an on-disk cache, and
  loudness normalization from YouTube's own metadata.
- The window is drawn on the graphics card with
  [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), the UI framework of the Zed
  editor. It only ever talks to the Rust core and never contacts YouTube itself.
- Google's sign-in page is the one web page left. It opens in a small program of its own that
  quits when you're signed in.

---

## Disclaimer

This project is not affiliated with, funded, authorized, endorsed by, or in
any way associated with YouTube, Google LLC, or any of their affiliates and
subsidiaries.

All trademarks, service marks, and intellectual property rights referenced in
this project belong to their respective owners.

---

## License

[GPL-3.0](LICENSE)

Karaoke uses the UVR-MDX-NET-Inst_HQ_3, UVR-MDX-NET-Inst_Main and UVR_MDXNET_3_9662 models from
[Ultimate Vocal Remover](https://github.com/Anjok07/ultimatevocalremovergui) by Anjok07 and aufr33 (MIT) and, on
Windows, ONNX Runtime and DirectML from Microsoft. The equalizer's headphone corrections come from
[AutoEq](https://github.com/jaakkopasanen/AutoEq) by Jaakko Pasanen (MIT). See
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
