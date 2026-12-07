//! Native NSH compositor motion, spring choreography, overlays, and storyboard clock.
//!
//! Uses `nsh_core`'s native animation graph (`AnimatedValue`, `Animation`, `Spring`,
//! `Timing`, `Easing`, `ElementRef::animate_layout`, `overlay()`) so animations run at
//! display refresh rate on the UI thread without Rust reactive re-renders, while
//! honoring `AuiClock` (`time_scale = 0.0` in headless tests for instant determinism).

use std::time::Duration;

use nsh_core::{
    LayoutTransition,
    element::{IntoElements, Overlay},
    prelude::*,
};

pub use crate::generated::motion_gen::*;
use crate::theme::use_aui_theme;

/// Shared choreography clock controlling timers and storyboard pacing.
///
/// - Live macOS desktop window: `time_scale = 1.0` (full cinematic choreography)
/// - Headless `cargo test` runs: `time_scale = 0.0` (instant deterministic settling)
#[derive(Clone, Copy, Debug)]
pub struct AuiClock {
    pub time_scale: f32,
}

impl Default for AuiClock {
    fn default() -> Self {
        Self { time_scale: 1.0 }
    }
}

impl AuiClock {
    pub const fn live() -> Self {
        Self { time_scale: 1.0 }
    }

    pub const fn instant() -> Self {
        Self { time_scale: 0.0 }
    }

    pub fn is_instant(self) -> bool {
        self.time_scale <= 0.001
    }

    pub fn scale_ms(self, ms: u64) -> u64 {
        if self.is_instant() {
            0
        } else {
            ((ms as f32) * self.time_scale).round().max(1.0) as u64
        }
    }

    pub fn scale_f32(self, ms: f32) -> f32 {
        if self.is_instant() {
            0.0
        } else {
            (ms * self.time_scale).max(1.0)
        }
    }
}

/// Provide an `AuiClock` to the subtree.
pub fn provide_aui_clock(clock: AuiClock) {
    provide_context(clock);
}

/// Retrieve the active `AuiClock` from context (defaults to `AuiClock::live()`).
pub fn use_aui_clock() -> AuiClock {
    use_context::<AuiClock>().unwrap_or_default()
}

/// Schedule a one-shot callback scaled by `AuiClock`.
/// When `clock.is_instant()`, runs immediately (with zero pending timer).
pub fn aui_after(ms: u64, f: impl FnOnce() + 'static) -> Option<Spawned<()>> {
    let clock = use_aui_clock();
    if clock.is_instant() || ms == 0 {
        f();
        return None;
    }
    Some(set_timeout(Duration::from_millis(clock.scale_ms(ms)), f))
}

/// Schedule a repeating interval scaled by `AuiClock`.
/// When `clock.is_instant()`, does not spawn an unbounded background timer.
pub fn aui_every(ms: u64, f: impl Fn() + 'static) -> Option<Spawned<()>> {
    let clock = use_aui_clock();
    if clock.is_instant() {
        return None;
    }
    Some(set_interval(
        Duration::from_millis(clock.scale_ms(ms).max(16)),
        f,
    ))
}

/// Tactile spring press wrapper (`on_press_down` -> `target_scale`, `on_press_up` -> `1.0`).
/// Runs 100% natively in the compositor via `AnimatedValue` + `.bind_scale(...)`.
pub fn aui_press(target_scale: f32, child: impl IntoElement) -> View {
    aui_press_when(target_scale, || true, child)
}

/// Tactile spring press wrapper that only depresses when `enabled()` is true
/// (prevents disabled or loading controls from bouncing on pointer down).
pub fn aui_press_when(
    target_scale: f32,
    enabled: impl Fn() -> bool + Copy + 'static,
    child: impl IntoElement,
) -> View {
    let scale = animated_value(1.0);
    let clock = use_aui_clock();
    view()
        .bind_scale(&scale)
        .on_press_down(move || {
            if !enabled() {
                return;
            }
            if clock.is_instant() {
                scale.set(target_scale);
            } else {
                let _ = scale.spring(target_scale, spring_press());
            }
        })
        .on_press_up(move || {
            if clock.is_instant() {
                scale.set(1.0);
            } else {
                let _ = scale.spring(1.0, spring_press());
            }
        })
        .child(child)
}

/// Canonical AUI layout transition for `.follow_transition(...)` sliding pill & underline indicators.
pub fn aui_follow_transition() -> Option<LayoutTransition> {
    let clock = use_aui_clock();
    (!clock.is_instant() && !reduce_motion()).then_some(LayoutTransition::spring(spring_glide()))
}

/// Directional compositor slide+fade entrance (`translate(dx, dy) -> (0, 0)`, `opacity: 0 -> 1`).
pub fn aui_slide_in(dx: f32, dy: f32, child: impl IntoElement) -> View {
    let clock = use_aui_clock();
    if clock.is_instant() || reduce_motion() {
        return view().child(child);
    }
    let opacity = animated_value(0.0);
    let tx = animated_value(dx);
    let ty = animated_value(dy);
    let anim = Animation::parallel([
        Animation::timing(&opacity, 1.0, Timing::new(DUR_NORMAL_MS, EASE_OUT_STRONG)),
        Animation::spring(&tx, 0.0, spring_slide()),
        Animation::spring(&ty, 0.0, spring_slide()),
    ]);
    let _ = anim.start();
    view()
        .bind_opacity(&opacity)
        .bind_translate_x(&tx)
        .bind_translate_y(&ty)
        .child(child)
}

/// Subtle live status pulse dot (solid core + softly expanding halo ring at 120fps).
/// Honors `AuiClock::instant()` and `reduce_motion()` cleanly.
pub fn aui_pulse_dot(size_px: f32, color_fn: impl Fn() -> Hsla + Copy + 'static) -> View {
    let clock = use_aui_clock();
    let halo_scale = animated_value(1.0);
    let halo_op = animated_value(0.0);
    if !clock.is_instant() && !reduce_motion() {
        let s_anim = Animation::keyframes(
            &halo_scale,
            [
                Keyframe::at(0.0, 1.0),
                Keyframe::at(0.65, 2.25).ease(Easing::EaseOut),
                Keyframe::at(1.0, 2.25),
            ],
            KeyframeTiming::new(1500.0).infinite(),
        );
        let o_anim = Animation::keyframes(
            &halo_op,
            [
                Keyframe::at(0.0, 0.55),
                Keyframe::at(0.65, 0.0).ease(Easing::EaseOut),
                Keyframe::at(1.0, 0.0),
            ],
            KeyframeTiming::new(1500.0).infinite(),
        );
        let _ = Animation::parallel([s_anim, o_anim]).start();
    }

    view()
        .relative()
        .w(px(size_px))
        .h(px(size_px))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .child(
            view()
                .absolute()
                .inset_0()
                .rounded(px(999.0))
                .pointer_events(PointerEvents::None)
                .bind_scale(&halo_scale)
                .bind_opacity(&halo_op)
                .style_with(move |s| s.bg(color_fn())),
        )
        .child(
            view()
                .w(px(size_px))
                .h(px(size_px))
                .rounded(px(999.0))
                .style_with(move |s| s.bg(color_fn())),
        )
}

/// Mount/unmount presence manager for native `overlay()` hosts.
///
/// Unlike [`aui_presence`], this returns `when(...)` directly with **zero** wrapper `view()`,
/// so closed and open overlays never inject phantom `0×0` flex items or consume `.gap(...)`
/// spacing inside parent flex containers. Supports returning either a single `overlay()` or
/// stacked layers (`vec![backdrop, panel]`).
pub fn aui_overlay_presence<E: IntoElements + 'static>(
    open: impl Fn() -> bool + Copy + 'static,
    exit_ms: u64,
    render: impl Fn(Signal<bool>) -> E + 'static,
) -> AnyElement {
    let clock = use_aui_clock();
    let init = untracked(open);
    let mounted = signal(init);
    let visible = signal(init);
    let generation = stored(0u64);

    effect(move || {
        let is_open = open();
        untracked(|| {
            let current_gen = generation.get().wrapping_add(1);
            generation.replace(current_gen);
            if is_open {
                mounted.set(true);
                visible.set(true);
            } else if mounted.get_untracked() {
                visible.set(false);
                if clock.is_instant() || reduce_motion() || exit_ms == 0 {
                    mounted.set(false);
                } else {
                    let _ = aui_after(exit_ms, move || {
                        if generation.get() == current_gen && !visible.get_untracked() {
                            mounted.set(false);
                        }
                    });
                }
            }
        });
    });

    when(move || mounted.get(), move || render(visible)).into_element()
}

/// Fullscreen compositor-fading backdrop `overlay().inset_0()` paired with [`aui_overlay_presence`].
///
/// Rendered as a sibling overlay strictly behind a foreground modal/sheet `overlay()` (matching
/// `nsh_base::sheet` & `nsh_base::popup`) so clicking anywhere inside the foreground panel never
/// bubbles to the backdrop and never requires a fake `.on_press(|| {})` focus stop on the panel.
pub fn aui_backdrop_overlay(
    visible: Signal<bool>,
    blur_px: f32,
    on_press: Option<impl Fn() + 'static>,
) -> Overlay {
    let ctx = use_aui_theme();
    let clock = use_aui_clock();
    let mut ov = overlay()
        .inset_0()
        .focusable(false)
        .pointer_events(move || {
            if visible.get() {
                PointerEvents::Auto
            } else {
                PointerEvents::None
            }
        })
        .style_with(move |s| s.bg(ctx.palette().scrim));

    if blur_px > 0.0 {
        ov = ov.backdrop_blur(px(blur_px));
    }

    if !clock.is_instant() && !reduce_motion() {
        let op = animated_value(0.0);
        effect(move || {
            if visible.get() {
                let _ = op.timing(1.0, DUR_FAST_MS, EASE_OUT_STRONG);
            } else {
                let _ = op.timing(0.0, DUR_FAST_MS, EASE_OUT_STRONG);
            }
        });
        ov = ov.bind_opacity(&op);
    }

    if let Some(cb) = on_press {
        ov = ov.on_press(move || cb());
    }

    ov
}

/// Mount/unmount presence manager that keeps content alive during its exit animation
/// and cancels pending unmounts if reopened mid-flight. Instant under `AuiClock::instant()`.
pub fn aui_presence(
    open: impl Fn() -> bool + Copy + 'static,
    exit_ms: u64,
    render: impl Fn(Signal<bool>) -> AnyElement + 'static,
) -> View {
    view().child(aui_overlay_presence(open, exit_ms, render))
}

/// Compositor scrim backdrop fade (`opacity: 0 <-> 1`) paired with `aui_presence`.
pub fn aui_scrim_presence(visible: Signal<bool>, child: impl IntoElement) -> View {
    let clock = use_aui_clock();
    if clock.is_instant() || reduce_motion() {
        return view().w_full().h_full().child(child);
    }
    let op = animated_value(0.0);
    effect(move || {
        if visible.get() {
            let _ = op.timing(1.0, DUR_FAST_MS, EASE_OUT_STRONG);
        } else {
            let _ = op.timing(0.0, DUR_FAST_MS, EASE_OUT_STRONG);
        }
    });
    view()
        .w_full()
        .h_full()
        .bind_opacity(&op)
        .style_with(move |s| {
            if visible.get() {
                s
            } else {
                s.pointer_events(PointerEvents::None)
            }
        })
        .child(child)
}

/// Compositor pop-in / pop-out (`opacity: 0 <-> 1`, `scale: 0.95 <-> 1.0`) paired with `aui_presence`.
pub fn aui_pop_presence(visible: Signal<bool>, child: impl IntoElement) -> View {
    let clock = use_aui_clock();
    if clock.is_instant() || reduce_motion() {
        return view().child(child);
    }
    let op = animated_value(0.0);
    let sc = animated_value(POP_IN_SCALE);
    effect(move || {
        if visible.get() {
            let anim = Animation::parallel([
                Animation::timing(&op, 1.0, Timing::new(DUR_NORMAL_MS, EASE_OUT_STRONG)),
                Animation::spring(&sc, 1.0, spring_pop_in()),
            ]);
            let _ = anim.start();
        } else {
            let anim = Animation::parallel([
                Animation::timing(&op, 0.0, Timing::new(DUR_FAST_MS, EASE_OUT_STRONG)),
                Animation::timing(&sc, 0.96, Timing::new(DUR_FAST_MS, EASE_OUT_STRONG)),
            ]);
            let _ = anim.start();
        }
    });
    view()
        .bind_opacity(&op)
        .bind_scale(&sc)
        .style_with(move |s| {
            if visible.get() {
                s
            } else {
                s.pointer_events(PointerEvents::None)
            }
        })
        .child(child)
}

/// Compositor directional drawer slide (`(dx, dy) <-> (0, 0)`) paired with `aui_presence`.
pub fn aui_slide_presence(
    visible: Signal<bool>,
    dx: f32,
    dy: f32,
    child: impl IntoElement,
) -> View {
    let clock = use_aui_clock();
    if clock.is_instant() || reduce_motion() {
        return view().child(child);
    }
    let tx = animated_value(dx);
    let ty = animated_value(dy);
    let op = animated_value(0.0);
    effect(move || {
        if visible.get() {
            let anim = Animation::parallel([
                Animation::spring(&tx, 0.0, spring_sidebar()),
                Animation::spring(&ty, 0.0, spring_sidebar()),
                Animation::timing(&op, 1.0, Timing::new(DUR_FAST_MS, EASE_OUT_STRONG)),
            ]);
            let _ = anim.start();
        } else {
            let anim = Animation::parallel([
                Animation::timing(&tx, dx, Timing::new(DUR_NORMAL_MS, EASE_OUT_STRONG)),
                Animation::timing(&ty, dy, Timing::new(DUR_NORMAL_MS, EASE_OUT_STRONG)),
                Animation::timing(&op, 0.0, Timing::new(DUR_FAST_MS, EASE_OUT_STRONG)),
            ]);
            let _ = anim.start();
        }
    });
    view()
        .bind_translate_x(&tx)
        .bind_translate_y(&ty)
        .bind_opacity(&op)
        .style_with(move |s| {
            if visible.get() {
                s
            } else {
                s.pointer_events(PointerEvents::None)
            }
        })
        .child(child)
}

/// Canonical AUI fade-up entrance (`opacity: 0 -> 1`, `translateY: 8px -> 0`) on the compositor.
pub fn aui_fade_up(delay_ms: f32, child: impl IntoElement) -> View {
    let clock = use_aui_clock();
    if clock.is_instant() {
        return view().child(child);
    }
    let opacity = animated_value(0.0);
    let ty = animated_value(FADE_UP_OFFSET_PX);
    let dur = clock.scale_f32(DUR_ENTER_MS);
    let delay = clock.scale_f32(delay_ms);
    let timing = Timing {
        duration_ms: dur,
        easing: EASE_OUT_STRONG,
        delay_ms: delay,
        frame_rate: None,
    };
    let anim = Animation::parallel([
        Animation::timing(&opacity, 1.0, timing),
        Animation::timing(&ty, 0.0, timing),
    ]);
    let _ = anim.start();
    view()
        .bind_opacity(&opacity)
        .bind_translate_y(&ty)
        .child(child)
}

/// Canonical AUI pop-in entrance (`opacity: 0 -> 1`, `scale: 0.95 -> 1.0`) for menus/chips/badges.
pub fn aui_pop_in(delay_ms: f32, child: impl IntoElement) -> View {
    let clock = use_aui_clock();
    if clock.is_instant() {
        return view().child(child);
    }
    let opacity = animated_value(0.0);
    let scale = animated_value(POP_IN_SCALE);
    let dur = clock.scale_f32(DUR_NORMAL_MS);
    let delay = clock.scale_f32(delay_ms);
    let anim = Animation::sequence([
        Animation::delay(delay),
        Animation::parallel([
            Animation::timing(&opacity, 1.0, Timing::new(dur, EASE_OUT_STRONG)),
            Animation::spring(&scale, 1.0, spring_pop_in()),
        ]),
    ]);
    let _ = anim.start();
    view()
        .bind_opacity(&opacity)
        .bind_scale(&scale)
        .child(child)
}

/// Beautiful UI 4-beat Home Entrance (`blur 17px -> 0`, `translateY 28px -> 0`, `opacity 0 -> 1`)
/// matching `EmptyState.vue`'s 170 / 330 / 400 / 550ms storyboard choreography.
pub fn aui_home_reveal(delay_ms: u64, child: impl IntoElement) -> View {
    let clock = use_aui_clock();
    if clock.is_instant() {
        return view().child(child);
    }
    let opacity = animated_value(0.0);
    let ty = animated_value(HOME_REVEAL_OFFSET_PX);
    let revealed = signal(false);

    let dur = clock.scale_f32(DUR_HERO_REVEAL_MS);
    let _task = aui_after(delay_ms, move || {
        revealed.set(true);
        let t = Timing::new(dur, EASE_LINK);
        let anim = Animation::parallel([
            Animation::timing(&opacity, 1.0, t),
            Animation::timing(&ty, 0.0, t),
        ]);
        let _ = anim.start();
    });

    view()
        .bind_opacity(&opacity)
        .bind_translate_y(&ty)
        .transition_all()
        .duration(DUR_HERO_REVEAL_MS)
        .style_with(move |s| {
            if revealed.get() {
                s.blur(px(0.0))
            } else {
                s.blur(px(HOME_REVEAL_BLUR_PX))
            }
        })
        .child(child)
}

/// Native NSH smooth collapsible reveal (exact equivalent of CSS `grid-template-rows: 0fr <-> 1fr`).
/// Uses `ElementRef::animate_layout(LayoutTransition::spring(spring_control()))` — the same
/// critically-damped layout spring `nsh_base::Collapsible` uses internally.
pub fn aui_collapsible(
    open: impl Fn() -> bool + Copy + 'static,
    content: impl Fn() -> AnyElement + 'static,
) -> View {
    let clock = use_aui_clock();
    let region = element_ref();
    let initial = untracked(open);
    let mounted = signal(initial);
    let shown = stored(initial);
    let generation = stored(0u64);

    effect(move || {
        let is_open = open();
        untracked(|| {
            if shown.replace(is_open) == is_open {
                return;
            }
            let current = generation.get().wrapping_add(1);
            generation.replace(current);
            let animated = !clock.is_instant() && !reduce_motion();
            let layout_motion = LayoutTransition::spring(spring_control());
            if animated {
                region.animate_layout(layout_motion);
            }
            if is_open || !animated {
                mounted.set(is_open);
                return;
            }
            let wait_ms = (layout_motion.run_ms() as u64).max(180);
            let _ = aui_after(wait_ms, move || {
                if generation.get() == current {
                    mounted.set(false);
                }
            });
        });
    });

    view()
        .element_ref(&region)
        .overflow_hidden()
        .style_with(move |s| {
            if open() {
                s
            } else {
                s.h(px(0.0)).pointer_events(PointerEvents::None)
            }
        })
        .child(when(move || mounted.get(), content))
}

/// Anchored native overlay popover with click-outside & top-overlay Escape dismiss and presence motion.
pub fn aui_popover(
    open: Signal<bool>,
    placement: Placement,
    align: Align,
    offset_px: f32,
    trigger: impl IntoElement,
    popup: impl Fn() -> AnyElement + 'static,
) -> View {
    let anchor = element_ref();
    view()
        .child(view().element_ref(&anchor).child(trigger))
        .child(aui_overlay_presence(
            move || open.get(),
            165,
            move |visible| {
                overlay()
                    .anchor(&anchor)
                    .placement(placement)
                    .align(align)
                    .offset(px(offset_px))
                    .margin(px(8.0))
                    .pointer_events(move || {
                        if visible.get() {
                            PointerEvents::Auto
                        } else {
                            PointerEvents::None
                        }
                    })
                    .on_press_outside(move |_: &Point<Points>| {
                        open.set(false);
                    })
                    .on_cancel(move || {
                        if open.get_untracked() {
                            open.set(false);
                        }
                    })
                    .child(aui_pop_presence(visible, popup()))
                    .into_element()
            },
        ))
}

/// Anchored native HoverCard overlay with pointer enter/leave open & close delays + exit transition.
/// Keeps layout completely untouched (zero shift!) just like Radix/Vue portaled previews.
pub fn aui_hover_card(
    placement: Placement,
    align: Align,
    offset_px: f32,
    open_delay_ms: u64,
    close_delay_ms: u64,
    trigger: impl IntoElement,
    card: impl Fn() -> AnyElement + 'static,
) -> View {
    let anchor = element_ref();
    let open = signal(false);
    let over_trigger = stored(false);
    let over_card = stored(false);
    let pending = stored(None::<Spawned<()>>);

    let schedule = move |next: bool| {
        if let Some(t) = pending.replace(None) {
            t.cancel();
        }
        let delay = if next { open_delay_ms } else { close_delay_ms };
        let task = aui_after(delay, move || {
            pending.replace(None);
            if !next && (over_trigger.get() || over_card.get()) {
                return;
            }
            open.set(next);
        });
        pending.replace(task);
    };

    view()
        .child(
            view()
                .element_ref(&anchor)
                .on_mouse_enter(move |_: &MouseEvent| {
                    over_trigger.replace(true);
                    schedule(true);
                })
                .on_mouse_leave(move |_: &MouseEvent| {
                    over_trigger.replace(false);
                    schedule(false);
                })
                .child(trigger),
        )
        .child(aui_overlay_presence(
            move || open.get(),
            160,
            move |visible| {
                overlay()
                    .anchor(&anchor)
                    .placement(placement)
                    .align(align)
                    .offset(px(offset_px))
                    .margin(px(8.0))
                    .pointer_events(move || {
                        if visible.get() {
                            PointerEvents::Auto
                        } else {
                            PointerEvents::None
                        }
                    })
                    .on_press_outside(move |_: &Point<Points>| {
                        open.set(false);
                    })
                    .child(
                        view()
                            .on_mouse_enter(move |_: &MouseEvent| {
                                over_card.replace(true);
                                if let Some(t) = pending.replace(None) {
                                    t.cancel();
                                }
                            })
                            .on_mouse_leave(move |_: &MouseEvent| {
                                over_card.replace(false);
                                schedule(false);
                            })
                            .child(aui_pop_presence(visible, card())),
                    )
                    .into_element()
            },
        ))
}

/// Native compositor shimmer text (`ink_3 <-> ink` smooth breathing sweep while active).
pub fn aui_shimmer_text(
    label: impl Fn() -> String + 'static,
    active: impl Fn() -> bool + Copy + 'static,
    font_size: f32,
    weight: FontWeight,
    dark: Signal<bool>,
) -> View {
    let clock = use_aui_clock();
    let pulse = animated_value(1.0);
    let shimmer_anim = Animation::sequence([
        Animation::timing(
            &pulse,
            0.42,
            Timing::new(DUR_SHIMMER_FAST_MS * 0.5, Easing::EaseInOut),
        ),
        Animation::timing(
            &pulse,
            1.0,
            Timing::new(DUR_SHIMMER_FAST_MS * 0.5, Easing::EaseInOut),
        ),
    ])
    .looped(None);

    effect(move || {
        let on = active();
        if on && !clock.is_instant() && !reduce_motion() {
            let _ = shimmer_anim.start();
        } else {
            shimmer_anim.stop();
            pulse.set(1.0);
        }
    });

    let pal = crate::theme::aui_palette_handle(dark);
    view().bind_opacity(&pulse).child(
        text(label)
            .text_size(px(font_size))
            .font_weight(weight)
            .style_with(move |s| {
                let p = pal.get();
                s.text_color(if active() { p.ink_2 } else { p.ink_3 })
            }),
    )
}

/// Vertical rolling odometer digit (`0..=9`) driven natively by `AnimatedValue` + `bind_translate_y`.
/// Matches `ApprovalCard`'s `1 / 4` -> `2 / 4` smooth rolling counter.
pub fn aui_rolling_digit(
    digit: impl Fn() -> usize + 'static,
    color_fn: impl Fn() -> Hsla + Copy + 'static,
    size_px: f32,
) -> View {
    let clock = use_aui_clock();
    if clock.is_instant() {
        return view().child(
            text(move || digit().to_string())
                .text_size(px(size_px))
                .font_weight(FontWeight::MEDIUM)
                .style_with(move |s| s.text_color(color_fn())),
        );
    }
    let line_h = (size_px * 1.35).round();
    let initial = (untracked(&digit).min(9) as f32) * -line_h;
    let ty = animated_value(initial);

    effect(move || {
        let d = digit().min(9);
        let target = (d as f32) * -line_h;
        let _ = ty.timing(target, DUR_NORMAL_MS, EASE_ODOMETER);
    });

    let mut stack = view().flex().flex_col().bind_translate_y(&ty);
    for n in 0..=9 {
        stack = stack.child(
            view()
                .h(px(line_h))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    text(n.to_string())
                        .text_size(px(size_px))
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(move |s| s.text_color(color_fn())),
                ),
        );
    }

    view()
        .h(px(line_h))
        .min_w(px(size_px * 0.65))
        .overflow_hidden()
        .child(stack)
}

/// Word-by-word reactive text streaming engine (`StreamLine` / `StreamingText`),
/// paced by `AuiClock` (55ms/word live, instant in headless tests).
pub fn use_stream_words(
    full_text: String,
    start_delay_ms: u64,
    word_interval_ms: u64,
) -> (Signal<usize>, Signal<bool>) {
    let words_total = full_text.split_whitespace().count().max(1);
    let clock = use_aui_clock();
    if clock.is_instant() {
        return (signal(words_total), signal(true));
    }
    let shown = signal(0usize);
    let done = signal(false);
    let _timer = stored(None::<Spawned<()>>);

    let start_fn = move || {
        let interval = aui_every(word_interval_ms, move || {
            let next = shown.get_untracked() + 1;
            if next >= words_total {
                shown.set(words_total);
                done.set(true);
            } else {
                shown.set(next);
            }
        });
        _timer.replace(interval);
    };

    if start_delay_ms == 0 {
        start_fn();
    } else {
        let _ = aui_after(start_delay_ms, start_fn);
    }

    // Cancel interval once streaming finishes
    effect(move || {
        if done.get() {
            if let Some(t) = _timer.replace(None) {
                t.cancel();
            }
        }
    });

    (shown, done)
}

/// Slice the first `word_count` words from `full_text` cleanly.
pub fn slice_words(full_text: &str, word_count: usize) -> String {
    if word_count == 0 {
        return String::new();
    }
    let mut words = full_text.split_whitespace();
    let mut out = String::new();
    for i in 0..word_count {
        match words.next() {
            Some(w) => {
                if i > 0 {
                    out.push(' ');
                }
                out.push_str(w);
            }
            None => break,
        }
    }
    out
}

/// Build an animated compositor-level 3x3 or 3x1 pixel wavefront indicator (`Drive`, `Dots`, `Orbit`).
pub fn aui_pixel_wavefront(
    delays: &'static [f32],
    cols: usize,
    cell_px: f32,
    gap_px: f32,
    color_fn: impl Fn() -> Hsla + Copy + 'static,
) -> View {
    let clock = use_aui_clock();
    let rows = (delays.len() + cols - 1) / cols;
    let mut grid = view().flex().flex_col().gap(px(gap_px));

    let mut animations: Vec<Animation> = Vec::new();
    for r in 0..rows {
        let mut row = view().flex().flex_row().gap(px(gap_px));
        for c in 0..cols {
            let idx = r * cols + c;
            if idx >= delays.len() {
                continue;
            }
            let delay = delays[idx];
            let op = animated_value(if delay < 0.0 {
                PIXEL_DIM_OPACITY
            } else if clock.is_instant() {
                if idx % 2 == 0 { 0.85 } else { 0.28 }
            } else {
                PIXEL_DIM_OPACITY
            });
            if delay >= 0.0 && !clock.is_instant() && !reduce_motion() {
                let frames = [
                    Keyframe::at(0.0, PIXEL_DIM_OPACITY),
                    Keyframe::at(0.24, PIXEL_PEAK_OPACITY).ease(Easing::EaseOut),
                    Keyframe::at(0.42, PIXEL_PEAK_OPACITY),
                    Keyframe::at(0.68, PIXEL_DIM_OPACITY).ease(Easing::EaseIn),
                    Keyframe::at(1.0, PIXEL_DIM_OPACITY),
                ];
                let timing = KeyframeTiming::new(PIXEL_CYCLE_MS)
                    .delay(delay)
                    .iterations(None);
                animations.push(Animation::keyframes(&op, frames, timing));
            }
            row = row.child(
                view()
                    .w(px(cell_px))
                    .h(px(cell_px))
                    .rounded(px(1.5))
                    .bind_opacity(&op)
                    .style_with(move |s| s.bg(color_fn())),
            );
        }
        grid = grid.child(row);
    }

    if !animations.is_empty() {
        let _ = Animation::parallel(animations).start();
    }

    grid
}
