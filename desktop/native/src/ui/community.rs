//! A separate identity for the profile, likes and shared conversation.
//! Session keys live only in memory. Google sign-out never changes this state.
use super::{cards, rating, toast, widgets};
use crate::i18n::t;
use gpui::{div, prelude::*, px, App, Context, Entity, Global, Window};
use gpui_component::{
    button::ButtonVariants as _,
    input::{Input, InputState},
    ActiveTheme as _, Disableable as _, WindowExt as _,
};
use innertube::SongItem;
use std::collections::HashSet;
use vyse_core::community::{request, Error, Reply, Request};

#[derive(Default)]
pub(super) struct Session {
    token: String,
    name: String,
    songs: Vec<SongItem>,
    ids: HashSet<String>,
    chat: Vec<(String, String)>,
    writing: bool,
}
impl Global for Session {}
impl Session {
    fn accept(&mut self, r: Reply) {
        if let Some(key) = r.token {
            self.token = key;
        }
        self.name = r.name;
        if let Some(songs) = r.likes {
            self.songs = songs.into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect();
            self.ids = self.songs.iter().map(|s| s.video_id.clone()).collect();
        }
        self.chat = r.chat;
    }
}
pub(super) fn display_name(cx: &App) -> Option<String> {
    let s = cx.global::<Session>();
    (!s.token.is_empty()).then(|| format!("@{}", s.name))
}

pub(super) fn liked(song: &SongItem, cx: &App) -> Option<bool> {
    let s = cx.global::<Session>();
    (!s.token.is_empty()).then(|| s.ids.contains(&song.video_id))
}

fn refresh_likes(cx: &App) {
    super::nav::state(cx).taste.community_likes(&cx.global::<Session>().songs);
}

fn error(e: Error) -> String {
    t(match e {
        Error::Invalid => "vyse_ui.invalid",
        Error::Taken => "vyse_ui.taken",
        Error::Denied => "vyse_ui.denied",
        Error::Offline => "vyse_ui.offline",
    })
}

pub(super) fn like(song: &SongItem, on: bool, cx: &mut App) -> bool {
    let session = cx.global_mut::<Session>();
    if session.token.is_empty() {
        return false;
    }
    if session.writing {
        return true;
    }
    session.writing = true;
    let token = session.token.clone();
    let id = song.video_id.clone();
    let track = on.then(|| serde_json::to_value(song).ok()).flatten();
    let job = vyse_core::rt::spawn(request(
        crate::data_dir(),
        token.clone(),
        Request::Like { id, track },
    ));
    cx.spawn(async move |cx| {
        let result = job.await.unwrap_or(Err(Error::Offline));
        let _ = cx.update(|cx| {
            let session = cx.global_mut::<Session>();
            if session.token != token {
                return;
            }
            session.writing = false;
            match result {
                Ok(mut reply) => {
                    reply.chat = std::mem::take(&mut session.chat);
                    session.accept(reply);
                    refresh_likes(cx);
                    if on {
                        cx.global_mut::<rating::Ratings>().pops += 1;
                    }
                    toast::success(
                        cx,
                        t(if on { "toasts.liked" } else { "toasts.rating_removed" }),
                    );
                }
                Err(e) => {
                    if e == Error::Denied {
                        *session = Session::default();
                        refresh_likes(cx);
                    }
                    toast::error(cx, error(e));
                }
            }
            cx.refresh_windows();
        });
    })
    .detach();
    true
}

pub(super) fn open(window: &mut Window, cx: &mut App) {
    let user = cx.new(|cx| InputState::new(window, cx).placeholder(t("vyse_ui.name")));
    let password =
        cx.new(|cx| InputState::new(window, cx).masked(true).placeholder(t("vyse_ui.password")));
    let message = cx.new(|cx| InputState::new(window, cx).placeholder(t("vyse_ui.message")));
    let form = cx.new(|cx| {
        let mut form = Profile { user, password, message, busy: false, chat: false };
        if !cx.global::<Session>().token.is_empty() {
            form.send(Request::Profile, window, cx);
        }
        // Poll only for as long as this dialog lives. A refresh must not
        // block typing, sending, or signing out.
        cx.spawn_in(window, async move |view, cx| loop {
            cx.background_executor().timer(std::time::Duration::from_secs(5)).await;
            let token = view.update(cx, |form, cx| {
                (form.chat && !form.busy).then(|| cx.global::<Session>().token.clone())
            });
            let Ok(token) = token else { break };
            let Some(token) = token.filter(|t| !t.is_empty()) else { continue };
            let job =
                vyse_core::rt::spawn(request(crate::data_dir(), token.clone(), Request::Chat));
            let Ok(Ok(reply)) = job.await else { continue };
            if view
                .update(cx, |form, cx| {
                    let s = cx.global_mut::<Session>();
                    if form.chat && !form.busy && s.token == token && s.chat != reply.chat {
                        s.chat = reply.chat;
                        cx.notify();
                    }
                })
                .is_err()
            {
                break;
            }
        })
        .detach();
        form
    });
    window.open_dialog(cx, move |d, w, cx| {
        widgets::dialog(d, w, cx).w(px(496.)).title(t("vyse_ui.account")).child(form.clone())
    });
}
struct Profile {
    user: Entity<InputState>,
    password: Entity<InputState>,
    message: Entity<InputState>,
    busy: bool,
    chat: bool,
}

impl Profile {
    fn auth(&mut self, signup: bool, w: &mut Window, cx: &mut Context<Self>) {
        let name = self.user.read(cx).value().to_string();
        let password = self.password.read(cx).value().to_string();
        self.send(
            if signup {
                Request::Register { name, password }
            } else {
                Request::Login { name, password }
            },
            w,
            cx,
        );
    }
    fn send(&mut self, req: Request, w: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        cx.notify();
        let posting = matches!(req, Request::Post { .. });
        let logout = matches!(req, Request::Logout);
        let token = cx.global::<Session>().token.clone();
        if logout {
            cx.set_global(Session::default());
            refresh_likes(cx);
            self.chat = false;
            cx.refresh_windows();
        }
        let job = vyse_core::rt::spawn(request(crate::data_dir(), token.clone(), req));
        cx.spawn_in(w, async move |this, cx| {
            let answer = job.await.unwrap_or(Err(Error::Offline));
            let _ = this.update_in(cx, |this, w, cx| {
                this.busy = false;
                cx.notify();
                if logout || cx.global::<Session>().token != token {
                    return;
                }
                match answer {
                    Ok(reply) => {
                        let changed = reply.likes.is_some();
                        cx.global_mut::<Session>().accept(reply);
                        if changed {
                            refresh_likes(cx);
                        }
                        this.password.update(cx, |i, cx| i.set_value("", w, cx));
                        if posting {
                            this.message.update(cx, |i, cx| i.set_value("", w, cx));
                        }
                    }
                    Err(e) => {
                        if e == Error::Denied {
                            cx.set_global(Session::default());
                            refresh_likes(cx);
                        }
                        toast::error(cx, error(e));
                    }
                }
                cx.refresh_windows();
            });
        })
        .detach();
    }
}

impl Render for Profile {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let session = cx.global::<Session>();
        let muted = cx.theme().muted_foreground;
        let surface =
            div().flex().flex_col().gap_3().child(div().text_sm().text_color(muted).child(t(
                if std::env::var_os("VYSE_COMMUNITY_URL").is_some() {
                    "vyse_ui.hub"
                } else {
                    "vyse_ui.local"
                },
            )));
        if session.token.is_empty() {
            return surface.child(Input::new(&self.user)).child(Input::new(&self.password)).child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        widgets::button("register")
                            .primary()
                            .disabled(self.busy)
                            .label(t("vyse_ui.register"))
                            .on_click(cx.listener(|this, _, w, cx| this.auth(true, w, cx))),
                    )
                    .child(
                        widgets::button("login")
                            .outline()
                            .disabled(self.busy)
                            .label(t("nav.sign_in"))
                            .on_click(cx.listener(|this, _, w, cx| this.auth(false, w, cx))),
                    ),
            );
        }
        let mut list = div().id("profile-content").h(px(226.)).overflow_y_scroll();
        if self.chat {
            for (user, body) in &session.chat {
                list = list.child(
                    div()
                        .py_2()
                        .child(div().text_xs().text_color(muted).child(format!("@{user}")))
                        .child(div().text_sm().child(body.clone())),
                );
            }
        } else {
            for (i, song) in session.songs.iter().enumerate() {
                let song = song.clone();
                list = list.child(
                    div()
                        .id(("vyse-song", i))
                        .py_2()
                        .cursor_pointer()
                        .truncate()
                        .child(format!("{} · {}", song.title, song.artists))
                        .on_click(move |_, w, cx| {
                            w.close_dialog(cx);
                            cards::play_song(song.clone(), cx);
                        }),
                );
            }
        }
        let title =
            format!("@{}   ·   {} {}", session.name, session.songs.len(), t("vyse_ui.likes"));
        surface
            .child(div().text_lg().child(title))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .flex_wrap()
                    .child(
                        widgets::button("profile-tab")
                            .outline()
                            .label(t("vyse_ui.likes"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.chat = false;
                                cx.notify();
                            })),
                    )
                    .child(
                        widgets::button("vyse-chat")
                            .outline()
                            .label(t(if self.chat { "vyse_ui.refresh" } else { "vyse_ui.chat" }))
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.chat = true;
                                this.send(Request::Chat, w, cx);
                            })),
                    )
                    .child(
                        widgets::button("logout-vyse").outline().label(t("nav.sign_out")).on_click(
                            cx.listener(|this, _, w, cx| this.send(Request::Logout, w, cx)),
                        ),
                    ),
            )
            .child(list)
            .when(self.chat, |d| {
                d.child(
                    div()
                        .flex()
                        .gap_2()
                        .child(div().flex_1().min_w_0().child(Input::new(&self.message)))
                        .child(
                            widgets::button("post")
                                .primary()
                                .label(t("vyse_ui.send"))
                                .disabled(self.busy)
                                .on_click(cx.listener(|this, _, w, cx| {
                                    let text = this.message.read(cx).value().to_string();
                                    this.send(Request::Post { text }, w, cx);
                                })),
                        ),
                )
            })
    }
}
