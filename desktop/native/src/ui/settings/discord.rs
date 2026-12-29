//! Discord Rich Presence and the shared settings dropdown.
use std::rc::Rc;

use std::time::Duration;

use gpui::{div, prelude::*, px, Anchor, AnyElement, Context, SharedString, Window};
use gpui_component::button::{ButtonCustomVariant, ButtonVariants as _};

use gpui_component::popover::Popover;
use gpui_component::ActiveTheme as _;
use serde_json::Value;
use vyse_core::discord::RpcConfig;
use vyse_core::state::AppState;

use super::super::{motion, widgets};
use super::rows::{self, Row, Section};
use super::Settings;

use crate::theme;

pub(super) const CONFIG_KEY: &str = "discord_rpc_config";
const ENABLED_KEY: &str = "discord_rpc";

/// The saved layout with every field filled, as core reads it.
pub(super) fn load(state: &AppState) -> Value {
    let cfg = RpcConfig::parse(state.db.get_setting(CONFIG_KEY).as_deref());
    serde_json::to_value(cfg).unwrap_or_default()
}

impl Settings {
    fn rpc_on(&self, key: &str) -> bool {
        self.rpc[key].as_bool().unwrap_or(false)
    }
    /// Change one field: the preview at once, the presence once the edits settle (Discord drops
    /// updates that come too close together). Detached, so closing the dialog keeps the last one.
    pub(super) fn set_rpc(&mut self, key: &str, value: Value, cx: &mut Context<Self>) {
        self.rpc[key] = value;
        self.rpc_gen += 1;
        let (gen, json, st) = (self.rpc_gen, self.rpc.to_string(), self.state.clone());
        // Stored now, so Settings reopened within the wait loads this edit; only the push waits.
        st.db.set_setting(CONFIG_KEY, &json);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(250)).await;
            let newer = this.update(cx, |this, _| this.rpc_gen != gen).unwrap_or(false);
            if !newer {
                st.set_discord_config(&json);
            }
        })
        .detach();
        cx.notify();
    }

    fn rpc_switch(&self, key: &'static str, cx: &Context<Self>) -> gpui_component::switch::Switch {
        let view = cx.entity().downgrade();
        rows::switch(
            SharedString::from(format!("rpc-{key}")),
            self.rpc_on(key),
            move |on, _, cx| {
                let _ = view.update(cx, |this, cx| this.set_rpc(key, Value::Bool(on), cx));
            },
        )
    }

    /// A dropdown over one slot's choices, each named by `label`.
    pub(super) fn discord(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> Vec<Section> {
        let enabled = self.on(ENABLED_KEY, true);
        let (st, view) = (self.state.clone(), cx.entity().downgrade());
        let enable = rows::switch("rpc-enabled", enabled, move |on, _, cx| {
            st.db.set_setting(ENABLED_KEY, if on { "true" } else { "false" });
            st.set_discord_enabled(on);
            crate::ui::topbar::discord_switched(on, cx);
            super::redraw(&view, cx);
        });
        let row = |key: &str| Row::new(SharedString::from(format!("settings.discord.{key}")));
        let hinted = |key: &str| row(key).hint(&format!("settings.discord.{key}_hint")).wide_desc();
        vec![Section::plain(vec![
            Row::new("settings.discord.enable")
                .hint("settings.discord.enable_hint")
                .wide_desc()
                .control(enable),
            hinted("cover").control(self.rpc_switch("cover", cx)),
            hinted("timestamps").control(self.rpc_switch("timestamps", cx)),
        ])]
    }

    /// A dropdown (shadcn's Select, `w-48`): the choice on a pill, the list under it on a click.
    /// One is open at a time, by `id`.
    pub(super) fn select(
        &mut self,
        id: &'static str,
        items: Vec<(&'static str, String)>,
        current: &str,
        pick: impl Fn(&mut Settings, &'static str, &mut Context<Settings>) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let open = self.open_select == Some(id);
        let label = items.iter().find(|(v, _)| *v == current).map(|(_, l)| l.clone());
        let label = label.unwrap_or_else(|| current.to_owned());
        let turn = motion::follow(
            motion::key(id, "turn"),
            open,
            motion::normal(cx),
            motion::moving(cx),
            true,
            window,
            cx,
        );
        let theme = cx.theme();
        let (fg, muted, input) = (theme.foreground, theme.muted_foreground, theme.input);
        // Material You's trigger (`[data-slot='select-trigger']`): a muted fill with no border, and
        // not a button's squeeze (D130). The kit draws a custom colour at a fifth: the fill is set
        // on the button.
        let material = crate::theme::extra(cx).material;
        let (fill, edge, lit) = if material {
            (theme.muted, theme.transparent, theme.muted.blend(fg.opacity(0.06)))
        } else {
            (input.opacity(0.3), input, input.opacity(0.5))
        };
        let variant = ButtonCustomVariant::new(cx)
            .color(if material { theme.transparent } else { fill })
            .foreground(fg)
            .hover(lit)
            .active(lit);
        let trigger = widgets::button(motion::key(id, "select"))
            .custom(variant)
            .when(material, |b| b.bg(fill).squeeze(None))
            .h_9()
            .w(px(192.))
            .px_3()
            .border_1()
            .border_color(edge)
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().min_w_0().truncate().text_sm().child(label))
                    .child(
                        widgets::icon("ArrowDown01Icon")
                            .size_4()
                            .flex_none()
                            .text_color(muted)
                            .with_transformation(gpui::Transformation::rotate(gpui::Radians(
                                std::f32::consts::PI * turn,
                            ))),
                    ),
            );
        let (view, list_view) = (cx.entity().downgrade(), cx.entity().downgrade());
        let pick = Rc::new(pick);
        let current = current.to_owned();
        Popover::new(motion::key(id, "list"))
            .anchor(Anchor::TopRight)
            .open(open)
            .on_open_change(move |open, _, cx| {
                let open = *open;
                let _ = view.update(cx, |this, cx| {
                    this.open_select = open.then_some(id);
                    cx.notify();
                });
            })
            .trigger(trigger)
            .p_1()
            .rounded(theme::radius_xl())
            .content(move |_, _, _| {
                let list = items.iter().enumerate().map(|(n, (value, label))| {
                    let (value, label, on) = (*value, label.clone(), *value == current);
                    let pick = pick.clone();
                    let view = list_view.clone();
                    motion::hovered(motion::key((id, n), "item"), move |h, _, cx| {
                        let theme = cx.theme();
                        let (fg, wash) = (theme.foreground, theme.accent);
                        let el = div()
                            .id(motion::key((id, n), "row"))
                            .h_8()
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_2()
                            .rounded(theme::radius_md())
                            .bg(wash.opacity(h.t))
                            .cursor_pointer()
                            .text_sm()
                            .child(div().flex_1().min_w_0().truncate().child(label))
                            .when(on, |d| {
                                d.child(
                                    widgets::icon("Tick02Icon").size_4().flex_none().text_color(fg),
                                )
                            })
                            .on_click(move |_, _, cx| {
                                let pick = pick.clone();
                                let _ = view.update(cx, |this, cx| {
                                    this.open_select = None;
                                    pick(this, value, cx);
                                });
                            });
                        h.track(el).into_any_element()
                    })
                });
                div().w(px(192.)).flex().flex_col().children(list)
            })
            .into_any_element()
    }
}
