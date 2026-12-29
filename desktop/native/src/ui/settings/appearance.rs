//! Settings ▸ Appearance (`AppearanceSettings.svelte`): the theme and light or dark, the accent and
//! the tint, the corners, the faces, the player view and theater mode's clock, beside a preview of
//! the app that follows every drag before the app does (`ThemeMock.svelte`).

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    div, img, linear_color_stop, linear_gradient, prelude::*, px, relative, Anchor, AnyElement,
    App, Bounds, Context, CursorStyle, DragMoveEvent, Empty, Entity, FontWeight, Hsla, ImageSource,
    MouseButton, MouseDownEvent, ObjectFit, Pixels, Point, RenderImage, Rgba, Subscription, Window,
};
use gpui_base::{ElementExt as _, Slider as BaseSlider, SliderIndicator, SliderThumb, SliderTrack};
use gpui_component::button::{ButtonCustomVariant, ButtonVariants as _};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::popover::Popover;
use gpui_component::slider::{SliderEvent, SliderState};
use gpui_component::{oklch, ActiveTheme as _, Disableable as _, Icon, WindowExt as _};
use vyse_core::state::AppState;

use super::super::detail::{BLUR_HEADER_KEY, NOW_PILL_KEY};
use super::super::now::{
    ALBUM_KEY, ARTWORK_BG_KEY, CLASSIC_KEY, COVER_KEY, EMPTY_CLICK_KEY, EMPTY_LYRICS_KEY,
    OPEN_ON_PLAY_KEY, TABBED_KEY,
};
use super::super::tracks::Hi;
use super::super::{devices, motion, nav::Ui, room, toast, widgets, Panels};
use super::rows::{self, Row, Section};
use super::{redraw, Settings};
use crate::i18n::{t, tf};
use crate::model::{HIDE_LIKED_KEY, HIDE_REPEAT_KEY};
use crate::theme::{self, hsv_rgb, rgb_hsv, Custom};

const MODES: [(&str, &str, &str); 3] = [
    ("light", "settings.themes.mode_light", "Sun01Icon"),
    ("dark", "settings.themes.mode_dark", "Moon02Icon"),
    ("system", "settings.themes.mode_system", "ComputerIcon"),
];

/// Picked to hold up as a fill under white text in both modes. Anything else is in the picker.
pub(in crate::ui) const ACCENTS: [&str; 8] =
    ["#e11d48", "#ea580c", "#d97706", "#16a34a", "#0d9488", "#2563eb", "#7c3aed", "#db2777"];

/// The picker's square, in pixels: fixed, so the marker needs no measuring.
const SQUARE: (f32, f32) = (224., 128.);

/// What a drag in progress would set. The preview draws it over the saved layer; the app follows
/// on release (`draft` in the web).
#[derive(Default)]
struct Draft {
    accent: Option<String>,
    hue: Option<f32>,
    radius: Option<f32>,
}

/// What the tab keeps between draws: its sliders and fields, made once, as the tab is built again
/// on every draw.
const COLORS: [&str; 3] = [theme::ACCENT_KEY, "vyse_secondary", "vyse_highlight"];
const THEME_FIELDS: [&str; 13] = [
    theme::THEME_KEY,
    theme::MODE_KEY,
    theme::HUE_KEY,
    theme::RADIUS_KEY,
    theme::SANS_KEY,
    theme::HEADING_KEY,
    COLORS[0],
    COLORS[1],
    COLORS[2],
    theme::OPTICS[0],
    theme::OPTICS[1],
    theme::OPTICS[2],
    theme::ARTWORK_KEY,
];
type Collection = std::collections::BTreeMap<String, Vec<Option<String>>>;

pub(super) struct Look {
    color_slot: usize,
    optics: [Entity<SliderState>; 3],
    name: Entity<InputState>,
    collection: Collection,
    tint: Entity<SliderState>,
    radius: Entity<SliderState>,
    /// The accent picker: its hue strip, hex field, and where on the square the pointer sat, which
    /// a hex cannot say for a grey.
    hue: Entity<SliderState>,
    hex: Entity<InputState>,
    sv: (f32, f32),
    picking: bool,
    square: Rc<Cell<Bounds<Pixels>>>,
    draft: Draft,
}

impl Look {
    pub fn new(state: &Arc<AppState>, window: &mut Window, cx: &mut Context<Settings>) -> Self {
        let custom = Custom::load(&state.db);
        let p = effective(state, &custom, cx);
        let tint = cx.new(|_| SliderState::new().min(0.).max(360.).step(1.).default_value(p.hue));
        let radius = cx
            .new(|_| SliderState::new().min(0.).max(1.5).step(0.05).default_value(p.radius / 16.));
        let hue = cx.new(|_| SliderState::new().min(0.).max(360.).step(1.));
        let hex = cx.new(|cx| InputState::new(window, cx));
        let amounts = theme::optics(&state.db);
        let optics = std::array::from_fn(|i| {
            cx.new(|_| {
                SliderState::new()
                    .min(if i == 1 { 10. } else { 0. })
                    .max(100.)
                    .step(1.)
                    .default_value(amounts[i])
            })
        });
        Look {
            color_slot: 0,
            optics,
            name: cx.new(|cx| InputState::new(window, cx).placeholder(t("vyse_ui.name_theme"))),
            collection: state
                .db
                .get_setting("vyse_themes")
                .and_then(|v| serde_json::from_str(&v).ok())
                .unwrap_or_default(),
            tint,
            radius,
            hue,
            hex,
            sv: (1., 1.),
            picking: false,
            square: Rc::default(),
            draft: Draft::default(),
        }
    }

    pub fn subscriptions(
        &self,
        window: &mut Window,
        cx: &mut Context<Settings>,
    ) -> Vec<Subscription> {
        let mut subs = vec![
            cx.subscribe_in(
                &self.tint,
                window,
                |this: &mut Settings, _, ev: &SliderEvent, _, cx| {
                    match ev {
                        SliderEvent::Change(v) => this.look.draft.hue = Some(v.start()),
                        SliderEvent::Release(v) => {
                            this.look.draft.hue = None;
                            this.save(theme::HUE_KEY, &v.start().round().to_string(), cx);
                        }
                    }
                    cx.notify();
                },
            ),
            cx.subscribe_in(&self.radius, window, |this, _, ev: &SliderEvent, _, cx| {
                match ev {
                    SliderEvent::Change(v) => this.look.draft.radius = Some(v.start()),
                    SliderEvent::Release(v) => {
                        this.look.draft.radius = None;
                        this.save(theme::RADIUS_KEY, &format!("{:.2}", v.start()), cx);
                    }
                }
                cx.notify();
            }),
            cx.subscribe_in(&self.hue, window, |this, _, ev: &SliderEvent, window, cx| {
                let (s, val) = this.look.sv;
                match ev {
                    SliderEvent::Change(v) => this.pick(v.start(), s, val, window, cx),
                    SliderEvent::Release(v) => {
                        this.pick(v.start(), s, val, window, cx);
                        this.commit_accent(cx);
                    }
                }
            }),
            // A typed hex lands as soon as it is a whole one.
            cx.subscribe_in(&self.hex, window, |this, input, ev: &InputEvent, window, cx| {
                if !matches!(ev, InputEvent::Change) {
                    return;
                }
                let Some(rgb) = rgb_of(input.read(cx).value().trim()) else { return };
                let (h, s, v) = rgb_hsv(rgb);
                this.look.sv = (s, v);
                this.look.hue.update(cx, |st, cx| st.set_value(h, window, cx));
                this.look.draft.accent = None;
                this.save(COLORS[this.look.color_slot], &hex_of(rgb), cx);
                cx.notify();
            }),
        ];
        for (i, slider) in self.optics.iter().enumerate() {
            subs.push(cx.subscribe(
                slider,
                move |this: &mut Settings, _, event: &SliderEvent, cx| {
                    let [blur, opacity, strength] =
                        std::array::from_fn(|j| this.look.optics[j].read(cx).value().start());
                    gpui::configure_glass(blur / 50., opacity / 100., strength / 100.);
                    if let SliderEvent::Release(v) = event {
                        this.save(theme::OPTICS[i], &v.start().round().to_string(), cx);
                    }
                    cx.notify();
                },
            ));
        }
        subs
    }

    /// Shut an open picker: Esc takes these before the dialog.
    pub fn close_popups(&mut self) -> bool {
        let open = self.picking;
        self.picking = false;
        self.draft.accent = None;
        open
    }

    /// Whether one of this tab's fields has the keyboard.
    pub fn typing(&self, window: &Window, cx: &App) -> bool {
        [&self.hex, &self.name]
            .into_iter()
            .any(|s| gpui::Focusable::focus_handle(s.read(cx), cx).is_focused(window))
    }
}

/// What the app is drawn in now: the saved preset and mode with `custom` over them.
fn effective(state: &AppState, custom: &Custom, cx: &App) -> theme::Palette {
    let preset = state.db.get_setting(theme::THEME_KEY).unwrap_or_else(|| "default".into());
    theme::palette(&preset, cx.theme().is_dark(), custom)
}

impl Settings {
    pub(super) fn appearance(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Section> {
        let preset = self.preset();
        let current = self.state.db.get_setting(theme::MODE_KEY).unwrap_or_else(|| "dark".into());
        let items = MODES.iter().map(|(id, key, icon)| (*id, t(key), Some(*icon))).collect();
        let (st, view) = (self.state.clone(), cx.entity().downgrade());
        let mode = rows::picker("mode", items, &current, move |id, _, cx| {
            set_theme(&st, theme::MODE_KEY, id, cx);
            redraw(&view, cx);
        });
        let mut theme_rows = vec![
            Row::new("settings.sections.theme").untitled().below(self.presets(cx)),
            Row::new("settings.themes.mode")
                .hint("settings.themes.mode_hint")
                .wide_desc()
                .below(div().flex().child(mode)),
        ];
        let link = devices::model(cx);
        let link = link.read(cx);
        if link.linked() {
            let (st, on) = (self.state.clone(), link.matches_look());
            theme_rows.push(
                Row::new("settings.themes.match")
                    .hint("settings.themes.match_hint_any")
                    .wide_desc()
                    .control(rows::switch("match-look", on, move |on, _, _| {
                        st.link.sync_set_match_theme(on)
                    })),
            );
        }

        let saved = theme::custom();
        // While a song's cover colours the app, the swatches do not show: say so (the web's note).
        let ui = cx.global::<Ui>();
        let following = ui.panels.read(cx).artwork && ui.playback.read(cx).now.is_some();
        let muted = cx.theme().muted_foreground;
        let mut channels = div().flex().flex_wrap().gap_1();
        for (i, label) in
            ["vyse_ui.primary", "vyse_ui.secondary", "vyse_ui.highlight"].into_iter().enumerate()
        {
            let color = [cx.theme().primary, cx.theme().secondary, cx.theme().ring][i];
            channels = channels.child(
                widgets::chip(("vyse-color", i), t(label), self.look.color_slot == i, cx)
                    .child(
                        div()
                            .size_3()
                            .rounded_full()
                            .bg(color)
                            .border_1()
                            .border_color(cx.theme().border),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.look.color_slot = i;
                        this.look.picking = false;
                        this.look.draft.accent = None;
                        cx.notify();
                    })),
            );
        }
        let accent =
            Row::new("vyse_ui.palette").hint("settings.themes.accent_hint").wide_desc().below(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(channels)
                    .child(self.swatches(&preset, cx))
                    .when(following, |d| {
                        d.child(
                            div()
                                .mt_3()
                                .max_w(px(560.))
                                .text_xs()
                                .line_height(px(19.5))
                                .text_color(muted)
                                .child(t("settings.themes.accent_artwork_note")),
                        )
                    }),
            );
        // The tint shades the greys of the default palette and Material You; the others bring theirs.
        let tint = Row::new("settings.themes.background_color").wide_desc();
        let tint = if matches!(preset.as_str(), "default" | "material") {
            let h = self.look.draft.hue.unwrap_or_else(|| self.look.tint.read(cx).value().start());
            let fill = oklch(0.72, 0.1, h);
            tint.hint("settings.themes.tint_hint")
                .control(self.reset("reset-tint", saved.hue.is_some(), theme::HUE_KEY, window, cx))
                .below(strip_slider(&self.look.tint, TINT.with(Arc::clone), fill, cx))
        } else {
            let name = theme::PRESETS.iter().find(|(id, _)| *id == preset).map_or("", |p| p.1);
            tint.desc(tf("settings.themes.tint_palette_hint", &[("theme", name)]))
        };
        let artwork = self
            .layout_switch(
                theme::ARTWORK_KEY,
                "artwork_accent",
                |p| p.artwork,
                |p, on| p.artwork = on,
                cx,
            )
            .below(self.artwork_pair(cx));

        let r = self.look.draft.radius.unwrap_or_else(|| self.look.radius.read(cx).value().start());
        let mono = cx.theme().mono_font_family.clone();
        let radius = Row::new("settings.themes.roundness")
            .hint("settings.themes.roundness_hint")
            .wide_desc()
            .control(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .font_family(mono)
                            .text_xs()
                            .text_color(muted)
                            .child(format!("{}px", (r * 16.).round())),
                    )
                    .child(self.reset(
                        "reset-radius",
                        saved.radius.is_some(),
                        theme::RADIUS_KEY,
                        window,
                        cx,
                    )),
            )
            .below(div().flex().child(widgets::slider(
                "radius",
                &self.look.radius,
                false,
                true,
                cx,
            )));

        let mut player = vec![
            self.layout_switch(
                CLASSIC_KEY,
                "classic_player",
                |p| p.classic,
                |p, on| p.classic = on,
                cx,
            ),
            self.layout_switch(
                TABBED_KEY,
                "tabbed_player",
                |p| !p.untabbed,
                |p, on| p.untabbed = !on,
                cx,
            ),
        ];
        player.extend(self.cover_lyric(cx));
        player.extend([
            self.layout_switch(ALBUM_KEY, "player_album", |p| p.album, |p, on| p.album = on, cx),
            self.layout_switch(
                OPEN_ON_PLAY_KEY,
                "open_player",
                |p| p.open_on_play,
                |p, on| p.open_on_play = on,
                cx,
            ),
            self.layout_switch(
                EMPTY_CLICK_KEY,
                "empty_click_player",
                |p| p.empty_click,
                |p, on| p.empty_click = on,
                cx,
            ),
            self.layout_switch(
                EMPTY_LYRICS_KEY,
                "empty_click_lyrics",
                |p| p.empty_lyrics,
                |p, on| p.empty_lyrics = on,
                cx,
            ),
            self.layout_switch(
                ARTWORK_BG_KEY,
                "artwork_background",
                |p| p.artwork_bg,
                |p, on| p.artwork_bg = on,
                cx,
            ),
        ]);
        player.extend(self.clock(cx));
        // shortcut: no matugen row: it waits on its feature in native. Add the row with it.
        let interface = vec![
            radius,
            zoom_row(window, cx),
            self.layout_switch(
                BLUR_HEADER_KEY,
                "blur_playlist_header",
                |p| p.blur_header,
                |p, on| p.blur_header = on,
                cx,
            ),
            self.layout_switch(
                NOW_PILL_KEY,
                "now_playing_pill",
                |p| p.now_pill,
                |p, on| p.now_pill = on,
                cx,
            ),
            self.layout_switch(
                "vyse_fs_overlay",
                "fullscreen_overlay",
                |p| p.fullscreen_float,
                |p, on| p.fullscreen_float = on,
                cx,
            ),
            self.layout_switch(
                "vyse_fs_controls",
                "fullscreen_controls",
                |p| p.fullscreen_full,
                |p, on| p.fullscreen_full = on,
                cx,
            ),
            Row::new("vyse_ui.hover_sidebar").control(rows::switch(
                "vyse-hover-sidebar",
                super::super::sidebar::hover_only(),
                |on, _, cx| super::super::sidebar::set_hover_only(on, cx),
            )),
            self.hide_switch(HIDE_LIKED_KEY, "hide_liked", cx),
            self.hide_switch(HIDE_REPEAT_KEY, "hide_on_repeat", cx),
        ];
        let themes = self.saved_themes(cx);
        let mut optics = div().flex().flex_col().gap_3();
        for (i, key) in
            ["vyse_ui.fog", "vyse_ui.opacity", "vyse_ui.intensity"].into_iter().enumerate()
        {
            let slider = &self.look.optics[i];
            let amount = slider.read(cx).value().start();
            optics = optics.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .text_sm()
                            .child(t(key))
                            .child(format!("{amount:.0}%")),
                    )
                    .child(widgets::slider(key, slider, false, false, cx)),
            );
        }
        let preview = div()
            .w(px(186.))
            .max_w(relative(0.42))
            .h(px(132.))
            .flex_none()
            .relative()
            .overflow_hidden()
            .rounded(px(18.))
            .flex()
            .items_center()
            .justify_center()
            .bg(linear_gradient(
                123.,
                linear_color_stop(gpui::rgb(0x432976), 0.),
                linear_color_stop(cx.theme().primary, 1.),
            ))
            .child(
                div()
                    .absolute()
                    .top(px(-16.))
                    .left(px(22.))
                    .size(px(94.))
                    .rounded_full()
                    .bg(gpui::rgb(0xf79c71)),
            )
            .child(
                div()
                    .absolute()
                    .bottom(px(-34.))
                    .right(px(12.))
                    .size(px(115.))
                    .rounded_full()
                    .bg(gpui::rgb(0x67b7e6)),
            )
            .child(
                div()
                    .relative()
                    .mx_3()
                    .flex_1()
                    .h(px(62.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .rounded(px(22.))
                    .bg(gpui::liquid_glass(cx.theme().background))
                    .border_1()
                    .border_color(cx.theme().foreground.opacity(0.18))
                    .child(img(crate::appicon::logo()).size(px(27.)))
                    .child(div().font_weight(FontWeight::BOLD).child("Vyse")),
            );
        let glass = Row::new("vyse_ui.glass").below(
            div()
                .w_full()
                .flex()
                .items_center()
                .gap_4()
                .child(optics.flex_1().min_w_0())
                .child(preview),
        );
        vec![
            Section::new("settings.sections.theme", theme_rows),
            Section::new("settings.sections.colors", vec![themes, accent, glass, tint, artwork]),
            Section::new("settings.sections.interface", interface),
            Section::new("settings.sections.player_view", player),
        ]
    }

    fn artwork_pair(&self, cx: &App) -> gpui::Div {
        let line = div()
            .flex()
            .gap_2()
            .flex_wrap()
            .items_center()
            .text_xs()
            .text_color(cx.theme().muted_foreground);
        if let Some(pair) = theme::artwork_colors() {
            {
                let st = self.state.clone();
                line.child(
                    widgets::button("vyse-cover-pair").outline().label(t("vyse_ui.pair")).on_click(
                        move |_, window, cx| {
                            let st = st.clone();
                            window.open_dialog(cx, move |d, w, cx| {
                                let st = st.clone();
                                let colors = div().flex().gap_3().children(
                                    pair.into_iter().enumerate().map(|(i, rgb)| {
                                        div()
                                            .flex_1()
                                            .flex()
                                            .flex_col()
                                            .gap_2()
                                            .child(div().h(px(104.)).rounded_xl().bg(hsla_of(rgb)))
                                            .child(t(
                                                ["vyse_ui.main_tone", "vyse_ui.second_tone"][i]
                                            ))
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child(hex_of(rgb)),
                                            )
                                    }),
                                );
                                widgets::dialog(d, w, cx)
                                    .w(px(448.))
                                    .title(t("settings.themes.artwork_accent"))
                                    .child(colors)
                                    .child(
                                        widgets::button("vyse-pin")
                                            .primary()
                                            .label(t("vyse_ui.keep_colors"))
                                            .on_click(move |_, w, cx| {
                                                for (slot, rgb) in COLORS.into_iter().zip(pair) {
                                                    st.db.set_setting(slot, &hex_of(rgb));
                                                }
                                                st.db.set_setting(theme::ARTWORK_KEY, "0");
                                                cx.global::<Ui>().panels.clone().update(
                                                    cx,
                                                    |p, cx| {
                                                        p.artwork = false;
                                                        cx.notify();
                                                    },
                                                );
                                                theme::set_art(None);
                                                theme::apply_saved(&st.db, cx);
                                                w.close_dialog(cx);
                                                cx.refresh_windows();
                                            }),
                                    )
                            });
                        },
                    ),
                )
                .children(pair.map(|c| {
                    div()
                        .size_5()
                        .rounded_full()
                        .bg(hsla_of(c))
                        .border_1()
                        .border_color(cx.theme().border)
                }))
            }
        } else {
            line.child(t("vyse_ui.no_art"))
        }
    }

    fn saved_themes(&self, cx: &mut Context<Self>) -> Row {
        let mut saved = div().flex().flex_wrap().gap_2();
        for (i, name) in self.look.collection.keys().cloned().enumerate() {
            let key = name.clone();
            saved = saved
                .child(
                    widgets::button(("vyse-theme", i))
                        .outline()
                        .label(name.clone())
                        .on_click(cx.listener(move |this, _, w, cx| this.apply_named(&key, w, cx))),
                )
                .child(
                    widgets::button(("vyse-remove", i))
                        .outline()
                        .icon(Icon::new(Hi("Cancel01Icon")))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.look.collection.remove(&name);
                            this.persist_collection(cx);
                        })),
                );
        }
        let save = widgets::button("vyse-save").primary().label(t("vyse_ui.save")).on_click(
            cx.listener(|this, _, _, cx| {
                let name = this.look.name.read(cx).value().trim().to_owned();
                if name.is_empty() || name.chars().count() > 40 {
                    toast::error(cx, t("vyse_ui.bad_name"));
                    return;
                }
                let values =
                    THEME_FIELDS.iter().map(|key| this.state.db.get_setting(key)).collect();
                this.look.collection.insert(name, values);
                this.persist_collection(cx);
            }),
        );
        Row::new("vyse_ui.collection").below(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(div().flex_1().min_w_0().child(Input::new(&self.look.name)))
                        .child(save),
                )
                .child(saved),
        )
    }

    fn persist_collection(&self, cx: &mut Context<Self>) {
        if let Ok(json) = serde_json::to_string(&self.look.collection) {
            self.state.db.set_setting("vyse_themes", &json);
        }
        cx.notify();
    }

    fn apply_named(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(values) = self.look.collection.get(name) else {
            return;
        };
        if values.len() != THEME_FIELDS.len() {
            return;
        }
        for (key, val) in THEME_FIELDS.iter().zip(values) {
            if let Some(v) = val {
                self.state.db.set_setting(key, v);
            } else {
                self.state.db.delete_setting(key);
            }
        }
        let on = self.state.db.get_setting(theme::ARTWORK_KEY).as_deref() == Some("1");
        cx.global::<Ui>().panels.clone().update(cx, |p, cx| {
            p.artwork = on;
            cx.notify();
        });
        self.look.name.update(cx, |s, cx| s.set_value(name.to_owned(), window, cx));
        theme::apply_saved(&self.state.db, cx);
        self.follow_look(window, cx);
        cx.notify();
    }

    fn preset(&self) -> String {
        self.state.db.get_setting(theme::THEME_KEY).unwrap_or_else(|| "default".into())
    }

    /// Keep `value` under `key` and draw the app in it.
    fn save(&mut self, key: &str, value: &str, cx: &mut Context<Self>) {
        self.state.db.set_setting(key, value);
        theme::apply_saved(&self.state.db, cx);
    }

    /// Put the sliders where the app is now: after a preset or a reset moved it under them.
    fn reseat(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let p = effective(&self.state, &theme::custom(), cx);
        self.look.draft = Draft::default();
        for (slider, value) in self.look.optics.iter().zip(theme::optics(&self.state.db)) {
            slider.update(cx, |s, cx| s.set_value(value, window, cx));
        }
        self.look.tint.update(cx, |s, cx| s.set_value(p.hue, window, cx));
        self.look.radius.update(cx, |s, cx| s.set_value(p.radius / 16., window, cx));
    }

    /// Another device's look was put on: the sliders show it.
    pub(super) fn follow_look(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.look.close_popups();
        self.reseat(window, cx);
        cx.notify();
    }

    fn reset(
        &self,
        id: &'static str,
        on: bool,
        key: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.undo(id, on, window, cx, move |this, window, cx| {
            this.save(key, "", cx);
            this.reseat(window, cx);
        })
    }

    /// The button that takes a row back to its default. It holds its place when there is nothing to
    /// reset, so the row does not shift as it comes and goes.
    fn undo(
        &self,
        id: &'static str,
        on: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
        act: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let shown = motion::follow(id, on, motion::fast(cx), motion::enter(cx), false, window, cx);
        if shown <= 0. {
            return div().size(px(32.)).into_any_element();
        }
        let view = cx.entity().downgrade();
        widgets::icon_button(
            id,
            "ArrowTurnBackwardIcon",
            15.,
            t("common.reset"),
            cx.theme().muted_foreground,
            cx,
            move |_, window, cx| {
                let _ = view.update(cx, |this, cx| {
                    act(this, window, cx);
                    cx.notify();
                });
            },
        )
        .opacity(shown)
        .into_any_element()
    }

    /// The presets as chips, each with its own background and accent in a split dot.
    fn presets(&self, cx: &mut Context<Self>) -> AnyElement {
        let current = self.preset();
        let dark = cx.theme().is_dark();
        let view = cx.entity().downgrade();
        let chips = theme::PRESETS.iter().enumerate().map(|(i, (id, label))| {
            let on = *id == current;
            let (st, view, id) = (self.state.clone(), view.clone(), *id);
            let (bg, primary) = theme::swatch(id, dark);
            motion::hovered(("preset", i), move |h, _, cx| {
                let theme = cx.theme();
                let (fg, muted, wash, primary_c, border) = (
                    theme.foreground,
                    theme.muted_foreground,
                    theme.muted,
                    theme.primary,
                    theme.border,
                );
                let el = div()
                    .id(("preset", i))
                    .flex()
                    .items_center()
                    .gap_2()
                    .py(px(6.))
                    .pl_2()
                    .pr(px(14.))
                    .rounded(theme::radius_4xl())
                    .border_1()
                    .cursor_pointer()
                    .text_sm()
                    .map(|d| {
                        if on {
                            d.border_color(primary_c)
                                .bg(primary_c.opacity(0.1))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(fg)
                        } else {
                            d.border_color(border)
                                .bg(wash.opacity(h.t))
                                .text_color(motion::mix(muted, fg, h.t))
                        }
                    })
                    .child(theme::split_dot(bg, primary, px(16.), fg.opacity(0.2)))
                    .child(*label)
                    .on_click(move |_, window, cx| {
                        set_theme(&st, theme::THEME_KEY, id, cx);
                        let _ = view.update(cx, |this, cx| {
                            this.reseat(window, cx);
                            cx.notify();
                        });
                    });
                h.track(el).into_any_element()
            })
        });
        div().flex().flex_wrap().gap_2().children(chips).into_any_element()
    }

    /// The preset's own accent, a rule, the eight picks, and the picker for anything else.
    fn swatches(&mut self, preset: &str, cx: &mut Context<Self>) -> AnyElement {
        let base = theme::palette(preset, cx.theme().is_dark(), &Custom::default());
        let now = self.look.draft.accent.clone().or_else(|| {
            self.state.db.get_setting(COLORS[self.look.color_slot]).filter(|s| !s.is_empty())
        });
        let now = now.map(|a| a.to_lowercase());
        let mine = now.clone().filter(|a| !ACCENTS.contains(&a.as_str()));
        let border = cx.theme().border;
        let view = cx.entity().downgrade();
        let choose = |value: &'static str| {
            let view = view.clone();
            move |_: &mut Window, cx: &mut App| {
                let _ = view.update(cx, |this, cx| {
                    this.look.draft.accent = None;
                    this.save(COLORS[this.look.color_slot], value, cx);
                    cx.notify();
                });
            }
        };
        let mut dots = vec![
            swatch(
                "accent-theme",
                28.,
                Face::Colour([base.primary, base.secondary, base.highlight][self.look.color_slot]),
                now.is_none(),
                Some(choose("")),
            )
            .into_any_element(),
            div().mx(px(2.)).h_5().w(px(1.)).bg(border).into_any_element(),
        ];
        for (i, hex) in ACCENTS.iter().enumerate() {
            let c = theme::parse_hex(hex).unwrap_or_default();
            let on = now.as_deref() == Some(*hex);
            dots.push(
                swatch(("accent", i), 28., Face::Colour(c), on, Some(choose(hex)))
                    .into_any_element(),
            );
        }
        // A colour wheel until a colour of the user's own is picked, then that colour.
        let face = match mine.as_deref().and_then(theme::parse_hex) {
            Some(c) => Face::Colour(c),
            None => Face::Wheel,
        };
        let picking = self.look.picking;
        let clear = ButtonCustomVariant::new(cx)
            .color(cx.theme().transparent)
            .hover(cx.theme().transparent)
            .active(cx.theme().transparent);
        let trigger = widgets::button("accent-custom")
            .custom(clear)
            .size(px(28.))
            .p_0()
            .rounded_full()
            .tooltip(t("a11y.choose_accent"))
            .child(swatch(
                "accent-mine",
                28.,
                face,
                mine.is_some() || picking,
                None::<fn(&mut Window, &mut App)>,
            ));
        let (open_view, panel_view) = (view.clone(), view.clone());
        dots.push(
            Popover::new("accent-picker")
                .anchor(Anchor::TopRight)
                .open(picking)
                .on_open_change(move |open, window, cx| {
                    let open = *open;
                    let _ = open_view.update(cx, |this, cx| this.open_picker(open, window, cx));
                })
                .trigger(trigger)
                .p_3()
                .rounded(theme::radius_xl())
                .content(move |_, window, cx| {
                    panel_view
                        .update(cx, |this, cx| this.picker_panel(window, cx))
                        .unwrap_or_else(|_| Empty.into_any_element())
                })
                .into_any_element(),
        );
        div().flex().flex_wrap().items_center().gap_2().children(dots).into_any_element()
    }

    /// Seat the picker on the accent drawn now as it opens; drop an unfinished drag as it shuts.
    fn open_picker(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.look.picking = open;
        if open {
            let p = effective(&self.state, &theme::custom(), cx);
            let c = Rgba::from(
                [p.primary, cx.theme().secondary, cx.theme().ring][self.look.color_slot],
            );
            let rgb = [c.r, c.g, c.b];
            let (h, s, v) = rgb_hsv(rgb);
            self.look.sv = (s, v);
            self.look.hue.update(cx, |st, cx| st.set_value(h, window, cx));
            let hex = hex_of(rgb);
            self.look.hex.update(cx, |st, cx| st.set_value(hex, window, cx));
        } else {
            self.look.draft.accent = None;
        }
        cx.notify();
    }

    /// A colour picked on the square or the strip: shown in the preview and the field, kept on
    /// release.
    fn pick(&mut self, h: f32, s: f32, v: f32, window: &mut Window, cx: &mut Context<Self>) {
        self.look.sv = (s, v);
        let hex = hex_of(hsv_rgb(h, s, v));
        self.look.hex.update(cx, |st, cx| st.set_value(hex.clone(), window, cx));
        self.look.draft.accent = Some(hex);
        cx.notify();
    }

    fn commit_accent(&mut self, cx: &mut Context<Self>) {
        if let Some(hex) = self.look.draft.accent.take() {
            self.save(COLORS[self.look.color_slot], &hex, cx);
            cx.notify();
        }
    }

    fn drag_square(
        &mut self,
        at: Point<Pixels>,
        b: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if b.size.width <= px(0.) {
            return;
        }
        let s = ((at.x - b.left()) / b.size.width).clamp(0., 1.);
        let v = 1. - ((at.y - b.top()) / b.size.height).clamp(0., 1.);
        let h = self.look.hue.read(cx).value().start();
        self.pick(h, s, v, window, cx);
    }

    /// The picker (`ColorPicker.svelte`): saturation and brightness on a square, the hue on a
    /// strip, the hex in a field. The square and strip show in the preview as they move; the app
    /// follows on release.
    fn picker_panel(&mut self, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let h = self.look.hue.read(cx).value().start();
        let (s, v) = self.look.sv;
        let pure = hsla_of(hsv_rgb(h, 1., 1.));
        let colour = hsla_of(hsv_rgb(h, s, v));
        // White and black over the hue, the marker white on a dark hairline: a picture of
        // colours, whatever the theme.
        let (white, black) = (gpui::white(), gpui::black());
        let fade = |c: Hsla, angle: f32| {
            div().absolute().top_0().left_0().size_full().rounded(theme::radius_lg()).bg(
                linear_gradient(
                    angle,
                    linear_color_stop(c, 0.),
                    linear_color_stop(c.opacity(0.), 1.),
                ),
            )
        };
        let marker = div()
            .absolute()
            .left(px(s * SQUARE.0 - 9.))
            .top(px((1. - v) * SQUARE.1 - 9.))
            .size(px(18.))
            .rounded_full()
            .border_1()
            .border_color(black.opacity(0.5))
            .child(div().size_full().rounded_full().border_2().border_color(white));
        let place = self.look.square.clone();
        let square = div()
            .id("accent-square")
            .relative()
            .w(px(SQUARE.0))
            .h(px(SQUARE.1))
            .rounded(theme::radius_lg())
            .bg(pure)
            .cursor(CursorStyle::Crosshair)
            .child(fade(white, 90.))
            .child(fade(black, 0.))
            .child(marker)
            .on_prepaint(move |b, _, _| place.set(b))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                    let b = this.look.square.get();
                    this.drag_square(ev.position, b, window, cx);
                }),
            )
            .on_drag(SquareDrag, |d, _, _, cx| {
                cx.stop_propagation();
                cx.new(|_| d.clone())
            })
            .on_drag_move(cx.listener(|this, ev: &DragMoveEvent<SquareDrag>, window, cx| {
                this.drag_square(ev.event.position, ev.bounds, window, cx);
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.commit_accent(cx)))
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.commit_accent(cx)),
            );
        div()
            .w(px(SQUARE.0))
            .flex()
            .flex_col()
            .gap_3()
            .child(square)
            .child(strip_slider(&self.look.hue, WHEEL.with(Arc::clone), pure, cx))
            .child(
                Input::new(&self.look.hex)
                    .prefix(
                        div()
                            .size(px(14.))
                            .flex_none()
                            .rounded(theme::radius_sm())
                            .border_1()
                            .border_color(cx.theme().foreground.opacity(0.15))
                            .bg(colour),
                    )
                    .rounded(theme::radius_lg()),
            )
            .into_any_element()
    }

    /// A face row: its list, and the field a family is typed into while it sits on Custom.
    pub(super) fn preview(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let mut custom = theme::custom();
        let d = &self.look.draft;
        if let Some(a) = &d.accent {
            match self.look.color_slot {
                1 => custom.secondary = Some(a.clone()),
                2 => custom.highlight = Some(a.clone()),
                _ => custom.accent = Some(a.clone()),
            }
        }
        custom.hue = d.hue.or(custom.hue);
        custom.radius = d.radius.or(custom.radius);
        let p = theme::palette(&self.preset(), cx.theme().is_dark(), &custom);
        let theme = cx.theme();
        let (muted, border) = (theme.muted_foreground, theme.border);
        let untouched = theme::custom() == Custom::default()
            && theme::optics(&self.state.db) == [55., 72., 80.];
        let view = cx.entity().downgrade();
        let reset = rows::outline("reset-look", t("common.reset"), move |_, window, cx| {
            let _ = view.update(cx, |this, cx| this.reset_all(window, cx));
        })
        .icon(Icon::new(Hi("ArrowTurnBackwardIcon")))
        .disabled(untouched)
        .when(untouched, |b| b.cursor_default());
        let note =
            |key: &str| div().text_xs().line_height(px(19.5)).text_color(muted).child(t(key));
        div()
            .w(px(352.))
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .gap_3()
            .border_l_1()
            // Material You's aside is in the sidebar's colour with no rule (D130).
            .map(|d| match crate::theme::extra(cx).material {
                true => d.border_color(theme.transparent).bg(theme.sidebar),
                false => d.border_color(border).bg(theme.muted.opacity(0.3)),
            })
            .px_5()
            .py_5()
            .child(rows::label(t("settings.themes.preview"), cx).mb_0())
            .child(mock(&p, cx))
            .child(note("settings.themes.preview_hint"))
            .child(
                div()
                    .mt_auto()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(px(6.))
                    .child(reset)
                    .child(note("settings.themes.reset_theme_hint")),
            )
            .into_any_element()
    }

    /// Every override dropped; the preset stays.
    fn reset_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for key in [
            COLORS[1],
            COLORS[2],
            theme::OPTICS[0],
            theme::OPTICS[1],
            theme::OPTICS[2],
            theme::ACCENT_KEY,
            theme::HUE_KEY,
            theme::RADIUS_KEY,
            theme::SANS_KEY,
            theme::HEADING_KEY,
        ] {
            self.state.db.set_setting(key, "");
        }
        theme::apply_saved(&self.state.db, cx);
        self.look.close_popups();
        self.reseat(window, cx);
        cx.notify();
    }

    /// A switch the window's panels hold (`settings.themes.<name>`, kept under `key`): a player
    /// view one, or the artwork's colours. The window follows it at once, and it is kept for the
    /// next launch.
    fn layout_switch(
        &self,
        key: &'static str,
        name: &str,
        get: fn(&Panels) -> bool,
        set: fn(&mut Panels, bool),
        cx: &mut Context<Self>,
    ) -> Row {
        let (st, view) = (self.state.clone(), cx.entity().downgrade());
        let on = get(cx.global::<Ui>().panels.read(cx));
        let switch = rows::switch(format!("layout-{name}"), on, move |on, _, cx| {
            st.db.set_setting(key, if on { "1" } else { "0" });
            cx.global::<Ui>().panels.clone().update(cx, |p, cx| {
                set(p, on);
                cx.notify();
            });
            // Pages that read a switch in render without observing `Panels` (a playlist's header
            // blur) draw again too.
            cx.refresh_windows();
            redraw(&view, cx);
        });
        Row::new(format!("settings.themes.{name}"))
            .hint(&format!("settings.themes.{name}_hint"))
            .wide_desc()
            .control(switch)
    }

    /// Liked Music or On Repeat kept out of sight. The library notifies, so every list drawn from it
    /// (sidebar, Library, Home) lays out again.
    fn hide_switch(&self, key: &'static str, name: &str, cx: &mut Context<Self>) -> Row {
        let (st, view) = (self.state.clone(), cx.entity().downgrade());
        let (liked, repeat) = crate::model::hiding();
        let on = if key == HIDE_LIKED_KEY { liked } else { repeat };
        let switch = rows::switch(format!("hide-{name}"), on, move |on, _, cx| {
            st.db.set_setting(key, if on { "1" } else { "0" });
            crate::model::set_hidden(key, on);
            cx.global::<Ui>().library.clone().update(cx, |_, cx| cx.notify());
            redraw(&view, cx);
        });
        Row::new(format!("settings.themes.{name}"))
            .hint(&format!("settings.themes.{name}_hint"))
            .wide_desc()
            .control(switch)
    }

    /// The line being sung under the stage's cover, and its romanized reading while it is on.
    /// Both belong to the new layout, so the classic one greys them out (the web leaves the first
    /// live there, a switch that does nothing).
    fn cover_lyric(&self, cx: &mut Context<Self>) -> Vec<Row> {
        use super::super::lyrics::{Prefs, COVER_ROMAN_KEY};
        let p = cx.global::<Ui>().panels.read(cx);
        let (on, classic) = (p.cover, p.classic);
        let (st, view) = (self.state.clone(), cx.entity().downgrade());
        let cover = rows::switch("layout-cover_lyric", on, move |on, _, cx| {
            st.db.set_setting(COVER_KEY, if on { "1" } else { "0" });
            cx.global::<Ui>().panels.clone().update(cx, |p, cx| {
                p.cover = on;
                cx.notify();
            });
            redraw(&view, cx);
        })
        .disabled(classic);
        let mut out = vec![Row::new("settings.themes.cover_lyric")
            .hint("settings.themes.cover_lyric_hint")
            .wide_desc()
            .control(cover)];
        if on {
            let roman = Prefs::current(&self.state.db, cx).cover_romanized;
            let (st, view) = (self.state.clone(), cx.entity().downgrade());
            let switch = rows::switch("layout-cover_lyric_romanized", roman, move |on, _, cx| {
                st.db.set_setting(COVER_ROMAN_KEY, if on { "1" } else { "0" });
                let prefs = Prefs { cover_romanized: on, ..Prefs::current(&st.db, cx) };
                cx.set_global(prefs);
                redraw(&view, cx);
            })
            .disabled(classic);
            out.push(
                Row::new("settings.themes.cover_lyric_romanized")
                    .hint("settings.themes.cover_lyric_romanized_hint")
                    .wide_desc()
                    .control(switch),
            );
        }
        out
    }

    /// Theater mode's clock (`theaterClock`), and its corner and format while it is on.
    fn clock(&self, cx: &mut Context<Self>) -> Vec<Row> {
        use super::super::theater::{CLOCK_FORMAT_KEY, CLOCK_KEY, CLOCK_SIDE_KEY};
        let on = self.state.db.get_setting(CLOCK_KEY).as_deref() == Some("1");
        let (st, view) = (self.state.clone(), cx.entity().downgrade());
        let switch = rows::switch("theater-clock", on, move |on, _, cx| {
            st.db.set_setting(CLOCK_KEY, if on { "1" } else { "0" });
            redraw(&view, cx);
        });
        let mut out = vec![Row::new("settings.themes.theater_clock")
            .hint("settings.themes.theater_clock_hint")
            .wide_desc()
            .control(switch)];
        if !on {
            return out;
        }
        let choice = |key: &'static str,
                      fallback: &str,
                      name: &str,
                      ids: &[&'static str],
                      cx: &Context<Self>| {
            let current = self.state.db.get_setting(key).unwrap_or_else(|| fallback.into());
            let items = ids
                .iter()
                .map(|id| (*id, t(&format!("settings.themes.{name}_{id}")), None))
                .collect();
            let (st, view) = (self.state.clone(), cx.entity().downgrade());
            rows::picker(key, items, &current, move |v, _, cx| {
                st.db.set_setting(key, v);
                redraw(&view, cx);
            })
        };
        out.push(Row::new("settings.themes.theater_clock_side").control(choice(
            CLOCK_SIDE_KEY,
            "right",
            "theater_clock",
            &["left", "right"],
            cx,
        )));
        out.push(Row::new("settings.themes.theater_clock_format").control(choice(
            CLOCK_FORMAT_KEY,
            "auto",
            "theater_clock_format",
            &["auto", "12", "24"],
            cx,
        )));
        out
    }
}

/// No rebuild: the kit's theme update repaints every view, cached ones included, and a rebuild
/// would make Home fetch its shelves again.
pub(super) fn set_theme(state: &AppState, key: &str, value: &str, cx: &mut App) {
    state.db.set_setting(key, value);
    theme::apply_saved(&state.db, cx);
}

/// The square being dragged.
#[derive(Clone)]
struct SquareDrag;

impl Render for SquareDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

#[derive(Clone, Copy)]
pub(in crate::ui) enum Face {
    Colour(Hsla),
    Wheel,
}

/// A round swatch `side` px across, ringed while chosen (`ring-2 ring-offset-2`) with a tick on it, the ring
/// fading in on hover too. `pick` None: a face for a button that takes the click itself.
pub(in crate::ui) fn swatch(
    id: impl Into<gpui::ElementId>,
    side: f32,
    face: Face,
    on: bool,
    pick: Option<impl Fn(&mut Window, &mut App) + 'static>,
) -> impl IntoElement {
    let id: gpui::ElementId = id.into();
    motion::hovered(id.clone(), move |h, window, cx| {
        let sel = motion::follow(
            motion::key(id.clone(), "sel"),
            on,
            motion::fast(cx),
            motion::enter(cx),
            false,
            window,
            cx,
        );
        let fg = cx.theme().foreground;
        let ring = (0.6 * sel).max(0.25 * h.t);
        let (fill, tick) = match face {
            Face::Colour(c) => (Some(c), theme::on_accent(c)),
            Face::Wheel => (None, gpui::white()),
        };
        let mark = if matches!(face, Face::Wheel) { "PlusSignIcon" } else { "Tick02Icon" };
        let mark_shown = if mark == "PlusSignIcon" { 1. } else { sel };
        let el = div()
            .id(id.clone())
            .relative()
            .size(px(side))
            .flex_none()
            .rounded_full()
            .cursor_pointer()
            .map(|d| match fill {
                Some(c) => d.bg(c),
                None => d.child(
                    img(ImageSource::Render(DISC.with(Arc::clone)))
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full(),
                ),
            })
            .child(
                div()
                    .absolute()
                    .top(px(-4.))
                    .left(px(-4.))
                    .size(px(side + 8.))
                    .rounded_full()
                    .border_2()
                    .border_color(fg.opacity(ring)),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .opacity(mark_shown)
                    .child(widgets::icon(mark).size(px(side / 2.)).text_color(tick)),
            )
            .when_some(pick, |d, pick| d.on_click(move |_, window, cx| pick(window, cx)));
        h.track(el).into_any_element()
    })
}

/// A slider over a picture of what it picks (the hue, the tint), its thumb a ring filled with the
/// colour under it.
fn strip_slider(
    state: &Entity<SliderState>,
    track: Arc<RenderImage>,
    fill: Hsla,
    cx: &App,
) -> impl IntoElement {
    let pct = state.read(cx).percentage().end;
    // Material You's thumb is its 6x22 pill bordered in the card's colour (D130), still filled with
    // the colour it sits on, and its track 12px tall.
    let material = crate::theme::extra(cx).material;
    let card = Hsla { a: 1., ..crate::theme::extra(cx).card };
    BaseSlider::new(state).flex().w_full().items_center().child(
        SliderTrack::new(state).flex().items_center().h_6().w_full().child(
            SliderIndicator::new(state)
                .relative()
                .w_full()
                .h(px(if material { 12. } else { 10. }))
                .child(
                    img(ImageSource::Render(track))
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .rounded_full()
                        .object_fit(ObjectFit::Fill),
                )
                .child(if material {
                    SliderThumb::new(state)
                        .absolute()
                        .top(px(-5.))
                        .left(relative(pct))
                        .ml(px(-3.))
                        .w(px(6.))
                        .h(px(22.))
                        .rounded_full()
                        .border_2()
                        .border_color(card)
                        .cursor_pointer()
                        .bg(fill)
                } else {
                    SliderThumb::new(state)
                        .absolute()
                        .top(px(-4.))
                        .left(relative(pct))
                        .ml(px(-9.))
                        .size(px(18.))
                        .rounded_full()
                        .border_1()
                        .border_color(gpui::black().opacity(0.35))
                        .cursor_pointer()
                        .child(
                            div()
                                .size_full()
                                .rounded_full()
                                .border_2()
                                .border_color(gpui::white())
                                .bg(fill),
                        )
                }),
        ),
    )
}

thread_local! {
    /// Every hue, left to right.
    static WHEEL: Arc<RenderImage> = strip(|t| hsv_rgb(t * 360., 1., 1.));
    /// The tint's hues as a shade of grey can carry them (`TINT_TRACK`, here a true oklch sweep
    /// rather than the web's stops every 30 degrees).
    static TINT: Arc<RenderImage> = strip(|t| {
        let c = Rgba::from(oklch(0.72, 0.1, t * 360.));
        [c.r, c.g, c.b]
    });
    /// The picker's swatch before a colour is picked: a hue wheel, drawn at twice its size.
    static DISC: Arc<RenderImage> = disc(56);
}

fn strip(colour: impl Fn(f32) -> [f32; 3]) -> Arc<RenderImage> {
    const W: u32 = 512;
    room::render(W, 2, |i| {
        let [r, g, b] = colour(((i as u32 % W) as f32 + 0.5) / W as f32);
        [r * 255., g * 255., b * 255., 255.]
    })
}

/// `conic-gradient(red, yellow, lime, aqua, blue, magenta, red)` in a circle, edges smoothed.
fn disc(side: u32) -> Arc<RenderImage> {
    let half = side as f32 / 2.;
    room::render(side, side, |i| {
        let (x, y) = ((i as u32 % side) as f32 + 0.5 - half, (i as u32 / side) as f32 + 0.5 - half);
        let a = (half - x.hypot(y)).clamp(0., 1.);
        let deg = x.atan2(-y).to_degrees().rem_euclid(360.);
        let [r, g, b] = hsv_rgb(deg, 1., 1.);
        [r * 255., g * 255., b * 255., a * 255.]
    })
}

/// The miniature: sidebar, a heading, a shelf of cards and the player bar, in `p`, sized off a
/// 10px em as the web's, its corners scaled down so a small card does not read as a pill.
fn mock(p: &theme::Palette, cx: &App) -> AnyElement {
    const K: f32 = 0.7;
    const W: f32 = 312.;
    let r = p.radius;
    let song = cx.global::<Ui>().playback.read(cx).now.clone();
    let (title, artist) = song.as_ref().map_or_else(
        || ("Higher Ground".to_owned(), "Nova Sky".to_owned()),
        |s| (s.title.clone(), s.artists.clone()),
    );
    let cover = match &song {
        Some(s) => widgets::cover(s, 26., px(r * K), 120, cx),
        None => div().size(px(26.)).flex_none().rounded(px(r * K)).bg(p.muted).into_any_element(),
    };
    let nav = |on: bool, short: bool| {
        div()
            .h(px(if on { 14. } else { 7. }))
            .when(short, |d| d.w(relative(0.65)))
            .rounded(px(r * K))
            .bg(if on {
                p.sidebar_accent.blend(p.highlight.opacity(0.22))
            } else {
                p.muted_foreground.opacity(0.35)
            })
    };
    // (W - 1px border) × 76%, less the main column's padding and the shelf's gaps, in three.
    let card_w = ((W - 2.) * 0.76 - 24. - 16.) / 3.;
    let card = || {
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(5.))
            .p(px(6.))
            .border_1()
            .border_color(p.border)
            .rounded(px(r * K * 1.4))
            .bg(p.card)
            .child(div().h(px(card_w - 14.)).rounded(px(r * K)).bg(p.muted))
            .child(div().h(px(5.5)).rounded_full().bg(p.muted_foreground.opacity(0.45)))
            .child(
                div()
                    .h(px(5.5))
                    .w(relative(0.6))
                    .rounded_full()
                    .bg(p.muted_foreground.opacity(0.25)),
            )
    };
    let hour = chrono::Timelike::hour(&chrono::Local::now());
    let greeting = t(match hour {
        0..5 => "home.good_night",
        5..12 => "home.good_morning",
        12..18 => "home.good_afternoon",
        _ => "home.good_evening",
    });
    div()
        .w(px(W))
        .h(px(W * 10. / 16.))
        .flex_none()
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(r * 1.6))
        .border_1()
        .border_color(p.border)
        .bg(p.background)
        .text_color(p.foreground)
        .font_family(p.sans.clone())
        .text_size(px(10.))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .child(
                    div()
                        .w(relative(0.24))
                        .flex_none()
                        .flex()
                        .flex_col()
                        .gap(px(7.))
                        .px(px(9.))
                        .py(px(10.))
                        .bg(p.sidebar)
                        .border_r_1()
                        .border_color(p.sidebar_border)
                        .child(div().size(px(14.)).mb(px(4.)).rounded_full().bg(p.primary))
                        .child(nav(true, false))
                        .child(nav(false, false))
                        .child(nav(false, true))
                        .child(nav(false, false)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(9.))
                        .overflow_hidden()
                        .px(px(12.))
                        .py(px(11.))
                        // `.main > * { flex-shrink: 0 }`: the shelf runs off the bottom, as a page
                        // that scrolls on.
                        .child(
                            div()
                                .flex_none()
                                .truncate()
                                .font_family(p.heading.clone())
                                .text_size(px(14.5))
                                .line_height(px(16.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(greeting),
                        )
                        .child(
                            div().flex_none().flex().child(
                                div()
                                    .px(px(10.))
                                    .py(px(3.5))
                                    .rounded(px(r * 2.6 * K))
                                    .bg(p.primary)
                                    .text_color(p.primary_foreground)
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(t("common.play_all")),
                            ),
                        )
                        .child(
                            div()
                                .flex_none()
                                .flex()
                                .gap(px(8.))
                                .child(card())
                                .child(card())
                                .child(card()),
                        ),
                ),
        )
        .child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap(px(10.))
                .px(px(12.))
                .py(px(8.))
                .border_t_1()
                .border_color(p.border)
                .bg(p.card)
                .child(cover)
                .child(
                    div()
                        .w(relative(0.26))
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(3.5))
                        .line_height(px(11.5))
                        .child(div().truncate().font_weight(FontWeight::SEMIBOLD).child(title))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(8.5))
                                .text_color(p.muted_foreground)
                                .child(artist),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .h(px(4.5))
                        .rounded_full()
                        .overflow_hidden()
                        .bg(p.muted)
                        .child(div().w(relative(0.38)).h_full().rounded_full().bg(p.primary)),
                )
                .child(div().size(px(22.)).flex_none().rounded_full().bg(p.primary)),
        )
        .into_any_element()
}

fn hex_of(rgb: [f32; 3]) -> String {
    let [r, g, b] = rgb.map(|c| (c.clamp(0., 1.) * 255.).round() as u8);
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// `#rrggbb`, the hash optional, as typed.
fn rgb_of(text: &str) -> Option<[f32; 3]> {
    let hex = text.strip_prefix('#').unwrap_or(text);
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let v = u32::from_str_radix(hex, 16).ok()?;
    Some([(v >> 16) & 255, (v >> 8) & 255, v & 255].map(|c| c as f32 / 255.))
}

fn hsla_of([r, g, b]: [f32; 3]) -> Hsla {
    Rgba { r, g, b, a: 1. }.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_and_hsv_round_trip() {
        for hex in ACCENTS {
            let rgb = rgb_of(hex).unwrap();
            let (h, s, v) = rgb_hsv(rgb);
            assert_eq!(hex_of(hsv_rgb(h, s, v)), hex);
        }
        assert_eq!(hex_of(hsv_rgb(0., 1., 1.)), "#ff0000");
        assert_eq!(hex_of(hsv_rgb(120., 1., 1.)), "#00ff00");
        assert_eq!(rgb_of("12345"), None);
        assert_eq!(rgb_of("+12345"), None);
        assert!(rgb_of("E11D48").is_some());
    }
}

/// Interface scale (the web's `zoomStepper`): a step either way, the size between them, which goes
/// back to 100% when clicked. A step the screen has no room for is greyed out and says so (D103).
/// No bubble here: the row shows the size itself.
fn zoom_row(window: &Window, cx: &App) -> Row {
    use super::super::zoom;
    let level = zoom::drawn(window, cx);
    let (grow, shrink) = (zoom::can_grow(window, cx), !zoom::at_smallest(window, cx));
    let colors = cx.theme();
    let fg = colors.foreground;
    let step = |id: &'static str, icon: &'static str, label: String, by: i32, on: bool| {
        widgets::icon_button(id, icon, 14., label, fg, cx, move |_, window, cx| {
            zoom::change(by, window, cx);
        })
        .size(px(28.))
        .rounded(theme::radius_md())
        .disabled(!on)
        .when(!on, |b| b.cursor_default())
    };
    let more =
        if grow { t("dialogs.shortcuts.zoom_in") } else { t("settings.themes.zoom_screen_limit") };
    Row::new("settings.themes.zoom").hint("settings.themes.zoom_hint").control(
        div()
            .flex()
            .flex_none()
            .items_center()
            .p(px(2.))
            .rounded(theme::radius_lg())
            .bg(colors.muted)
            .child(step("zoom-out", "MinusSignIcon", t("dialogs.shortcuts.zoom_out"), -1, shrink))
            .child(
                widgets::button("zoom-level")
                    .custom(widgets::ghost(fg, cx))
                    .label(zoom::percent(level))
                    .h(px(28.))
                    .w(px(56.))
                    .rounded(theme::radius_md())
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .tooltip(t("dialogs.shortcuts.reset_zoom"))
                    .on_click(|_, window, cx| zoom::set(1., window, cx)),
            )
            .child(step("zoom-in", "PlusSignIcon", more, 1, grow)),
    )
}

#[cfg(all(test, windows))]
#[test]
fn glass_controls_change_the_preview_and_text_panels() {
    let draw = |blur, opacity, strength| {
        gpui::configure_glass(blur, opacity, strength);
        [gpui::liquid_glass(gpui::black()), gpui::glass_overlay(gpui::black())]
    };
    let reference = draw(1., 0.72, 0.8);
    assert_ne!(reference[0], reference[1]);
    assert!(reference.iter().all(|surface| surface.refracts()));
    for variant in [draw(0., 0.72, 0.8), draw(1., 0.35, 0.8), draw(1., 0.72, 0.3)] {
        for i in 0..2 {
            assert_ne!(reference[i], variant[i]);
        }
    }
    assert!(draw(1., 0.72, 0.).iter().all(|surface| !surface.refracts()));
    gpui::configure_glass(1., 0.68, 0.8);
}
