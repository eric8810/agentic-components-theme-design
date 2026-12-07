//! `StreamingText` — 55ms/word live streaming prose with pulsing caret, inline
//! domain citation pill (`scoopdata.io`), 4 vector action buttons (Copy/Regenerate/
//! ThumbsUp/ThumbsDown), `aui_collapsible` `10 sources` drawer, and staggered `Follow-ups`.

use nsh_core::prelude::*;

use crate::{
    atoms::aui_icon_button,
    icons::{AuiIcon, aui_chevron_animated, aui_icon_reactive},
    motion::*,
    theme::*,
};

#[derive(Clone, Debug)]
pub struct StreamingSource {
    pub name: String,
    pub domain: String,
    pub badge_letter: String,
    pub badge_color: Hsla,
}

#[derive(Clone, Debug)]
pub struct StreamingTextProps {
    pub before_cite: String,
    pub after_cite: String,
    pub cite_domain: Option<String>,
    pub sources: Vec<StreamingSource>,
    pub sources_label: String,
    pub follow_ups: Vec<String>,
    pub start_delay_ms: u64,
}

impl Default for StreamingTextProps {
    fn default() -> Self {
        Self {
            before_cite: "Pistachio is your fastest-growing flavor — sales are up 23% this month and margins beat vanilla by 8 points.".to_string(),
            after_cite: "Stone-fruit flavors are trending in the same range.".to_string(),
            cite_domain: Some("scoopdata.io".to_string()),
            sources: vec![
                StreamingSource {
                    name: "Scoop Data".to_string(),
                    domain: "scoopdata.io".to_string(),
                    badge_letter: "S".to_string(),
                    badge_color: hsla(0.45, 0.60, 0.34, 1.0),
                },
                StreamingSource {
                    name: "Trends Index".to_string(),
                    domain: "trends.google.com".to_string(),
                    badge_letter: "T".to_string(),
                    badge_color: hsla(0.60, 0.80, 0.55, 1.0),
                },
                StreamingSource {
                    name: "Market Basket".to_string(),
                    domain: "marketbasket.io".to_string(),
                    badge_letter: "M".to_string(),
                    badge_color: hsla(0.06, 0.80, 0.52, 1.0),
                },
            ],
            sources_label: "10 sources".to_string(),
            follow_ups: vec![
                "Which flavors sell best in winter".to_string(),
                "Compare gelato and soft serve margins".to_string(),
            ],
            start_delay_ms: 0,
        }
    }
}

/// Render `StreamingText` with real word-by-word streaming, action row, sources drawer, and follow-up chips.
pub fn streaming_text(
    props: StreamingTextProps,
    dark: Signal<bool>,
    on_follow_up: Option<Box<dyn Fn(String) + 'static>>,
) -> View {
    streaming_text_with_done(props, dark, on_follow_up, None)
}

/// Render `StreamingText` with an additional `on_done` callback fired once word streaming completes
/// (used by choreographed turns such as `WorkloadAnswer` to reveal `InsightCards` after prose settles).
pub fn streaming_text_with_done(
    props: StreamingTextProps,
    dark: Signal<bool>,
    on_follow_up: Option<Box<dyn Fn(String) + 'static>>,
    on_done: Option<Box<dyn Fn() + 'static>>,
) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let full_prose = if props.after_cite.is_empty() {
        props.before_cite.clone()
    } else {
        format!("{} {}", props.before_cite, props.after_cite)
    };
    let before_words = props.before_cite.split_whitespace().count();
    let total_words = full_prose.split_whitespace().count().max(1);

    let clock = use_aui_clock();
    let shown_words = signal(if clock.is_instant() { total_words } else { 0usize });
    let done = signal(clock.is_instant());
    let sources_open = signal(false);
    let copied = signal(false);
    let thumb = signal(0i8); // 0 = none, 1 = up, -1 = down
    let timer_slot = stored(None::<Spawned<()>>);
    let done_cb = stored(on_done);
    let done_fired = stored(false);

    let fire_done = move || {
        if !done_fired.replace(true) {
            done_cb.with(|cb| {
                if let Some(f) = cb {
                    f();
                }
            });
        }
    };

    let start_stream = move |delay_ms: u64| {
        if let Some(t) = timer_slot.replace(None) {
            t.cancel();
        }
        if clock.is_instant() {
            shown_words.set(total_words);
            done.set(true);
            fire_done();
            return;
        }
        shown_words.set(0);
        done.set(false);
        let begin = move || {
            let iv = aui_every(STREAM_WORD_REVEAL_MS, move || {
                let next = shown_words.get_untracked() + 1;
                if next >= total_words {
                    shown_words.set(total_words);
                    done.set(true);
                    if let Some(t) = timer_slot.replace(None) {
                        t.cancel();
                    }
                    fire_done();
                } else {
                    shown_words.set(next);
                }
            });
            timer_slot.replace(iv);
        };
        if delay_ms == 0 {
            begin();
        } else {
            let _ = aui_after(delay_ms, begin);
        }
    };

    start_stream(props.start_delay_ms);

    let before_text = props.before_cite.clone();
    let has_cite = props.cite_domain.is_some();
    let cite_str = props.cite_domain.clone().unwrap_or_default();
    let has_after = !props.after_cite.is_empty();
    let after_for_view = props.after_cite.clone();
    let cite_badge_color = props
        .sources
        .first()
        .map(|s| s.badge_color)
        .unwrap_or_else(|| hsla(0.45, 0.60, 0.34, 1.0));
    let copy_plain = full_prose.clone();

    let mut caret = view()
        .w(px(2.0))
        .h(px(14.0))
        .rounded(px(1.0))
        .style_with(move |s| s.bg(_aui_pal.get().ink_2));
    if !clock.is_instant() && !reduce_motion() {
        caret = caret.animation(
            KeyframeAnimation::new(Keyframes::Pulse).duration(DUR_CARET_BLINK_MS),
        );
    }

    let prose = view()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(5.0))
        .child(
            text(move || {
                let w = shown_words.get();
                slice_words(&before_text, w.min(before_words))
            })
            .text_size(px(13.5))
            .style_with(move |s| s.text_color(_aui_pal.get().ink)),
        )
        .child(when(
            move || has_cite && shown_words.get() >= before_words,
            move || {
                let cite = cite_str.clone();
                aui_pop_in(
                    0.0,
                    view()
                        .h(px(21.0))
                        .px(px(6.0))
                        .rounded(px(RADIUS_CHIP))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(5.0))
                        .border_1()
                        .style_with(move |s| {
                            let p = _aui_pal.get();
                            s.bg(p.field).border_color(p.line)
                        })
                        .child(
                            view()
                                .w(px(12.0))
                                .h(px(12.0))
                                .rounded(px(3.0))
                                .bg(cite_badge_color),
                        )
                        .child(
                            text(cite)
                                .text_size(px(11.5))
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(move |s| {
                                    s.text_color(_aui_pal.get().ink_2)
                                }),
                        ),
                )
            },
        ))
        .child(when(
            move || has_after && shown_words.get() > before_words,
            move || {
                let after = after_for_view.clone();
                text(move || {
                    let extra = shown_words.get().saturating_sub(before_words);
                    slice_words(&after, extra)
                })
                .text_size(px(13.5))
                .style_with(move |s| s.text_color(_aui_pal.get().ink))
            },
        ))
        .child(when(move || !done.get(), move || caret.clone()));

    // Action bar (Copy, Regenerate, ThumbsUp, ThumbsDown + Sources toggle)
    let sources_label = props.sources_label.clone();
    let has_sources = !props.sources.is_empty();
    let sources_preview = props.sources.clone();

    let actions = when(
        move || done.get(),
        move || {
            let copy_str = copy_plain.clone();
            let sources_lbl = sources_label.clone();
            let dots = sources_preview.clone();
            aui_fade_up(
                0.0,
                view()
                    .pt(px(8.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        view()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(2.0))
                            .child(
                                aui_press(
                                    PRESS_SCALE_ICON,
                                    view()
                                        .w(px(28.0))
                                        .h(px(28.0))
                                        .rounded(px(RADIUS_CONTROL))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor(Cursor::Pointer)
                                        .transition_colors()
                                        .duration(DUR_INSTANT_MS)
                                        .on_press(move || {
                                            let _ = set_clipboard(copy_str.clone());
                                            copied.set(true);
                                            let _ = aui_after(1400, move || copied.set(false));
                                        })
                                        .child(when(
                                            move || copied.get(),
                                            move || {
                                                aui_pop_in(
                                                    0.0,
                                                    aui_icon_reactive(AuiIcon::Check, 14.0, move || {
                                                        _aui_pal.get().success
                                                    }),
                                                )
                                            },
                                        ))
                                        .child(when(
                                            move || !copied.get(),
                                            move || {
                                                aui_icon_reactive(AuiIcon::Copy, 14.0, move || {
                                                    _aui_pal.get().ink_3
                                                })
                                            },
                                        )),
                                ),
                            )
                            .child(aui_icon_button(AuiIcon::Refresh, 14.0, 28.0, dark, move || {
                                start_stream(0);
                            }))
                            .child(
                                aui_press(
                                    PRESS_SCALE_ICON,
                                    view()
                                        .w(px(28.0))
                                        .h(px(28.0))
                                        .rounded(px(RADIUS_CONTROL))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor(Cursor::Pointer)
                                        .transition_colors()
                                        .duration(DUR_INSTANT_MS)
                                        .on_press(move || {
                                            thumb.set(if thumb.get_untracked() == 1 { 0 } else { 1 });
                                        })
                                        .style_with(move |s| {
                                            let p = _aui_pal.get();
                                            s.bg(if thumb.get() == 1 {
                                                p.hover
                                            } else {
                                                hsla(0.0, 0.0, 0.0, 0.0)
                                            })
                                        })
                                        .child(aui_icon_reactive(AuiIcon::ThumbsUp, 14.0, move || {
                                            let p = _aui_pal.get();
                                            if thumb.get() == 1 { p.ink } else { p.ink_3 }
                                        })),
                                ),
                            )
                            .child(
                                aui_press(
                                    PRESS_SCALE_ICON,
                                    view()
                                        .w(px(28.0))
                                        .h(px(28.0))
                                        .rounded(px(RADIUS_CONTROL))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor(Cursor::Pointer)
                                        .transition_colors()
                                        .duration(DUR_INSTANT_MS)
                                        .on_press(move || {
                                            thumb.set(if thumb.get_untracked() == -1 { 0 } else { -1 });
                                        })
                                        .style_with(move |s| {
                                            let p = _aui_pal.get();
                                            s.bg(if thumb.get() == -1 {
                                                p.hover
                                            } else {
                                                hsla(0.0, 0.0, 0.0, 0.0)
                                            })
                                        })
                                        .child(aui_icon_reactive(
                                            AuiIcon::ThumbsDown,
                                            14.0,
                                            move || {
                                                let p = _aui_pal.get();
                                                if thumb.get() == -1 { p.ink } else { p.ink_3 }
                                            },
                                        )),
                                ),
                            ),
                    )
                    .child(when(
                        move || has_sources,
                        move || {
                            let mut avatars = view().flex().flex_row().items_center().gap(px(2.0));
                            for src in dots.iter().take(3) {
                                avatars = avatars.child(
                                    view()
                                        .w(px(14.0))
                                        .h(px(14.0))
                                        .rounded(px(4.0))
                                        .bg(src.badge_color)
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(
                                            text(src.badge_letter.clone())
                                                .text_size(px(9.0))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(hsla(0.0, 0.0, 1.0, 1.0)),
                                        ),
                                );
                            }
                            aui_press(
                                PRESS_SCALE,
                                view()
                                    .h(px(26.0))
                                    .px(px(8.0))
                                    .rounded(px(RADIUS_PILL))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.0))
                                    .border_1()
                                    .cursor(Cursor::Pointer)
                                    .transition_colors()
                                    .duration(DUR_INSTANT_MS)
                                    .on_press(move || sources_open.set(!sources_open.get_untracked()))
                                    .style_with(move |s| {
                                        let p = _aui_pal.get();
                                        s.bg(if sources_open.get() { p.hover } else { p.surface })
                                            .border_color(p.line)
                                    })
                                    .child(avatars)
                                    .child(
                                        text(sources_lbl.clone())
                                            .text_size(px(12.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .style_with(move |s| {
                                                s.text_color(_aui_pal.get().ink_2)
                                            }),
                                    )
                                    .child(aui_chevron_animated(
                                        AuiIcon::ChevronDown,
                                        12.0,
                                        move || sources_open.get(),
                                        180.0,
                                        move || _aui_pal.get().ink_3,
                                    )),
                            )
                        },
                    )),
            )
        },
    );

    // Collapsible sources drawer
    let sources_list = props.sources.clone();
    let sources_drawer = aui_collapsible(
        move || sources_open.get(),
        move || {
            let mut list = view()
                .mt(px(8.0))
                .p(px(6.0))
                .rounded(px(RADIUS_CARD))
                .border_1()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .style_with(move |s| {
                    let p = _aui_pal.get();
                    s.bg(p.surface).border_color(p.card_ring)
                });
            for src in &sources_list {
                let name = src.name.clone();
                let domain = src.domain.clone();
                let letter = src.badge_letter.clone();
                let col = src.badge_color;
                let hovered = signal(false);
                list = list.child(
                    view()
                        .px(px(8.0))
                        .py(px(6.0))
                        .rounded(px(RADIUS_CHIP))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .cursor(Cursor::Pointer)
                        .transition_colors()
                        .duration(DUR_INSTANT_MS)
                        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
                        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
                        .style_with(move |s| {
                            let p = _aui_pal.get();
                            s.bg(if hovered.get() {
                                p.hover
                            } else {
                                hsla(0.0, 0.0, 0.0, 0.0)
                            })
                        })
                        .child(
                            view()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    view()
                                        .w(px(18.0))
                                        .h(px(18.0))
                                        .rounded(px(5.0))
                                        .bg(col)
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(
                                            text(letter)
                                                .text_size(px(10.0))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(hsla(0.0, 0.0, 1.0, 1.0)),
                                        ),
                                )
                                .child(
                                    text(name)
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .style_with(move |s| {
                                            s.text_color(_aui_pal.get().ink)
                                        }),
                                )
                                .child(
                                    text(domain)
                                        .text_size(px(12.0))
                                        .style_with(move |s| {
                                            s.text_color(_aui_pal.get().ink_3)
                                        }),
                                ),
                        )
                        .child(aui_icon_reactive(AuiIcon::ArrowUpRight, 12.0, move || {
                            let p = _aui_pal.get();
                            if hovered.get() { p.ink } else { p.ink_3 }
                        })),
                );
            }
            list.into_element()
        },
    );

    // Follow-up chips
    let follow_cb = stored(on_follow_up);
    let has_follow_ups = !props.follow_ups.is_empty();
    let follow_ups = props.follow_ups.clone();
    let follow_up_section = when(
        move || done.get() && has_follow_ups,
        move || {
            let mut col = view().pt(px(12.0)).flex().flex_col().gap(px(6.0)).child(
                text("Follow-ups")
                    .text_size(px(11.5))
                    .font_weight(FontWeight::MEDIUM)
                    .style_with(move |s| s.text_color(_aui_pal.get().ink_3)),
            );
            for (idx, fu) in follow_ups.iter().enumerate() {
                let text_val = fu.clone();
                let click_val = fu.clone();
                let hovered = signal(false);
                let arrow_x = animated_value(0.0);
                effect(move || {
                    let target = if hovered.get() { 3.5 } else { 0.0 };
                    if clock.is_instant() || reduce_motion() {
                        arrow_x.set(target);
                    } else {
                        let _ = arrow_x.spring(target, spring_press());
                    }
                });
                col = col.child(aui_fade_up(
                    (idx as f32) * 70.0,
                    aui_press(
                        PRESS_SCALE_ROW,
                        view()
                            .px(px(10.0))
                            .py(px(7.0))
                            .rounded(px(RADIUS_CONTROL))
                            .border_1()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .cursor(Cursor::Pointer)
                            .transition_colors()
                            .duration(DUR_INSTANT_MS)
                            .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
                            .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
                            .on_press(move || {
                                let v = click_val.clone();
                                follow_cb.with(|cb| {
                                    if let Some(f) = cb {
                                        f(v);
                                    }
                                });
                            })
                            .style_with(move |s| {
                                let p = _aui_pal.get();
                                s.bg(if hovered.get() { p.hover } else { p.surface })
                                    .border_color(if hovered.get() { p.line_strong } else { p.line })
                            })
                            .child(
                                text(text_val)
                                    .text_size(px(12.5))
                                    .style_with(move |s| {
                                        s.text_color(_aui_pal.get().ink)
                                    }),
                            )
                            .child(
                                view().bind_translate_x(&arrow_x).child(aui_icon_reactive(
                                    AuiIcon::ArrowRight,
                                    13.0,
                                    move || {
                                        let p = _aui_pal.get();
                                        if hovered.get() { p.ink } else { p.ink_3 }
                                    },
                                )),
                            ),
                    ),
                ));
            }
            col
        },
    );

    view()
        .flex()
        .flex_col()
        .child(prose)
        .child(actions)
        .child(sources_drawer)
        .child(follow_up_section)
}
