//! Artist header artwork. Use the public catalog page for the same editorial
//! assets as Android, without embedding an Apple developer credential.
use gpui::ImageFormat;
use serde_json::Value;
use std::{sync::Arc, time::Duration};

fn source(format: ImageFormat, data: Vec<u8>) -> Arc<gpui::Image> {
    Arc::new(gpui::Image::from_bytes(format, data))
}

pub(super) fn local(name: &str) -> Option<Arc<gpui::Image>> {
    if !name.trim().eq_ignore_ascii_case("illit") {
        return None;
    }
    logo(include_bytes!("../../assets/artist-logos/illit.webp"))
}

fn logo(bytes: &[u8]) -> Option<Arc<gpui::Image>> {
    let mut image = image::load_from_memory(bytes).ok()?.into_rgba8();
    // Preserve colored wordmarks. Lift black lettering over the dark hero.
    if !image.pixels().any(|p| p[3] > 100) {
        return None;
    }
    for p in image.pixels_mut() {
        if p[0].max(p[1]).max(p[2]) < 70 {
            p.0 = [255, 255, 255, p[3]];
        }
    }
    let mut buf = std::io::Cursor::new(Vec::new());
    image.write_to(&mut buf, image::ImageFormat::Png).ok()?;
    Some(source(ImageFormat::Png, buf.into_inner()))
}

fn find<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key).or_else(|| m.values().find_map(|x| find(x, key))),
        Value::Array(a) => a.iter().find_map(|x| find(x, key)),
        _ => None,
    }
}
fn assets(html: &str) -> Option<(Option<String>, Option<String>)> {
    extract(html, &["motionArtistWide16x9", "motionArtistFullscreen16x9", "motionArtistSquare1x1"])
}
fn extract(html: &str, keys: &[&str]) -> Option<(Option<String>, Option<String>)> {
    let data = html
        .split_once("id=\"serialized-server-data\"")?
        .1
        .split_once('>')?
        .1
        .split_once("</script>")?
        .0;
    let root: Value = serde_json::from_str(data).ok()?;
    let mark = find(&root, "artistLogo").and_then(|v| {
        let d = v.get("dictionary")?;
        let ratio = d["height"].as_f64()? / d["width"].as_f64()?;
        let url = d["url"].as_str()?;
        if !url.starts_with("https://") || !url.split('/').nth(2)?.ends_with(".mzstatic.com") {
            return None;
        }
        Some(
            url.replace("{w}", "1000")
                .replace("{h}", &format!("{:.0}", (1000. * ratio).clamp(1., 1600.)))
                .replace("{c}", "")
                .replace("{f}", "png"),
        )
    });
    let video = keys.iter().find_map(|k| {
        let url = find(&root, k)?.get("video")?.as_str()?;
        (url.starts_with("https://mvod.itunes.apple.com/") && url.ends_with(".m3u8"))
            .then(|| url.to_string())
    });
    Some((mark, video))
}

async fn get(url: &str) -> Option<Vec<u8>> {
    let mut response = vyse_core::http::client()
        .get(url)
        .timeout(Duration::from_secs(12))
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?;
    let mut bytes = vec![];
    while let Some(chunk) = response.chunk().await.ok()? {
        if bytes.len() + chunk.len() > 8_000_000 {
            return None;
        }
        bytes.extend_from_slice(&chunk);
    }
    Some(bytes)
}

async fn fetch_metadata(name: String) -> Option<(Option<Arc<gpui::Image>>, Option<String>)> {
    let term = name.trim().to_lowercase();
    if term.is_empty() {
        return None;
    }
    let encoded: String = term.bytes().map(|b| format!("%{b:02X}")).collect();
    let url = format!("https://itunes.apple.com/search?term={encoded}&entity=musicArtist&limit=5");
    let result: Value = serde_json::from_slice(&get(&url).await?).ok()?;
    let page = result["results"]
        .as_array()?
        .iter()
        .find(|a| a["artistName"].as_str().is_some_and(|n| n.trim().to_lowercase() == term))?
        ["artistLinkUrl"]
        .as_str()?;
    if !page.starts_with("https://music.apple.com/us/artist/") {
        return None;
    }
    let (mark, video) = assets(std::str::from_utf8(&get(page).await?).ok()?)?;
    let mark = match mark {
        Some(url) => get(&url).await.and_then(|b| logo(&b)),
        None => None,
    };
    Some((mark, video))
}

type Metadata = (Option<Arc<gpui::Image>>, Option<String>);
type SharedLookup = Arc<tokio::sync::OnceCell<Option<Metadata>>>;

pub(super) async fn lookup(name: String) -> Option<Metadata> {
    // Share results between the shelf and the artist header, including in-flight requests.
    static CACHE: std::sync::LazyLock<
        std::sync::Mutex<std::collections::HashMap<String, SharedLookup>>,
    > = std::sync::LazyLock::new(Default::default);
    static SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(3);
    let key = name.trim().to_lowercase();
    let cell = {
        let mut entries = CACHE.lock().ok()?;
        if entries.len() >= 64 && !entries.contains_key(&key) {
            entries.clear();
        }
        entries.entry(key.clone()).or_default().clone()
    };
    let result = cell
        .get_or_init(|| async {
            let _permit = SLOTS.acquire().await.ok()?;
            fetch_metadata(name).await
        })
        .await
        .clone();
    if result.is_none() {
        CACHE.lock().ok()?.remove(&key);
    }
    result
}

// Store compressed frames instead of retaining the full animation in the GPU atlas.
type Frames = Arc<Vec<Vec<u8>>>;
// Read the MJPEG pipe one frame at a time. Never retain the complete FFmpeg
// output alongside a second copy of every frame.
async fn read_frames(input: impl tokio::io::AsyncRead + Unpin) -> Option<Frames> {
    use tokio::io::{AsyncBufReadExt, BufReader};
    let mut reader = BufReader::new(input);
    let mut frames = Vec::new();
    let mut frame = Vec::new();
    while reader.read_until(0xd9, &mut frame).await.ok()? != 0 {
        if frame.ends_with(&[0xff, 0xd9]) {
            if !frame.starts_with(&[0xff, 0xd8]) { return None; }
            frame.shrink_to_fit();
            frames.push(std::mem::take(&mut frame));
        }
    }
    (frames.len() > 1).then(|| Arc::new(frames))
}
pub(super) struct Clip {
    frames: Frames,
    epoch: std::time::Instant,
    image: Option<Arc<gpui::RenderImage>>,
    pending: bool,
}
impl Clip {
    pub(super) fn new(frames: Frames) -> Self {
        Self { frames, epoch: std::time::Instant::now(), image: None, pending: false }
    }
}
fn decode(frame: &[u8]) -> Option<Arc<gpui::RenderImage>> {
    let mut pixels =
        image::load_from_memory_with_format(frame, image::ImageFormat::Jpeg).ok()?.into_rgba8();
    for pixel in pixels.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Some(Arc::new(gpui::RenderImage::new(vec![image::Frame::new(pixels)])))
}
impl gpui::Render for Clip {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use gpui::prelude::*;
        if !self.pending {
            self.pending = true;
            let frames = self.frames.clone();
            let epoch = self.epoch;
            let elapsed = epoch.elapsed().as_secs_f64() * 24.;
            let next = if self.image.is_none() { elapsed.floor() } else { elapsed.floor() + 1. };
            let index = next as usize % frames.len();
            let job = cx.background_spawn(async move { decode(&frames[index]) });
            cx.spawn_in(window, async move |this, cx| {
                let image = job.await;
                let delay = Duration::from_secs_f64(next / 24.).saturating_sub(epoch.elapsed());
                cx.background_executor().timer(delay).await;
                let _ = this.update_in(cx, |this, window, cx| {
                    this.pending = false;
                    if let Some(image) = image {
                        if let Some(old) = this.image.replace(image) {
                            let _ = window.drop_image(old);
                        }
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        gpui::div().size_full().when_some(self.image.clone(), |d, frame| {
            d.child(gpui::img(frame).size_full().object_fit(gpui::ObjectFit::Cover))
        })
    }
}
pub(super) async fn motion(url: String) -> Option<Frames> {
    render_loop(url, false).await
}

pub(super) async fn song_loop(title: String, artists: String) -> Option<Frames> {
    let artist = artists.split(", ").next()?.trim().to_lowercase();
    let title = title.trim().to_lowercase();
    if artist.is_empty() || title.is_empty() {
        return None;
    }
    let term: String = format!("{artist} {title}").bytes().map(|b| format!("%{b:02X}")).collect();
    let url = format!("https://itunes.apple.com/search?term={term}&entity=song&limit=8");
    let result: Value = serde_json::from_slice(&get(&url).await?).ok()?;
    let track = result["results"].as_array()?.iter().find(|v| {
        v["trackName"].as_str().is_some_and(|t| t.trim().to_lowercase() == title)
            && v["artistName"].as_str().is_some_and(|a| {
                let name = a.trim().to_lowercase();
                name == artist || name.starts_with(&format!("{artist} & "))
            })
    })?;
    let page = track["collectionViewUrl"].as_str()?;
    if !page.starts_with("https://music.apple.com/us/album/") {
        return None;
    }
    let bytes = get(page).await?;
    let (_, video) = extract(
        std::str::from_utf8(&bytes).ok()?,
        &[
            "motionSquareVideo1x1",
            "motionAlbumSquare1x1",
            "motionDetailSquare",
            "motionDetailTall",
            "motionTallVideo3x4",
        ],
    )?;
    render_loop(video?, true).await
}

async fn render_loop(url: String, square: bool) -> Option<Frames> {
    static SLOT: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(1);
    let _slot = SLOT.acquire().await.ok()?;
    let mut cmd = tokio::process::Command::new("ffmpeg");
    #[cfg(windows)]
    cmd.creation_flags(0x08000000);
    let job = cmd
        .kill_on_drop(true)
        .args([
            "-nostdin",
            "-v",
            "error",
            "-protocol_whitelist",
            "https,tls,tcp",
            "-rw_timeout",
            "6000000",
            "-i",
            &url,
            "-an",
            "-sn",
            "-t",
            "6",
            "-vf",
            if square {
                "fps=24,scale=640:640:force_original_aspect_ratio=increase,crop=640:640"
            } else {
                "fps=24,scale=960:540:force_original_aspect_ratio=increase,crop=960:540"
            },
            "-threads",
            "2",
            "-q:v",
            "4",
            "-c:v",
            "mjpeg",
            "-f",
            "image2pipe",
            "pipe:1",
        ])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    let decode = async move {
        let mut child = job;
        let frames = read_frames(child.stdout.take()?).await?;
        if !child.wait().await.ok()?.success() {
            tracing::warn!("artist motion decoding failed");
            return None;
        }
        Some(frames)
    };
    tokio::time::timeout(Duration::from_secs(25), decode).await.ok()?
}
#[tokio::test]
async fn motion_keeps_distinct_frames() {
    let mut bytes = Vec::new();
    for value in [32, 220] {
        let pixels = image::RgbImage::from_pixel(8, 8, image::Rgb([value, 0, 0]));
        image::codecs::jpeg::JpegEncoder::new(&mut bytes).encode_image(&pixels).unwrap();
    }
    let frames = read_frames(bytes.as_slice()).await.unwrap();
    assert_eq!(frames.len(), 2);
    assert_ne!(decode(&frames[0]).unwrap().as_bytes(0), decode(&frames[1]).unwrap().as_bytes(0));
    assert!(read_frames(frames[0].as_slice()).await.is_none());
}
#[test]
fn editorial_assets_are_independent() {
    assert!(local("ILLIT").is_some());
    let (logo,video)=assets(r#"<script id="serialized-server-data">{"artistLogo":{"dictionary":{"width":20,"height":4,"url":"https://is1.mzstatic.com/{w}x{h}{c}.{f}"}},"motionArtistWide16x9":{"video":"https://mvod.itunes.apple.com/v.m3u8"}}</script>"#).unwrap();
    assert!(logo.unwrap().ends_with("1000x200.png"));
    assert!(video.is_some());
}
