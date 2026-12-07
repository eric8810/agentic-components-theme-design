//! Track B Primitive: `AuiTokenBudgetMeter` — Restrained 4px context-window & cost meter
//! (`<70% ink_3`, `70–90% warning`, `>90% danger`) with hover `AuiTooltip` breakdown.

use nsh_core::prelude::*;

use crate::{
    controls::overlay_ui::AuiTooltip,
    icons::{AuiIcon, aui_icon_reactive},
    motion::{DUR_MORPH_MS, aui_after, use_aui_clock},
    theme::{RADIUS_PILL, use_aui_theme},
};

pub struct AuiTokenBudgetMeter {
    used_tokens: u64,
    max_tokens: u64,
    input_tokens: u64,
    output_tokens: u64,
    cached_tokens: u64,
    cost_usd: f64,
    width: f32,
}

impl AuiTokenBudgetMeter {
    pub fn new(used_tokens: u64, max_tokens: u64) -> Self {
        Self {
            used_tokens,
            max_tokens: max_tokens.max(1),
            input_tokens: (used_tokens * 7) / 10,
            output_tokens: (used_tokens * 3) / 10,
            cached_tokens: 0,
            cost_usd: (used_tokens as f64) * 0.000003,
            width: 220.0,
        }
    }

    pub fn breakdown(mut self, input: u64, output: u64, cached: u64, cost_usd: f64) -> Self {
        self.input_tokens = input;
        self.output_tokens = output;
        self.cached_tokens = cached;
        self.cost_usd = cost_usd;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

fn fmt_k(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", (n as f64) / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}k", (n as f64) / 1_000.0)
    } else {
        n.to_string()
    }
}

impl IntoElement for AuiTokenBudgetMeter {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let clock = use_aui_clock();
        let ratio = ((self.used_tokens as f32) / (self.max_tokens as f32)).clamp(0.0, 1.0);
        let pct_int = (ratio * 100.0).round() as u32;
        let fill_w = (self.width * ratio).max(if self.used_tokens > 0 { 4.0 } else { 0.0 });
        let grown = signal(clock.is_instant() || reduce_motion());
        if !clock.is_instant() && !reduce_motion() {
            let _ = aui_after(40, move || grown.set(true));
        }

        let danger_pulse = animated_value(1.0);
        if ratio >= 0.90 && !clock.is_instant() && !reduce_motion() {
            let _ = Animation::sequence([
                Animation::timing(&danger_pulse, 0.58, Timing::new(720.0, Easing::EaseInOut)),
                Animation::timing(&danger_pulse, 1.0, Timing::new(720.0, Easing::EaseInOut)),
            ])
            .looped(None)
            .start();
        }

        let tip = format!(
            "In {} · Out {} · Cache {} · ${:.3}",
            fmt_k(self.input_tokens),
            fmt_k(self.output_tokens),
            fmt_k(self.cached_tokens),
            self.cost_usd
        );

        let meter = view()
            .w(px(self.width))
            .flex()
            .flex_col()
            .gap(px(5.0))
            .child(
                view()
                    .w_full()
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
                            .gap(px(5.0))
                            .flex_shrink_0()
                            .child(aui_icon_reactive(AuiIcon::Cpu, 12.0, move || {
                                ctx.palette().ink_3
                            }))
                            .child(
                                text(format!("{} / {}", fmt_k(self.used_tokens), fmt_k(self.max_tokens)))
                                    .text_size(px(11.0))
                                    .font_family("JetBrains Mono, ui-monospace, monospace")
                                    .style_with(move |s| s.text_color(ctx.palette().ink_2)),
                            ),
                    )
                    .child(
                        text(format!("{pct_int}%"))
                            .text_size(px(11.0))
                            .font_weight(FontWeight::MEDIUM)
                            .font_family("JetBrains Mono, ui-monospace, monospace")
                            .flex_shrink_0()
                            .style_with(move |s| {
                                let p = ctx.palette();
                                let col = if ratio >= 0.90 {
                                    p.danger
                                } else if ratio >= 0.70 {
                                    p.warning
                                } else {
                                    p.ink_3
                                };
                                s.text_color(col)
                            }),
                    ),
            )
            .child(
                view()
                    .w_full()
                    .h(px(4.0))
                    .rounded(px(RADIUS_PILL))
                    .overflow_hidden()
                    .style_with(move |s| s.bg(ctx.palette().field))
                    .child(
                        view()
                            .h_full()
                            .rounded(px(RADIUS_PILL))
                            .transition_all()
                            .duration(DUR_MORPH_MS)
                            .bind_opacity(&danger_pulse)
                            .style_with(move |s| {
                                let p = ctx.palette();
                                let col = if ratio >= 0.90 {
                                    p.danger
                                } else if ratio >= 0.70 {
                                    p.warning
                                } else {
                                    p.ink_3
                                };
                                s.w(px(if grown.get() { fill_w } else { 0.0 })).bg(col)
                            }),
                    ),
            );

        AuiTooltip::new(meter, tip).into_element()
    }
}
