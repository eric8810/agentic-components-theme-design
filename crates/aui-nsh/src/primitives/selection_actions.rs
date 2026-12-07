//! `SelectionActions` — Inline highlighted passage with floating anchored action bar
//! (`Explain`, `Improve`, expandable `Shorten`/`Tone`/`Grammar`, custom `Describe edits…`
//! input), shimmering thinking transition, live word-by-word rewrite, and `Keep`/`Discard`/Retry.

use nsh_core::{element::input, prelude::*};

use crate::{
    atoms::{AuiButtonSize, AuiButtonVariant, aui_button_with_icon, aui_icon_button},
    icons::{AuiIcon, aui_chevron_animated, aui_icon_reactive},
    motion::*,
    theme::*,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RewriteMode {
    Idle,
    Thinking,
    Streaming,
    Result,
}

const LEAD: &str = "Pistachio holds the top slot all weekend. ";
const ORIGINAL: &str =
    "Churn it first thing Saturday so the batch has time to firm up before the afternoon rush.";

fn rewrite_for(action: &str) -> &'static str {
    match action {
        "Shorten" => "Churn pistachio early Saturday so it firms before the afternoon rush.",
        "Change tone" => "Kick off Saturday with pistachio — it'll set nicely before the afternoon crowd.",
        "Fix grammar" => "Churn pistachio first thing on Saturday so the batch firms up before the afternoon rush.",
        "Explain" => "Pistachio leads weekend volume; churning early gives it 4+ hours to reach scoopable firmness.",
        _ => "Churn pistachio first thing Saturday so the batch has time to fully firm before the afternoon rush.",
    }
}

/// Render `SelectionActions` matching `SelectionActions.vue` 1:1.
pub fn selection_actions(dark: Signal<bool>) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let clock = use_aui_clock();
    let bar_shown = signal(clock.is_instant());
    let mode = signal(RewriteMode::Idle);
    let action_name = signal("Improve".to_string());
    let more_open = signal(false);
    let custom_prompt = signal(String::new());
    let kept_text = signal(ORIGINAL.to_string());
    let stream_words = signal(0usize);
    let stream_timer = stored(None::<Spawned<()>>);
    let think_timer = stored(None::<Spawned<()>>);

    if !clock.is_instant() {
        let _ = aui_after(260, move || bar_shown.set(true));
    }

    let cancel_timers = move || {
        if let Some(t) = think_timer.replace(None) {
            t.cancel();
        }
        if let Some(t) = stream_timer.replace(None) {
            t.cancel();
        }
    };

    let run_action = move |next_action: String| {
        cancel_timers();
        action_name.set(next_action.clone());
        more_open.set(false);
        let target = rewrite_for(&next_action);
        let total = target.split_whitespace().count().max(1);

        if clock.is_instant() {
            stream_words.set(total);
            mode.set(RewriteMode::Result);
            return;
        }

        mode.set(RewriteMode::Thinking);
        let t = aui_after(650, move || {
            mode.set(RewriteMode::Streaming);
            stream_words.set(0);
            let iv = aui_every(42, move || {
                let next = stream_words.get_untracked() + 1;
                if next >= total {
                    stream_words.set(total);
                    mode.set(RewriteMode::Result);
                    if let Some(st) = stream_timer.replace(None) {
                        st.cancel();
                    }
                } else {
                    stream_words.set(next);
                }
            });
            stream_timer.replace(iv);
        });
        think_timer.replace(t);
    };

    // Passage card with highlighted selection span
    let passage = aui_card_box(dark)
        .w_full()
        .p(px(14.0))
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            text(LEAD)
                .text_size(px(13.5))
                .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
        )
        .child(
            view()
                .px(px(8.0))
                .py(px(6.0))
                .rounded(px(RADIUS_CHIP))
                .transition_colors()
                .duration(DUR_NORMAL_MS)
                .style_with(move |s| {
                    let p = _aui_pal.get();
                    let m = mode.get();
                    s.bg(match m {
                        RewriteMode::Result => p.success_tint,
                        _ => p.accent_tint,
                    })
                })
                .child(
                    text(move || {
                        let m = mode.get();
                        match m {
                            RewriteMode::Idle | RewriteMode::Thinking => kept_text.get(),
                            RewriteMode::Streaming => {
                                let target = rewrite_for(&action_name.get());
                                slice_words(target, stream_words.get())
                            }
                            RewriteMode::Result => rewrite_for(&action_name.get()).to_string(),
                        }
                    })
                    .text_size(px(13.5))
                    .style_with(move |s| s.text_color(_aui_pal.get().ink)),
                ),
        );

    // Floating Selection Bar
    let action_bar = when(
        move || bar_shown.get(),
        move || {
            aui_pop_in(
                0.0,
                view()
                    .mt(px(8.0))
                    .p(px(5.0))
                    .rounded(px(RADIUS_WINDOW))
                    .border_1()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(4.0))
                    .style_with(move |s| {
                        let p = _aui_pal.get();
                        s.bg(p.surface)
                            .border_color(p.overlay_ring)
                            .shadow(p.shadow_overlay())
                    })
                    // Idle mode actions
                    .child(when(
                        move || mode.get() == RewriteMode::Idle,
                        move || {
                            view()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .items_center()
                                .gap(px(4.0))
                                .child(pill_action(AuiIcon::Explain, "Explain", dark, move || {
                                    run_action("Explain".to_string());
                                }))
                                .child(pill_action(
                                    AuiIcon::SparkleSoft,
                                    "Improve",
                                    dark,
                                    move || {
                                        run_action("Improve".to_string());
                                    },
                                ))
                                .child(when(
                                    move || more_open.get(),
                                    move || {
                                        view()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(4.0))
                                            .child(pill_action(
                                                AuiIcon::Shorten,
                                                "Shorten",
                                                dark,
                                                move || run_action("Shorten".to_string()),
                                            ))
                                            .child(pill_action(
                                                AuiIcon::Tone,
                                                "Tone",
                                                dark,
                                                move || run_action("Change tone".to_string()),
                                            ))
                                            .child(pill_action(
                                                AuiIcon::Grammar,
                                                "Grammar",
                                                dark,
                                                move || run_action("Fix grammar".to_string()),
                                            ))
                                    },
                                ))
                                .child(
                                    view()
                                        .w(px(26.0))
                                        .h(px(26.0))
                                        .rounded(px(RADIUS_CHIP))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor(Cursor::Pointer)
                                        .on_press(move || {
                                            more_open.set(!more_open.get_untracked())
                                        })
                                        .child(aui_chevron_animated(
                                            AuiIcon::ChevronRight,
                                            13.0,
                                            move || more_open.get(),
                                            180.0,
                                            move || _aui_pal.get().ink_3,
                                        )),
                                )
                                .child(
                                    view()
                                        .w(px(1.0))
                                        .h(px(16.0))
                                        .mx(px(2.0))
                                        .style_with(move |s| {
                                            s.bg(_aui_pal.get().line)
                                        }),
                                )
                                .child(
                                    input()
                                        .w(px(144.0))
                                        .h(px(26.0))
                                        .px(px(8.0))
                                        .text_size(px(12.5))
                                        .placeholder("Describe edits…")
                                        .value(move || custom_prompt.get())
                                        .on_change(move |v: &str| {
                                            custom_prompt.set(v.to_string())
                                        })
                                        .on_submit(move |v: &str| {
                                            if !v.trim().is_empty() {
                                                let q = v.trim().to_string();
                                                custom_prompt.set(String::new());
                                                run_action(q);
                                            }
                                        })
                                        .style_with(move |s| {
                                            s.bg(hsla(0.0, 0.0, 0.0, 0.0))
                                                .text_color(_aui_pal.get().ink)
                                        }),
                                )
                                .child(aui_icon_button(
                                    AuiIcon::ArrowUp,
                                    13.0,
                                    26.0,
                                    dark,
                                    move || {
                                        let q = custom_prompt.get_untracked();
                                        let label = if q.trim().is_empty() {
                                            "Improve".to_string()
                                        } else {
                                            custom_prompt.set(String::new());
                                            q
                                        };
                                        run_action(label);
                                    },
                                ))
                        },
                    ))
                    // Thinking / Streaming status mode
                    .child(when(
                        move || {
                            matches!(mode.get(), RewriteMode::Thinking | RewriteMode::Streaming)
                        },
                        move || {
                            view()
                                .px(px(8.0))
                                .h(px(28.0))
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .child(aui_pixel_wavefront(
                                    &PIXEL_DOTS_DELAYS_MS,
                                    3,
                                    3.5,
                                    2.5,
                                    move || _aui_pal.get().accent,
                                ))
                                .child(aui_shimmer_text(
                                    move || format!("{}…", action_name.get()),
                                    || true,
                                    12.5,
                                    FontWeight::MEDIUM,
                                    dark,
                                ))
                                .child(aui_icon_button(
                                    AuiIcon::Close,
                                    12.0,
                                    24.0,
                                    dark,
                                    move || {
                                        cancel_timers();
                                        mode.set(RewriteMode::Idle);
                                    },
                                ))
                        },
                    ))
                    // Result Keep / Discard / Retry mode
                    .child(when(
                        move || mode.get() == RewriteMode::Result,
                        move || {
                            view()
                                .px(px(4.0))
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                .child(aui_button_with_icon(
                                    Some(AuiIcon::Check),
                                    "Keep",
                                    AuiButtonVariant::Primary,
                                    AuiButtonSize::Sm,
                                    dark,
                                    move || {
                                        kept_text
                                            .set(rewrite_for(&action_name.get_untracked()).to_string());
                                        mode.set(RewriteMode::Idle);
                                    },
                                ))
                                .child(aui_button_with_icon(
                                    Some(AuiIcon::Close),
                                    "Discard",
                                    AuiButtonVariant::Secondary,
                                    AuiButtonSize::Sm,
                                    dark,
                                    move || {
                                        mode.set(RewriteMode::Idle);
                                    },
                                ))
                                .child(aui_icon_button(
                                    AuiIcon::Refresh,
                                    13.5,
                                    27.0,
                                    dark,
                                    move || {
                                        run_action(action_name.get_untracked());
                                    },
                                ))
                        },
                    )),
            )
        },
    );

    aui_fade_up(
        0.0,
        view()
            .w_full()
            .flex()
            .flex_col()
            .items_start()
            .child(passage)
            .child(action_bar),
    )
}

fn pill_action(
    icon: AuiIcon,
    label: &'static str,
    dark: Signal<bool>,
    on_press: impl Fn() + 'static,
) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let hov = signal(false);
    aui_press(
        PRESS_SCALE,
        view()
            .h(px(27.0))
            .px(px(8.0))
            .rounded(px(RADIUS_CONTROL))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(5.0))
            .cursor(Cursor::Pointer)
            .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
            .on_press(on_press)
            .style_with(move |s| {
                let p = _aui_pal.get();
                s.bg(if hov.get() {
                    p.hover
                } else {
                    hsla(0.0, 0.0, 0.0, 0.0)
                })
            })
            .child(aui_icon_reactive(icon, 13.5, move || {
                let p = _aui_pal.get();
                if hov.get() { p.ink } else { p.ink_2 }
            }))
            .child(
                text(label)
                    .text_size(px(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .style_with(move |s| s.text_color(_aui_pal.get().ink)),
            ),
    )
}
