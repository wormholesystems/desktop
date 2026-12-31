//! The look the main window and the overlay share, after EVE's Photon UI: near-black
//! frames with a hairline border and a thin accent line along the top, quiet mixed-case
//! titles, flat square buttons with a light outline (the main one tinted with the accent),
//! and a short notice that slides in and fades out.

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::component::{ActiveTheme as _, Theme};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Animation, AnimationExt, AnyElement, App, Div, ElementId, Hsla, Image, InteractiveElement,
    IntoElement, ParentElement, Rems, RenderOnce, SharedString, Stateful,
    StatefulInteractiveElement, Styled, TitlebarOptions, Window, WindowControlArea, div,
    ease_out_quint, img, linear_color_stop, linear_gradient, px, rems, rgb, svg,
};

use crate::theme::{self, HEADING};

/// The base font size the sizes here are written against.
pub(crate) const BASE_FONT: f32 = 16.0;

/// The base font size at `percent`, kept to sizes the layout holds up at.
pub(crate) fn scaled_font(percent: u8) -> f32 {
    BASE_FONT * f32::from(percent.clamp(75, 150)) / 100.0
}

/// `value` pixels at the base font size, growing and shrinking with the window's font size
/// setting like the text does.
pub(crate) fn rpx(value: f32) -> Rems {
    rems(value / BASE_FONT)
}

/// The space at the left and right edge of everything in the main window.
pub(crate) const GUTTER: f32 = 16.0;

/// The height of the bars across the top and bottom of the main window, its sidebar's and
/// its page's alike, so their lines meet.
pub(crate) const BAR: f32 = 40.0;

/// The height of a row between them: a page in the sidebar, a line of a panel.
pub(crate) const ROW: f32 = 36.0;

/// Whether the windows draw their own title bar, in their header. Only on Windows: macOS
/// has its own look for one, and on Linux the desktop decides.
const OWN_TITLE_BAR: bool = cfg!(windows);

/// The title bar of a window called `title`, which the taskbar shows either way.
pub(crate) fn titlebar(title: &'static str) -> TitlebarOptions {
    TitlebarOptions {
        title: Some(title.into()),
        appears_transparent: OWN_TITLE_BAR,
        ..Default::default()
    }
}

/// Makes `part` of a header what the window is dragged by, where that is ours to do.
/// Windows does the moving, and maximizes on a double click.
pub(crate) fn drags_window(part: Div) -> Div {
    part.when(OWN_TITLE_BAR, |d| {
        d.window_control_area(WindowControlArea::Drag)
    })
}

/// Which buttons a window has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WindowButtons {
    All,
    /// For one that keeps its size and stays up until it is closed.
    Close,
}

/// The window's buttons for the right end of its header, where they are ours to draw.
/// Windows is told which is which and does what they say, so the maximize button has its
/// snap layouts.
pub(crate) fn window_buttons(which: WindowButtons, window: &Window, theme: &Theme) -> Option<Div> {
    if !OWN_TITLE_BAR {
        return None;
    }
    let maximize = if window.is_maximized() {
        "icons/window-restore.svg"
    } else {
        "icons/window-maximize.svg"
    };
    let color = if window.is_window_active() {
        theme.foreground
    } else {
        theme.muted_foreground
    };
    let button = |id: &'static str, icon: &'static str, area, hover: Hsla, on_hover: Hsla| {
        div()
            .id(id)
            .group(id)
            .w(rpx(45.0))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .window_control_area(area)
            .hover(move |s| s.bg(hover))
            .child(
                svg()
                    .path(icon)
                    .size(rpx(14.0))
                    .text_color(color)
                    .group_hover(id, move |s| s.text_color(on_hover)),
            )
    };
    let quiet = theme.foreground.opacity(0.08);
    // The close button turns the red it has in every other window.
    Some(
        div()
            .flex_none()
            .h_full()
            .flex()
            .when(which == WindowButtons::All, |d| {
                d.child(button(
                    "window-minimize",
                    "icons/window-minimize.svg",
                    WindowControlArea::Min,
                    quiet,
                    theme.foreground,
                ))
                .child(button(
                    "window-maximize",
                    maximize,
                    WindowControlArea::Max,
                    quiet,
                    theme.foreground,
                ))
            })
            .child(button(
                "window-close",
                "icons/window-close.svg",
                WindowControlArea::Close,
                rgb(0x00c4_2b1c).into(),
                gpui_kit::white(),
            )),
    )
}

/// The text size choices, in percent.
pub(crate) const TEXT_SIZES: &[(u8, &str)] = &[
    (90, "Small"),
    (100, "Normal"),
    (115, "Large"),
    (130, "Larger"),
];

/// The overlay's background opacity choices, in percent.
pub(crate) const OPACITIES: &[(u8, &str)] = &[(60, "60%"), (75, "75%"), (85, "85%"), (100, "100%")];

/// What a button is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// The one thing to do here: tinted with the accent, like EVE's "Place Buy Order".
    Primary,
    Normal,
    /// The chosen one of a row of choices: an accent underline, like a Photon tab.
    Selected,
    Danger,
}

/// Whether a button takes clicks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ButtonState {
    Enabled,
    /// Dimmed, and no hover.
    Disabled,
}

impl From<bool> for ButtonState {
    /// Enabled when `enabled`.
    fn from(enabled: bool) -> Self {
        if enabled {
            Self::Enabled
        } else {
            Self::Disabled
        }
    }
}

/// A flat button with a hairline outline. The caller adds `on_click`; a disabled one is
/// dimmed and takes no clicks.
pub(crate) fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    kind: Kind,
    state: ButtonState,
    theme: &Theme,
) -> Stateful<Div> {
    frame(id, kind, state, theme).child(label.into())
}

/// A button for a character: their portrait, then their name. Until the portrait is in,
/// a dim square holds its place.
pub(crate) fn character(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    portrait: Option<Arc<Image>>,
    kind: Kind,
    theme: &Theme,
) -> Stateful<Div> {
    let face = rpx(20.0);
    let picture = match portrait {
        Some(portrait) => img(portrait).size(face).rounded(px(1.0)).into_any_element(),
        None => div()
            .size(face)
            .rounded(px(1.0))
            .bg(theme.foreground.opacity(0.08))
            .into_any_element(),
    };
    frame(id, kind, ButtonState::Enabled, theme)
        .pl(rpx(3.0))
        .gap(rpx(6.0))
        .child(picture)
        .child(name.into())
}

fn frame(id: impl Into<ElementId>, kind: Kind, state: ButtonState, theme: &Theme) -> Stateful<Div> {
    let accent = theme.primary;
    let white = theme.foreground;
    let (text, border, fill) = match kind {
        Kind::Primary => (white, accent.opacity(0.75), accent.opacity(0.2)),
        Kind::Selected => (white, white.opacity(0.22), white.opacity(0.09)),
        Kind::Normal => (
            white.opacity(0.85),
            white.opacity(0.16),
            white.opacity(0.035),
        ),
        Kind::Danger => (
            theme.danger,
            theme.danger.opacity(0.45),
            theme.danger.opacity(0.08),
        ),
    };
    let hover = match kind {
        Kind::Danger => theme.danger,
        Kind::Primary => accent,
        _ => white,
    };
    div()
        .id(id.into())
        .relative()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .gap_1()
        .h(rpx(26.0))
        .px(rpx(12.0))
        .rounded(px(2.0))
        .border_1()
        .border_color(border)
        .bg(fill)
        .font_family(HEADING)
        .text_size(rpx(13.0))
        .text_color(text)
        .when(kind == Kind::Selected, |d| {
            d.child(
                div()
                    .absolute()
                    .left(px(-1.0))
                    .right(px(-1.0))
                    .bottom(px(-1.0))
                    .h(px(2.0))
                    .bg(accent),
            )
        })
        .map(|d| match state {
            ButtonState::Enabled => d
                .cursor_pointer()
                .hover(move |s| s.border_color(hover.opacity(0.6)).bg(hover.opacity(0.12)))
                .active(move |s| s.bg(hover.opacity(0.22))),
            ButtonState::Disabled => d.opacity(0.4),
        })
}

/// A framed section, like a Photon window: a quiet title, then each child a row, with a
/// line between them from one side of the frame to the other.
#[derive(IntoElement)]
pub(crate) struct Section {
    title: SharedString,
    rows: Vec<AnyElement>,
}

impl Section {
    pub(crate) fn new(title: impl Into<SharedString>) -> Self {
        Section {
            title: title.into(),
            rows: Vec::new(),
        }
    }
}

impl ParentElement for Section {
    fn extend(&mut self, rows: impl IntoIterator<Item = AnyElement>) {
        self.rows.extend(rows);
    }
}

impl RenderOnce for Section {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let row = || {
            div()
                .min_h(rpx(ROW))
                .px(rpx(GUTTER))
                .flex()
                .flex_col()
                .justify_center()
        };
        div()
            .flex_none()
            .relative()
            .flex()
            .flex_col()
            .border_1()
            .border_color(theme.border)
            .bg(theme.foreground.opacity(0.02))
            .child(top_line(theme))
            .child(row().child(title_text(self.title, theme)))
            .children(self.rows.into_iter().map(|child| {
                // Tall enough for a button, so a row with a switch is no shorter.
                row()
                    .min_h(rpx(BAR))
                    .py(rpx(6.0))
                    .border_t_1()
                    .border_color(theme.border)
                    .child(child)
            }))
    }
}

/// The thin accent line along a frame's top edge.
pub(crate) fn top_line(theme: &Theme) -> Div {
    div()
        .absolute()
        .top(px(-1.0))
        .left(px(-1.0))
        .right(px(-1.0))
        .h(px(1.0))
        .bg(linear_gradient(
            90.0,
            linear_color_stop(theme.primary.opacity(0.7), 0.0),
            linear_color_stop(theme.primary.opacity(0.1), 1.0),
        ))
}

/// A window title the way Photon writes it: small, mixed case, muted.
pub(crate) fn title_text(title: impl Into<SharedString>, theme: &Theme) -> Div {
    div()
        .font_family(HEADING)
        .text_size(rpx(13.0))
        .text_color(theme.muted_foreground)
        .child(title.into())
}

/// How a notice reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mood {
    Info,
    Done,
    Problem,
}

/// A short line about what just happened, shown under the signatures for a few seconds.
#[derive(Debug, Clone)]
pub(crate) struct Notice {
    pub mood: Mood,
    pub text: String,
    /// Tells one notice from the next, so a timer only clears its own.
    pub id: u64,
    /// Fading out.
    pub leaving: bool,
}

impl Notice {
    /// How long it stays before fading: a problem gets time to be read.
    pub(crate) fn lasts(&self) -> Duration {
        match self.mood {
            Mood::Problem => Duration::from_secs(7),
            _ => Duration::from_millis(2600),
        }
    }
}

pub(crate) const FADE: Duration = Duration::from_millis(260);

/// The icon and color a notice of that mood is shown with.
pub(crate) fn mood_look(mood: Mood, theme: &Theme) -> (&'static str, Hsla) {
    match mood {
        Mood::Done => ("icons/circle-check.svg", theme::added()),
        Mood::Info => ("icons/info.svg", theme.primary),
        Mood::Problem => ("icons/circle-alert.svg", theme.danger),
    }
}

/// The notice as a chip: an icon and the line, sliding in from above and fading out when it
/// leaves.
pub(crate) fn notice(notice: &Notice, theme: &Theme) -> AnyElement {
    let (icon, color) = mood_look(notice.mood, theme);
    let chip = div()
        .flex()
        .items_center()
        .gap(rpx(6.0))
        .min_w_0()
        .h(rpx(22.0))
        .px(rpx(10.0))
        .rounded_full()
        .border_1()
        .border_color(color.opacity(0.45))
        .bg(color.opacity(0.12))
        .text_xs()
        .child(
            svg()
                .flex_none()
                .path(icon)
                .size(rpx(13.0))
                .text_color(color),
        )
        .child(div().truncate().child(notice.text.clone()));
    let easing = ease_out_quint();
    if notice.leaving {
        chip.with_animation(
            ElementId::NamedInteger("notice-out".into(), notice.id),
            Animation::new(FADE),
            |d, t| d.opacity(1.0 - t),
        )
        .into_any_element()
    } else {
        chip.with_animation(
            ElementId::NamedInteger("notice-in".into(), notice.id),
            Animation::new(Duration::from_millis(240)).with_easing(easing),
            |d, t| d.opacity(t).relative().top(px((1.0 - t) * -8.0)),
        )
        .into_any_element()
    }
}
