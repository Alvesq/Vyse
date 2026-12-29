//! Profile media stays on this machine. Channel changes swap the entire profile.
use super::{account, nav, widgets};
use crate::i18n::t;
use gpui::{
    div, img, prelude::*, px, AnyElement, App, FontWeight, Global, ImageFormat, ImageSource,
    ObjectFit, Window,
};
use gpui_component::ActiveTheme as _;
use serde_json::Value;
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    io::Cursor,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};

#[derive(Clone)]
pub(super) struct Profile {
    pub key: String,
    pub name: String,
    pub bio: String,
    pub color: u32,
    pub pictures: [Option<ImageSource>; 2],
    pub busy: bool,
}
impl Global for Profile {}

fn storage(key: &str, slot: usize) -> PathBuf {
    crate::data_dir().join("profiles").join(format!("{key}-{slot}.media"))
}
fn source(bytes: Vec<u8>) -> ImageSource {
    let format = if bytes.starts_with(b"GIF") { ImageFormat::Gif } else { ImageFormat::Png };
    ImageSource::Image(Arc::new(gpui::Image::from_bytes(format, bytes)))
}
pub fn init(info: &Value, cx: &mut App) {
    let mut hash = DefaultHasher::new();
    let id = ["channelId", "email", "handle", "name"]
        .into_iter()
        .filter_map(|k| info[k].as_str())
        .find(|v| !v.is_empty())
        .unwrap_or("guest");
    id.hash(&mut hash);
    let key = format!("profile_{:016x}", hash.finish());
    let state = nav::state(cx);
    let channel =
        info["channelId"].as_str().or_else(|| info["email"].as_str()).unwrap_or("").to_owned();
    state.taste.reset(&channel);
    if info["signedIn"] == true || account::previewing() {
        let st = state.clone();
        cx.background_executor()
            .spawn(async move {
                st.taste.refresh(&channel, st.db.search_plays(), &[], &[]);
            })
            .detach();
    }
    let v: Value =
        state.db.get_setting(&key).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let pictures = std::array::from_fn(|slot| std::fs::read(storage(&key, slot)).ok().map(source));
    cx.set_global(Profile {
        key,
        name: v["name"].as_str().filter(|s| valid_name(s)).unwrap_or_default().to_owned(),
        bio: v["bio"].as_str().unwrap_or_default().to_owned(),
        color: v["color"].as_u64().unwrap_or(0x6559a7) as u32,
        pictures,
        busy: false,
    });
}
pub const NAME_MAX: usize = 32;
pub const BIO_MAX: usize = 240;

pub fn valid_name(s: &str) -> bool {
    (1..=NAME_MAX).contains(&s.trim().chars().count()) && !s.chars().any(char::is_control)
}
pub fn valid_bio(s: &str) -> bool {
    s.chars().count() <= BIO_MAX && s.lines().count() <= 6
}
pub fn display_name(cx: &App) -> String {
    let p = cx.global::<Profile>();
    if !p.name.is_empty() {
        return p.name.clone();
    }
    account::entity(cx).read(cx).info["name"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(crate::APP_NAME)
        .to_string()
}

pub fn save(name: String, bio: String, color: u32, cx: &mut App) -> Result<(), &'static str> {
    if !valid_name(&name) {
        return Err("vyse_ui.invalid_name");
    }
    if !valid_bio(&bio) {
        return Err("vyse_ui.invalid_bio");
    }
    let key = cx.global::<Profile>().key.clone();
    let name = name.trim().to_string();
    let bio = bio.trim().to_string();
    let json = serde_json::json!({"name":name,"bio":bio,"color":color}).to_string();
    let state = nav::state(cx);
    state.db.set_setting(&key, &json);
    if state.db.get_setting(&key).as_deref() != Some(json.as_str()) {
        return Err("vyse_ui.save_failed");
    }
    cx.update_global::<Profile, _>(|profile, _| {
        profile.name = name;
        profile.bio = bio;
        profile.color = color
    });
    cx.refresh_windows();
    Ok(())
}

pub fn avatar(size: f32, cx: &App) -> Option<AnyElement> {
    let src = cx.global::<Profile>().pictures[0].clone()?;
    Some(
        div()
            .relative()
            .size(px(size))
            .flex_none()
            .rounded_full()
            .overflow_hidden()
            .child(
                img(src)
                    .id(("profile-avatar", size as usize))
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .rounded_full(),
            )
            .into_any_element(),
    )
}

// Keep the declared bounds independent of the intrinsic aspect ratio of each
// animation frame. The clipping parent also prevents the banner painting over text.
fn banner(height: f32, color: u32, compact: bool, cx: &App) -> gpui::Div {
    let accent = gpui::Hsla::from(gpui::rgb(color));
    let bg = cx.theme().background;
    let light = super::motion::mix(accent, gpui::white(), 0.16);
    let shade = super::motion::mix(accent, bg, 0.68);
    div()
        .relative()
        .w_full()
        .h(px(height))
        .flex_none()
        .overflow_hidden()
        .bg(gpui::linear_gradient(
            122.,
            gpui::linear_color_stop(light, 0.),
            gpui::linear_color_stop(shade, 1.),
        ))
        .when_some(cx.global::<Profile>().pictures[1].clone(), |d, src| {
            d.child(
                img(src)
                    .id(if compact { "profile-preview-banner" } else { "profile-page-banner" })
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover),
            )
        })
        .children(super::detail::fade(true, [bg.opacity(0.48), bg.opacity(0.05), bg.opacity(0.)]))
}

fn portrait(side: f32, cx: &App) -> gpui::Div {
    let picture = avatar(side, cx).unwrap_or_else(|| {
        account::avatar(account::entity(cx).read(cx).info["thumbnail"].as_str(), side, cx)
    });
    div()
        .size(px(side + 8.))
        .flex_none()
        .rounded_full()
        .bg(cx.theme().background)
        .p_1()
        .child(picture)
}

fn badges(cx: &App) -> gpui::Div {
    let ink = cx.theme().foreground;
    let badge = |id: &'static str, icon: &'static str| {
        div()
            .rounded_full()
            .px_3()
            .py_1()
            .flex()
            .items_center()
            .gap_2()
            .border_1()
            .border_color(ink.opacity(0.12))
            .bg(ink.opacity(0.04))
            .text_sm()
            .child(widgets::icon(icon).size(px(15.)).text_color(ink))
            .child(t(id))
    };
    div()
        .flex()
        .flex_wrap()
        .gap_2()
        .child(badge("vyse_ui.member", "UserCircleIcon"))
        .when(account::entity(cx).read(cx).info["signedIn"] == true, |d| {
            d.child(badge("vyse_ui.linked", "Tick02Icon"))
        })
        .when(cx.global::<Profile>().pictures.iter().any(Option::is_some), |d| {
            d.child(badge("vyse_ui.creator", "DashboardSquare02Icon"))
        })
}

pub fn preview(name: String, color: u32, cx: &App) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .relative()
        .w_full()
        .overflow_hidden()
        .rounded(crate::theme::radius_2xl())
        .bg(gpui::Hsla::from(gpui::rgb(color)).opacity(0.14))
        .child(banner(138., color, true, cx))
        .child(
            div()
                .flex()
                .items_end()
                .gap_3()
                .px_5()
                .mt(px(-28.))
                .pb_4()
                .child(portrait(66., cx))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .pb_1()
                        .text_xl()
                        .font_weight(FontWeight::BOLD)
                        .truncate()
                        .child(name),
                ),
        )
}

pub struct ProfilePage;
impl Render for ProfilePage {
    fn render(&mut self, w: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let p = cx.global::<Profile>();
        let wide = f32::from(w.viewport_size().width) > 920.;
        let height = (f32::from(w.viewport_size().height) * 0.4).clamp(196., 410.);
        let side = if wide { 138. } else { 96. };
        let pad = if wide { 48. } else { 24. };
        let bg = cx.theme().background;
        let hue = gpui::Hsla::from(gpui::rgb(p.color));
        let edit = widgets::button("profile-edit")
            .rounded_full()
            .px_4()
            .h(px(38.))
            .label(t("vyse_ui.edit_profile"))
            .on_click(|_, w, cx| super::open_settings_at(super::settings::Tab::Profile, w, cx));
        div().id("user-profile").size_full().overflow_y_scroll().bg(bg).child(
            div()
                .w_full()
                .relative()
                .flex()
                .flex_col()
                .pb(px(146.))
                .child(banner(height, p.color, false, cx))
                .child(
                    div()
                        .w_full()
                        .relative()
                        .child(div().absolute().top_0().left_0().w_full().h(px(260.)).bg(
                            gpui::linear_gradient(
                                0.,
                                gpui::linear_color_stop(bg, 0.),
                                gpui::linear_color_stop(hue.opacity(0.18), 1.),
                            ),
                        ))
                        .child(
                            div()
                                .relative()
                                .px(px(pad))
                                .flex()
                                .flex_col()
                                .gap_4()
                                .child(
                                    div()
                                        .flex()
                                        .items_end()
                                        .justify_between()
                                        .mt(px(-side * 0.58))
                                        .child(portrait(side, cx))
                                        .child(edit),
                                )
                                .child(
                                    div()
                                        .font_family(crate::theme::heading())
                                        .font_weight(FontWeight::BOLD)
                                        .text_size(px(if wide { 52. } else { 36. }))
                                        .line_height(px(if wide { 62. } else { 46. }))
                                        .truncate()
                                        .child(display_name(cx)),
                                )
                                .child(badges(cx))
                                .when(!p.bio.is_empty(), |d| {
                                    d.child(
                                        div()
                                            .w_full()
                                            .max_w(px(680.))
                                            .mt_2()
                                            .text_base()
                                            .line_height(px(26.))
                                            .text_color(cx.theme().foreground.opacity(0.85))
                                            .child(p.bio.clone()),
                                    )
                                }),
                        ),
                ),
        )
    }
}
pub fn open(_w: &mut Window, cx: &mut App) {
    nav::go(nav::Page::Profile, cx);
}

fn command(name: &str) -> Command {
    #[allow(unused_mut)]
    let mut cmd = Command::new(name);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd
}
fn convert(path: &Path, banner: bool) -> Result<Vec<u8>, &'static str> {
    let invalid = "vyse_ui.bad_media";
    if !path.is_file() || path.metadata().map_err(|_| invalid)?.len() > 50 * 1024 * 1024 {
        return Err(invalid);
    }
    let ext = path.extension().and_then(|e| e.to_str()).ok_or(invalid)?.to_ascii_lowercase();
    let (w, h) = if banner { (1440, 432) } else { (384, 384) };
    let format = match ext.as_str() {
        "gif" => "gif",
        "mp4" | "mov" | "m4v" => "mov",
        "webm" => "matroska",
        "png" | "jpg" | "jpeg" | "webp" => {
            let reader = image::ImageReader::open(path)
                .map_err(|_| invalid)?
                .with_guessed_format()
                .map_err(|_| invalid)?;
            let (x, y) = reader.into_dimensions().map_err(|_| invalid)?;
            if u64::from(x) * u64::from(y) > 32_000_000 {
                return Err(invalid);
            }
            let mut buf = Cursor::new(Vec::new());
            image::open(path)
                .map_err(|_| invalid)?
                .resize_to_fill(w, h, image::imageops::FilterType::Lanczos3)
                .write_to(&mut buf, image::ImageFormat::Png)
                .map_err(|_| invalid)?;
            return Ok(buf.into_inner());
        }
        _ => return Err(invalid),
    };
    let missing = "vyse_ui.need_ffmpeg";
    let probe = command("ffprobe")
        .args([
            "-v",
            "error",
            "-protocol_whitelist",
            "file",
            "-f",
            format,
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height:format=duration",
            "-of",
            "json",
            "-i",
        ])
        .arg(path)
        .output()
        .map_err(|_| missing)?;
    let meta: Value = serde_json::from_slice(&probe.stdout).map_err(|_| invalid)?;
    let duration =
        meta["format"]["duration"].as_str().and_then(|d| d.parse::<f64>().ok()).ok_or(invalid)?;
    let stream = &meta["streams"][0];
    if !probe.status.success()
        || stream["width"]
            .as_u64()
            .unwrap_or(0)
            .saturating_mul(stream["height"].as_u64().unwrap_or(0))
            > 8_500_000
    {
        return Err(invalid);
    }
    if !(duration > 0. && duration <= 7.0) {
        return Err("vyse_ui.too_long");
    }
    let (w, h) = if banner { (720, 216) } else { (224, 224) };
    let filter = format!(
        "fps=12,scale={w}:{h}:force_original_aspect_ratio=increase,crop={w}:{h},split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=bayer"
    );
    let result = command("ffmpeg")
        .args([
            "-nostdin",
            "-loglevel",
            "error",
            "-protocol_whitelist",
            "file",
            "-f",
            format,
            "-threads",
            "2",
            "-i",
        ])
        .arg(path)
        .args([
            "-an",
            "-sn",
            "-t",
            "7",
            "-frames:v",
            "84",
            "-filter_complex_threads",
            "2",
            "-vf",
            &filter,
            "-loop",
            "0",
            "-f",
            "gif",
            "pipe:1",
        ])
        .output()
        .map_err(|_| missing)?;
    if !result.status.success() || !result.stdout.starts_with(b"GIF") {
        return Err(invalid);
    }
    Ok(result.stdout)
}
pub fn remove(slot: usize, cx: &mut App) {
    let path = storage(&cx.global::<Profile>().key, slot);
    if path.exists() && std::fs::remove_file(path).is_err() {
        super::toast::error(cx, t("vyse_ui.bad_media"));
        return;
    }
    cx.update_global::<Profile, _>(|p, _| p.pictures[slot] = None);
    cx.refresh_windows();
}
pub fn pick(slot: usize, cx: &mut App) {
    let p = cx.global::<Profile>();
    if p.busy {
        return;
    }
    let key = p.key.clone();
    let dialog = cx.prompt_for_paths(gpui::PathPromptOptions {
        files: true,
        directories: false,
        multiple: false,
        prompt: Some(t("vyse_ui.choose").into()),
    });
    cx.update_global::<Profile, _>(|p, _| p.busy = true);
    cx.spawn(async move |cx| {
        let picked = match dialog.await {
            Ok(Ok(Some(paths))) => paths.into_iter().next(),
            _ => None,
        };
        let dest = storage(&key, slot);
        let result = if let Some(path) = picked {
            Some(
                cx.background_executor()
                    .spawn(async move {
                        let bytes = convert(&path, slot == 1)?;
                        let err = "vyse_ui.bad_media";
                        std::fs::create_dir_all(dest.parent().unwrap()).map_err(|_| err)?;
                        let temp = dest.with_extension("part");
                        std::fs::write(&temp, &bytes).map_err(|_| err)?;
                        std::fs::rename(&temp, dest).map_err(|_| err)?;
                        Ok::<_, &'static str>(bytes)
                    })
                    .await,
            )
        } else {
            None
        };
        cx.update(|cx| {
            if cx.global::<Profile>().key != key {
                return;
            }
            cx.update_global::<Profile, _>(|p, cx| {
                p.busy = false;
                match result {
                    Some(Ok(src)) => p.pictures[slot] = Some(source(src)),
                    Some(Err(k)) => super::toast::error(cx, t(k)),
                    None => {}
                }
            });
            cx.refresh_windows();
        });
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limits_apply_to_multibyte_text_and_blank_names() {
        assert!(!valid_name("   "));
        assert!(valid_name(&"é".repeat(NAME_MAX)));
        assert!(!valid_name(&"🎧".repeat(NAME_MAX + 1)));
        assert!(valid_bio(&"á".repeat(BIO_MAX)));
        assert!(!valid_bio(&"á".repeat(BIO_MAX + 1)));
        assert!(!valid_bio(&"x\n".repeat(7)));
    }
    #[test]
    fn local_photo_is_sized_for_both_slots() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/icons/icon.png");
        for (banner, size) in [(false, (384, 384)), (true, (1440, 432))] {
            let png = convert(&path, banner).unwrap();
            assert_eq!(
                image::ImageReader::new(Cursor::new(png))
                    .with_guessed_format()
                    .unwrap()
                    .into_dimensions()
                    .unwrap(),
                size
            );
        }
    }

    #[test]
    fn media_duration_and_frame_count() {
        if command("ffmpeg").arg("-version").output().is_err()
            || command("ffprobe").arg("-version").output().is_err()
        {
            return;
        }
        for (ext, seconds) in [("mp4", 7), ("gif", 1), ("mp4", 8)] {
            let path =
                std::env::temp_dir().join(format!("vyse-{}-{seconds}.{ext}", std::process::id()));
            let status = command("ffmpeg")
                .args([
                    "-nostdin",
                    "-loglevel",
                    "error",
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc2=size=128x72:rate=8",
                    "-t",
                    &seconds.to_string(),
                    "-an",
                    "-y",
                ])
                .arg(&path)
                .status()
                .unwrap();
            assert!(status.success());
            let got = convert(&path, false);
            let _ = std::fs::remove_file(path);
            if seconds > 7 {
                assert_eq!(got.unwrap_err(), "vyse_ui.too_long");
            } else {
                use image::AnimationDecoder as _;
                let n = image::codecs::gif::GifDecoder::new(Cursor::new(got.unwrap()))
                    .unwrap()
                    .into_frames()
                    .count();
                assert!((2..=84).contains(&n));
            }
        }
    }
}
