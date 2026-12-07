//! `ContextCards` — Retrieved RAG/document context chunk cards with staggered
//! fade-up entrance and 700ms delayed source chip pop-in (`PDF`/`CSV` badges + arrow).

use nsh_core::prelude::*;

use crate::{
    icons::{AuiIcon, aui_icon_reactive},
    motion::*,
    theme::*,
};

#[derive(Clone, Debug)]
pub struct ContextChunk {
    pub title: String,
    pub chars: String,
    pub body: String,
    pub source: String,
    pub badge: String,
    pub danger_tone: bool,
}

#[derive(Clone, Debug)]
pub struct ContextCardsProps {
    pub header: String,
    pub count: String,
    pub chunks: Vec<ContextChunk>,
}

impl Default for ContextCardsProps {
    fn default() -> Self {
        Self {
            header: "All chunks".to_string(),
            count: "32".to_string(),
            chunks: vec![
                ContextChunk {
                    title: "Vendor onboarding rule".to_string(),
                    chars: "290 characters".to_string(),
                    body: "Cold-chain certification must be verified before a new dairy can be added to the reorder workflow.".to_string(),
                    source: "Dairy Onboarding SOP.pdf".to_string(),
                    badge: "PDF".to_string(),
                    danger_tone: true,
                },
                ContextChunk {
                    title: "Seasonal demand row".to_string(),
                    chars: "1,250 characters".to_string(),
                    body: "Q4 velocity table: pistachio +18%, vanilla +6%, rocky road -11%; retire flavors below 40 scoops weekly.".to_string(),
                    source: "Sales Velocity Export.csv".to_string(),
                    badge: "CSV".to_string(),
                    danger_tone: false,
                },
            ],
        }
    }
}

/// Render `ContextCards` matching `ContextCards.vue` 1:1.
pub fn context_cards(props: ContextCardsProps, dark: Signal<bool>) -> View {
    let _aui_pal = crate::theme::aui_palette_handle(dark);
    let clock = use_aui_clock();
    let chips_shown = signal(clock.is_instant());
    if !clock.is_instant() {
        let _ = aui_after(CONTEXT_CHIP_DELAY_MS, move || chips_shown.set(true));
    }

    let mut wrap = view()
        .w_full()
        .max_w(px(384.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(2.0))
                .child(
                    text(props.header)
                        .text_size(px(12.5))
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
                )
                .child(
                    text(props.count)
                        .text_size(px(11.5))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_3)),
                ),
        );

    for (idx, chunk) in props.chunks.into_iter().enumerate() {
        let title = chunk.title;
        let chars = chunk.chars;
        let body = chunk.body;
        let source = chunk.source;
        let badge = chunk.badge;
        let danger_tone = chunk.danger_tone;
        let chip_delay = (idx as f32) * 80.0;

        let card = aui_card_box(dark)
            .w_full()
            .flex()
            .flex_col()
            .child(
                view()
                    .px(px(12.0))
                    .py(px(9.0))
                    .border_b_1()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .style_with(move |s| s.border_color(_aui_pal.get().line))
                    .child(
                        view()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .child(aui_icon_reactive(AuiIcon::AlignLeft, 11.5, move || {
                                _aui_pal.get().ink_3
                            }))
                            .child(
                                text(title)
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .style_with(move |s| {
                                        s.text_color(_aui_pal.get().ink)
                                    }),
                            ),
                    )
                    .child(
                        text(chars)
                            .text_size(px(11.0))
                            .style_with(move |s| {
                                s.text_color(_aui_pal.get().ink_3)
                            }),
                    ),
            )
            .child(
                view().px(px(12.0)).pt(px(10.0)).pb(px(8.0)).child(
                    text(body)
                        .text_size(px(12.5))
                        .style_with(move |s| s.text_color(_aui_pal.get().ink_2)),
                ),
            )
            .child(
                view()
                    .px(px(12.0))
                    .pb(px(10.0))
                    .min_h(px(30.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .child(when(
                        move || chips_shown.get(),
                        move || {
                            let b_str = badge.clone();
                            let s_str = source.clone();
                            aui_pop_in(
                                chip_delay,
                                view()
                                    .h(px(23.0))
                                    .px(px(7.0))
                                    .rounded(px(RADIUS_CHIP))
                                    .border_1()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.0))
                                    .style_with(move |s| {
                                        let p = _aui_pal.get();
                                        s.bg(p.field).border_color(p.line)
                                    })
                                    .child(
                                        view()
                                            .px(px(4.0))
                                            .py(px(1.0))
                                            .rounded(px(4.0))
                                            .style_with(move |s| {
                                                let p = _aui_pal.get();
                                                s.bg(if danger_tone {
                                                    p.danger_tint
                                                } else {
                                                    p.success_tint
                                                })
                                            })
                                            .child(
                                                text(b_str)
                                                    .text_size(px(9.5))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .style_with(move |s| {
                                                        let p = _aui_pal.get();
                                                        s.text_color(if danger_tone {
                                                            p.danger
                                                        } else {
                                                            p.success
                                                        })
                                                    }),
                                            ),
                                    )
                                    .child(
                                        text(s_str)
                                            .text_size(px(11.5))
                                            .font_weight(FontWeight::MEDIUM)
                                            .style_with(move |s| {
                                                s.text_color(_aui_pal.get().ink_2)
                                            }),
                                    )
                                    .child(aui_icon_reactive(
                                        AuiIcon::ArrowUpRight,
                                        10.0,
                                        move || _aui_pal.get().ink_3,
                                    )),
                            )
                        },
                    )),
            );

        wrap = wrap.child(aui_fade_up((idx as f32) * 100.0, card));
    }

    wrap
}
