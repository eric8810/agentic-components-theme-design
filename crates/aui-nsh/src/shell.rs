//! Layer 3 application shell primitives: `AuiWindow` (NSH v2 desktop window) and `AuiRoot`
//! (unified provider for `AuiTheme`, `AuiClock`, and global notification/overlay hosts).

use std::rc::Rc;

use nsh_core::{
    desktop::{QuitMode, WindowPosition},
    element::{
        IntoReactive, Reactive, ScrollEvent,
        desktop::{set_quit_mode, window as desktop_window},
    },
    prelude::*,
};

use crate::{
    icons::{AuiIcon, aui_icon_reactive},
    motion::{
        AuiClock, DUR_FAST_MS, DUR_INSTANT_MS, DUR_NORMAL_MS, PRESS_SCALE, aui_after,
        aui_pop_presence, aui_presence, aui_press, provide_aui_clock, use_aui_clock,
    },
    theme::{
        AuiTheme, RADIUS_PILL, RADIUS_WINDOW, READING_COLUMN_MAX_W, provide_aui_theme_signal,
        use_aui_theme,
    },
};

/// Ergonomic NSH 0.8 (Window Model v2) desktop window builder.
///
/// Wraps `nsh_core::element::desktop::window()` with sensible defaults (`centered`,
/// `QuitMode::LastWindowClosed` opt-in) so standalone desktop apps never hit hidden host windows.
pub struct AuiWindow {
    id: String,
    title: String,
    size: (f32, f32),
    position: WindowPosition,
    quit_on_close: bool,
    content: Option<Rc<dyn Fn() -> AnyElement>>,
}

impl AuiWindow {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: "Agentic UI".to_string(),
            size: (1280.0, 820.0),
            position: WindowPosition::Center,
            quit_on_close: true,
            content: None,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }

    pub fn position(mut self, position: WindowPosition) -> Self {
        self.position = position;
        self
    }

    pub fn quit_on_last_window_closed(mut self, quit: bool) -> Self {
        self.quit_on_close = quit;
        self
    }

    pub fn content<E: IntoElement + 'static>(mut self, f: impl Fn() -> E + 'static) -> Self {
        self.content = Some(Rc::new(move || f().into_element()));
        self
    }
}

impl IntoElement for AuiWindow {
    fn into_element(self) -> AnyElement {
        if self.quit_on_close {
            set_quit_mode(QuitMode::LastWindowClosed);
        }
        let content = self.content.unwrap_or_else(|| Rc::new(|| view().into_element()));
        desktop_window()
            .id(self.id)
            .title(self.title)
            .default_size(Size::new(px(self.size.0), px(self.size.1)))
            .default_position(self.position)
            .content(move || content())
            .into_element()
    }
}

/// Root provider injecting `AuiTheme`, `AuiClock`, `AuiToastHandle` (under `controls`),
/// and ambient AUI canvas surface.
///
/// Mount once near the top of your application tree so every descendant `Aui*` control
/// and primitive automatically tracks theme changes without threading `dark` signals.
pub struct AuiRoot {
    initial_theme: AuiTheme,
    theme_signal: Option<Signal<AuiTheme>>,
    clock: AuiClock,
    #[cfg(feature = "controls")]
    toast_anchor: nsh_base::Anchor,
    content: Option<Box<dyn FnOnce() -> AnyElement>>,
    children: Vec<AnyElement>,
}

impl Default for AuiRoot {
    fn default() -> Self {
        Self::new()
    }
}

impl AuiRoot {
    pub fn new() -> Self {
        Self {
            initial_theme: AuiTheme::Light,
            theme_signal: None,
            clock: AuiClock::live(),
            #[cfg(feature = "controls")]
            toast_anchor: nsh_base::Anchor::BottomRight,
            content: None,
            children: Vec::new(),
        }
    }

    pub fn theme(mut self, theme: AuiTheme) -> Self {
        self.initial_theme = theme;
        self
    }

    pub fn theme_signal(mut self, sig: Signal<AuiTheme>) -> Self {
        self.theme_signal = Some(sig);
        self
    }

    pub fn clock(mut self, clock: AuiClock) -> Self {
        self.clock = clock;
        self
    }

    #[cfg(feature = "controls")]
    pub fn toast_anchor(mut self, anchor: nsh_base::Anchor) -> Self {
        self.toast_anchor = anchor;
        self
    }

    /// Lazily build the subtree AFTER `AuiTheme`, `AuiClock`, and `AuiToastHandle`
    /// have been provided into reactive context (recommended over `.child(...)`).
    pub fn content<E: IntoElement + 'static>(mut self, f: impl FnOnce() -> E + 'static) -> Self {
        self.content = Some(Box::new(move || f().into_element()));
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_element());
        self
    }
}

impl IntoElement for AuiRoot {
    fn into_element(self) -> AnyElement {
        provide_aui_clock(self.clock);
        let theme_sig = self
            .theme_signal
            .unwrap_or_else(|| signal(self.initial_theme));
        let ctx = provide_aui_theme_signal(theme_sig);

        #[cfg(feature = "controls")]
        let (_toast_handle, toast_host) = crate::controls::toast::provide_aui_toast(self.toast_anchor);

        let mut root = view()
            .w_full()
            .h_full()
            .flex()
            .flex_col()
            .transition_colors()
            .duration(DUR_FAST_MS)
            .style_with(move |s| {
                let p = ctx.palette();
                s.bg(p.canvas).text_color(p.ink)
            });

        if let Some(build) = self.content {
            root = root.child(build());
        }

        for ch in self.children {
            root = root.child(ch);
        }

        #[cfg(feature = "controls")]
        {
            root = root.child(toast_host);
        }

        root.into_element()
    }
}

// =========================================================================
// AuiThreadViewport (Layer 3 Pin-to-Bottom conversational scroll container)
// =========================================================================

/// Pin-to-Bottom conversation viewport designed for streaming Agent threads.
///
/// Tracks scroll position relative to the bottom edge (`threshold_px`, default `64px`):
/// while pinned, updates to `.follow_signal(...)` automatically glide to the newest content;
/// when the user scrolls up to inspect history, auto-scroll pauses and a floating
/// `Jump to latest` pill appears at bottom-center.
pub struct AuiThreadViewport {
    content: AnyElement,
    bottom_slot: Option<AnyElement>,
    follow_signal: Option<Reactive<u64>>,
    max_width: Option<f32>,
    padding_x: f32,
    padding_y: f32,
    threshold_px: f32,
    jump_label: String,
}

impl AuiThreadViewport {
    pub fn new(content: impl IntoElement) -> Self {
        Self {
            content: content.into_element(),
            bottom_slot: None,
            follow_signal: None,
            max_width: Some(READING_COLUMN_MAX_W),
            padding_x: 24.0,
            padding_y: 22.0,
            threshold_px: 64.0,
            jump_label: "Jump to latest".to_string(),
        }
    }

    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = Some(width);
        self
    }

    pub fn full_width(mut self) -> Self {
        self.max_width = None;
        self
    }

    pub fn padding(mut self, px_val: f32, py_val: f32) -> Self {
        self.padding_x = px_val;
        self.padding_y = py_val;
        self
    }

    pub fn threshold_px(mut self, threshold: f32) -> Self {
        self.threshold_px = threshold;
        self
    }

    pub fn jump_label(mut self, label: impl Into<String>) -> Self {
        self.jump_label = label.into();
        self
    }

    /// Reactive monotonic counter (e.g. message count or streaming chunk tick) that triggers
    /// automatic scroll-to-end while the viewport remains pinned to bottom.
    pub fn follow_signal(mut self, sig: impl IntoReactive<u64>) -> Self {
        self.follow_signal = Some(sig.into_reactive());
        self
    }

    /// Sticky bottom slot (typically a `PromptBar` composer) anchored cleanly below the thread.
    pub fn bottom_slot(mut self, slot: impl IntoElement) -> Self {
        self.bottom_slot = Some(slot.into_element());
        self
    }
}

impl IntoElement for AuiThreadViewport {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let clock = use_aui_clock();
        let scroll_ref = element_ref();
        let pinned = signal(true);
        let threshold = self.threshold_px;
        let jump_lbl = self.jump_label;

        if let Some(follow) = self.follow_signal {
            let follow = Rc::new(follow);
            let last_seen = stored(untracked(|| follow.get()));
            effect(move || {
                let current = follow.get();
                if last_seen.replace(current) != current && pinned.get_untracked() {
                    let anim = !clock.is_instant() && !reduce_motion();
                    let _ = aui_after(16, move || {
                        scroll_ref.scroll_to_end(anim);
                    });
                }
            });
        }

        let last_content_h = stored(0.0f32);
        let last_scroll_content_h = stored(0.0f32);
        let last_offset_y = stored(0.0f32);

        let mut col = view()
            .w_full()
            .px(px(self.padding_x))
            .py(px(self.padding_y))
            .flex()
            .flex_col()
            .on_layout(move |bounds: &Bounds<Points>| {
                let h = bounds.size.height.0;
                let prev = last_content_h.replace(h);
                if h > prev + 1.0 && pinned.get_untracked() {
                    let anim = !clock.is_instant() && !reduce_motion();
                    scroll_ref.scroll_to_end(anim);
                }
            });
        if let Some(mw) = self.max_width {
            col = col.max_w(px(mw));
        }
        col = col.child(self.content);

        let scroller = scroll()
            .element_ref(&scroll_ref)
            .flex_1()
            .min_h(px(0.0))
            .min_w(px(0.0))
            .on_scroll(move |ev: &ScrollEvent| {
                let ch = ev.content_size.height.0;
                let prev_ch = last_scroll_content_h.replace(ch);
                let oy = ev.offset.y.0;
                let prev_oy = last_offset_y.replace(oy);
                let dist = (ch - (oy + ev.size.height.0)).max(0.0);

                // If content grew while pinned and the user did not scroll upward,
                // keep pinned and follow the new bottom smoothly instead of falsely unpinning.
                if ch > prev_ch + 1.0 && pinned.get_untracked() && oy + 1.0 >= prev_oy {
                    let anim = !clock.is_instant() && !reduce_motion();
                    scroll_ref.scroll_to_end(anim);
                    return;
                }

                let is_bottom = dist <= threshold;
                if pinned.get_untracked() != is_bottom {
                    pinned.set(is_bottom);
                }
            })
            .child(
                view()
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(col),
            );

        let jump_pill = view()
            .absolute()
            .bottom(px(14.0))
            .left(px(0.0))
            .right(px(0.0))
            .pointer_events(PointerEvents::BoxNone)
            .flex()
            .flex_row()
            .justify_center()
            .child(aui_presence(
                move || !pinned.get(),
                160,
                move |visible| {
                    let hov = signal(false);
                    let lbl = jump_lbl.clone();
                    aui_pop_presence(
                        visible,
                        aui_press(
                            PRESS_SCALE,
                            view()
                                .h(px(30.0))
                                .px(px(11.0))
                                .rounded(px(RADIUS_PILL))
                                .border_1()
                                .cursor(Cursor::Pointer)
                                .transition_colors()
                                .duration(DUR_INSTANT_MS)
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
                                .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                                .on_press(move || {
                                    pinned.set(true);
                                    scroll_ref.scroll_to_end(!clock.is_instant());
                                })
                                .style_with(move |s| {
                                    let p = ctx.palette();
                                    s.bg(if hov.get() { p.hover } else { p.surface })
                                        .border_color(p.overlay_ring)
                                        .shadow(p.shadow_overlay())
                                })
                                .child(aui_icon_reactive(AuiIcon::ChevronDown, 13.0, move || {
                                    ctx.palette().ink_2
                                }))
                                .child(
                                    text(lbl)
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .style_with(move |s| s.text_color(ctx.palette().ink)),
                                ),
                        ),
                    )
                    .into_element()
                },
            ));

        let viewport_stage = view()
            .relative()
            .flex_1()
            .min_h(px(0.0))
            .min_w(px(0.0))
            .flex()
            .flex_col()
            .child(scroller)
            .child(jump_pill);

        let mut outer = view()
            .flex_1()
            .min_h(px(0.0))
            .min_w(px(0.0))
            .flex()
            .flex_col()
            .child(viewport_stage);

        if let Some(bottom) = self.bottom_slot {
            outer = outer.child(bottom);
        }

        outer.into_element()
    }
}

// =========================================================================
// AuiWorkspaceShell (Layer 3 Desktop 3-Pane Application Shell)
// =========================================================================

/// Standard 3-pane desktop Agent application shell:
/// persistent left navigation rail + floating primary stage window card + optional
/// right artifact / inspector surface.
pub struct AuiWorkspaceShell {
    sidebar: Option<AnyElement>,
    header: Option<AnyElement>,
    primary: AnyElement,
    secondary: Option<AnyElement>,
    secondary_width: f32,
}

impl AuiWorkspaceShell {
    pub fn new(primary: impl IntoElement) -> Self {
        Self {
            sidebar: None,
            header: None,
            primary: primary.into_element(),
            secondary: None,
            secondary_width: 420.0,
        }
    }

    pub fn sidebar(mut self, sidebar: impl IntoElement) -> Self {
        self.sidebar = Some(sidebar.into_element());
        self
    }

    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_element());
        self
    }

    pub fn secondary(mut self, secondary: impl IntoElement) -> Self {
        self.secondary = Some(secondary.into_element());
        self
    }

    pub fn secondary_width(mut self, width: f32) -> Self {
        self.secondary_width = width;
        self
    }
}

impl IntoElement for AuiWorkspaceShell {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let mut stage = view()
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .rounded(px(RADIUS_WINDOW))
            .overflow_hidden()
            .border_1()
            .transition_colors()
            .duration(DUR_NORMAL_MS)
            .flex()
            .flex_col()
            .style_with(move |s| {
                let p = ctx.palette();
                s.bg(p.surface)
                    .border_color(p.card_ring)
                    .shadow(p.shadow_card())
            });

        if let Some(hdr) = self.header {
            stage = stage.child(hdr);
        }
        stage = stage.child(self.primary);

        let mut content_row = view()
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .p(px(10.0))
            .pl(px(0.0))
            .flex()
            .flex_row()
            .gap(px(10.0))
            .child(stage);

        if let Some(sec) = self.secondary {
            content_row = content_row.child(
                view()
                    .w(px(self.secondary_width))
                    .h_full()
                    .flex_shrink_0()
                    .rounded(px(RADIUS_WINDOW))
                    .overflow_hidden()
                    .border_1()
                    .transition_colors()
                    .duration(DUR_NORMAL_MS)
                    .flex()
                    .flex_col()
                    .style_with(move |s| {
                        let p = ctx.palette();
                        s.bg(p.surface)
                            .border_color(p.card_ring)
                            .shadow(p.shadow_card())
                    })
                    .child(sec),
            );
        }

        let mut shell = view()
            .w_full()
            .h_full()
            .flex()
            .flex_row()
            .transition_colors()
            .duration(DUR_FAST_MS)
            .style_with(move |s| s.bg(ctx.palette().canvas));

        if let Some(sb) = self.sidebar {
            shell = shell.child(sb);
        }
        shell.child(content_row).into_element()
    }
}
