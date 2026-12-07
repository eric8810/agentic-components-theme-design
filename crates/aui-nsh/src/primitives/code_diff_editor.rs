//! Track B Primitive: `AuiCodeDiffEditor` — Interactive hunk-level code review diff viewer
//! supporting `Unified / Split` layout toggle, per-hunk `Accept` / `Reject` actions,
//! `tabular-nums` line numbers, and batch write callback `on_apply(accepted_hunk_ids)`.

use std::{collections::HashMap, rc::Rc};

#[cfg(feature = "code-diff")]
use nsh_base::{
    DiffChange, DiffHunk, DiffIndicators, DiffInline, DiffLayout, DiffStats, DiffView, DiffViewApi,
    diff_view,
};
use nsh_core::prelude::*;

use crate::{
    atoms::{AuiButtonSize, AuiButtonVariant},
    controls::{
        basic::{AuiBadge, AuiButton, AuiIconButton},
        choice::AuiSegmentedControl,
    },
    icons::{AuiIcon, aui_icon_reactive},
    motion::{DUR_NORMAL_MS, aui_fade_up, aui_pop_in, aui_rolling_digit},
    theme::{AuiSize, AuiTone, aui_surface_card, use_aui_theme},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AuiCodeDiffMode {
    Unified,
    Split,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AuiCodeDiffLineKind {
    Context,
    Added,
    Removed,
}

#[derive(Clone, Debug)]
pub struct AuiCodeDiffLine {
    pub old_line: Option<u32>,
    pub new_line: Option<u32>,
    pub kind: AuiCodeDiffLineKind,
    pub content: String,
}

impl AuiCodeDiffLine {
    pub fn ctx(old_n: u32, new_n: u32, content: impl Into<String>) -> Self {
        Self {
            old_line: Some(old_n),
            new_line: Some(new_n),
            kind: AuiCodeDiffLineKind::Context,
            content: content.into(),
        }
    }

    pub fn del(old_n: u32, content: impl Into<String>) -> Self {
        Self {
            old_line: Some(old_n),
            new_line: None,
            kind: AuiCodeDiffLineKind::Removed,
            content: content.into(),
        }
    }

    pub fn add(new_n: u32, content: impl Into<String>) -> Self {
        Self {
            old_line: None,
            new_line: Some(new_n),
            kind: AuiCodeDiffLineKind::Added,
            content: content.into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct AuiCodeHunk {
    pub id: String,
    pub header: String,
    pub lines: Vec<AuiCodeDiffLine>,
}

impl AuiCodeHunk {
    pub fn new(
        id: impl Into<String>,
        header: impl Into<String>,
        lines: Vec<AuiCodeDiffLine>,
    ) -> Self {
        Self {
            id: id.into(),
            header: header.into(),
            lines,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HunkDecision {
    Pending,
    Accepted,
    Rejected,
}

enum DiffSource {
    Hunks(Vec<AuiCodeHunk>),
    #[cfg(feature = "code-diff")]
    Texts {
        old_text: String,
        new_text: String,
    },
    #[cfg(feature = "code-diff")]
    Patch(String),
}

pub struct AuiCodeDiffEditor {
    filename: String,
    source: DiffSource,
    height: f32,
    fill_height: bool,
    show_engine_badge: bool,
    show_footer: bool,
    initial_mode: AuiCodeDiffMode,
    close_label: Option<String>,
    on_close: Option<Rc<dyn Fn()>>,
    on_apply: Option<Rc<dyn Fn(Vec<String>)>>,
    #[cfg(feature = "code-diff")]
    on_text_change: Option<Rc<dyn Fn(String, String)>>,
}

impl AuiCodeDiffEditor {
    /// Structured hunk-based review card (lightweight; works with or without `code-diff` feature).
    pub fn new(filename: impl Into<String>, hunks: Vec<AuiCodeHunk>) -> Self {
        Self {
            filename: filename.into(),
            source: DiffSource::Hunks(hunks),
            height: 280.0,
            fill_height: false,
            show_engine_badge: true,
            show_footer: true,
            initial_mode: AuiCodeDiffMode::Unified,
            close_label: None,
            on_close: None,
            on_apply: None,
            #[cfg(feature = "code-diff")]
            on_text_change: None,
        }
    }

    /// Native `nsh_base::diff_view()` backed by `imara-diff` + `syntect` syntax highlighting,
    /// inline word-level change markers, Unified/Split layout, and live hunk accept/revert.
    #[cfg(feature = "code-diff")]
    pub fn from_texts(
        filename: impl Into<String>,
        old_text: impl Into<String>,
        new_text: impl Into<String>,
    ) -> Self {
        Self {
            filename: filename.into(),
            source: DiffSource::Texts {
                old_text: old_text.into(),
                new_text: new_text.into(),
            },
            height: 280.0,
            fill_height: false,
            show_engine_badge: true,
            show_footer: true,
            initial_mode: AuiCodeDiffMode::Unified,
            close_label: None,
            on_close: None,
            on_apply: None,
            on_text_change: None,
        }
    }

    /// Native `nsh_base::diff_view()` parsing a unified `git diff` patch with syntax highlighting.
    #[cfg(feature = "code-diff")]
    pub fn from_patch(filename: impl Into<String>, unified_patch: impl Into<String>) -> Self {
        Self {
            filename: filename.into(),
            source: DiffSource::Patch(unified_patch.into()),
            height: 280.0,
            fill_height: false,
            show_engine_badge: true,
            show_footer: true,
            initial_mode: AuiCodeDiffMode::Unified,
            close_label: None,
            on_close: None,
            on_apply: None,
            on_text_change: None,
        }
    }

    /// Height in pixels for the native `diff_view()` viewport (`from_texts` / `from_patch`).
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(120.0);
        self.fill_height = false;
        self
    }

    /// Expand flexibly (`flex_1().min_h(180px)`) to fill the parent pane height.
    pub fn fill_height(mut self) -> Self {
        self.fill_height = true;
        self
    }

    /// Toggle the engine badge (`"imara-diff · syntect"`) in the header (defaults to `true`).
    pub fn show_engine_badge(mut self, show: bool) -> Self {
        self.show_engine_badge = show;
        self
    }

    /// Toggle the hunk-apply footer bar (set `false` for read-only patch inspection).
    pub fn show_footer(mut self, show: bool) -> Self {
        self.show_footer = show;
        self
    }

    /// Initial layout mode (`Unified` or `Split`).
    pub fn initial_mode(mut self, mode: AuiCodeDiffMode) -> Self {
        self.initial_mode = mode;
        self
    }

    /// Accessibility label for the optional close button (defaults to `"Close"`).
    pub fn close_label(mut self, label: impl Into<String>) -> Self {
        self.close_label = Some(label.into());
        self
    }

    /// Optional close button callback shown on the right side of the header.
    pub fn on_close(mut self, f: impl Fn() + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }

    pub fn on_apply(mut self, f: impl Fn(Vec<String>) + 'static) -> Self {
        self.on_apply = Some(Rc::new(f));
        self
    }

    /// Called whenever a hunk is accepted or reverted in native `from_texts` mode.
    #[cfg(feature = "code-diff")]
    pub fn on_text_change(mut self, f: impl Fn(String, String) + 'static) -> Self {
        self.on_text_change = Some(Rc::new(f));
        self
    }
}

#[cfg(feature = "code-diff")]
#[allow(clippy::too_many_arguments)]
fn render_native_diff_view(
    filename: String,
    old_init: Option<String>,
    new_init: Option<String>,
    patch_init: Option<String>,
    height: f32,
    fill_height: bool,
    show_engine_badge: bool,
    show_footer: bool,
    initial_mode: AuiCodeDiffMode,
    close_label: Option<String>,
    on_close: Option<Rc<dyn Fn()>>,
    on_text_change: Option<Rc<dyn Fn(String, String)>>,
    on_apply: Option<Rc<dyn Fn(Vec<String>)>>,
) -> AnyElement {
    let ctx = use_aui_theme();
    let mode = signal(initial_mode);
    let stats = signal(DiffStats::default());
    let accepted_count = signal(0usize);
    let applied = signal(false);
    let dv = component_ref::<DiffView>();

    let old_sig = signal(old_init.unwrap_or_default());
    let new_sig = signal(new_init.unwrap_or_default());
    let is_patch = patch_init.is_some();
    let lang = SharedString::from(filename.clone());

    let mut title_row = view()
        .flex_1()
        .min_w(px(0.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(aui_icon_reactive(AuiIcon::FileCode, 14.0, move || {
            ctx.palette().ink_2
        }))
        .child(
            text(filename)
                .min_w(px(0.0))
                .text_size(px(12.5))
                .font_weight(FontWeight::MEDIUM)
                .font_family("JetBrains Mono, ui-monospace, monospace")
                .style_with(move |s| s.text_color(ctx.palette().ink)),
        )
        .child(
            text(move || format!("+{}", stats.get().added))
                .text_size(px(11.5))
                .font_family("JetBrains Mono, ui-monospace, monospace")
                .style_with(move |s| s.text_color(ctx.palette().success)),
        )
        .child(
            text(move || format!("-{}", stats.get().deleted))
                .text_size(px(11.5))
                .font_family("JetBrains Mono, ui-monospace, monospace")
                .style_with(move |s| s.text_color(ctx.palette().danger)),
        );
    if show_engine_badge {
        title_row = title_row.child(AuiBadge::new("imara-diff · syntect").tone(AuiTone::Accent));
    }

    let mut header_right = view()
        .flex_shrink_0()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .child(AuiSegmentedControl::new(
            mode,
            vec![
                ("Unified", AuiCodeDiffMode::Unified),
                ("Split", AuiCodeDiffMode::Split),
            ],
        ));
    if let Some(close_cb) = on_close {
        header_right = header_right.child(
            AuiIconButton::new(AuiIcon::Close)
                .size(AuiSize::Xs)
                .label(close_label.unwrap_or_else(|| "Close".to_string()))
                .on_press(move || close_cb()),
        );
    }

    let header = view()
        .w_full()
        .px(px(12.0))
        .py(px(8.0))
        .border_b_1()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(10.0))
        .style_with(move |s| s.border_color(ctx.palette().line))
        .child(title_row)
        .child(header_right);

    let mut el = diff_view()
        .component_ref(&dv)
        .language(lang)
        .layout(move || match mode.get() {
            AuiCodeDiffMode::Unified => DiffLayout::Unified,
            AuiCodeDiffMode::Split => DiffLayout::Split,
        })
        .inline(DiffInline::Word)
        .indicators(DiffIndicators::Bars)
        .line_numbers(true)
        .background(true)
        .font_size(px(12.0))
        .line_height(px(20.0))
        .on_stats_change(move |st: &DiffStats| {
            stats.set(*st);
        })
        .on_change(move |ch: &DiffChange| {
            old_sig.set(ch.old_value.clone());
            new_sig.set(ch.new_value.clone());
            if let Some(cb) = &on_text_change {
                cb(ch.old_value.clone(), ch.new_value.clone());
            }
        })
        .size_full();

    if !is_patch || show_footer {
        el = el.render_hunk_actions(move |h: &DiffHunk| {
            let idx = h.index;
            let dv_acc = dv;
            let dv_rev = dv;
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .child(
                    AuiButton::new("Revert")
                        .variant(AuiButtonVariant::Ghost)
                        .size(AuiButtonSize::Xs)
                        .on_press(move || {
                            if let Some(api) = dv_rev.api::<DiffViewApi>() {
                                api.revert_hunk(idx);
                            }
                        }),
                )
                .child(
                    AuiButton::new("Accept Hunk")
                        .variant(AuiButtonVariant::Secondary)
                        .size(AuiButtonSize::Xs)
                        .on_press(move || {
                            if let Some(api) = dv_acc.api::<DiffViewApi>() {
                                api.accept_hunk(idx);
                            }
                            accepted_count.set(accepted_count.get_untracked() + 1);
                        }),
                )
        });
    }

    el = if let Some(patch) = patch_init {
        el.patch(SharedString::from(patch))
    } else {
        el.old_value(move || SharedString::from(old_sig.get()))
            .new_value(move || SharedString::from(new_sig.get()))
    };

    let footer = view()
        .w_full()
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
        .child(
            text(move || {
                let st = stats.get();
                if is_patch {
                    format!("{} hunks in patch", st.hunks)
                } else {
                    format!(
                        "{} pending hunks · {} accepted",
                        st.hunks,
                        accepted_count.get()
                    )
                }
            })
            .text_size(px(12.0))
            .style_with(move |s| s.text_color(ctx.palette().ink_3)),
        )
        .child(dynamic(move || {
            if applied.get() {
                aui_pop_in(
                    0.0,
                    AuiBadge::new("Patch applied").tone(AuiTone::Success).dot(),
                )
                .into_element()
            } else {
                let oa = on_apply.clone();
                let dv_all = dv;
                AuiButton::new("Apply changes")
                    .variant(AuiButtonVariant::Primary)
                    .size(AuiButtonSize::Sm)
                    .on_press(move || {
                        if !is_patch {
                            if let Some(api) = dv_all.api::<DiffViewApi>() {
                                let count = api.hunks().len();
                                for _ in 0..count {
                                    api.accept_hunk(0);
                                }
                            }
                        }
                        applied.set(true);
                        if let Some(cb) = &oa {
                            cb(vec!["native-diff".to_string()]);
                        }
                    })
                    .into_element()
            }
        }));

    let body_box = if fill_height {
        view().w_full().flex_1().min_h(px(180.0)).child(el)
    } else {
        view().w_full().h(px(height)).child(el)
    };

    let mut card = aui_surface_card().w_full().flex().flex_col();
    if fill_height {
        card = card.flex_1().min_h(px(0.0));
    }
    card = card.child(header).child(body_box);
    if show_footer {
        card = card.child(footer);
    }
    card.into_element()
}

impl IntoElement for AuiCodeDiffEditor {
    fn into_element(self) -> AnyElement {
        let hunks = match self.source {
            DiffSource::Hunks(h) => h,
            #[cfg(feature = "code-diff")]
            DiffSource::Texts { old_text, new_text } => {
                return render_native_diff_view(
                    self.filename,
                    Some(old_text),
                    Some(new_text),
                    None,
                    self.height,
                    self.fill_height,
                    self.show_engine_badge,
                    self.show_footer,
                    self.initial_mode,
                    self.close_label,
                    self.on_close,
                    self.on_text_change,
                    self.on_apply,
                );
            }
            #[cfg(feature = "code-diff")]
            DiffSource::Patch(patch) => {
                return render_native_diff_view(
                    self.filename,
                    None,
                    None,
                    Some(patch),
                    self.height,
                    self.fill_height,
                    self.show_engine_badge,
                    self.show_footer,
                    self.initial_mode,
                    self.close_label,
                    self.on_close,
                    self.on_text_change,
                    self.on_apply,
                );
            }
        };

        let ctx = use_aui_theme();
        let mode = signal(self.initial_mode);
        let fill_height = self.fill_height;
        let show_footer = self.show_footer;
        let close_label = self.close_label;
        let on_close = self.on_close;
        let _ = self.show_engine_badge;
        let init_map: HashMap<String, HunkDecision> = hunks
            .iter()
            .map(|h| (h.id.clone(), HunkDecision::Pending))
            .collect();
        let decisions = signal(init_map);
        let applied = signal(false);

        let adds: usize = hunks
            .iter()
            .flat_map(|h| h.lines.iter())
            .filter(|l| l.kind == AuiCodeDiffLineKind::Added)
            .count();
        let dels: usize = hunks
            .iter()
            .flat_map(|h| h.lines.iter())
            .filter(|l| l.kind == AuiCodeDiffLineKind::Removed)
            .count();

        let hunks = Rc::new(hunks);
        let on_apply = self.on_apply;

        let mut header_right = view()
            .flex_shrink_0()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .child(AuiSegmentedControl::new(
                mode,
                vec![
                    ("Unified", AuiCodeDiffMode::Unified),
                    ("Split", AuiCodeDiffMode::Split),
                ],
            ));
        if let Some(close_cb) = on_close {
            header_right = header_right.child(
                AuiIconButton::new(AuiIcon::Close)
                    .size(AuiSize::Xs)
                    .label(close_label.unwrap_or_else(|| "Close".to_string()))
                    .on_press(move || close_cb()),
            );
        }

        let header = view()
            .w_full()
            .px(px(12.0))
            .py(px(8.0))
            .border_b_1()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .style_with(move |s| s.border_color(ctx.palette().line))
            .child(
                view()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(aui_icon_reactive(AuiIcon::FileCode, 14.0, move || {
                        ctx.palette().ink_2
                    }))
                    .child(
                        text(self.filename)
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .font_family("JetBrains Mono, ui-monospace, monospace")
                            .style_with(move |s| s.text_color(ctx.palette().ink)),
                    )
                    .child(
                        text(format!("+{adds}"))
                            .text_size(px(11.5))
                            .font_family("JetBrains Mono, ui-monospace, monospace")
                            .style_with(move |s| s.text_color(ctx.palette().success)),
                    )
                    .child(
                        text(format!("-{dels}"))
                            .text_size(px(11.5))
                            .font_family("JetBrains Mono, ui-monospace, monospace")
                            .style_with(move |s| s.text_color(ctx.palette().danger)),
                    ),
            )
            .child(header_right);

        let hunks_body = hunks.clone();
        let body = dynamic(move || {
            let cur_mode = mode.get();
            let mut col = view().w_full().flex().flex_col();

            for (idx, hunk) in hunks_body.iter().cloned().enumerate() {
                let hid_a = hunk.id.clone();
                let hid_r = hunk.id.clone();
                let hid_s = hunk.id.clone();
                let hid_body = hunk.id.clone();
                let hid_hdr = hunk.id.clone();

                let hunk_hdr = view()
                    .w_full()
                    .px(px(12.0))
                    .py(px(6.0))
                    .border_b_1()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .style_with(move |s| {
                        let p = ctx.palette();
                        s.bg(p.inset).border_color(p.line_soft)
                    })
                    .child(
                        view()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                view()
                                    .w(px(3.0))
                                    .h(px(14.0))
                                    .rounded(px(999.0))
                                    .transition_colors()
                                    .duration(DUR_NORMAL_MS)
                                    .style_with(move |s| {
                                        let p = ctx.palette();
                                        let st = decisions
                                            .get()
                                            .get(&hid_hdr)
                                            .copied()
                                            .unwrap_or(HunkDecision::Pending);
                                        s.bg(match st {
                                            HunkDecision::Accepted => p.success,
                                            HunkDecision::Rejected => p.danger,
                                            HunkDecision::Pending => p.line_strong,
                                        })
                                    }),
                            )
                            .child(
                                text(hunk.header)
                                    .text_size(px(11.5))
                                    .font_family("JetBrains Mono, ui-monospace, monospace")
                                    .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                            ),
                    )
                    .child(dynamic(move || {
                        let st = decisions
                            .get()
                            .get(&hid_s)
                            .copied()
                            .unwrap_or(HunkDecision::Pending);
                        let ha = hid_a.clone();
                        let hr = hid_r.clone();
                        match st {
                            HunkDecision::Accepted => aui_pop_in(
                                0.0,
                                AuiBadge::new("Accepted").tone(AuiTone::Success).dot(),
                            )
                            .into_element(),
                            HunkDecision::Rejected => aui_pop_in(
                                0.0,
                                AuiBadge::new("Rejected").tone(AuiTone::Danger),
                            )
                            .into_element(),
                            HunkDecision::Pending => view()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(4.0))
                                .child(
                                    AuiButton::new("Reject")
                                        .variant(AuiButtonVariant::Ghost)
                                        .size(AuiButtonSize::Xs)
                                        .on_press(move || {
                                            let mut m = decisions.get_untracked();
                                            m.insert(hr.clone(), HunkDecision::Rejected);
                                            decisions.set(m);
                                        }),
                                )
                                .child(
                                    AuiButton::new("Accept Hunk")
                                        .variant(AuiButtonVariant::Secondary)
                                        .size(AuiButtonSize::Xs)
                                        .on_press(move || {
                                            let mut m = decisions.get_untracked();
                                            m.insert(ha.clone(), HunkDecision::Accepted);
                                            decisions.set(m);
                                        }),
                                )
                                .into_element(),
                        }
                    }));

                let mut lines_box = view()
                    .w_full()
                    .flex()
                    .flex_col()
                    .transition_opacity()
                    .duration(DUR_NORMAL_MS)
                    .style_with(move |s| {
                        let st = decisions
                            .get()
                            .get(&hid_body)
                            .copied()
                            .unwrap_or(HunkDecision::Pending);
                        s.opacity(if st == HunkDecision::Rejected { 0.42 } else { 1.0 })
                    });

                if cur_mode == AuiCodeDiffMode::Unified {
                    for line in hunk.lines {
                        let kind = line.kind;
                        let sigil = match kind {
                            AuiCodeDiffLineKind::Added => "+",
                            AuiCodeDiffLineKind::Removed => "-",
                            AuiCodeDiffLineKind::Context => " ",
                        };
                        let ln = line
                            .new_line
                            .or(line.old_line)
                            .map(|n| format!("{n:>3}"))
                            .unwrap_or_else(|| "   ".to_string());
                        lines_box = lines_box.child(
                            view()
                                .w_full()
                                .px(px(12.0))
                                .py(px(2.5))
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(10.0))
                                .style_with(move |s| {
                                    let p = ctx.palette();
                                    s.bg(match kind {
                                        AuiCodeDiffLineKind::Added => p.success_tint,
                                        AuiCodeDiffLineKind::Removed => p.danger_tint,
                                        AuiCodeDiffLineKind::Context => p.surface,
                                    })
                                })
                                .child(
                                    text(ln)
                                        .text_size(px(11.0))
                                        .font_family("JetBrains Mono, ui-monospace, monospace")
                                        .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                                )
                                .child(
                                    text(sigil)
                                        .text_size(px(12.0))
                                        .font_family("JetBrains Mono, ui-monospace, monospace")
                                        .style_with(move |s| {
                                            let p = ctx.palette();
                                            s.text_color(match kind {
                                                AuiCodeDiffLineKind::Added => p.success,
                                                AuiCodeDiffLineKind::Removed => p.danger,
                                                AuiCodeDiffLineKind::Context => p.ink_3,
                                            })
                                        }),
                                )
                                .child(
                                    text(line.content)
                                        .text_size(px(12.0))
                                        .font_family("JetBrains Mono, ui-monospace, monospace")
                                        .style_with(move |s| s.text_color(ctx.palette().ink)),
                                ),
                        );
                    }
                } else {
                    // Split side-by-side layout: left (Before) | right (After)
                    let mut left_col = view().flex_1().min_w(px(0.0)).flex().flex_col();
                    let mut right_col = view()
                        .flex_1()
                        .min_w(px(0.0))
                        .border_l_1()
                        .flex()
                        .flex_col()
                        .style_with(move |s| s.border_color(ctx.palette().line));

                    for line in hunk.lines {
                        match line.kind {
                            AuiCodeDiffLineKind::Context => {
                                left_col = left_col.child(split_row(line.old_line, &line.content, AuiCodeDiffLineKind::Context));
                                right_col = right_col.child(split_row(line.new_line, &line.content, AuiCodeDiffLineKind::Context));
                            }
                            AuiCodeDiffLineKind::Removed => {
                                left_col = left_col.child(split_row(line.old_line, &line.content, AuiCodeDiffLineKind::Removed));
                            }
                            AuiCodeDiffLineKind::Added => {
                                right_col = right_col.child(split_row(line.new_line, &line.content, AuiCodeDiffLineKind::Added));
                            }
                        }
                    }

                    lines_box = lines_box.child(
                        view()
                            .w_full()
                            .flex()
                            .flex_row()
                            .child(left_col)
                            .child(right_col),
                    );
                }
                col = col.child(aui_fade_up(
                    (idx as f32) * 95.0,
                    view()
                        .w_full()
                        .flex()
                        .flex_col()
                        .child(hunk_hdr)
                        .child(lines_box),
                ));
            }
            col
        });

        let total_hunks = hunks.len();
        let footer = view()
            .w_full()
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
            .child(
                view()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(4.0))
                    .child(aui_rolling_digit(
                        move || {
                            decisions
                                .get()
                                .values()
                                .filter(|&&d| d == HunkDecision::Accepted)
                                .count()
                        },
                        move || ctx.palette().ink_2,
                        12.0,
                    ))
                    .child(
                        text(format!("/ {total_hunks} hunks accepted"))
                            .text_size(px(12.0))
                            .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                    ),
            )
            .child(dynamic(move || {
                if applied.get() {
                    aui_pop_in(
                        0.0,
                        AuiBadge::new("Patch applied").tone(AuiTone::Success).dot(),
                    )
                    .into_element()
                } else {
                    let map = decisions.get();
                    let mut accepted_ids: Vec<String> = map
                        .into_iter()
                        .filter_map(|(k, v)| (v == HunkDecision::Accepted).then_some(k))
                        .collect();
                    accepted_ids.sort();
                    let count = accepted_ids.len();
                    let oa = on_apply.clone();
                    AuiButton::new(format!("Write {count} hunks"))
                        .variant(AuiButtonVariant::Primary)
                        .size(AuiButtonSize::Sm)
                        .disabled(count == 0)
                        .on_press(move || {
                            applied.set(true);
                            if let Some(cb) = &oa {
                                cb(accepted_ids.clone());
                            }
                        })
                        .into_element()
                }
            }));

        let mut card = aui_surface_card().w_full().flex().flex_col();
        if fill_height {
            card = card
                .flex_1()
                .min_h(px(0.0))
                .child(header)
                .child(scroll().flex_1().min_h(px(180.0)).child(body));
        } else {
            card = card.child(header).child(body);
        }
        if show_footer {
            card = card.child(footer);
        }
        card.into_element()
    }
}

fn split_row(line_no: Option<u32>, content: &str, kind: AuiCodeDiffLineKind) -> View {
    let ctx = use_aui_theme();
    let ln = line_no
        .map(|n| format!("{n:>3}"))
        .unwrap_or_else(|| "   ".to_string());
    view()
        .w_full()
        .px(px(8.0))
        .py(px(2.5))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .style_with(move |s| {
            let p = ctx.palette();
            s.bg(match kind {
                AuiCodeDiffLineKind::Added => p.success_tint,
                AuiCodeDiffLineKind::Removed => p.danger_tint,
                AuiCodeDiffLineKind::Context => p.surface,
            })
        })
        .child(
            text(ln)
                .text_size(px(11.0))
                .font_family("JetBrains Mono, ui-monospace, monospace")
                .style_with(move |s| s.text_color(ctx.palette().ink_3)),
        )
        .child(
            text(content.to_string())
                .text_size(px(11.5))
                .font_family("JetBrains Mono, ui-monospace, monospace")
                .style_with(move |s| s.text_color(ctx.palette().ink)),
        )
}
