//! Track B Primitive: `AuiCitationInspector` — Source provenance card highlighting
//! matched spans (`accent_tint`), 3-bar relevance meter, document badge, and open link callback.

use std::rc::Rc;

use nsh_core::prelude::*;

use crate::{
    atoms::{AuiButtonSize, AuiButtonVariant},
    controls::basic::{AuiBadge, AuiButton},
    icons::AuiIcon,
    motion::{aui_fade_up, aui_pop_in},
    theme::{AuiTone, RADIUS_CHIP, aui_surface_card, use_aui_theme},
};

#[derive(Clone, Debug)]
pub struct AuiCitationMatch {
    pub id: String,
    pub document: String,
    pub section: String,
    pub before: String,
    pub highlight: String,
    pub after: String,
    pub relevance_bars: u8, // 1..=3
    pub url: String,
}

impl AuiCitationMatch {
    pub fn new(
        id: impl Into<String>,
        document: impl Into<String>,
        highlight: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            document: document.into(),
            section: "Section 1".to_string(),
            before: String::new(),
            highlight: highlight.into(),
            after: String::new(),
            relevance_bars: 3,
            url: String::new(),
        }
    }

    pub fn context(
        mut self,
        section: impl Into<String>,
        before: impl Into<String>,
        after: impl Into<String>,
    ) -> Self {
        self.section = section.into();
        self.before = before.into();
        self.after = after.into();
        self
    }

    pub fn relevance(mut self, bars: u8) -> Self {
        self.relevance_bars = bars.clamp(1, 3);
        self
    }

    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }
}

pub struct AuiCitationInspector {
    citation: AuiCitationMatch,
    on_open_source: Option<Rc<dyn Fn(String)>>,
}

impl AuiCitationInspector {
    pub fn new(citation: AuiCitationMatch) -> Self {
        Self {
            citation,
            on_open_source: None,
        }
    }

    pub fn on_open_source(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_open_source = Some(Rc::new(f));
        self
    }
}

impl IntoElement for AuiCitationInspector {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let c = self.citation;
        let on_open = self.on_open_source;
        let url_cb = c.url.clone();

        let mut meter = view().flex().flex_row().items_end().gap(px(2.0));
        for i in 0..3u8 {
            let h = 5.0 + (i as f32) * 3.0;
            let lit = i < c.relevance_bars;
            meter = meter.child(aui_pop_in(
                (i as f32) * 45.0,
                view()
                    .w(px(3.0))
                    .h(px(h))
                    .rounded(px(1.5))
                    .style_with(move |s| {
                        let p = ctx.palette();
                        s.bg(if lit { p.accent } else { p.line_strong })
                    }),
            ));
        }

        let mut excerpt = view().w_full().flex().flex_col().gap(px(6.0));
        if !c.before.is_empty() {
            excerpt = excerpt.child(
                text(c.before)
                    .text_size(px(12.5))
                    .style_with(move |s| s.text_color(ctx.palette().ink_3)),
            );
        }
        excerpt = excerpt.child(
            view()
                .w_full()
                .px(px(9.0))
                .py(px(6.0))
                .rounded(px(RADIUS_CHIP))
                .style_with(move |s| s.bg(ctx.palette().accent_tint))
                .child(
                    text(c.highlight)
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(move |s| s.text_color(ctx.palette().ink)),
                ),
        );
        if !c.after.is_empty() {
            excerpt = excerpt.child(
                text(c.after)
                    .text_size(px(12.5))
                    .style_with(move |s| s.text_color(ctx.palette().ink_3)),
            );
        }

        aui_fade_up(
            0.0,
            aui_surface_card()
                .w_full()
                .flex()
                .flex_col()
                .child(
                    view()
                        .w_full()
                        .px(px(12.0))
                        .py(px(9.0))
                        .border_b_1()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .style_with(move |s| s.border_color(ctx.palette().line))
                        .child(
                            view()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .child(AuiBadge::new(c.document).tone(AuiTone::Neutral))
                                .child(
                                    text(c.section)
                                        .text_size(px(12.0))
                                        .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                                ),
                        )
                        .child(meter),
                )
                .child(view().w_full().p(px(12.0)).child(excerpt))
                .child(
                    view()
                        .w_full()
                        .px(px(12.0))
                        .py(px(8.0))
                        .border_t_1()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .style_with(move |s| {
                            let p = ctx.palette();
                            s.bg(p.inset).border_color(p.line)
                        })
                        .child(
                            text(if c.url.is_empty() {
                                "Local index".to_string()
                            } else {
                                c.url
                            })
                            .text_size(px(11.5))
                            .font_family("JetBrains Mono, ui-monospace, monospace")
                            .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                        )
                        .child(
                            AuiButton::new("Open source")
                                .icon(AuiIcon::ExternalLink)
                                .variant(AuiButtonVariant::Secondary)
                                .size(AuiButtonSize::Xs)
                                .on_press(move || {
                                    if let Some(cb) = &on_open {
                                        cb(url_cb.clone());
                                    }
                                }),
                        ),
                ),
        )
        .into_element()
    }
}
