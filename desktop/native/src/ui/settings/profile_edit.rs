use super::{
    rows::{self, Row, Section},
    Settings,
};
use crate::i18n::t;
use crate::ui::{
    profile::{self, Profile},
    toast, widgets,
};
use gpui::{div, prelude::*, px, Context, Entity, Window};
use gpui_component::button::ButtonVariants as _;
use gpui_component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_component::Disableable as _;

pub(super) struct Editor {
    name: Entity<InputState>,
    bio: Entity<TextareaState>,
    color: Entity<InputState>,
}
impl Editor {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Settings>) -> Self {
        let p = cx.global::<Profile>().clone();
        let initial = profile::display_name(cx).chars().take(profile::NAME_MAX).collect::<String>();
        let name = cx.new(|cx| {
            InputState::new(w, cx).default_value(initial).validate(|s, _| {
                s.chars().count() <= profile::NAME_MAX && !s.chars().any(char::is_control)
            })
        });
        let bio = cx.new(|cx| TextareaState::new(w, cx).default_value(limit_bio(&p.bio)).rows(3));
        cx.subscribe_in(&bio, w, |_, input, event: &InputEvent, w, cx| {
            if matches!(event, InputEvent::Change) {
                let raw = input.read(cx).value().to_string();
                let limited = limit_bio(&raw);
                if limited != raw {
                    input.update(cx, |i, cx| i.set_value(limited, w, cx));
                }
                cx.notify();
            }
        })
        .detach();
        cx.subscribe(&name, |_, _, _: &InputEvent, cx| cx.notify()).detach();
        let color = cx.new(|cx| {
            let mut s = InputState::new(w, cx);
            s.set_value(format!("#{:06X}", p.color), w, cx);
            s
        });
        cx.subscribe(&color, |_, _, _: &InputEvent, cx| cx.notify()).detach();
        Self { name, bio, color }
    }
}
fn limit_bio(s: &str) -> String {
    let mut lines = 1;
    s.chars()
        .take(profile::BIO_MAX)
        .take_while(|c| {
            if *c == '\n' {
                lines += 1;
            }
            lines <= 6
        })
        .collect()
}
fn parse(v: &str) -> Option<u32> {
    let s = v.trim().trim_start_matches('#');
    (s.len() == 6 && s.bytes().all(|c| c.is_ascii_hexdigit()))
        .then(|| u32::from_str_radix(s, 16).ok())
        .flatten()
}
impl Settings {
    pub(super) fn profile(&self, cx: &mut Context<Self>) -> Vec<Section> {
        let p = cx.global::<Profile>();
        let media = |slot: usize| {
            let mut row = Row::new(["vyse_ui.avatar", "vyse_ui.banner"][slot]);
            row = row
                .hint(if slot == 0 { "vyse_ui.media" } else { "vyse_ui.profile_media_limit" })
                .wide_desc();
            row.control(
                div()
                    .flex()
                    .gap_2()
                    .items_center()
                    .when(p.pictures[slot].is_some(), |d| {
                        d.child(
                            widgets::button(("remove-image", slot))
                                .ghost()
                                .disabled(p.busy)
                                .label(t("common.remove"))
                                .on_click(move |_, _, cx| profile::remove(slot, cx)),
                        )
                    })
                    .child(
                        rows::outline(
                            ("image-file", slot),
                            t("vyse_ui.choose"),
                            move |_, _, cx| profile::pick(slot, cx),
                        )
                        .disabled(p.busy),
                    ),
            )
        };
        let swatches = div()
            .flex()
            .gap_2()
            .items_center()
            .flex_wrap()
            .children(
                [0x6559a7, 0xa84475, 0x1a8587, 0xc26b42, 0x436db1, 0x52496b]
                    .into_iter()
                    .enumerate()
                    .map(|(i, color)| {
                        let field = self.editor.color.clone();
                        div()
                            .id(("profile-tone", i))
                            .size(px(24.))
                            .rounded_full()
                            .cursor_pointer()
                            .bg(gpui::rgb(color))
                            .hover(|d| d.opacity(0.72))
                            .on_click(move |_, w, cx| {
                                field
                                    .update(cx, |f, cx| f.set_value(format!("#{color:06X}"), w, cx))
                            })
                    }),
            )
            .child(div().w(px(116.)).child(Input::new(&self.editor.color)));
        let save =
            widgets::button("save-profile").primary().px_4().label(t("common.save")).on_click(
                cx.listener(|this, _, _, cx| {
                    let Some(rgb) = parse(&this.editor.color.read(cx).value()) else {
                        toast::error(cx, t("vyse_ui.hex"));
                        return;
                    };
                    let bio = this.editor.bio.read(cx).value().to_string();
                    let name = this.editor.name.read(cx).value().to_string();
                    if let Err(reason) = profile::save(name, bio, rgb, cx) {
                        toast::error(cx, t(reason));
                        return;
                    }
                    toast::success(cx, t("vyse_ui.profile_saved"));
                    cx.notify();
                }),
            );
        vec![
            Section::bare(profile::preview(
                self.editor.name.read(cx).value().to_string(),
                parse(&self.editor.color.read(cx).value()).unwrap_or(p.color),
                cx,
            )),
            Section::plain(vec![
                Row::new("vyse_ui.user_name").hint("vyse_ui.user_limits").wide_desc().below(
                    div()
                        .flex()
                        .gap_2()
                        .items_center()
                        .child(div().flex_1().min_w_0().child(Input::new(&self.editor.name)))
                        .child(div().text_xs().child(format!(
                            "{}/{}",
                            self.editor.name.read(cx).value().chars().count(),
                            profile::NAME_MAX
                        ))),
                ),
                media(0),
                media(1),
                Row::new("vyse_ui.profile_color").below(swatches),
                Row::new("vyse_ui.bio").hint("vyse_ui.invalid_bio").wide_desc().below(
                    div().flex().flex_col().gap_1().child(Textarea::new(&self.editor.bio)).child(
                        div().text_xs().child(format!(
                            "{}/{}",
                            self.editor.bio.read(cx).value().chars().count(),
                            profile::BIO_MAX
                        )),
                    ),
                ),
            ]),
            Section::bare(
                div()
                    .w_full()
                    .flex()
                    .gap_2()
                    .justify_end()
                    .child(
                        widgets::button("view-user-profile")
                            .ghost()
                            .label(t("vyse_ui.view_profile"))
                            .on_click(|_, w, cx| {
                                use gpui_component::WindowExt as _;
                                w.close_dialog(cx);
                                profile::open(w, cx);
                            }),
                    )
                    .child(save.disabled(p.busy)),
            ),
        ]
    }
}
#[test]
fn six_digits() {
    assert_eq!(parse("#aa33Ff"), Some(0xaa33ff));
    assert_eq!(parse("123"), None);
}
