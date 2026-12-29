//! Store the moving highlight on the page, outside virtual rows. A list reset
//! (e.g. when switching the feed) must not discard its position and velocity.
use super::{motion, widgets};
use gpui::{div, prelude::*, px, App, Context, FontWeight, Window};
use gpui_component::ActiveTheme as _;
use rust_glass::animation::{Spring, Tuning};
use std::{cell::Cell, time::Instant};

#[derive(Default)]
pub struct Track(Cell<Option<(Spring, Instant, f32)>>);

impl Track {
    fn sample(&self, to: f32, now: Instant, compact: bool) -> (f32, bool) {
        let (mut s, last, previous) = self.0.get().unwrap_or((Spring::new(to), now, to));
        // A target change after an idle period must start at the current position.
        let moving = if previous != to {
            true
        } else {
            let dt = now.saturating_duration_since(last).as_secs_f32().min(0.05);
            s.step(to, Tuning::new(if compact { 0.28 } else { 0.44 }, 0.93), dt)
        };
        self.0.set(Some((s, now, to)));
        (s.value, moving)
    }

    pub fn at(&self, to: f32, w: &Window, cx: &App) -> f32 {
        let (value, moving) = self.sample(to, Instant::now(), motion::still(cx));
        if moving {
            w.request_animation_frame();
        }
        value
    }
}

pub fn glide(id: &'static str, to: f32, w: &mut Window, cx: &mut App) -> f32 {
    let track = w.use_keyed_state(id, cx, |_, _| Track::default());
    track.read(cx).at(to, w, cx)
}

#[derive(Default)]
pub struct Strip {
    left: Track,
    right: Track,
}
impl Strip {
    pub fn row<T: 'static>(
        &self,
        id: &'static str,
        entries: Vec<(String, Option<&'static str>)>,
        active: usize,
        window: &mut Window,
        cx: &mut Context<T>,
        pick: impl Fn(&mut T, usize, &mut Context<T>) + 'static,
    ) -> gpui::Div {
        let mut x = 0.;
        let cells = entries
            .into_iter()
            .map(|(title, icon)| {
                let width = widgets::text_width(&title, 14., FontWeight::MEDIUM, window, cx).ceil()
                    + 32.
                    + if icon.is_some() { 22. } else { 0. };
                let start = x;
                x += width + 8.;
                (title, icon, start, width)
            })
            .collect::<Vec<_>>();
        let Some((_, _, start, width)) = cells.get(active).or_else(|| cells.first()) else {
            return div();
        };
        let left = self.left.at(*start, window, cx);
        let right = self.right.at(*start + *width, window, cx);
        let accent = cx.theme().primary;
        let fg = cx.theme().foreground;
        let ink = cx.theme().primary_foreground;
        let pick = std::rc::Rc::new(pick);
        div()
            .relative()
            .flex()
            .gap(px(8.))
            .h(px(34.))
            .flex_none()
            .w(px(x - 8.))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left(px(left))
                    .h_full()
                    .w(px((right - left).max(1.)))
                    .rounded_full()
                    .bg(accent),
            )
            .children(cells.into_iter().enumerate().map(|(i, (label, icon, x, width))| {
                let pick = pick.clone();
                let overlap = ((right.min(x + width) - left.max(x)) / width).clamp(0., 1.);
                let tone = motion::mix(fg, ink, overlap);
                let hover = motion::Hover::new(&(id, i).into(), window, cx);
                let button = div()
                    .id((id, i))
                    .flex_none()
                    .w(px(width))
                    .h_full()
                    .flex()
                    .gap(px(6.))
                    .items_center()
                    .justify_center()
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(px(14.))
                    .rounded_full()
                    .cursor_pointer()
                    .bg(fg.opacity((0.055 + 0.075 * hover.t) * (1. - overlap)))
                    .text_color(tone)
                    .on_click(cx.listener(move |this, _, _, cx| pick(this, i, cx)))
                    .when_some(icon, |d, ic| {
                        d.child(widgets::icon(ic).size(px(16.)).text_color(tone))
                    })
                    .child(label);
                hover.track(button)
            }))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indicator_travels_and_retargets_without_teleporting() {
        use std::time::Duration;
        let t = Track::default();
        let now = Instant::now();
        let at = |x, ms| t.sample(x, now + Duration::from_millis(ms), false).0;
        assert_eq!(at(24., 0), 24.);
        assert_eq!(at(418., 5000), 24.);
        let a = at(418., 5016);
        let b = at(418., 5032);
        assert!(24. < a && a < b && b < 418.);
        assert_eq!(at(84., 5033), b);
        for n in 1..100 {
            at(84., 5033 + n * 16);
        }
        assert_eq!(at(84., 6650), 84.);
    }
}
