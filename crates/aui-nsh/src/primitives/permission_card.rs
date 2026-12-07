//! Track B Primitive: `AuiPermissionCard` — Risk-tiered tool execution & policy approval card
//! (`Low` / `Medium` / `High`) with structured argument preview and 3-way resolution
//! (`Deny`, `Allow once`, `Always allow for session`).

use std::rc::Rc;

use nsh_core::prelude::*;

use crate::{
    atoms::{AuiButtonSize, AuiButtonVariant, aui_code_block},
    controls::basic::{AuiBadge, AuiButton, AuiChip},
    icons::{AuiIcon, aui_icon_reactive},
    motion::{aui_fade_up, aui_pop_in},
    theme::{AuiTone, aui_surface_card, use_aui_theme},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AuiRiskLevel {
    Low,
    Medium,
    High,
}

impl AuiRiskLevel {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Low => "Low risk",
            Self::Medium => "Medium risk",
            Self::High => "High risk",
        }
    }

    pub const fn tone(self) -> AuiTone {
        match self {
            Self::Low => AuiTone::Neutral,
            Self::Medium => AuiTone::Warning,
            Self::High => AuiTone::Danger,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AuiPermissionDecision {
    Denied,
    AllowedOnce,
    AlwaysAllowed,
}

pub struct AuiPermissionCard {
    tool_name: String,
    summary: String,
    risk: AuiRiskLevel,
    payload_preview: Option<String>,
    on_decide: Option<Rc<dyn Fn(AuiPermissionDecision)>>,
}

impl AuiPermissionCard {
    pub fn new(tool_name: impl Into<String>, summary: impl Into<String>) -> Self {
        Self {
            tool_name: tool_name.into(),
            summary: summary.into(),
            risk: AuiRiskLevel::Medium,
            payload_preview: None,
            on_decide: None,
        }
    }

    pub fn risk(mut self, risk: AuiRiskLevel) -> Self {
        self.risk = risk;
        self
    }

    pub fn payload_preview(mut self, payload: impl Into<String>) -> Self {
        self.payload_preview = Some(payload.into());
        self
    }

    pub fn on_decide(mut self, f: impl Fn(AuiPermissionDecision) + 'static) -> Self {
        self.on_decide = Some(Rc::new(f));
        self
    }
}

impl IntoElement for AuiPermissionCard {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let decision = signal(None::<AuiPermissionDecision>);
        let risk = self.risk;
        let on_decide = self.on_decide;

        let icon = if risk == AuiRiskLevel::High {
            AuiIcon::ShieldAlert
        } else {
            AuiIcon::Shield
        };

        let mut body = view()
            .w_full()
            .p(px(14.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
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
                            .gap(px(8.0))
                            .child(aui_icon_reactive(icon, 16.0, move || {
                                let (_, _, _, dot) = risk.tone().colors(ctx.palette());
                                dot
                            }))
                            .child(
                                text("Tool permission required")
                                    .text_size(px(13.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .style_with(move |s| s.text_color(ctx.palette().ink)),
                            ),
                    )
                    .child(if risk == AuiRiskLevel::High {
                        AuiBadge::new(risk.label()).tone(risk.tone()).pulse()
                    } else {
                        AuiBadge::new(risk.label()).tone(risk.tone()).dot()
                    }),
            )
            .child(
                view()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(AuiChip::new(self.tool_name).tone(AuiTone::Accent))
                    .child(
                        text(self.summary)
                            .text_size(px(13.0))
                            .style_with(move |s| s.text_color(ctx.palette().ink_2)),
                    ),
            );

        if let Some(preview) = self.payload_preview {
            body = body.child(aui_code_block("parameters.json", "json", preview, ctx.dark));
        }

        let footer = view()
            .w_full()
            .px(px(12.0))
            .py(px(10.0))
            .border_t_1()
            .flex()
            .flex_row()
            .items_center()
            .justify_end()
            .gap(px(8.0))
            .style_with(move |s| {
                let p = ctx.palette();
                s.bg(p.inset).border_color(p.line)
            })
            .child(dynamic(move || {
                let od = on_decide.clone();
                match decision.get() {
                    Some(AuiPermissionDecision::Denied) => aui_pop_in(
                        0.0,
                        AuiBadge::new("Denied").tone(AuiTone::Danger).dot(),
                    )
                    .into_element(),
                    Some(AuiPermissionDecision::AllowedOnce) => aui_pop_in(
                        0.0,
                        AuiBadge::new("Allowed once").tone(AuiTone::Success).dot(),
                    )
                    .into_element(),
                    Some(AuiPermissionDecision::AlwaysAllowed) => aui_pop_in(
                        0.0,
                        AuiBadge::new("Always allowed for session")
                            .tone(AuiTone::Accent)
                            .dot(),
                    )
                    .into_element(),
                    None => {
                        let d1 = od.clone();
                        let d2 = od.clone();
                        let d3 = od.clone();
                        let primary_variant = if risk == AuiRiskLevel::High {
                            AuiButtonVariant::Danger
                        } else {
                            AuiButtonVariant::Accent
                        };
                        view()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                AuiButton::new("Deny")
                                    .variant(AuiButtonVariant::Ghost)
                                    .size(AuiButtonSize::Sm)
                                    .on_press(move || {
                                        decision.set(Some(AuiPermissionDecision::Denied));
                                        if let Some(cb) = &d1 {
                                            cb(AuiPermissionDecision::Denied);
                                        }
                                    }),
                            )
                            .child(
                                AuiButton::new("Allow once")
                                    .variant(AuiButtonVariant::Secondary)
                                    .size(AuiButtonSize::Sm)
                                    .on_press(move || {
                                        decision.set(Some(AuiPermissionDecision::AllowedOnce));
                                        if let Some(cb) = &d2 {
                                            cb(AuiPermissionDecision::AllowedOnce);
                                        }
                                    }),
                            )
                            .child(
                                AuiButton::new("Always allow")
                                    .variant(primary_variant)
                                    .size(AuiButtonSize::Sm)
                                    .on_press(move || {
                                        decision.set(Some(AuiPermissionDecision::AlwaysAllowed));
                                        if let Some(cb) = &d3 {
                                            cb(AuiPermissionDecision::AlwaysAllowed);
                                        }
                                    }),
                            )
                            .into_element()
                    }
                }
            }));

        aui_fade_up(
            0.0,
            aui_surface_card()
                .w_full()
                .flex()
                .flex_col()
                .child(body)
                .child(footer),
        )
        .into_element()
    }
}
