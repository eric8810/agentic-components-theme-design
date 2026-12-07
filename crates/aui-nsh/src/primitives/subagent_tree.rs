//! Track B Primitive: `AuiSubagentTree` — Multi-agent / Swarm orchestration tree with
//! vertical `1px line` rails, role badges, live status indicators, token/duration summaries,
//! and spring-collapsible per-subagent execution steps.

use nsh_core::prelude::*;

use crate::{
    atoms::aui_progress_ring,
    controls::basic::AuiBadge,
    icons::{AuiIcon, aui_chevron_animated, aui_icon_reactive},
    motion::{DUR_INSTANT_MS, PRESS_SCALE_ROW, aui_collapsible, aui_fade_up, aui_press},
    theme::{AuiTagHue, AuiTone, RADIUS_CONTROL, aui_surface_card, tag_hue_for_name, use_aui_theme},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AuiSubagentStatus {
    Running,
    Done,
    Failed,
}

#[derive(Clone, Debug)]
pub struct AuiSubagentNode {
    pub id: String,
    pub role: String,
    pub model: String,
    pub status: AuiSubagentStatus,
    pub summary: String,
    pub tokens: String,
    pub elapsed: String,
    pub steps: Vec<String>,
}

impl AuiSubagentNode {
    pub fn new(
        id: impl Into<String>,
        role: impl Into<String>,
        model: impl Into<String>,
        status: AuiSubagentStatus,
    ) -> Self {
        Self {
            id: id.into(),
            role: role.into(),
            model: model.into(),
            status,
            summary: String::new(),
            tokens: "0 tok".to_string(),
            elapsed: "0.0s".to_string(),
            steps: Vec::new(),
        }
    }

    pub fn summary(mut self, summary: impl Into<String>) -> Self {
        self.summary = summary.into();
        self
    }

    pub fn metrics(mut self, tokens: impl Into<String>, elapsed: impl Into<String>) -> Self {
        self.tokens = tokens.into();
        self.elapsed = elapsed.into();
        self
    }

    pub fn steps(mut self, steps: Vec<impl Into<String>>) -> Self {
        self.steps = steps.into_iter().map(Into::into).collect();
        self
    }
}

pub struct AuiSubagentTree {
    title: String,
    agents: Vec<AuiSubagentNode>,
}

impl AuiSubagentTree {
    pub fn new(title: impl Into<String>, agents: Vec<AuiSubagentNode>) -> Self {
        Self {
            title: title.into(),
            agents,
        }
    }
}

impl IntoElement for AuiSubagentTree {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();

        let running_n = self
            .agents
            .iter()
            .filter(|a| a.status == AuiSubagentStatus::Running)
            .count();

        let mut tree_col = view()
            .w_full()
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(8.0));

        for (idx, agent) in self.agents.into_iter().enumerate() {
            let status = agent.status;
            let row_open = signal(status == AuiSubagentStatus::Running);
            let hue: AuiTagHue = tag_hue_for_name(&agent.role);
            let steps = agent.steps;

            let status_icon = match status {
                AuiSubagentStatus::Running => {
                    let p = ctx.palette();
                    aui_progress_ring(14.0, 1.8, p.line_strong, p.accent, true, 0.30)
                }
                AuiSubagentStatus::Done => {
                    view().child(aui_icon_reactive(AuiIcon::CheckCircle, 14.5, move || {
                        ctx.palette().success
                    }))
                }
                AuiSubagentStatus::Failed => {
                    view().child(aui_icon_reactive(AuiIcon::XCircle, 14.5, move || {
                        ctx.palette().danger
                    }))
                }
            };

            let row_hov = signal(false);
            let row_hdr = aui_press(
                PRESS_SCALE_ROW,
                view()
                    .w_full()
                    .px(px(10.0))
                    .py(px(8.0))
                    .rounded(px(RADIUS_CONTROL))
                    .border_1()
                    .cursor(Cursor::Pointer)
                    .transition_colors()
                    .duration(DUR_INSTANT_MS)
                    .on_mouse_enter(move |_: &MouseEvent| row_hov.set(true))
                    .on_mouse_leave(move |_: &MouseEvent| row_hov.set(false))
                    .on_press(move || row_open.set(!row_open.get_untracked()))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .style_with(move |s| {
                        let p = ctx.palette();
                        s.bg(if row_hov.get() { p.hover } else { p.inset })
                            .border_color(if row_hov.get() { p.line_strong } else { p.line })
                    })
                    .child(
                        view()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(aui_chevron_animated(
                                AuiIcon::ChevronRight,
                                11.5,
                                move || row_open.get(),
                                90.0,
                                move || ctx.palette().ink_3,
                            ))
                            .child(status_icon)
                            .child(
                                text(agent.role)
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .style_with(move |s| s.text_color(ctx.palette().ink)),
                            )
                            .child(AuiBadge::new(agent.model).hue(hue)),
                    )
                    .child(
                        text(format!("{} · {}", agent.tokens, agent.elapsed))
                            .text_size(px(11.5))
                            .font_family("JetBrains Mono, ui-monospace, monospace")
                            .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                    ),
            );

            let detail = aui_collapsible(
                move || row_open.get(),
                move || {
                    let mut rail = view()
                        .ml(px(18.0))
                        .pl(px(12.0))
                        .py(px(6.0))
                        .border_l_1()
                        .flex()
                        .flex_col()
                        .gap(px(5.0))
                        .style_with(move |s| s.border_color(ctx.palette().line));

                    if !agent.summary.is_empty() {
                        rail = rail.child(aui_fade_up(
                            0.0,
                            text(agent.summary.clone())
                                .text_size(px(12.5))
                                .style_with(move |s| s.text_color(ctx.palette().ink_2)),
                        ));
                    }
                    for (sidx, step) in steps.iter().enumerate() {
                        rail = rail.child(aui_fade_up(
                            ((sidx + 1) as f32) * 35.0,
                            text(step.clone())
                                .text_size(px(12.0))
                                .font_family("JetBrains Mono, ui-monospace, monospace")
                                .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                        ));
                    }
                    rail.into_element()
                },
            );

            tree_col = tree_col.child(aui_fade_up(
                (idx as f32) * 90.0,
                view()
                    .w_full()
                    .flex()
                    .flex_col()
                    .child(row_hdr)
                    .child(detail),
            ));
        }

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
                            .gap(px(7.0))
                            .child(aui_icon_reactive(AuiIcon::GitBranch, 14.0, move || {
                                ctx.palette().ink_2
                            }))
                            .child(
                                text(self.title)
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .style_with(move |s| s.text_color(ctx.palette().ink)),
                            ),
                    )
                    .child(if running_n > 0 {
                        AuiBadge::new(format!("{running_n} active"))
                            .tone(AuiTone::Accent)
                            .pulse()
                    } else {
                        AuiBadge::new("All settled")
                            .tone(AuiTone::Success)
                            .dot()
                    }),
            )
            .child(tree_col)
            .into_element()
    }
}
