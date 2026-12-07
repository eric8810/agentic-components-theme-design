//! Interactive playgrounds for all Track A General Controls (3 pages) and
//! Track B Next-Gen Agent Primitives (4 pages) introduced in `crates/aui-nsh` v1.0.

use aui_nsh::prelude::*;
use nsh_core::prelude::*;

use crate::catalog::{GalleryPage, event_callout, page_intro, segmented_control, specimen_frame};

// =========================================================================
// TRACK A — 1. FORMS & INPUTS
// =========================================================================

pub fn forms_inputs_section(dark: Signal<bool>) -> View {
    let workspace = signal("Creamery Operations".to_string());
    let prompt_notes = signal(String::new());
    let invalid_mode = signal(false);
    let strict_check = signal(true);
    let indet_check = signal(false);
    let exec_mode = signal("balanced".to_string());
    let grounding_sw = signal(true);
    let model = signal(Some("s5".to_string()));
    let last_ev = signal("Edit inputs, toggle checks, or pick a model…".to_string());

    let validation_ctrl = view()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(
            text("Validation error")
                .text_size(px(11.5))
                .style_with(move |s| s.text_color(use_aui_palette().ink_2)),
        )
        .child(AuiSwitchControl::new(invalid_mode).compact());

    let inputs_body = view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            AuiField::new(
                "Workspace name",
                AuiTextInput::new(workspace)
                    .leading_icon(AuiIcon::Layers)
                    .placeholder("e.g. Creamery Ops")
                    .clearable()
                    .invalid(invalid_mode)
                    .on_submit(move |v| last_ev.set(format!("Submitted: {v}"))),
            )
            .required()
            .hint("Press Enter to submit (IME-safe)")
            .error(move || {
                if invalid_mode.get() {
                    Some("Workspace name must be unique across organization.".to_string())
                } else {
                    None
                }
            }),
        )
        .child(
            AuiField::new(
                "System instructions",
                AuiTextarea::new(prompt_notes)
                    .placeholder("Describe guardrails, tone, and approval thresholds…")
                    .min_height(84.0)
                    .invalid(invalid_mode),
            )
            .hint("Multiline native text input backed by NSTextView / UITextView"),
        );

    let choices_body = view()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(px(28.0))
        .child(
            view()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    AuiCheckbox::new(strict_check)
                        .label("Require approval for destructive tools")
                        .description("Pause execution before file deletion or DB writes")
                        .on_change(move |v| last_ev.set(format!("Checkbox strict={v}"))),
                )
                .child(
                    AuiCheckbox::new(indet_check)
                        .indeterminate(move || !indet_check.get())
                        .label("Indeterminate partial selection"),
                )
                .child(
                    AuiSwitchControl::new(grounding_sw)
                        .label("Web grounding enabled")
                        .on_change(move |v| last_ev.set(format!("Switch grounding={v}"))),
                ),
        )
        .child(
            AuiRadioGroup::new(
                exec_mode,
                vec![
                    AuiRadioOption::new("fast", "Fast")
                        .description("Lowest latency, single-pass planning"),
                    AuiRadioOption::new("balanced", "Balanced")
                        .description("Verify edits with headless test run"),
                    AuiRadioOption::new("thorough", "Thorough")
                        .description("Full diff review + multi-agent critique"),
                ],
            )
            .on_change(move |v| last_ev.set(format!("Radio mode={v}"))),
        );

    let select_body = view()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(16.0))
        .child(
            AuiSelect::combobox(
                model,
                vec![
                    AuiSelectOption::new("v1", "Vanilla 1").meta("Fast"),
                    AuiSelectOption::new("s5", "Sprinkles 5").meta("Reasoning"),
                    AuiSelectOption::new("p3", "Pistachio Pro").meta("1M ctx"),
                    AuiSelectOption::new("m2", "Matcha Mini").meta("Edge"),
                ],
            )
            .width(280.0)
            .placeholder("Choose agent model…")
            .on_change(move |v| {
                if let Some(id) = v {
                    last_ev.set(format!("Combobox selected: {id}"));
                }
            }),
        );

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::FormsInputs, dark))
        .child(event_callout("Form event:", last_ev, dark))
        .child(specimen_frame(
            "AuiField, AuiTextInput & AuiTextarea",
            "8px radii, hairline focus borders, clear button, and semantic danger errors",
            Some(validation_ctrl.into_element()),
            inputs_body,
            dark,
        ))
        .child(specimen_frame(
            "AuiCheckbox, AuiRadioGroup & AuiSwitchControl",
            "Wrapped over nsh-base accessible checkbox & roving radio_group engines",
            None,
            choices_body,
            dark,
        ))
        .child(specimen_frame(
            "AuiSelect / Searchable Combobox",
            "Anchored native overlay with live search filter and GlideMenu hover bar",
            None,
            select_body,
            dark,
        ))
}

// =========================================================================
// TRACK A — 2. OVERLAYS & FEEDBACK
// =========================================================================

pub fn overlays_feedback_section(palette_open: Signal<bool>, dark: Signal<bool>) -> View {
    let toast = use_aui_toast();
    let tab_pill = signal("overview".to_string());
    let tab_line = signal("changes".to_string());
    let dialog_open = signal(false);
    let sheet_open = signal(false);
    let sheet_side = signal(AuiSheetSide::Right);
    let last_ev = signal("Trigger Dialog, Sheet, Toast, Tooltip, or ⌘K Command Palette…".to_string());

    let tabs_body = view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            AuiTabs::new(
                tab_pill,
                vec![
                    AuiTabItem::new("overview", "Overview").icon(AuiIcon::Compass),
                    AuiTabItem::new("runs", "Runs").icon(AuiIcon::Terminal).badge("12"),
                    AuiTabItem::new("policy", "Policies").icon(AuiIcon::Shield),
                ],
            )
            .variant(AuiTabsVariant::Pill)
            .on_change(move |id| last_ev.set(format!("Pill tab={id}"))),
        )
        .child(
            AuiTabs::new(
                tab_line,
                vec![
                    AuiTabItem::new("changes", "Changes").badge("4"),
                    AuiTabItem::new("checks", "Checks").badge("11"),
                    AuiTabItem::new("logs", "Logs"),
                ],
            )
            .variant(AuiTabsVariant::Underline)
            .on_change(move |id| last_ev.set(format!("Underline tab={id}"))),
        );

    let overlays_body = view()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(10.0))
        .child(
            AuiButton::new("Open Dialog")
                .icon(AuiIcon::Layers)
                .variant(AuiButtonVariant::Primary)
                .on_press(move || dialog_open.set(true)),
        )
        .child(
            AuiButton::new("Open Sheet Drawer")
                .icon(AuiIcon::PanelRight)
                .variant(AuiButtonVariant::Secondary)
                .on_press(move || sheet_open.set(true)),
        )
        .child(
            AuiButton::new("Command Palette")
                .icon(AuiIcon::Command)
                .variant(AuiButtonVariant::Secondary)
                .on_press(move || palette_open.set(true)),
        )
        .child(
            AuiTooltip::new(
                AuiButton::new("Hover for Tooltip")
                    .variant(AuiButtonVariant::Ghost)
                    .icon(AuiIcon::Info),
                "Quick jump across all 27 gallery views",
            )
            .shortcut("⌘K"),
        )
        .child(AuiContextMenu::new(
            view()
                .h(px(34.0))
                .px(px(12.0))
                .rounded(px(8.0))
                .border_1()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .style_with(move |s| {
                    let p = use_aui_palette();
                    s.bg(p.field).border_color(p.line_strong)
                })
                .child(aui_icon_reactive(AuiIcon::MoreHorizontal, 14.0, move || {
                    use_aui_palette().ink_2
                }))
                .child(
                    text("Right-click here (ContextMenu)")
                        .text_size(px(12.0))
                        .style_with(move |s| s.text_color(use_aui_palette().ink_2)),
                ),
            vec![
                AuiContextMenuItem::action("Copy Thread Link")
                    .icon(AuiIcon::Copy)
                    .shortcut("⌘C")
                    .on_select(move || {
                        last_ev.set("ContextMenu: Copy Thread Link".to_string());
                        if let Some(t) = toast {
                            t.info("Copied thread link");
                        }
                    }),
                AuiContextMenuItem::action("Fork Branch")
                    .icon(AuiIcon::GitFork)
                    .shortcut("⇧⌘F")
                    .on_select(move || {
                        last_ev.set("ContextMenu: Fork Branch".to_string());
                    }),
                AuiContextMenuItem::separator(),
                AuiContextMenuItem::action("Delete Thread")
                    .icon(AuiIcon::Trash)
                    .destructive()
                    .on_select(move || {
                        last_ev.set("ContextMenu: Delete Thread".to_string());
                        if let Some(t) = toast {
                            t.warning("Marked thread for deletion");
                        }
                    }),
            ],
        ))
        .child(
            AuiDialog::new(dialog_open, "Promote release v1.0?")
                .subtitle("Publishes crates/aui-nsh tokens and component manifests")
                .body(|| {
                    text("All 21 component manifests passed schema validation and headless tests are green. Continue?")
                        .text_size(px(13.0))
                        .style_with(move |s| s.text_color(use_aui_palette().ink_2))
                })
                .footer(move || {
                    view()
                        .flex()
                        .flex_row()
                        .gap(px(8.0))
                        .child(
                            AuiButton::new("Cancel")
                                .variant(AuiButtonVariant::Ghost)
                                .size(AuiButtonSize::Sm)
                                .on_press(move || dialog_open.set(false)),
                        )
                        .child(
                            AuiButton::new("Promote Release")
                                .variant(AuiButtonVariant::Primary)
                                .size(AuiButtonSize::Sm)
                                .on_press(move || {
                                    dialog_open.set(false);
                                    last_ev.set("Dialog confirmed: Promote Release".to_string());
                                    if let Some(t) = toast {
                                        t.success("Release v1.0 promoted");
                                    }
                                }),
                        )
                }),
        )
        .child(dynamic(move || {
            let side = sheet_side.get();
            AuiSheet::new(sheet_open, "Agent Inspector Drawer")
                .side(side)
                .body(|| {
                    view()
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(AuiTextRow::new("Engine", "NSH 0.8.1 Native").divider())
                        .child(AuiTextRow::new("Motion", "120fps Compositor").divider())
                        .child(AuiTextRow::new("Icons", "90 Vector SVG Paths"))
                })
                .footer(move || {
                    AuiButton::new("Done")
                        .variant(AuiButtonVariant::Primary)
                        .size(AuiButtonSize::Sm)
                        .on_press(move || sheet_open.set(false))
                })
        }));

    let toasts_body = view()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(8.0))
        .child(
            AuiButton::new("Success Toast")
                .variant(AuiButtonVariant::Success)
                .size(AuiButtonSize::Sm)
                .on_press(move || {
                    if let Some(t) = toast {
                        t.success("Saved 4 diff hunks cleanly");
                    }
                    last_ev.set("Toast fired: Success".to_string());
                }),
        )
        .child(
            AuiButton::new("Warning Toast")
                .variant(AuiButtonVariant::Secondary)
                .size(AuiButtonSize::Sm)
                .on_press(move || {
                    if let Some(t) = toast {
                        t.warning("Context window reached 82%");
                    }
                    last_ev.set("Toast fired: Warning".to_string());
                }),
        )
        .child(
            AuiButton::new("Danger Toast")
                .variant(AuiButtonVariant::Danger)
                .size(AuiButtonSize::Sm)
                .on_press(move || {
                    if let Some(t) = toast {
                        t.error("Sandbox command exited with code 1");
                    }
                    last_ev.set("Toast fired: Danger".to_string());
                }),
        )
        .child(
            AuiButton::new("Undoable Toast")
                .variant(AuiButtonVariant::Accent)
                .size(AuiButtonSize::Sm)
                .on_press(move || {
                    if let Some(t) = toast {
                        t.push(
                            AuiToastSpec::new("Archived thread")
                                .description("Supplier onboarding audit")
                                .tone(AuiTone::Accent)
                                .action("Undo", move || {
                                    last_ev.set("Toast Undo action clicked!".to_string());
                                }),
                        );
                    }
                }),
        );

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::OverlaysFeedback, dark))
        .child(event_callout("Overlay event:", last_ev, dark))
        .child(specimen_frame(
            "AuiTabs (Pill & Underline)",
            "Roving arrow-key navigation built on nsh_base::Tabs",
            None,
            tabs_body,
            dark,
        ))
        .child(specimen_frame(
            "AuiDialog, AuiSheet, AuiTooltip, AuiContextMenu & ⌘K CommandPalette",
            "Backdrop-blurred overlays, edge slide drawers, right-click menus, and keyboard-driven Cmd+K launcher",
            Some(
                segmented_control(
                    &[
                        ("Right", AuiSheetSide::Right),
                        ("Left", AuiSheetSide::Left),
                        ("Bottom", AuiSheetSide::Bottom),
                    ],
                    sheet_side,
                    dark,
                )
                .into_element(),
            ),
            overlays_body,
            dark,
        ))
        .child(specimen_frame(
            "AuiToastHost & use_aui_toast()",
            "Sonner-style stacked notifications with hover pause, swipe dismiss, and action callbacks",
            None,
            toasts_body,
            dark,
        ))
}

// =========================================================================
// TRACK A — 3. LAYOUT & SURFACES
// =========================================================================

pub fn layout_surfaces_section(dark: Signal<bool>) -> View {
    let busy = signal(false);
    let split_sizes = signal("Drag the vertical 1px divider between panes…".to_string());

    let split_demo = view()
        .w_full()
        .h(px(200.0))
        .rounded(px(10.0))
        .overflow_hidden()
        .border_1()
        .style_with(move |s| {
            let p = use_aui_palette();
            s.bg(p.surface).border_color(p.line)
        })
        .child(
            AuiSplitPane::horizontal()
                .on_resize(move |sz| {
                    let fmt: Vec<String> = sz.iter().map(|v| format!("{v:.0}px")).collect();
                    split_sizes.set(format!("Resized panes -> [{}]", fmt.join(", ")));
                })
                .panel(
                    AuiSplitPanel::new(
                        view()
                            .w_full()
                            .h_full()
                            .p(px(14.0))
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                text("Left Explorer Pane")
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .style_with(move |s| s.text_color(use_aui_palette().ink)),
                            )
                            .child(
                                text("min_size: 160px")
                                    .text_size(px(11.5))
                                    .style_with(move |s| s.text_color(use_aui_palette().ink_3)),
                            ),
                    )
                    .size(240.0)
                    .min_size(160.0),
                )
                .panel(AuiSplitPanel::new(
                    view()
                        .w_full()
                        .h_full()
                        .p(px(14.0))
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .style_with(move |s| s.bg(use_aui_palette().inset))
                        .child(
                            text("Primary Editor / Thread Pane")
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM)
                                .style_with(move |s| s.text_color(use_aui_palette().ink)),
                        )
                        .child(
                            text("Fluidly shares remaining width with native core drag handling.")
                                .text_size(px(12.0))
                                .style_with(move |s| s.text_color(use_aui_palette().ink_2)),
                        ),
                )),
        );

    let micro_body = view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            view()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(10.0))
                .child(
                    AuiButton::new("Save Changes")
                        .icon(AuiIcon::Check)
                        .variant(AuiButtonVariant::Primary)
                        .loading(busy)
                        .on_press(move || busy.set(!busy.get_untracked())),
                )
                .child(AuiSwitchControl::new(busy).compact().label("Loading state"))
                .child(AuiKbd::new("⌘K"))
                .child(AuiKbd::new("⇧⌘P"))
                .child(AuiKbd::new("Esc"))
                .child(AuiChip::new("crates/aui-nsh").tone(AuiTone::Accent)),
        )
        .child(AuiDivider::horizontal().label("Summary Rows & Skeletons"))
        .child(
            aui_surface_card()
                .w_full()
                .px(px(14.0))
                .child(AuiTextRow::new("Active backend", "macOS AppKit + CoreAnimation").meta("120Hz").divider())
                .child(AuiTextRow::new("Compiled icons", "90 SVG paths").meta("OnceLock cached").divider())
                .child(AuiTextRow::new("Headless suite", "0.8s").meta("AuiClock::instant()")),
        )
        .child(
            view()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(AuiSkeleton::new(14.0).width(220.0))
                .child(AuiSkeleton::new(12.0))
                .child(AuiSkeleton::new(12.0).width(360.0)),
        )
        .child(
            AuiEmptyState::new("No active alerts")
                .icon(AuiIcon::CheckCircle)
                .description("All monitored supplier pipelines are operating within cold-chain tolerances.")
                .action(
                    AuiButton::new("Run diagnostics")
                        .icon(AuiIcon::Play)
                        .variant(AuiButtonVariant::Secondary)
                        .size(AuiButtonSize::Sm),
                ),
        );

    let vlist_body = {
        let ctx = use_aui_theme();
        view().w_full().h(px(210.0)).child(
            AuiVirtualList::new(10_000usize, move |pos| {
                view()
                    .h(px(34.0))
                    .px(px(12.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        text(move || format!("Audit Stream Row #{:05}", pos.index() + 1))
                            .text_size(px(12.5))
                            .font_family("JetBrains Mono, ui-monospace, monospace")
                            .style_with(move |s| s.text_color(ctx.palette().ink)),
                    )
                    .child(
                        text(move || format!("{} / 10,000", pos.index() + 1))
                            .text_size(px(11.0))
                            .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                    )
            })
            .estimated_item_size(34.0)
            .dividers(true)
            .framed(true),
        )
    };

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::LayoutSurfaces, dark))
        .child(event_callout("Split state:", split_sizes, dark))
        .child(specimen_frame(
            "AuiSplitPane (nsh_base::ResizablePanelGroup)",
            "Core-driven 1px hairline divider illuminating to accent on hover/drag",
            None,
            split_demo,
            dark,
        ))
        .child(specimen_frame(
            "AuiVirtualList (10,000 Virtualized Rows · O(viewport) Cell Recycling)",
            "Native nsh_core::virtual_list handling 10k+ rows with hairline dividers and zero full-tree layout",
            None,
            vlist_body,
            dark,
        ))
        .child(specimen_frame(
            "AuiButton (Builder), AuiKbd, AuiDivider, AuiTextRow, AuiSkeleton & AuiEmptyState",
            "Zero-dark-arg v1.0 Fluent Builders reacting directly to AuiRoot theme context",
            None,
            micro_body,
            dark,
        ))
}

// =========================================================================
// TRACK B — 1. MARKDOWN & CITATIONS
// =========================================================================

pub fn markdown_citations_section(replay_epoch: Signal<u64>, dark: Signal<bool>) -> View {
    let streaming_mode = signal(true);
    let last_ev = signal("Click a markdown link or Open source…".to_string());

    let md_source = r#"## Release Readiness Audit

All **4 layers** of `crates/aui-nsh` now share a single Cool Slate token source:

> Design constraint: keep 90%+ of local surface area neutral so status pills and diffs command attention.

- Zero Unicode fallback icons (**90 vector SVG paths**)
- Feature-gated heavy engines (`markdown`, `math`, `code-diff`, `terminal`)

```rust title="app.rs"
AuiRoot::new()
    .theme(AuiTheme::WarmPaper)
    .child(AuiButton::new("Ship v1.0").variant(AuiButtonVariant::Primary))
```"#;

    let ctrl = view()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(
            text("Live stream")
                .text_size(px(11.5))
                .style_with(move |s| s.text_color(use_aui_palette().ink_2)),
        )
        .child(AuiSwitchControl::new(streaming_mode).compact());

    let clock = use_aui_clock();
    let stream_len = signal(md_source.len());
    let stream_timer = stored(None::<Spawned<()>>);
    effect(move || {
        let on = streaming_mode.get();
        let _ep = replay_epoch.get();
        if let Some(t) = stream_timer.replace(None) {
            t.cancel();
        }
        if !on || clock.is_instant() {
            stream_len.set(md_source.len());
        } else {
            stream_len.set(24);
            let total = md_source.len();
            let iv = aui_nsh::motion::aui_every(36, move || {
                let cur = stream_len.get_untracked();
                if cur >= total {
                    if let Some(t) = stream_timer.replace(None) {
                        t.cancel();
                    }
                    return;
                }
                let mut next = (cur + 6).min(total);
                while next < total && !md_source.is_char_boundary(next) {
                    next += 1;
                }
                stream_len.set(next);
            });
            stream_timer.replace(iv);
        }
    });

    let md_body = AuiMarkdown::new(move || {
        let len = stream_len.get().min(md_source.len());
        md_source[..len].to_string()
    })
    .streaming(move || streaming_mode.get() && stream_len.get() < md_source.len())
    .on_link_press(move |url| last_ev.set(format!("Link pressed: {url}")));

    let cite = AuiCitationMatch::new(
        "cit-1",
        "spec/06-aui-nsh-production-design.md",
        "All v1.0 controls read theme reactively via use_aui_theme() — eliminating dark: Signal<bool> threading.",
    )
    .context(
        "Section 4.1 · AuiRoot",
        "Mount AuiRoot once near the top of your application tree:",
        "Supports Light, Dark, WarmPaper, HighContrast, and Custom(AuiPalette).",
    )
    .relevance(3)
    .url("spec/06-aui-nsh-production-design.md");

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::MarkdownCitations, dark))
        .child(event_callout("Event:", last_ev, dark))
        .child(specimen_frame(
            "AuiMarkdown (nsh_base::TextView + AuiCodeBlock)",
            "Restrained H1–H3 scale, streaming unclosed-fence repair, and copyable embedded code blocks",
            Some(ctrl.into_element()),
            md_body,
            dark,
        ))
        .child(specimen_frame(
            "AuiCitationInspector",
            "Matched passage highlight in accent.tint with 3-bar relevance meter and source link",
            None,
            AuiCitationInspector::new(cite)
                .on_open_source(move |u| last_ev.set(format!("Open source: {u}"))),
            dark,
        ))
}

// =========================================================================
// TRACK B — 2. TERMINAL & PERMISSIONS
// =========================================================================

pub fn terminal_permissions_section(replay_epoch: Signal<u64>, dark: Signal<bool>) -> View {
    let toast = use_aui_toast();
    let term_status = signal(AuiTermStatus::Exited(0));
    let risk = signal(AuiRiskLevel::High);
    let last_ev = signal("Switch terminal exit status or decide tool permission…".to_string());

    let term_lines = signal(vec![
        AuiTermLine::ansi("\x1b[1;36m$\x1b[0m \x1b[1mcargo test\x1b[0m \x1b[2m--manifest-path crates/aui-nsh/Cargo.toml --all-features\x1b[0m"),
        AuiTermLine::ansi("   \x1b[1;32mCompiling\x1b[0m aui-nsh v0.2.0 \x1b[2m(/workspace/crates/aui-nsh)\x1b[0m"),
        AuiTermLine::ansi("     \x1b[1;32mRunning\x1b[0m tests/controls_tests.rs \x1b[2m(5 tests)\x1b[0m"),
        AuiTermLine::ansi("     \x1b[1;32mRunning\x1b[0m tests/primitives_v1_tests.rs \x1b[2m(1 test)\x1b[0m"),
        AuiTermLine::ansi("     \x1b[1;32mRunning\x1b[0m tests/track_b_tests.rs \x1b[2m(5 tests)\x1b[0m"),
        AuiTermLine::ansi("test result: \x1b[1;32mok\x1b[0m. 11 passed; 0 failed; \x1b[2mfinished in 0.85s\x1b[0m"),
    ]);

    let term_ctrl = segmented_control(
        &[
            ("Running", AuiTermStatus::Running),
            ("exit 0", AuiTermStatus::Exited(0)),
            ("exit 1", AuiTermStatus::Exited(1)),
        ],
        term_status,
        dark,
    );

    let risk_ctrl = segmented_control(
        &[
            ("Low", AuiRiskLevel::Low),
            ("Medium", AuiRiskLevel::Medium),
            ("High", AuiRiskLevel::High),
        ],
        risk,
        dark,
    );

    let perm_body = dynamic(move || {
        let _ep = replay_epoch.get();
        let r = risk.get();
        AuiPermissionCard::new(
            "shell.exec",
            "Apply production schema migration to primary database cluster",
        )
        .risk(r)
        .payload_preview(
            "{\n  \"command\": \"sqlx migrate run --database-url $PROD_DB\",\n  \"dryRun\": false\n}",
        )
        .on_decide(move |d| {
            last_ev.set(format!("Permission decision: {d:?}"));
            if let Some(t) = toast {
                match d {
                    AuiPermissionDecision::Denied => t.warning("Tool execution denied"),
                    _ => t.success(format!("Policy recorded: {d:?}")),
                };
            }
        })
    });

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::TerminalPermissions, dark))
        .child(event_callout("Decision / Output:", last_ev, dark))
        .child(specimen_frame(
            "AuiTerminalStream",
            "Collapsible command console with live spinner / exit status pill and semantic line colors",
            Some(term_ctrl.into_element()),
            AuiTerminalStream::new(
                "cargo test --all-features",
                term_lines,
                term_status,
            )
            .elapsed("0.85s")
            .on_copy(move |txt| {
                last_ev.set(format!("Copied {} chars of terminal output", txt.len()));
            }),
            dark,
        ))
        .child(specimen_frame(
            "AuiPermissionCard",
            "3-tier risk badge + structured payload preview + Deny / Allow once / Always allow",
            Some(risk_ctrl.into_element()),
            perm_body,
            dark,
        ))
}

// =========================================================================
// TRACK B — 3. WORKSPACE, CODEDIFF & ARTIFACT VIEWER
// =========================================================================

pub fn workspace_codediff_section(replay_epoch: Signal<u64>, dark: Signal<bool>) -> View {
    let toast = use_aui_toast();
    let selected_file = signal(Some("crates/aui-nsh/src/theme.rs".to_string()));
    let last_ev = signal("Click files, switch Unified/Split diff, or accept hunks…".to_string());

    let files = vec![
        AuiFileNode::dir(
            "crates/aui-nsh",
            "crates/aui-nsh",
            vec![
                AuiFileNode::dir(
                    "crates/aui-nsh/src",
                    "src",
                    vec![
                        AuiFileNode::file("crates/aui-nsh/src/lib.rs", "lib.rs")
                            .status(AuiFileStatus::Modified),
                        AuiFileNode::file("crates/aui-nsh/src/theme.rs", "theme.rs")
                            .status(AuiFileStatus::AgentEditing),
                        AuiFileNode::file("crates/aui-nsh/src/shell.rs", "shell.rs")
                            .status(AuiFileStatus::Added),
                    ],
                ),
                AuiFileNode::file("crates/aui-nsh/Cargo.toml", "Cargo.toml")
                    .status(AuiFileStatus::Modified),
            ],
        ),
        AuiFileNode::file("README.md", "README.md"),
    ];

    let hunks = vec![
        AuiCodeHunk::new(
            "hunk-theme",
            "@@ -14,3 +14,4 @@ pub enum AuiTheme",
            vec![
                AuiCodeDiffLine::ctx(14, 14, "pub enum AuiTheme {"),
                AuiCodeDiffLine::del(15, "    Light, Dark,"),
                AuiCodeDiffLine::add(15, "    Light, Dark, WarmPaper, HighContrast,"),
                AuiCodeDiffLine::add(16, "    Custom(AuiPalette),"),
                AuiCodeDiffLine::ctx(16, 17, "}"),
            ],
        ),
        AuiCodeHunk::new(
            "hunk-root",
            "@@ -42,2 +43,3 @@ impl AuiRoot",
            vec![
                AuiCodeDiffLine::del(42, "provide_aui_theme(dark);"),
                AuiCodeDiffLine::add(43, "provide_aui_theme_signal(theme_sig);"),
                AuiCodeDiffLine::add(44, "provide_aui_toast(self.toast_anchor);"),
            ],
        ),
    ];

    let versions = vec![
        AuiArtifactVersion::new(
            "v1",
            "rust",
            "Initial single-theme root provider without toast host.",
            "pub fn root(dark: Signal<bool>) {\n    provide_aui_theme(dark);\n}",
            "- old()\n+ provide_aui_theme(dark)",
        ),
        AuiArtifactVersion::new(
            "v2",
            "rust",
            "Production AuiRoot with multi-preset AuiTheme, AuiClock, and Sonner ToastHost.",
            "AuiRoot::new()\n    .theme(AuiTheme::WarmPaper)\n    .clock(AuiClock::live())\n    .child(workspace())",
            "- provide_aui_theme(dark);\n+ AuiRoot::new().theme(AuiTheme::WarmPaper)",
        ),
    ];

    let diff_view = dynamic(move || {
        let _ep = replay_epoch.get();
        AuiCodeDiffEditor::new("crates/aui-nsh/src/theme.rs", hunks.clone()).on_apply(move |ids| {
            last_ev.set(format!("Written hunks: {ids:?}"));
            if let Some(t) = toast {
                t.success(format!("Applied {} diff hunks", ids.len()));
            }
        })
    });

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::WorkspaceCodeDiff, dark))
        .child(event_callout("Workspace event:", last_ev, dark))
        .child(
            view()
                .w_full()
                .flex()
                .flex_row()
                .items_start()
                .gap(px(16.0))
                .child(
                    view().w(px(270.0)).flex_shrink_0().child(
                        AuiFileTree::new(files, selected_file)
                            .title("Explorer")
                            .default_expanded(vec!["crates/aui-nsh", "crates/aui-nsh/src"])
                            .on_select(move |p| last_ev.set(format!("Opened file: {p}"))),
                    ),
                )
                .child(view().flex_1().min_w(px(0.0)).child(diff_view)),
        )
        .child(specimen_frame(
            "AuiCodeDiffEditor::from_texts (Native nsh_base::diff_view · imara-diff + syntect)",
            "Real Myers/Histogram diff engine with syntect highlighting, word-level markers, and live hunk accept/revert",
            None,
            AuiCodeDiffEditor::from_texts(
                "crates/aui-nsh/src/shell.rs",
                "pub fn root(dark: Signal<bool>) {\n    provide_aui_theme(dark);\n    let status = \"legacy\";\n}\n",
                "pub fn root(theme: Signal<AuiTheme>) {\n    let ctx = provide_aui_theme_signal(theme);\n    let status = ctx.theme.get().label();\n}\n",
            )
            .height(170.0)
            .on_apply(move |_| {
                last_ev.set("Native diff_view changes applied".to_string());
            }),
            dark,
        ))
        .child(specimen_frame(
            "AuiArtifactViewer (v1 / v2 · Preview / Source / Diff)",
            "Versioned artifact inspection surface for generated code, documents, and diffs",
            None,
            AuiArtifactViewer::new("AuiRoot.rs", versions),
            dark,
        ))
}

// =========================================================================
// TRACK B — 4. SWARM, TOKEN BUDGET & MULTIMODAL VOICE BAR
// =========================================================================

pub fn swarm_budget_voice_section(_replay_epoch: Signal<u64>, dark: Signal<bool>) -> View {
    let voice_rec = signal(false);
    let transcript = signal("Summarize Q4 cold-chain supplier risks and draft restock orders".to_string());
    let attachments = signal(vec![
        AuiAttachment::image("shot-1", "dashboard-capture.png"),
        AuiAttachment::file("csv-2", "suppliers-q4.csv"),
    ]);
    let last_ev = signal("Expand subagents, hover token meters, or test voice bar…".to_string());

    let agents = vec![
        AuiSubagentNode::new("r1", "Researcher", "Gemini Pro", AuiSubagentStatus::Done)
            .summary("Scanned 60 supplier records and verified cold-chain certs.")
            .metrics("12.4k tok", "2.8s")
            .steps(vec![
                "read_table(suppliers.csv) -> 60 rows",
                "verify_certs(cold_chain) -> 58 valid, 2 expiring",
            ]),
        AuiSubagentNode::new("c1", "Coder", "Gemini Pro", AuiSubagentStatus::Running)
            .summary("Implementing Track B primitives and headless tests.")
            .metrics("19.1k tok", "6.2s")
            .steps(vec![
                "edit_file(src/primitives/code_diff_editor.rs)",
                "cargo test --all-features (running…)",
            ]),
        AuiSubagentNode::new("v1", "Verifier", "Gemini Flash", AuiSubagentStatus::Failed)
            .summary("Caught missing PartialEq on ToastEntry; fixed in retry.")
            .metrics("3.2k tok", "1.1s")
            .steps(vec!["validate-manifests.py -> 21/21 OK"]),
    ];

    let budgets = view()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(28.0))
        .child(AuiTokenBudgetMeter::new(54_000, 128_000).breakdown(38_000, 16_000, 22_000, 0.142))
        .child(AuiTokenBudgetMeter::new(100_000, 128_000).breakdown(74_000, 26_000, 41_000, 0.289))
        .child(AuiTokenBudgetMeter::new(121_000, 128_000).breakdown(91_000, 30_000, 52_000, 0.364));

    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(page_intro(GalleryPage::SwarmBudgetVoice, dark))
        .child(event_callout("Orchestration event:", last_ev, dark))
        .child(specimen_frame(
            "AuiSubagentTree",
            "Multi-agent swarm execution tree with vertical rails, role badges, and spring-collapsible steps",
            None,
            AuiSubagentTree::new("Production Upgrade Swarm", agents),
            dark,
        ))
        .child(specimen_frame(
            "AuiTokenBudgetMeter (42% Neutral · 78% Warning · 95% Danger)",
            "Hover any 4px threshold bar to inspect input / output / cache tokens and USD cost",
            None,
            budgets,
            dark,
        ))
        .child(specimen_frame(
            "AuiMultimodalVoiceBar",
            "Removable image/file attachment chips + 16-bar compositor animated voice waveform",
            None,
            AuiMultimodalVoiceBar::new(voice_rec, transcript, attachments)
                .on_end(move |t| last_ev.set(format!("Voice transcript captured: \"{t}\""))),
            dark,
        ))
}
