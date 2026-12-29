//! Home mixes saved shortcuts and recent listening in a single row of playable tiles.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

use gpui::{
    div, img, linear_color_stop, linear_gradient, prelude::*, px, AnyElement, App, Context, Div,
    DragMoveEvent, ElementId, Entity, FontWeight, Global, Hsla, MouseButton, Pixels, SharedString,
    Stateful, Window,
};

use gpui_component::menu::{ContextMenuExt as _, PopupMenu, PopupMenuItem};
use gpui_component::{ActiveTheme as _, Icon};
use innertube::{BrowseItem, SongItem};
use vyse_core::shortcuts::{self as store, Added};
use vyse_core::state::{AppState, ON_REPEAT_ID};
use vyse_core::writes::LIKED_MUSIC_ID;

use super::hover::{self, Draw, Look};
use super::tracks::Hi;
use super::widgets::{cover, cover_src, icon};
use super::{cards, motion, nav, toast};
use crate::i18n::t;
use crate::model::{hidden, Library};
use crate::theme;

/// A tile's height; the cover fills it at the tile's left.
const TILE_H: f32 = 64.;
/// The narrowest a tile gets before the grid drops a column, and the most columns it draws.
const MIN_W: f32 = 220.;
const MOST_COLS: usize = 6;
const GAP: f32 = 12.;
/// The page's side margin (`cards::PAD`).
const PAD: f32 = 24.;

pub struct Shortcuts {
    pub items: Vec<BrowseItem>,
    /// The tile a drag holds, and the slot it would land in.
    drag: Option<(String, usize)>,
}

pub(super) struct Model(Entity<Shortcuts>);

impl Global for Model {}

pub(super) fn init(state: &AppState, cx: &mut App) {
    let items = store::list(&state.db);

    let model = cx.new(|_| Shortcuts { items, drag: None });
    cx.set_global(Model(model));
}

pub(super) fn model(cx: &App) -> Entity<Shortcuts> {
    cx.global::<Model>().0.clone()
}

/// Whether `id` is pinned.
pub(super) fn has(id: &str, cx: &App) -> bool {
    model(cx).read(cx).items.iter().any(|i| i.id == id)
}

impl Shortcuts {
    /// The ids in the order the grid draws them: a drag's tile already in the slot it would take.
    fn order(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.items.iter().map(|i| i.id.clone()).collect();
        if let Some((id, slot)) = &self.drag {
            if let Some(at) = ids.iter().position(|i| i == id) {
                let held = ids.remove(at);
                ids.insert((*slot).min(ids.len()), held);
            }
        }
        ids
    }

    /// The list again from the store, the tiles gliding to their new places.
    fn reload(&mut self, st: &AppState, cx: &mut Context<Self>) {
        glide_now();
        self.items = store::list(&st.db);
        self.drag = None;
        cx.notify();
    }

    /// A drag moved over slot `slot`.
    fn drag_to(&mut self, slot: usize, cx: &mut Context<Self>) {
        let Some((_, at)) = &mut self.drag else { return };
        if *at != slot {
            glide_now();
            *at = slot;
            cx.notify();
        }
    }

    /// The drag let go over the grid: the order it showed is kept.
    fn drop_here(&mut self, st: &AppState, cx: &mut Context<Self>) {
        if self.drag.is_none() {
            return;
        }
        let ids = self.order();
        store::arrange(&st.db, &ids);
        self.items.sort_by_key(|i| ids.iter().position(|id| *id == i.id));
        self.drag = None;
        cx.notify();
    }

    /// The drag went nowhere: the tiles glide back.
    fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.drag.take().is_some() {
            glide_now();
            cx.notify();
        }
    }
}

/// Pins `item`, saying how it went. `quiet`: the picker's ticks say it already.
fn pin(item: &BrowseItem, quiet: bool, cx: &mut App) {
    let st = nav::state(cx);
    let got = store::add(&st.db, item);
    if got == Added::Added {
        model(cx).update(cx, |s, cx| s.reload(&st, cx));
    }
    match got {
        Added::Full => toast::info(cx, t("toasts.shortcuts_full")),
        _ if quiet => {}
        Added::Added => toast::success(cx, t("toasts.added_to_shortcuts")),
        Added::Already => toast::info(cx, t("toasts.already_in_shortcuts")),
    }
}

fn unpin(id: &str, quiet: bool, cx: &mut App) {
    let st = nav::state(cx);
    store::remove(&st.db, id);
    model(cx).update(cx, |s, cx| s.reload(&st, cx));
    if !quiet {
        toast::success(cx, t("toasts.removed_from_shortcuts"));
    }
}

/// "Add to shortcuts", or "Remove from shortcuts" for one already there: in every card's, page's
/// and track's menu (`ItemMenu`, `TrackMenu`, `PlaylistMenu`).
pub(super) fn menu_entry(menu: PopupMenu, item: &BrowseItem, cx: &App) -> PopupMenu {
    let pinned = has(&item.id, cx);
    let (label, mark) = match pinned {
        false => ("player.add_to_shortcuts", "DashboardSquareAddIcon"),
        true => ("home.remove_shortcut", "DashboardSquareRemoveIcon"),
    };
    let it = item.clone();
    menu.item(PopupMenuItem::new(t(label)).icon(Icon::new(Hi(mark))).on_click(
        move |_, _, cx: &mut App| match pinned {
            true => unpin(&it.id, false, cx),
            false => pin(&it, false, cx),
        },
    ))
}

thread_local! {
    /// The tiles' glide (`animate:flip` in the web): where each was drawn last, where each set off
    /// from when the order last changed, and when. Kept beside the page, not in it: the page draws
    /// it, the model only says when it moves (D42).
    static GLIDE: RefCell<Glide> = RefCell::default();
}

#[derive(Default)]
struct Glide {
    drawn: HashMap<String, (f32, f32)>,
    from: HashMap<String, (f32, f32)>,
    since: Option<Instant>,
}

/// The order is about to change: every tile sets off from where it is drawn now.
fn glide_now() {
    GLIDE.with_borrow_mut(|g| {
        g.from = g.drawn.clone();
        g.since = Some(Instant::now());
    });
}

/// How many columns of tiles fit across `width`.
fn columns(width: f32) -> usize {
    (((width + GAP) / (MIN_W + GAP)).floor() as usize).clamp(1, MOST_COLS)
}

/// Where tile `i` of a grid `cols` across, tiles `w` wide, sits.
fn place(i: usize, cols: usize, w: f32) -> (f32, f32) {
    ((i % cols) as f32 * (w + GAP), (i / cols) as f32 * (TILE_H + GAP))
}

/// The slot under a point `(x, y)` in the grid, for a drag over `n` tiles. A gap belongs to the
/// slot it leads into, so the slot never flickers as the pointer crosses one.
fn slot_at(x: f32, y: f32, cols: usize, w: f32, n: usize) -> usize {
    let col = ((x + GAP / 2.) / (w + GAP)).floor().clamp(0., cols as f32 - 1.) as usize;
    let row = ((y + GAP / 2.) / (TILE_H + GAP)).floor().max(0.) as usize;
    (row * cols + col).min(n.saturating_sub(1))
}

/// The card as the library has it now: a playlist renamed or grown since it was pinned shows its
/// new name and cover (`freshen`, #67). Anything else keeps the card it was pinned as.
fn fresh(item: &BrowseItem, lib: &Library) -> BrowseItem {
    let Some(row) = lib.playlists.iter().chain(&lib.albums).find(|i| i.id == item.id) else {
        return item.clone();
    };
    BrowseItem {
        title: row.title.clone(),
        subtitle: row.subtitle.clone().or_else(|| item.subtitle.clone()),
        thumbnail: row.thumbnail.clone().or_else(|| item.thumbnail.clone()),
        ..item.clone()
    }
}

/// Fill unused slots from listening history, the library, then the current feed.
fn suggestions<'a>(
    pool: &'a [BrowseItem],
    feed: impl Iterator<Item = &'a BrowseItem>,
    items: &[BrowseItem],
    lib: &Library,
    n: usize,
) -> Vec<BrowseItem> {
    let liked = lib.playlists.iter().filter(|p| p.id == LIKED_MUSIC_ID);
    let repeat = lib.playlists.iter().filter(|p| p.id == ON_REPEAT_ID);
    let rest = lib.playlists.iter().filter(|p| p.id != LIKED_MUSIC_ID && p.id != ON_REPEAT_ID);
    let mut out: Vec<BrowseItem> = Vec::new();
    if n == 0 {
        return out;
    }
    let mut add = |i: &BrowseItem| {
        if !i.id.is_empty() && !hidden(&i.id) && !items.iter().chain(&out).any(|o| o.id == i.id) {
            out.push(i.clone());
        }
        out.len() < n
    };
    let mut preferred =
        liked.chain(pool).chain(repeat).chain(rest).chain(&lib.albums).chain(&lib.artists);
    if preferred.all(&mut add) {
        for item in feed {
            if !add(item) {
                break;
            }
        }
    }
    out
}

/// Whether the tile holds what plays: the album the song is from (`cards::NOW`), or the playlist
/// the queue plays from (`from`, the sidebar's mark).
fn plays(item: &BrowseItem, from: Option<&str>) -> bool {
    let bare = |id: &str| id.strip_prefix("VL").unwrap_or(id).to_owned();
    cards::playing(item)
        || (item.kind == "playlist" && from.is_some_and(|f| bare(f) == bare(&item.id)))
}

/// The cover's colour, brought halfway to the page's lightness: deep on a dark theme, a pastel on
/// a light one, so it tints the tile without darkening the words on it.
fn seep_of(item: &BrowseItem, window: &mut Window, cx: &mut App) -> Hsla {
    let tint = cards::tint_of(item, window, cx);
    let bg = cx.theme().background;
    Hsla { l: (tint.l + bg.l) / 2., a: 1., ..tint }
}

/// What a drag carries: the tile's id, and the song the ghost draws (`queue::Ghost`).
#[derive(Clone)]
struct Pin {
    id: String,
    song: SongItem,
}

/// Existing pins keep their places. Automatic tiles can be played immediately.
pub(super) fn section<'a>(
    pool: &'a [BrowseItem],
    feed: impl Iterator<Item = &'a BrowseItem>,
    from: Option<&str>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let width = (super::detail::page_width(window, cx) - 2. * PAD).max(MIN_W);
    let cols = columns(width);
    let w = ((width - GAP * (cols - 1) as f32) / cols as f32).floor();
    let model = model(cx);
    let lib = cx.global::<nav::Ui>().library.clone();
    let (items, order, dragged) = {
        let s = model.read(cx);
        let lib = lib.read(cx);
        let items: Vec<BrowseItem> =
            s.items.iter().filter(|i| !hidden(&i.id)).map(|i| fresh(i, lib)).collect();
        (items, s.order(), s.drag.as_ref().map(|d| d.0.clone()))
    };
    let shown: Vec<BrowseItem> =
        order.iter().filter_map(|id| items.iter().find(|i| i.id == *id).cloned()).collect();
    let extra = suggestions(pool, feed, &items, lib.read(cx), cols.saturating_sub(items.len()));
    if shown.is_empty() && extra.is_empty() {
        return div();
    }
    let body = grid(&shown, &extra, dragged.as_deref(), from, (cols, w, width), model, window, cx);
    div().w_full().px_6().pb_8().child(body)
}

/// The tiles and the suggestions after them, each placed by hand so a change of order can glide.
#[allow(clippy::too_many_arguments)]
fn grid(
    shown: &[BrowseItem],
    extra: &[BrowseItem],
    dragged: Option<&str>,
    from: Option<&str>,
    (cols, w, width): (usize, f32, f32),
    model: Entity<Shortcuts>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let total = shown.len() + extra.len();
    let rows = total.div_ceil(cols).max(1);
    let (from_at, since) = GLIDE.with_borrow(|g| (g.from.clone(), g.since));
    let p = match since {
        Some(s) if !motion::still(cx) => {
            (s.elapsed().as_secs_f32() / motion::normal(cx).as_secs_f32()).min(1.)
        }
        _ => 1.,
    };
    if p < 1. {
        window.request_animation_frame();
    } else if since.is_some() {
        GLIDE.with_borrow_mut(|g| g.since = None);
    }
    let e = motion::moving(cx).sample(p);
    let arrive = motion::enter(cx).sample(p);
    let mut drawn = HashMap::new();
    let mut cells: Vec<AnyElement> = Vec::with_capacity(total);
    let n = shown.len();
    for (i, item) in shown.iter().chain(extra).enumerate() {
        let (tx, ty) = place(i, cols, w);
        let start = since.and_then(|_| from_at.get(&item.id).copied());
        let (x, y) = match start {
            Some((fx, fy)) => (motion::lerp(fx, tx, e), motion::lerp(fy, ty, e)),
            None => (tx, ty),
        };
        drawn.insert(item.id.clone(), (x, y));
        // Something new on the grid fades in where it lands; what moved glides there.
        let fade = if since.is_some() && start.is_none() { arrive } else { 1. };
        let id = SharedString::from(format!("shortcut-{}", item.id));
        let el = if i >= n {
            let key: ElementId = id.into();
            let seep = seep_of(item, window, cx);
            let (copy, draw_key) = (item.clone(), key.clone());
            let on = plays(item, from);
            let draw: Draw = Rc::new(move |look, _, cx| {
                face(&copy, seep, w, &draw_key, look, false, on, cx).into_any_element()
            });
            let el = face(item, seep, w, &key, Look::REST, true, on, cx);
            let menu = item.clone();
            hover::report(el, key, draw)
                .context_menu(move |m, w, cx| cards::item_menu(m, &menu, w, cx))
                .into_any_element()
        } else if dragged == Some(item.id.as_str()) {
            // Where the held tile would land: its shape, faint and inert, unseen by the hover layer.
            let seep = seep_of(item, window, cx);
            div()
                .opacity(0.35)
                .child(face(item, seep, w, &id.into(), Look::REST, false, false, cx))
                .into_any_element()
        } else {
            let seep = seep_of(item, window, cx);
            tile(item, seep, w, i, plays(item, from), id.into(), model.clone(), cx)
        };
        cells.push(
            div().absolute().left(px(x)).top(px(y)).opacity(fade).child(el).into_any_element(),
        );
    }
    GLIDE.with_borrow_mut(|g| g.drawn = drawn);
    let st = nav::state(cx);
    let (over, dropped, out) = (model.clone(), model.clone(), model);
    div()
        .id("shortcuts-grid")
        .relative()
        .w(px(width))
        .h(px(rows as f32 * TILE_H + (rows - 1) as f32 * GAP))
        .on_drag_move(move |ev: &DragMoveEvent<Pin>, _, cx| {
            let (pos, b) = (ev.event.position, ev.bounds);
            if b.contains(&pos) {
                let (x, y) = (f32::from(pos.x - b.left()), f32::from(pos.y - b.top()));
                let slot = slot_at(x, y, cols, w, n);
                over.update(cx, |s, cx| s.drag_to(slot, cx));
            }
        })
        .on_drop(move |_: &Pin, _, cx| dropped.update(cx, |s, cx| s.drop_here(&st, cx)))
        // Let go outside the grid, or the drop went nowhere: the tiles go back.
        .on_mouse_up_out(MouseButton::Left, move |_, _, cx| out.update(cx, |s, cx| s.cancel(cx)))
        .children(cells)
        .into_any_element()
}

/// A shortcut on the page: it opens on a click, its cover plays, it drags to a new place, and the
/// hover layer draws it lit (D24).
#[allow(clippy::too_many_arguments)]
fn tile(
    item: &BrowseItem,
    seep: Hsla,
    w: f32,
    at: usize,
    on: bool,
    id: ElementId,
    model: Entity<Shortcuts>,
    cx: &App,
) -> AnyElement {
    let (copy, key) = (item.clone(), id.clone());
    let draw: Draw = Rc::new(move |look, _, cx| {
        face(&copy, seep, w, &key, look, false, on, cx).into_any_element()
    });
    let menu = item.clone();
    let held = Pin {
        id: item.id.clone(),
        song: SongItem {
            title: item.title.clone(),
            thumbnail: item.thumbnail.clone(),
            ..Default::default()
        },
    };
    let el =
        face(item, seep, w, &id, Look::REST, true, on, cx).on_drag(held, move |p, grab, _, cx| {
            let id = p.id.clone();
            model.update(cx, |s, cx| {
                s.drag = Some((id, at));
                cx.notify();
            });
            cx.new(|_| super::queue::Ghost { song: p.song.clone(), grab })
        });
    hover::report(el, id, draw)
        .context_menu(move |m, window, cx| cards::item_menu(m, &menu, window, cx))
        .into_any_element()
}

/// A tile at `look`. `live` is the page's tile, taking the clicks; otherwise the hover layer's
/// copy, opaque and inert. The cover fills the tile's left end (round and inset for an artist), its
/// colour (`seep`) runs into the tile behind the words, and under the pointer that colour deepens,
/// the cover dims under its play mark and the ⋯ fades in at the right end.
#[allow(clippy::too_many_arguments)]
fn face(
    item: &BrowseItem,
    seep: Hsla,
    w: f32,
    id: &ElementId,
    look: Look,
    live: bool,
    on: bool,
    cx: &App,
) -> Stateful<Div> {
    let theme = cx.theme();
    let (bg, fg, muted, primary) =
        (theme.background, theme.foreground, theme.muted_foreground, theme.primary);
    // Material You's tile (`[data-pick-tile]`, D130): 16px round on the card, the popover under
    // the pointer.
    let material = theme::extra(cx).material;
    let radius = if material { px(16.) } else { theme::radius_lg() };
    let tint = if material {
        motion::mix(theme::extra(cx).card, theme.popover, look.t)
    } else {
        fg.opacity(0.05 + 0.03 * look.t)
    };
    let round = item.kind == "artist";
    let side = if round { TILE_H - 16. } else { TILE_H };
    let art_radius = if round { px(side / 2.) } else { radius };
    let art = art(item, side, art_radius, round, cx);
    let wash = linear_gradient(
        90.,
        linear_color_stop(seep.opacity(0.55 + 0.35 * look.t), 0.),
        linear_color_stop(seep.opacity(0.), 0.75),
    );
    let (it, card) = (item.clone(), id.clone());
    let cover_box = div()
        .relative()
        .size(px(side))
        .flex_none()
        .when(round, |d| d.ml_2())
        .child(div().absolute().inset_0().child(art))
        // The page's tile: the cover is the play button, a bare hit area (an artist opens, as its
        // card does). The copy: a bare white mark on the dimmed cover, as Quick picks' tiles.
        .when(live && !round, |d| {
            d.child(
                div()
                    .id(SharedString::from(format!("{id}-play")))
                    .absolute()
                    .inset_0()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        if !hover::held(cx, &card) {
                            cards::play_item(&it, false, Some(card.clone()), cx)
                        }
                    }),
            )
        })
        .when(!live && !round, |d| {
            let mark = match look.busy {
                Some(since) => {
                    motion::loader(since, 24., gpui::white(), motion::still(cx)).into_any_element()
                }
                None => icon("PlayIcon").size(px(20.)).text_color(gpui::white()).into_any_element(),
            };
            d.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded_l(art_radius)
                    .bg(gpui::black().opacity(0.45 * look.t)),
            )
            .child(motion::reveal(
                div().absolute().inset_0().flex().items_center().justify_center().child(mark),
                look.play.max(look.busy.map_or(0., |_| 1.)),
            ))
        });
    let title = div()
        .min_w_0()
        .flex()
        .items_center()
        .gap_1p5()
        .when(on, |d| d.child(icon("VolumeHighIcon").size(px(14.)).flex_none().text_color(primary)))
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if on { primary } else { fg })
                .child(item.title.clone()),
        );
    let sub = item
        .subtitle
        .clone()
        .filter(|s| !s.is_empty())
        .map(|s| div().min_w_0().truncate().text_xs().text_color(muted).child(s));
    let open = item.clone();
    div()
        .id(id.clone())
        .relative()
        .w(px(w))
        .h(px(TILE_H))
        .flex()
        .items_center()
        .rounded(radius)
        // Opaque over the tile it covers; over Home's header light the layer paints the base (D24).
        .when(!live && !hover::under(), |d| d.bg(bg))
        .when(live, |d| d.cursor_pointer().on_click(move |_, _, cx| cards::open_item(&open, cx)))
        .child(div().absolute().inset_0().rounded(radius).bg(tint))
        .child(div().absolute().inset_0().rounded(radius).bg(wash))
        .child(cover_box)
        // Clear of the ⋯, which fades in over the tile's end.
        .child(
            div()
                .flex_1()
                .min_w_0()
                .pl_3()
                .pr(px(44.))
                .flex()
                .flex_col()
                .child(title)
                .children(sub),
        )
        .child(cards::more_spot(id, live, look.t, 8., (TILE_H - 32.) / 2., bg.opacity(0.9), fg))
}

/// A tile's picture: flush with the tile's left corners, a circle for an artist, On Repeat's mark
/// on the primary's wash, the cover cache's placeholder until the cover loads or when it has none.
fn art(item: &BrowseItem, side: f32, radius: Pixels, round: bool, cx: &App) -> AnyElement {
    let primary = cx.theme().primary;
    if item.id == ON_REPEAT_ID {
        return div()
            .size(px(side))
            .rounded_l(radius)
            .bg(cx.theme().background.blend(primary.opacity(0.12)))
            .flex()
            .items_center()
            .justify_center()
            .child(icon("ListRestartIcon").size(px(24.)).text_color(primary))
            .into_any_element();
    }
    let song = SongItem { thumbnail: item.thumbnail.clone(), ..Default::default() };
    if round {
        return cover(&song, side, radius, 120, cx);
    }
    let (bg, fg) = (cx.theme().muted, cx.theme().muted_foreground);
    // The placeholder's logo, square on the right where the tile goes on.
    let none = move || placeholder(px(side), px(0.), bg, fg).rounded_l(radius).into_any_element();
    let Some(src) = cover_src(&song, 120) else { return none() };
    img(src)
        .size(px(side))
        .aspect_ratio(1.)
        .flex_none()
        .rounded_l(radius)
        .object_fit(gpui::ObjectFit::Cover)
        .with_fallback(none)
        .into_any_element()
}

/// The cover cache's placeholder (`widgets::placeholder`) from colours, for a fallback that runs
/// with no `App` at hand.
fn placeholder(side: Pixels, radius: Pixels, bg: Hsla, _fg: Hsla) -> Div {
    div()
        .size(side)
        .flex_none()
        .rounded(radius)
        .bg(bg)
        .flex()
        .items_center()
        .justify_center()
        .child(gpui::img(crate::appicon::logo()).size(side * 0.75).opacity(0.55))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatic_tiles_use_the_feed_without_repeating_pins_or_recents() {
        let item = |id: &str| {
            serde_json::from_value::<BrowseItem>(serde_json::json!({
                "kind":"album","id":id,"title":id
            }))
            .unwrap()
        };
        let feed = [item("pinned"), item("last"), item("a"), item("a"), item("b")];
        let recent = [item("last")];
        let pinned = [item("pinned")];
        let lib = Library::default();
        let got = suggestions(&recent, feed.iter(), &pinned, &lib, 3);
        assert_eq!(got.iter().map(|i| i.id.as_str()).collect::<Vec<_>>(), ["last", "a", "b"]);
        assert_eq!(suggestions(&[], feed.iter(), &[], &lib, 1)[0].id, "pinned");
        assert!(suggestions(&[], feed.iter(), &[], &lib, 0).is_empty());
    }

    #[test]
    fn the_grid_drops_columns_as_it_narrows_and_a_drag_lands_on_the_slot_under_it() {
        // The 640 px window's page, a laptop's, a wide screen's.
        assert_eq!((columns(528.), columns(900.), columns(3000.)), (2, 3, MOST_COLS));
        let w = 200.;
        assert_eq!(place(5, 3, w), (2. * (w + GAP), TILE_H + GAP));
        // On a tile, in the gap before the next one, and past the last tile.
        assert_eq!(slot_at(10., 10., 3, w, 5), 0);
        assert_eq!(slot_at(w + GAP / 2. + 1., 10., 3, w, 5), 1);
        assert_eq!(slot_at(10., TILE_H + GAP + 5., 3, w, 5), 3);
        assert_eq!(slot_at(2. * (w + GAP) + 5., TILE_H + GAP + 5., 3, w, 5), 4);
        assert_eq!(slot_at(-40., -40., 3, w, 5), 0);
    }
}
