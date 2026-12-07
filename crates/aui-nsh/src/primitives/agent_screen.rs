//! `AgentScreen` — Live agent browser viewport (`Loading` -> `Working` macOS FauxWindow)
//! with compositor-drifting cursor, hover `Open` expand button, native `overlay()`
//! fullscreen viewer with `.backdrop_blur(2px)`, and persistent `Teach a task` REC timer.

use nsh_core::prelude::*;

use crate::{
    atoms::{AuiButtonSize, AuiButtonVariant, aui_button_with_icon, aui_progress_ring},
    icons::{AuiIcon, aui_icon_colored},
    motion::*,
    theme::*,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentScreenMode {
    Loading,
    Working,
}

#[derive(Clone, Debug)]
pub struct AgentScreenProps {
    pub agent_name: String,
    pub url: String,
    pub initial_mode: AgentScreenMode,
    pub auto_ready_ms: Option<u64>,
}

impl Default for AgentScreenProps {
    fn default() -> Self {
        Self {
            agent_name: "Agent".to_string(),
            url: "cityportal.gov/parking/appeals/A4471902".to_string(),
            initial_mode: AgentScreenMode::Loading,
            auto_ready_ms: Some(BROWSER_LOADING_MS),
        }
    }
}

/// Render `AgentScreen` with Loading -> Working transition, drifting cursor, and fullscreen modal.
pub fn agent_screen(props: AgentScreenProps, dark: Signal<bool>) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let clock = use_aui_clock();
    let mode = signal(if clock.is_instant() {
        AgentScreenMode::Working
    } else {
        props.initial_mode
    });
    let modal_open = signal(false);
    let card_hov = signal(false);
    let recording = signal(false);
    let rec_secs = signal(0u32);
    let rec_timer = stored(None::<Spawned<()>>);

    if let Some(ms) = props.auto_ready_ms {
        if !clock.is_instant() && props.initial_mode == AgentScreenMode::Loading {
            let _ = aui_after(ms, move || mode.set(AgentScreenMode::Working));
        }
    }

    // Persistent recording timer (survives closing modal just like AgentScreen.vue!)
    effect(move || {
        let is_rec = recording.get();
        if let Some(t) = rec_timer.replace(None) {
            t.cancel();
        }
        if is_rec {
            let iv = aui_every(1000, move || {
                rec_secs.set(rec_secs.get_untracked() + 1);
            });
            rec_timer.replace(iv);
        }
    });

    // Smooth figure-8 drifting macOS cursor on compositor
    let cx = animated_value(130.0);
    let cy = animated_value(84.0);
    if !clock.is_instant() && !reduce_motion() {
        let anim_x = Animation::keyframes(
            &cx,
            [
                Keyframe::at(0.0, 118.0),
                Keyframe::at(0.35, 198.0).ease(Easing::EaseInOut),
                Keyframe::at(0.70, 152.0).ease(Easing::EaseInOut),
                Keyframe::at(1.0, 118.0).ease(Easing::EaseInOut),
            ],
            KeyframeTiming::new(4200.0).infinite(),
        );
        let anim_y = Animation::keyframes(
            &cy,
            [
                Keyframe::at(0.0, 82.0),
                Keyframe::at(0.35, 112.0).ease(Easing::EaseInOut),
                Keyframe::at(0.70, 146.0).ease(Easing::EaseInOut),
                Keyframe::at(1.0, 82.0).ease(Easing::EaseInOut),
            ],
            KeyframeTiming::new(4200.0).infinite(),
        );
        let _ = Animation::parallel([anim_x, anim_y]).start();
    }

    let url = props.url.clone();
    let url_modal = props.url.clone();
    let agent_name = props.agent_name.clone();

    let fmt_time = move || {
        let s = rec_secs.get();
        format!("{:02}:{:02}", s / 60, s % 60)
    };

    let faux_window = |u: String, large: bool| {
        let body_rows: &[f32] = if large {
            &[210.0, 260.0, 175.0, 230.0, 195.0]
        } else {
            &[110.0, 140.0, 92.0, 118.0]
        };
        let mut rows = view().p(px(if large { 18.0 } else { 10.0 })).flex().flex_col().gap(px(if large { 12.0 } else { 7.0 }));
        // Top nav skeleton
        rows = rows.child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    view()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            view()
                                .w(px(if large { 24.0 } else { 18.0 }))
                                .h(px(if large { 24.0 } else { 18.0 }))
                                .rounded(px(5.0))
                                .bg(hsla(0.61, 0.72, 0.50, 1.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    text("P")
                                        .text_size(px(if large { 12.0 } else { 10.0 }))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(hsla(0.0, 0.0, 1.0, 1.0)),
                                ),
                        )
                        .child(
                            text("Municipal Parking Appeals Portal")
                                .text_size(px(if large { 13.0 } else { 10.5 }))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(hsla(0.62, 0.14, 0.22, 1.0)),
                        ),
                )
                .child(
                    view()
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(px(RADIUS_PILL))
                        .bg(hsla(0.42, 0.58, 0.90, 1.0))
                        .child(
                            text("Citation #A4471902")
                                .text_size(px(if large { 11.0 } else { 9.0 }))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(hsla(0.42, 0.65, 0.28, 1.0)),
                        ),
                ),
        );

        for &w in body_rows {
            rows = rows.child(
                view()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        view()
                            .w(px(if large { 20.0 } else { 14.0 }))
                            .h(px(if large { 20.0 } else { 14.0 }))
                            .rounded(px(RADIUS_PILL))
                            .bg(hsla(0.60, 0.12, 0.90, 1.0)),
                    )
                    .child(
                        view()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                view()
                                    .w(px(w))
                                    .h(px(if large { 9.0 } else { 6.0 }))
                                    .rounded(px(3.0))
                                    .bg(hsla(0.60, 0.12, 0.84, 1.0)),
                            )
                            .child(
                                view()
                                    .w(px(w * 0.62))
                                    .h(px(if large { 7.0 } else { 5.0 }))
                                    .rounded(px(3.0))
                                    .bg(hsla(0.60, 0.12, 0.92, 1.0)),
                            ),
                    ),
            );
        }

        view()
            .w_full()
            .h_full()
            .rounded(px(RADIUS_CONTROL))
            .bg(hsla(0.0, 0.0, 0.99, 1.0))
            .border_1()
            .border_color(hsla(0.0, 0.0, 0.0, 0.10))
            .overflow_hidden()
            .flex()
            .flex_col()
            // macOS titlebar
            .child(
                view()
                    .h(px(if large { 32.0 } else { 24.0 }))
                    .px(px(10.0))
                    .bg(hsla(0.60, 0.10, 0.95, 1.0))
                    .border_b_1()
                    .border_color(hsla(0.0, 0.0, 0.0, 0.07))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        view()
                            .flex()
                            .flex_row()
                            .gap(px(5.0))
                            .child(view().w(px(8.0)).h(px(8.0)).rounded(px(RADIUS_PILL)).bg(hsla(0.01, 0.88, 0.65, 1.0)))
                            .child(view().w(px(8.0)).h(px(8.0)).rounded(px(RADIUS_PILL)).bg(hsla(0.11, 0.92, 0.56, 1.0)))
                            .child(view().w(px(8.0)).h(px(8.0)).rounded(px(RADIUS_PILL)).bg(hsla(0.36, 0.70, 0.48, 1.0))),
                    )
                    .child(
                        view()
                            .px(px(8.0))
                            .py(px(2.0))
                            .rounded(px(5.0))
                            .bg(hsla(0.0, 0.0, 1.0, 0.95))
                            .child(
                                text("Appeal Form · City Portal")
                                    .text_size(px(if large { 11.0 } else { 9.5 }))
                                    .text_color(hsla(0.60, 0.12, 0.30, 1.0)),
                            ),
                    ),
            )
            // Browser URL bar
            .child(
                view()
                    .h(px(if large { 30.0 } else { 22.0 }))
                    .px(px(8.0))
                    .bg(hsla(0.0, 0.0, 0.98, 1.0))
                    .border_b_1()
                    .border_color(hsla(0.0, 0.0, 0.0, 0.06))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .child(aui_icon_colored(AuiIcon::ChevronLeft, 11.0, hsla(0.60, 0.10, 0.55, 1.0)))
                    .child(aui_icon_colored(AuiIcon::ChevronRight, 11.0, hsla(0.60, 0.10, 0.55, 1.0)))
                    .child(
                        view()
                            .flex_1()
                            .px(px(7.0))
                            .py(px(2.0))
                            .rounded(px(4.0))
                            .bg(hsla(0.60, 0.10, 0.94, 1.0))
                            .child(
                                text(u)
                                    .text_size(px(if large { 11.0 } else { 9.5 }))
                                    .text_color(hsla(0.60, 0.10, 0.40, 1.0)),
                            ),
                    ),
            )
            .child(rows)
    };

    // Resting card
    let resting = view()
        .relative()
        .w_full()
        .h(px(212.0))
        .rounded(px(RADIUS_CARD))
        .overflow_hidden()
        .border_1()
        .cursor(Cursor::Pointer)
        .on_mouse_enter(move |_: &MouseEvent| card_hov.set(true))
        .on_mouse_leave(move |_: &MouseEvent| card_hov.set(false))
        .on_press(move || {
            if mode.get_untracked() == AgentScreenMode::Working {
                modal_open.set(true);
            }
        })
        .style_with(move |s| {
            let p = _aui_pal.get();
            s.bg(hsla(0.62, 0.16, 0.13, 1.0))
                .border_color(p.card_ring)
                .shadow(p.shadow_card())
        })
        // Loading state
        .child(when(
            move || mode.get() == AgentScreenMode::Loading,
            move || {
                view()
                    .w_full()
                    .h_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(10.0))
                    .child(aui_progress_ring(
                        26.0,
                        2.0,
                        hsla(0.0, 0.0, 1.0, 0.18),
                        hsla(0.0, 0.0, 1.0, 0.95),
                        true,
                        0.30,
                    ))
                    .child(
                        text("Connecting to agent's screen")
                            .text_size(px(12.0))
                            .text_color(hsla(0.0, 0.0, 1.0, 0.72)),
                    )
            },
        ))
        // Working state
        .child(when(
            move || mode.get() == AgentScreenMode::Working,
            move || {
                view()
                    .relative()
                    .w_full()
                    .h_full()
                    .p(px(10.0))
                    .child(faux_window(url.clone(), false))
                    // Drifting macOS cursor
                    .child(
                        view()
                            .absolute()
                            .top(px(0.0))
                            .left(px(0.0))
                            .pointer_events(PointerEvents::None)
                            .bind_translate_x(&cx)
                            .bind_translate_y(&cy)
                            .child(aui_icon_colored(
                                AuiIcon::CursorPointer,
                                20.0,
                                hsla(0.62, 0.16, 0.10, 1.0),
                            )),
                    )
                    // Persistent REC floating pill when recording outside modal
                    .child(when(
                        move || recording.get(),
                        move || {
                            view()
                                .absolute()
                                .top(px(16.0))
                                .right(px(16.0))
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(RADIUS_PILL))
                                .bg(hsla(0.01, 0.80, 0.48, 0.95))
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(5.0))
                                .child(aui_pulse_dot(6.0, || hsla(0.0, 0.0, 1.0, 1.0)))
                                .child(
                                    text(move || format!("REC {}", fmt_time()))
                                        .text_size(px(10.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(hsla(0.0, 0.0, 1.0, 1.0)),
                                )
                        },
                    ))
                    // Hover Open pill
                    .child(when(
                        move || card_hov.get(),
                        move || {
                            view()
                                .absolute()
                                .bottom(px(16.0))
                                .right(px(16.0))
                                .child(aui_pop_in(
                                    0.0,
                                    aui_button_with_icon(
                                        Some(AuiIcon::Expand),
                                        "Open",
                                        AuiButtonVariant::Primary,
                                        AuiButtonSize::Sm,
                                        dark,
                                        move || modal_open.set(true),
                                    ),
                                ))
                        },
                    ))
            },
        ));

    // Fullscreen modal overlay with native `.backdrop_blur(2px)`, exit presence & Teach a task REC bar
    let modal = aui_presence(
        move || modal_open.get(),
        175,
        move |visible| {
            let u = url_modal.clone();
            let an = agent_name.clone();
            overlay()
                .inset_0()
                .child(aui_scrim_presence(
                    visible,
                    view()
                        .w_full()
                        .h_full()
                        .backdrop_blur(px(2.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .style_with(move |s| s.bg(_aui_pal.get().scrim))
                        .child(aui_pop_presence(
                            visible,
                            view()
                                .w(px(760.0))
                                .h(px(520.0))
                                .rounded(px(RADIUS_MODAL))
                                .overflow_hidden()
                                .border_1()
                                .flex()
                                .flex_col()
                                .style_with(move |s| {
                                    let p = _aui_pal.get();
                                    s.bg(p.surface)
                                        .border_color(p.overlay_ring)
                                        .shadow(p.shadow_overlay())
                                })
                                .child(
                                    view()
                                        .h(px(46.0))
                                        .px(px(14.0))
                                        .border_b_1()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .style_with(move |s| {
                                            s.border_color(_aui_pal.get().line)
                                        })
                                        .child(
                                            view()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(8.0))
                                                .child(aui_pulse_dot(7.0, move || {
                                                    _aui_pal.get().success
                                                }))
                                                .child(
                                                    text(format!("{} · Live session", an))
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .style_with(move |s| {
                                                            s.text_color(
                                                                _aui_pal.get()
                                                                    .ink,
                                                            )
                                                        }),
                                                ),
                                        )
                                        .child(
                                            view()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(8.0))
                                                .child(dynamic(move || {
                                                    if recording.get() {
                                                        aui_button_with_icon(
                                                            Some(AuiIcon::RecordDot),
                                                            format!("Stop {}", fmt_time()),
                                                            AuiButtonVariant::Danger,
                                                            AuiButtonSize::Sm,
                                                            dark,
                                                            move || {
                                                                recording.set(false);
                                                                rec_secs.set(0);
                                                            },
                                                        )
                                                    } else {
                                                        aui_button_with_icon(
                                                            Some(AuiIcon::RecordDot),
                                                            "Teach a task",
                                                            AuiButtonVariant::Secondary,
                                                            AuiButtonSize::Sm,
                                                            dark,
                                                            move || {
                                                                rec_secs.set(0);
                                                                recording.set(true);
                                                            },
                                                        )
                                                    }
                                                }))
                                                .child(aui_button_with_icon(
                                                    Some(AuiIcon::Collapse),
                                                    "Minimize",
                                                    AuiButtonVariant::Ghost,
                                                    AuiButtonSize::Sm,
                                                    dark,
                                                    move || modal_open.set(false),
                                                )),
                                        ),
                                )
                                .child(
                                    view()
                                        .flex_1()
                                        .min_h(px(0.0))
                                        .p(px(14.0))
                                        .bg(hsla(0.62, 0.16, 0.13, 1.0))
                                        .child(faux_window(u, true)),
                                ),
                        )),
                ))
                .into_element()
        },
    );

    aui_fade_up(0.0, view().w_full().child(resting).child(modal))
}
