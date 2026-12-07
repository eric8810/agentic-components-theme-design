//! Track B Primitive: `AuiArtifactViewer` (`#[cfg(feature = "workspace")]`) — Multi-version
//! artifact pane (`44px` toolbar with version selector `v1/v2`, `Preview / Source / Diff`
//! segmented switcher, copy & close actions, and adaptive content body).

use std::rc::Rc;

use nsh_core::prelude::*;

use crate::{
    atoms::aui_code_block,
    controls::{
        basic::{AuiBadge, AuiIconButton},
        choice::AuiSegmentedControl,
    },
    icons::AuiIcon,
    motion::aui_fade_up,
    theme::{AuiSize, AuiTone, HEADER_BAR_H, aui_surface_card, use_aui_theme},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AuiArtifactMode {
    Preview,
    Source,
    Diff,
}

#[derive(Clone, Debug)]
pub struct AuiArtifactVersion {
    pub version: String,
    pub language: String,
    pub preview_summary: String,
    pub source_code: String,
    pub diff_summary: String,
}

impl AuiArtifactVersion {
    pub fn new(
        version: impl Into<String>,
        language: impl Into<String>,
        preview_summary: impl Into<String>,
        source_code: impl Into<String>,
        diff_summary: impl Into<String>,
    ) -> Self {
        Self {
            version: version.into(),
            language: language.into(),
            preview_summary: preview_summary.into(),
            source_code: source_code.into(),
            diff_summary: diff_summary.into(),
        }
    }
}

pub struct AuiArtifactViewer {
    title: String,
    versions: Vec<AuiArtifactVersion>,
    on_close: Option<Rc<dyn Fn()>>,
}

impl AuiArtifactViewer {
    pub fn new(title: impl Into<String>, versions: Vec<AuiArtifactVersion>) -> Self {
        Self {
            title: title.into(),
            versions,
            on_close: None,
        }
    }

    pub fn on_close(mut self, f: impl Fn() + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }
}

impl IntoElement for AuiArtifactViewer {
    fn into_element(self) -> AnyElement {
        let ctx = use_aui_theme();
        let ver_idx = signal(self.versions.len().saturating_sub(1));
        let mode = signal(AuiArtifactMode::Preview);
        let versions = Rc::new(self.versions);
        let on_close = self.on_close;
        let title_body = self.title.clone();

        let ver_opts: Vec<(String, usize)> = versions
            .iter()
            .enumerate()
            .map(|(i, v)| (v.version.clone(), i))
            .collect();

        let mut right = view()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .child(AuiSegmentedControl::new(
                mode,
                vec![
                    ("Preview", AuiArtifactMode::Preview),
                    ("Source", AuiArtifactMode::Source),
                    ("Diff", AuiArtifactMode::Diff),
                ],
            ));

        if let Some(cb) = on_close {
            right = right.child(
                AuiIconButton::new(AuiIcon::Close)
                    .size(AuiSize::Xs)
                    .on_press(move || cb()),
            );
        }

        let header = view()
            .w_full()
            .h(px(HEADER_BAR_H))
            .px(px(12.0))
            .border_b_1()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .style_with(move |s| s.border_color(ctx.palette().line))
            .child(
                view()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        text(self.title)
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .style_with(move |s| s.text_color(ctx.palette().ink)),
                    )
                    .child(AuiSegmentedControl::new(ver_idx, ver_opts)),
            )
            .child(right);

        let body = dynamic(move || {
            let Some(v) = versions.get(ver_idx.get()) else {
                return view().into_element();
            };
            let panel: AnyElement = match mode.get() {
                AuiArtifactMode::Preview => view()
                    .w_full()
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        view()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(AuiBadge::new(v.version.clone()).tone(AuiTone::Accent))
                            .child(AuiBadge::new("Live Preview").tone(AuiTone::Success).pulse()),
                    )
                    .child(
                        text(v.preview_summary.clone())
                            .text_size(px(13.5))
                            .style_with(move |s| s.text_color(ctx.palette().ink)),
                    )
                    .into_element(),
                AuiArtifactMode::Source => view()
                    .w_full()
                    .p(px(12.0))
                    .child(aui_code_block(
                        title_body.clone(),
                        v.language.clone(),
                        v.source_code.clone(),
                        ctx.dark,
                    ))
                    .into_element(),
                AuiArtifactMode::Diff => view()
                    .w_full()
                    .p(px(12.0))
                    .child(aui_code_block(
                        format!("{} ({})", title_body, v.version),
                        "diff",
                        v.diff_summary.clone(),
                        ctx.dark,
                    ))
                    .into_element(),
            };
            aui_fade_up(0.0, panel).into_element()
        });

        aui_surface_card()
            .w_full()
            .flex()
            .flex_col()
            .child(header)
            .child(body)
            .into_element()
    }
}
