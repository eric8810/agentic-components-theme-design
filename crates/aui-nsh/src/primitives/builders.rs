//! Production v1.0 Fluent Builder APIs for all 15 Agent Primitives.
//!
//! Eliminates `dark: Signal<bool>` threading and `Option<Box<dyn Fn(...)>>` boilerplate,
//! and decouples `AuiDiffTable`, `AuiRecommendationCard`, `AuiSelectionActions`,
//! `AuiInsightCards`, and `AuiRecordsTable` from hardcoded demo content so real apps
//! pass typed domain data & intent callbacks directly.

use std::{collections::HashMap, rc::Rc};

use nsh_core::{
    element::{IntoReactive, Reactive},
    prelude::*,
};

use crate::{
    atoms::{AuiButtonSize, AuiButtonVariant, aui_entity_chip, aui_tag_pill, aui_value_pill},
    controls::basic::{AuiBadge, AuiButton, AuiIconButton},
    icons::{AuiIcon, aui_icon_reactive},
    motion::{
        DUR_FAST_MS, DUR_INSTANT_MS, DUR_NORMAL_MS, PRESS_SCALE_ROW, aui_collapsible, aui_fade_up,
        aui_pop_in, aui_press, use_aui_clock,
    },
    primitives::{
        AgentScreenMode, AgentScreenProps, ApprovalCardProps, ApprovalQuestion, ContextCardsProps,
        ContextChunk, LoadingStateProps, LoadingVariant, PromptBarProps, SidebarNavCallbacks,
        SidebarRecentItem, StreamingSource, StreamingTextProps, TaskRowItem, TaskRowsProps,
        TaskRowsVariant, ThinkingRow, ThinkingStateProps, ThinkingVariant, ToolChipsProps,
        ToolDiffFile, ToolStep, agent_screen, approval_card, context_cards, loading_state,
        prompt_bar, sidebar_nav, streaming_text, task_rows, thinking_state,
        thinking_state_controlled, tool_chips,
    },
    theme::{
        AuiSize, AuiTone, RADIUS_CARD, RADIUS_CHIP, RADIUS_CONTROL, RADIUS_PILL, aui_surface_card,
        tag_hue_for_name, use_aui_theme, with_alpha,
    },
};

// =========================================================================
// 1. Controlled Data-Driven `AuiDiffTable`
// =========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AuiDiffKind {
    Added,
    Removed,
    Unchanged,
}

#[derive(Clone, Debug)]
pub struct AuiDiffRow {
    pub id: String,
    pub title: String,
    pub category: String,
    pub detail: String,
    pub kind: AuiDiffKind,
}

impl AuiDiffRow {
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        category: impl Into<String>,
        detail: impl Into<String>,
        kind: AuiDiffKind,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            category: category.into(),
            detail: detail.into(),
            kind,
        }
    }
}

pub struct AuiDiffTable {
    title: String,
    rows: Vec<AuiDiffRow>,
    on_apply: Option<Rc<dyn Fn(Vec<String>)>>,
}

impl AuiDiffTable {
    pub fn new(title: impl Into<String>, rows: Vec<AuiDiffRow>) -> Self {
        Self {
            title: title.into(),
            rows,
            on_apply: None,
        }
    }

    pub fn on_apply(mut self, f: impl Fn(Vec<String>) + 'static) -> Self {
        self.on_apply = Some(Rc::new(f));
        self
    }
}

impl IntoElement for AuiDiffTable {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let initial: HashMap<String, bool> = self
            .rows
            .iter()
            .filter(|r| r.kind != AuiDiffKind::Unchanged)
            .map(|r| (r.id.clone(), true))
            .collect();
        let included = signal(initial);
        let applied = signal(false);
        let rows = Rc::new(self.rows);
        let on_apply = self.on_apply;

        let selected_ids = move || -> Vec<String> {
            let map = included.get();
            let mut out: Vec<String> = map
                .into_iter()
                .filter_map(|(k, v)| if v { Some(k) } else { None })
                .collect();
            out.sort();
            out
        };

        let mut list = view().w_full().flex().flex_col();
        for row in rows.iter().cloned() {
            let id_toggle = row.id.clone();
            let id_state = row.id.clone();
            let id_check = row.id.clone();
            let kind = row.kind;
            let interactive = kind != AuiDiffKind::Unchanged;

            let mut tr = view()
                .w_full()
                .px(px(12.0))
                .py(px(9.0))
                .border_b_1()
                .transition_colors()
                .duration(DUR_NORMAL_MS)
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .cursor(if interactive {
                    Cursor::Pointer
                } else {
                    Cursor::Default
                })
                .on_press(move || {
                    if !interactive || applied.get_untracked() {
                        return;
                    }
                    let mut m = included.get_untracked();
                    let cur = m.get(&id_toggle).copied().unwrap_or(false);
                    m.insert(id_toggle.clone(), !cur);
                    included.set(m);
                })
                .style_with(move |s| {
                    let p = ctx.palette();
                    let on = included.get().get(&id_state).copied().unwrap_or(false);
                    let bg = match (kind, on) {
                        (AuiDiffKind::Added, true) => p.success_tint,
                        (AuiDiffKind::Removed, true) => p.danger_tint,
                        _ => p.surface,
                    };
                    s.bg(bg).border_color(p.line_soft)
                });

            let mut left = view().flex().flex_row().items_center().gap(px(9.0));
            if interactive {
                left = left.child(
                    view()
                        .w(px(16.0))
                        .h(px(16.0))
                        .rounded(px(4.0))
                        .border_1()
                        .transition_colors()
                        .duration(DUR_FAST_MS)
                        .flex()
                        .items_center()
                        .justify_center()
                        .style_with(move |s| {
                            let p = ctx.palette();
                            let on = included.get().get(&id_check).copied().unwrap_or(false);
                            let fill = if !on {
                                p.surface
                            } else if kind == AuiDiffKind::Added {
                                p.success
                            } else {
                                p.danger
                            };
                            s.bg(fill)
                                .border_color(if on { fill } else { p.line_strong })
                        })
                        .child(aui_icon_reactive(
                            if kind == AuiDiffKind::Added {
                                AuiIcon::Plus
                            } else {
                                AuiIcon::Minus
                            },
                            10.0,
                            move || ctx.palette().on_accent,
                        )),
                );
            } else {
                left = left.child(view().w(px(16.0)));
            }

            left = left
                .child(
                    text(row.title)
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(move |s| s.text_color(ctx.palette().ink)),
                )
                .child(aui_tag_pill(
                    row.category.clone(),
                    tag_hue_for_name(&row.category),
                    ctx.dark,
                ));

            tr = tr.child(left).child(
                text(row.detail)
                    .text_size(px(12.0))
                    .font_family("JetBrains Mono, ui-monospace, monospace")
                    .style_with(move |s| s.text_color(ctx.palette().ink_3)),
            );

            list = list.child(tr);
        }

        let footer = view()
            .w_full()
            .px(px(12.0))
            .py(px(9.0))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .style_with(move |s| s.bg(ctx.palette().inset))
            .child(dynamic(move || {
                let n = selected_ids().len();
                text(format!("{n} changes selected"))
                    .text_size(px(12.0))
                    .style_with(move |s| s.text_color(ctx.palette().ink_3))
            }))
            .child(dynamic(move || {
                if applied.get() {
                    aui_pop_in(
                        0.0,
                        AuiBadge::new("Applied").tone(AuiTone::Success).dot(),
                    )
                    .into_element()
                } else {
                    let n = selected_ids().len();
                    let oa = on_apply.clone();
                    AuiButton::new(format!("Apply {n} changes"))
                        .variant(AuiButtonVariant::Primary)
                        .size(AuiButtonSize::Sm)
                        .disabled(n == 0)
                        .on_press(move || {
                            let ids = selected_ids();
                            applied.set(true);
                            if let Some(cb) = &oa {
                                cb(ids);
                            }
                        })
                        .into_element()
                }
            }));

        aui_fade_up(
            0.0,
            aui_surface_card()
                .w_full()
                .flex()
                .flex_col()
                .child(
                    view()
                        .px(px(12.0))
                        .py(px(10.0))
                        .border_b_1()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .style_with(move |s| s.border_color(ctx.palette().line))
                        .child(
                            text(self.title)
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(move |s| s.text_color(ctx.palette().ink)),
                        )
                        .child(
                            text("Click changed rows to toggle")
                                .text_size(px(11.5))
                                .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                        ),
                )
                .child(list)
                .child(footer),
        )
        .into_element()
    }
}

// =========================================================================
// 2. Controlled Data-Driven `AuiRecommendationCard`
// =========================================================================

#[derive(Clone, Debug)]
pub struct AuiRecommendationOption {
    pub id: String,
    pub title: String,
    pub rationale: String,
    pub confidence_bars: u8, // 0..=3
    pub confidence_label: String,
    pub cta_label: String,
    pub entity_tag: Option<String>,
    pub value_tag: Option<String>,
}

impl AuiRecommendationOption {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            rationale: String::new(),
            confidence_bars: 3,
            confidence_label: "High confidence".to_string(),
            cta_label: "Accept".to_string(),
            entity_tag: None,
            value_tag: None,
        }
    }

    pub fn rationale(mut self, text: impl Into<String>) -> Self {
        self.rationale = text.into();
        self
    }

    pub fn confidence(mut self, bars: u8, label: impl Into<String>) -> Self {
        self.confidence_bars = bars.min(3);
        self.confidence_label = label.into();
        self
    }

    pub fn cta(mut self, label: impl Into<String>) -> Self {
        self.cta_label = label.into();
        self
    }

    pub fn entity(mut self, name: impl Into<String>) -> Self {
        self.entity_tag = Some(name.into());
        self
    }

    pub fn value_pill(mut self, pill: impl Into<String>) -> Self {
        self.value_tag = Some(pill.into());
        self
    }
}

pub struct AuiRecommendationCard {
    heading: String,
    options: Vec<AuiRecommendationOption>,
    on_accept: Option<Rc<dyn Fn(String)>>,
    on_decline: Option<Rc<dyn Fn()>>,
}

impl AuiRecommendationCard {
    pub fn new(heading: impl Into<String>, options: Vec<AuiRecommendationOption>) -> Self {
        Self {
            heading: heading.into(),
            options,
            on_accept: None,
            on_decline: None,
        }
    }

    pub fn on_accept(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_accept = Some(Rc::new(f));
        self
    }

    pub fn on_decline(mut self, f: impl Fn() + 'static) -> Self {
        self.on_decline = Some(Rc::new(f));
        self
    }
}

impl IntoElement for AuiRecommendationCard {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let selected = signal(0usize);
        let alts_open = signal(false);
        let resolved = signal(None::<bool>); // Some(true)=accepted, Some(false)=declined
        let options = Rc::new(self.options);
        let on_accept = self.on_accept;
        let on_decline = self.on_decline;

        let opts_body = options.clone();
        let opts_alts = options.clone();
        let opts_foot = options.clone();

        aui_surface_card()
            .w_full()
            .flex()
            .flex_col()
            .child(
                view()
                    .p(px(14.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        text(self.heading)
                            .text_size(px(14.0))
                            .font_weight(FontWeight::MEDIUM)
                            .style_with(move |s| s.text_color(ctx.palette().ink)),
                    )
                    .child(dynamic(move || {
                        let Some(opt) = opts_body.get(selected.get()) else {
                            return view().into_element();
                        };
                        let mut col = view().flex().flex_col().gap(px(6.0)).child(
                            text(opt.title.clone())
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(move |s| s.text_color(ctx.palette().ink)),
                        );
                        if !opt.rationale.is_empty() {
                            col = col.child(
                                text(opt.rationale.clone())
                                    .text_size(px(12.5))
                                    .style_with(move |s| s.text_color(ctx.palette().ink_2)),
                            );
                        }
                        if opt.entity_tag.is_some() || opt.value_tag.is_some() {
                            let mut pills = view().flex().flex_row().flex_wrap().gap(px(6.0));
                            if let Some(ent) = &opt.entity_tag {
                                pills = pills.child(aui_entity_chip(ent.clone(), None, ctx.dark));
                            }
                            if let Some(vp) = &opt.value_tag {
                                pills = pills.child(aui_value_pill(vp.clone(), ctx.dark));
                            }
                            col = col.child(pills);
                        }
                        aui_fade_up(0.0, col).into_element()
                    })),
            )
            .child(aui_collapsible(
                move || alts_open.get(),
                move || {
                    let mut col = view()
                        .w_full()
                        .px(px(12.0))
                        .pb(px(10.0))
                        .flex()
                        .flex_col()
                        .gap(px(4.0));
                    for (idx, opt) in opts_alts.iter().enumerate() {
                        let title = opt.title.clone();
                        let conf = opt.confidence_label.clone();
                        let row_hov = signal(false);
                        col = col.child(aui_press(
                            PRESS_SCALE_ROW,
                            view()
                                .w_full()
                                .px(px(10.0))
                                .py(px(7.0))
                                .rounded(px(RADIUS_CONTROL))
                                .border_1()
                                .cursor(Cursor::Pointer)
                                .transition_colors()
                                .duration(DUR_INSTANT_MS)
                                .on_mouse_enter(move |_: &MouseEvent| row_hov.set(true))
                                .on_mouse_leave(move |_: &MouseEvent| row_hov.set(false))
                                .on_press(move || {
                                    selected.set(idx);
                                    alts_open.set(false);
                                })
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .style_with(move |s| {
                                    let p = ctx.palette();
                                    let on = selected.get() == idx;
                                    s.bg(if on || row_hov.get() {
                                        p.hover
                                    } else {
                                        p.surface
                                    })
                                    .border_color(if on { p.line_strong } else { p.line })
                                })
                                .child(
                                    text(title)
                                        .text_size(px(12.5))
                                        .style_with(move |s| s.text_color(ctx.palette().ink)),
                                )
                                .child(
                                    text(conf)
                                        .text_size(px(11.5))
                                        .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                                ),
                        ));
                    }
                    col.into_element()
                },
            ))
            .child(
                view()
                    .px(px(12.0))
                    .py(px(9.0))
                    .border_t_1()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .style_with(move |s| {
                        let p = ctx.palette();
                        s.bg(p.inset).border_color(p.line)
                    })
                    .child(dynamic(move || {
                        if opts_foot.len() > 1 && resolved.get().is_none() {
                            AuiButton::new("Alternatives")
                                .variant(AuiButtonVariant::Ghost)
                                .size(AuiButtonSize::Xs)
                                .on_press(move || alts_open.set(!alts_open.get_untracked()))
                                .into_element()
                        } else {
                            view().into_element()
                        }
                    }))
                    .child(dynamic(move || {
                        let oa = on_accept.clone();
                        let od = on_decline.clone();
                        match resolved.get() {
                            Some(true) => aui_pop_in(
                                0.0,
                                AuiBadge::new("Accepted").tone(AuiTone::Success).dot(),
                            )
                            .into_element(),
                            Some(false) => aui_pop_in(
                                0.0,
                                AuiBadge::new("Declined").tone(AuiTone::Neutral),
                            )
                            .into_element(),
                            None => {
                                let opt = options.get(selected.get()).cloned();
                                let cta = opt
                                    .as_ref()
                                    .map(|o| o.cta_label.clone())
                                    .unwrap_or_else(|| "Accept".to_string());
                                let opt_id = opt.map(|o| o.id).unwrap_or_default();
                                view()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(
                                        AuiButton::new("Decline")
                                            .variant(AuiButtonVariant::Ghost)
                                            .size(AuiButtonSize::Sm)
                                            .on_press(move || {
                                                resolved.set(Some(false));
                                                if let Some(cb) = &od {
                                                    cb();
                                                }
                                            }),
                                    )
                                    .child(
                                        AuiButton::new(cta)
                                            .variant(AuiButtonVariant::Accent)
                                            .size(AuiButtonSize::Sm)
                                            .on_press(move || {
                                                resolved.set(Some(true));
                                                if let Some(cb) = &oa {
                                                    cb(opt_id.clone());
                                                }
                                            }),
                                    )
                                    .into_element()
                            }
                        }
                    })),
            )
            .into_element()
    }
}

// =========================================================================
// 3. Controlled Data-Driven `AuiSelectionActions`
// =========================================================================

#[derive(Clone, Debug)]
pub struct AuiRewritePreset {
    pub label: String,
    pub rewritten: String,
    pub icon: Option<AuiIcon>,
}

impl AuiRewritePreset {
    pub fn new(label: impl Into<String>, rewritten: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            rewritten: rewritten.into(),
            icon: None,
        }
    }

    pub fn icon(mut self, icon: AuiIcon) -> Self {
        self.icon = Some(icon);
        self
    }
}

pub struct AuiSelectionActions {
    lead_text: String,
    selected_text: String,
    presets: Vec<AuiRewritePreset>,
    on_keep: Option<Rc<dyn Fn(String)>>,
    on_discard: Option<Rc<dyn Fn()>>,
}

impl AuiSelectionActions {
    pub fn new(
        lead_text: impl Into<String>,
        selected_text: impl Into<String>,
        presets: Vec<AuiRewritePreset>,
    ) -> Self {
        Self {
            lead_text: lead_text.into(),
            selected_text: selected_text.into(),
            presets,
            on_keep: None,
            on_discard: None,
        }
    }

    pub fn on_keep(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_keep = Some(Rc::new(f));
        self
    }

    pub fn on_discard(mut self, f: impl Fn() + 'static) -> Self {
        self.on_discard = Some(Rc::new(f));
        self
    }
}

impl IntoElement for AuiSelectionActions {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let current = signal(self.selected_text.clone());
        let proposed = signal(None::<(String, String)>); // (action, rewritten)
        let lead = self.lead_text;
        let presets = Rc::new(self.presets);
        let on_keep = self.on_keep;
        let on_discard = self.on_discard;

        let mut bar = view()
            .p(px(4.0))
            .rounded(px(RADIUS_PILL))
            .border_1()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(4.0))
            .style_with(move |s| {
                let p = ctx.palette();
                s.bg(p.surface)
                    .border_color(p.overlay_ring)
                    .shadow(p.shadow_raised())
            });

        for preset in presets.iter().cloned() {
            let lbl = preset.label.clone();
            let rew = preset.rewritten.clone();
            let mut btn = AuiButton::new(lbl.clone())
                .variant(AuiButtonVariant::Ghost)
                .size(AuiButtonSize::Xs)
                .on_press(move || proposed.set(Some((lbl.clone(), rew.clone()))));
            if let Some(ic) = preset.icon {
                btn = btn.icon(ic);
            }
            bar = bar.child(btn);
        }

        let passage = aui_surface_card()
            .w_full()
            .p(px(14.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                text(lead)
                    .text_size(px(13.5))
                    .style_with(move |s| s.text_color(ctx.palette().ink_2)),
            )
            .child(dynamic(move || {
                let txt = current.get();
                view()
                    .px(px(8.0))
                    .py(px(5.0))
                    .rounded(px(RADIUS_CHIP))
                    .style_with(move |s| s.bg(ctx.palette().accent_tint))
                    .child(
                        text(txt)
                            .text_size(px(13.5))
                            .style_with(move |s| s.text_color(ctx.palette().ink)),
                    )
            }));

        let proposal_panel = dynamic(move || {
            let Some((act, next_text)) = proposed.get() else {
                return view().into_element();
            };
            let ok = on_keep.clone();
            let od = on_discard.clone();
            let nt_keep = next_text.clone();
            aui_fade_up(
                0.0,
                aui_surface_card()
                    .w_full()
                    .p(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        view()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(AuiBadge::new(act).tone(AuiTone::Accent))
                            .child(
                                AuiIconButton::new(AuiIcon::Close)
                                    .size(AuiSize::Xs)
                                    .on_press(move || proposed.set(None)),
                            ),
                    )
                    .child(
                        text(next_text)
                            .text_size(px(13.0))
                            .style_with(move |s| s.text_color(ctx.palette().ink)),
                    )
                    .child(
                        view()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_end()
                            .gap(px(6.0))
                            .child(
                                AuiButton::new("Discard")
                                    .variant(AuiButtonVariant::Ghost)
                                    .size(AuiButtonSize::Xs)
                                    .on_press(move || {
                                        proposed.set(None);
                                        if let Some(cb) = &od {
                                            cb();
                                        }
                                    }),
                            )
                            .child(
                                AuiButton::new("Keep")
                                    .variant(AuiButtonVariant::Primary)
                                    .size(AuiButtonSize::Xs)
                                    .on_press(move || {
                                        current.set(nt_keep.clone());
                                        proposed.set(None);
                                        if let Some(cb) = &ok {
                                            cb(nt_keep.clone());
                                        }
                                    }),
                            ),
                    ),
            )
            .into_element()
        });

        view()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(passage)
            .child(bar)
            .child(proposal_panel)
            .into_element()
    }
}

// =========================================================================
// 4. Controlled Generic `AuiDataRecordsTable` (Schema-driven table)
// =========================================================================

#[derive(Clone, Debug)]
pub struct AuiTableRow {
    pub id: String,
    pub cells: Vec<String>,
    pub tags: Vec<String>,
    pub category: String,
}

impl AuiTableRow {
    pub fn new(
        id: impl Into<String>,
        cells: Vec<impl Into<String>>,
        category: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            cells: cells.into_iter().map(Into::into).collect(),
            tags: Vec::new(),
            category: category.into(),
        }
    }

    pub fn tags(mut self, tags: Vec<impl Into<String>>) -> Self {
        self.tags = tags.into_iter().map(Into::into).collect();
        self
    }
}

pub struct AuiDataRecordsTable {
    columns: Vec<String>,
    rows: Vec<AuiTableRow>,
    filter: Option<Signal<Option<String>>>,
    on_row_press: Option<Rc<dyn Fn(String)>>,
}

impl AuiDataRecordsTable {
    pub fn new(columns: Vec<impl Into<String>>, rows: Vec<AuiTableRow>) -> Self {
        Self {
            columns: columns.into_iter().map(Into::into).collect(),
            rows,
            filter: None,
            on_row_press: None,
        }
    }

    pub fn filter(mut self, filter: Signal<Option<String>>) -> Self {
        self.filter = Some(filter);
        self
    }

    pub fn on_row_press(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_row_press = Some(Rc::new(f));
        self
    }
}

impl IntoElement for AuiDataRecordsTable {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let cols = Rc::new(self.columns);
        let rows = Rc::new(self.rows);
        let filter = self.filter;
        let on_row = self.on_row_press;

        let mut hdr = view()
            .w_full()
            .px(px(12.0))
            .py(px(8.0))
            .border_b_1()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(12.0))
            .style_with(move |s| {
                let p = ctx.palette();
                s.bg(p.inset).border_color(p.line)
            });

        for c in cols.iter() {
            hdr = hdr.child(
                view().flex_1().min_w(px(0.0)).child(
                    text(c.clone())
                        .text_size(px(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                ),
            );
        }

        let body = dynamic(move || {
            let active_f = filter.map(|f| f.get()).flatten();
            let mut list = view().w_full().flex().flex_col();
            for row in rows.iter() {
                if let Some(ref f) = active_f {
                    if row.category != *f && !row.tags.iter().any(|t| t == f) {
                        continue;
                    }
                }
                let rid = row.id.clone();
                let cb = on_row.clone();
                let hov = signal(false);
                let mut tr = view()
                    .w_full()
                    .px(px(12.0))
                    .py(px(8.0))
                    .border_b_1()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(12.0))
                    .cursor(Cursor::Pointer)
                    .on_mouse_enter(move |_: &MouseEvent| hov.set(true))
                    .on_mouse_leave(move |_: &MouseEvent| hov.set(false))
                    .on_press(move || {
                        if let Some(f) = &cb {
                            f(rid.clone());
                        }
                    })
                    .style_with(move |s| {
                        let p = ctx.palette();
                        s.bg(if hov.get() { p.hover } else { p.surface })
                            .border_color(p.line_soft)
                    });

                for (i, cell) in row.cells.iter().enumerate() {
                    tr = tr.child(
                        view().flex_1().min_w(px(0.0)).child(
                            text(cell.clone())
                                .text_size(px(12.5))
                                .font_weight(if i == 0 {
                                    FontWeight::MEDIUM
                                } else {
                                    FontWeight::NORMAL
                                })
                                .style_with(move |s| {
                                    let p = ctx.palette();
                                    s.text_color(if i == 0 { p.ink } else { p.ink_2 })
                                }),
                        ),
                    );
                }
                list = list.child(tr);
            }
            list
        });

        aui_surface_card()
            .w_full()
            .flex()
            .flex_col()
            .child(hdr)
            .child(scroll().max_h(px(360.0)).child(body))
            .into_element()
    }
}

// =========================================================================
// 5. Context-Aware Fluent Builders for Remaining Core Primitives (Zero `dark`)
// =========================================================================

pub struct AuiLoadingState {
    props: LoadingStateProps,
}

impl AuiLoadingState {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            props: LoadingStateProps {
                label: label.into(),
                ..LoadingStateProps::default()
            },
        }
    }

    pub fn variant(mut self, variant: LoadingVariant) -> Self {
        self.props.variant = variant;
        self
    }

    pub fn show_elapsed(mut self, show: bool) -> Self {
        self.props.show_elapsed = show;
        self
    }
}

impl IntoElement for AuiLoadingState {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        loading_state(self.props, ctx.dark).into_element()
    }
}

pub struct AuiThinkingState {
    props: ThinkingStateProps,
    on_settled: Option<Box<dyn Fn() + 'static>>,
    streaming: Option<Reactive<bool>>,
    open: Option<Reactive<bool>>,
    active_label_reactive: Option<Reactive<String>>,
    done_label_reactive: Option<Reactive<String>>,
    rows_reactive: Option<Rc<dyn Fn() -> Vec<ThinkingRow>>>,
    on_toggle: Option<Rc<dyn Fn()>>,
}

impl Default for AuiThinkingState {
    fn default() -> Self {
        Self::new()
    }
}

impl AuiThinkingState {
    pub fn new() -> Self {
        Self {
            props: ThinkingStateProps::default(),
            on_settled: None,
            streaming: None,
            open: None,
            active_label_reactive: None,
            done_label_reactive: None,
            rows_reactive: None,
            on_toggle: None,
        }
    }

    pub fn variant(mut self, variant: ThinkingVariant) -> Self {
        self.props.variant = variant;
        self
    }

    pub fn rows(mut self, rows: Vec<ThinkingRow>) -> Self {
        self.props.rows = Some(rows);
        self
    }

    /// Controlled reactive reasoning rows (enables zero-timer backend-driven mode).
    pub fn rows_reactive(mut self, rows: impl Fn() -> Vec<ThinkingRow> + 'static) -> Self {
        self.rows_reactive = Some(Rc::new(rows));
        self
    }

    /// Controlled live streaming flag (enables zero-timer backend-driven mode so
    /// settled historical messages never replay animations under `AuiClock::live()`).
    pub fn streaming(mut self, streaming: impl IntoReactive<bool>) -> Self {
        self.streaming = Some(streaming.into_reactive());
        self
    }

    /// Controlled disclosure open state (persists across virtual list recycling or tab switches).
    pub fn open(mut self, open: impl IntoReactive<bool>) -> Self {
        self.open = Some(open.into_reactive());
        self
    }

    /// Callback invoked when the user presses the thinking header to toggle disclosure.
    pub fn on_toggle(mut self, f: impl Fn() + 'static) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }

    /// Reactive label shown while `streaming` is true (e.g. `"Thinking…"` / `"正在思考…"`).
    pub fn active_label(mut self, label: impl IntoReactive<String>) -> Self {
        let reactive = label.into_reactive();
        if let Reactive::Static(ref s) = reactive {
            self.props.active_label = Some(s.clone());
        }
        self.active_label_reactive = Some(reactive);
        self
    }

    /// Reactive label shown once settled (e.g. `"Thought for 2.4s"` / `"已思考 2.4s"`).
    pub fn done_label(mut self, label: impl IntoReactive<String>) -> Self {
        let reactive = label.into_reactive();
        if let Reactive::Static(ref s) = reactive {
            self.props.done_label = Some(s.clone());
        }
        self.done_label_reactive = Some(reactive);
        self
    }

    pub fn auto_collapse(mut self, auto: bool) -> Self {
        self.props.auto_collapse = auto;
        self
    }

    pub fn on_settled(mut self, f: impl Fn() + 'static) -> Self {
        self.on_settled = Some(Box::new(f));
        self
    }
}

impl IntoElement for AuiThinkingState {
    fn into_element(self) -> AnyElement {
        let controlled = self.streaming.is_some()
            || self.open.is_some()
            || self.rows_reactive.is_some()
            || self.on_toggle.is_some();
        if controlled {
            let streaming = self.streaming.unwrap_or(Reactive::Static(false));
            let active_label = self
                .active_label_reactive
                .or_else(|| self.props.active_label.map(Reactive::Static))
                .unwrap_or_else(|| Reactive::Static("Thinking…".to_string()));
            let done_label = self
                .done_label_reactive
                .or_else(|| self.props.done_label.map(Reactive::Static))
                .unwrap_or_else(|| Reactive::Static("Thought process".to_string()));
            let rows: Rc<dyn Fn() -> Vec<ThinkingRow>> =
                if let Some(rf) = self.rows_reactive {
                    rf
                } else {
                    let static_rows = self.props.rows.unwrap_or_default();
                    Rc::new(move || static_rows.clone())
                };
            return thinking_state_controlled(
                self.props.variant,
                streaming,
                self.open,
                active_label,
                done_label,
                rows,
                self.on_toggle,
            )
            .into_element();
        }
        let ctx = use_aui_theme();
        thinking_state(self.props, ctx.dark, self.on_settled).into_element()
    }
}

pub struct AuiStreamingText {
    props: StreamingTextProps,
    on_follow_up: Option<Box<dyn Fn(String) + 'static>>,
}

impl AuiStreamingText {
    pub fn new(before_cite: impl Into<String>) -> Self {
        Self {
            props: StreamingTextProps {
                before_cite: before_cite.into(),
                after_cite: String::new(),
                cite_domain: None,
                sources: Vec::new(),
                sources_label: String::new(),
                follow_ups: Vec::new(),
                start_delay_ms: 0,
            },
            on_follow_up: None,
        }
    }

    pub fn citation(mut self, domain: impl Into<String>, after_cite: impl Into<String>) -> Self {
        self.props.cite_domain = Some(domain.into());
        self.props.after_cite = after_cite.into();
        self
    }

    pub fn sources(mut self, label: impl Into<String>, sources: Vec<StreamingSource>) -> Self {
        self.props.sources_label = label.into();
        self.props.sources = sources;
        self
    }

    pub fn follow_ups(mut self, items: Vec<impl Into<String>>) -> Self {
        self.props.follow_ups = items.into_iter().map(Into::into).collect();
        self
    }

    pub fn on_follow_up(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_follow_up = Some(Box::new(f));
        self
    }
}

impl IntoElement for AuiStreamingText {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        streaming_text(self.props, ctx.dark, self.on_follow_up).into_element()
    }
}

pub struct AuiToolChips {
    props: ToolChipsProps,
}

impl AuiToolChips {
    pub fn new(header: impl Into<String>, steps: Vec<ToolStep>) -> Self {
        Self {
            props: ToolChipsProps {
                header: header.into(),
                steps,
                diffs: Vec::new(),
                more_label: None,
            },
        }
    }

    pub fn diffs(mut self, diffs: Vec<ToolDiffFile>) -> Self {
        self.props.diffs = diffs;
        self
    }

    pub fn more_label(mut self, label: impl Into<String>) -> Self {
        self.props.more_label = Some(label.into());
        self
    }
}

impl IntoElement for AuiToolChips {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        tool_chips(self.props, ctx.dark).into_element()
    }
}

pub struct AuiApprovalCard {
    props: ApprovalCardProps,
    on_submitted: Option<Box<dyn Fn(HashMap<usize, Vec<usize>>) + 'static>>,
}

impl AuiApprovalCard {
    pub fn new(questions: Vec<ApprovalQuestion>) -> Self {
        Self {
            props: ApprovalCardProps {
                questions,
                resettable: true,
            },
            on_submitted: None,
        }
    }

    pub fn resettable(mut self, resettable: bool) -> Self {
        self.props.resettable = resettable;
        self
    }

    pub fn on_submitted(mut self, f: impl Fn(HashMap<usize, Vec<usize>>) + 'static) -> Self {
        self.on_submitted = Some(Box::new(f));
        self
    }
}

impl IntoElement for AuiApprovalCard {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        approval_card(self.props, ctx.dark, self.on_submitted).into_element()
    }
}

pub struct AuiPromptBar {
    props: PromptBarProps,
    on_send: Rc<dyn Fn(String)>,
}

impl AuiPromptBar {
    pub fn new(on_send: impl Fn(String) + 'static) -> Self {
        Self {
            props: PromptBarProps::default(),
            on_send: Rc::new(on_send),
        }
    }

    pub fn tall(mut self, tall: bool) -> Self {
        self.props.tall = tall;
        self
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.props.placeholder = text.into();
        self
    }
}

impl IntoElement for AuiPromptBar {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let cb = self.on_send;
        prompt_bar(self.props, ctx.dark, move |s| cb(s)).into_element()
    }
}

pub struct AuiTaskRows {
    props: TaskRowsProps,
}

impl AuiTaskRows {
    pub fn new(rows: Vec<TaskRowItem>) -> Self {
        Self {
            props: TaskRowsProps {
                variant: TaskRowsVariant::Capsules,
                rows,
            },
        }
    }

    pub fn variant(mut self, variant: TaskRowsVariant) -> Self {
        self.props.variant = variant;
        self
    }
}

impl IntoElement for AuiTaskRows {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        task_rows(self.props, ctx.dark).into_element()
    }
}

pub struct AuiContextCards {
    props: ContextCardsProps,
}

impl AuiContextCards {
    pub fn new(header: impl Into<String>, chunks: Vec<ContextChunk>) -> Self {
        let count = chunks.len().to_string();
        Self {
            props: ContextCardsProps {
                header: header.into(),
                count,
                chunks,
            },
        }
    }

    pub fn count(mut self, count: impl Into<String>) -> Self {
        self.props.count = count.into();
        self
    }
}

impl IntoElement for AuiContextCards {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        context_cards(self.props, ctx.dark).into_element()
    }
}

pub struct AuiAgentScreen {
    props: AgentScreenProps,
}

impl AuiAgentScreen {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            props: AgentScreenProps {
                url: url.into(),
                ..AgentScreenProps::default()
            },
        }
    }

    pub fn agent_name(mut self, name: impl Into<String>) -> Self {
        self.props.agent_name = name.into();
        self
    }

    pub fn mode(mut self, mode: AgentScreenMode) -> Self {
        self.props.initial_mode = mode;
        self
    }

    pub fn auto_ready_ms(mut self, ms: Option<u64>) -> Self {
        self.props.auto_ready_ms = ms;
        self
    }
}

impl IntoElement for AuiAgentScreen {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        agent_screen(self.props, ctx.dark).into_element()
    }
}

pub struct AuiSidebarNav {
    collapsed: Signal<bool>,
    active_title: Signal<Option<String>>,
    recents: Vec<SidebarRecentItem>,
    callbacks: SidebarNavCallbacks,
}

impl AuiSidebarNav {
    pub fn new(
        collapsed: Signal<bool>,
        active_title: Signal<Option<String>>,
        recents: Vec<SidebarRecentItem>,
        callbacks: SidebarNavCallbacks,
    ) -> Self {
        Self {
            collapsed,
            active_title,
            recents,
            callbacks,
        }
    }
}

impl IntoElement for AuiSidebarNav {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        sidebar_nav(
            self.collapsed,
            self.active_title,
            self.recents,
            ctx.dark,
            self.callbacks,
        )
        .into_element()
    }
}

/// Silence unused import lint when `use_aui_clock` / `with_alpha` / `RADIUS_CARD` are referenced in tests.
#[allow(dead_code)]
fn _keep_imports() {
    let _ = (use_aui_clock, with_alpha, RADIUS_CARD);
}
