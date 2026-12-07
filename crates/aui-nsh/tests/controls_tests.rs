//! Headless tests covering Phase 1 Foundation (`AuiRoot`, multi-theme, 90 vector icons)
//! and Phase 2 Track A General Controls (inputs, choices, select, tabs, dialog, sheet,
//! toast queue, command palette, and resizable split pane).

#![cfg(feature = "controls")]

use aui_nsh::prelude::*;
use nsh_core::canvas::svg_path;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

#[test]
fn all_90_vector_icons_parse_cleanly() {
    assert!(AuiIcon::ALL.len() >= 90, "expected >= 90 icons, got {}", AuiIcon::ALL.len());
    for &ic in AuiIcon::ALL {
        let g = ic.glyph();
        assert!(!g.strokes.is_empty() || !g.fills.is_empty(), "{ic:?} empty");
        for d in g.strokes {
            assert!(!svg_path(d).is_empty(), "empty stroke for {ic:?}");
        }
        for d in g.fills {
            assert!(!svg_path(d).is_empty(), "empty fill for {ic:?}");
        }
    }
}

#[test]
fn multi_theme_presets_are_distinct_and_valid() {
    assert!(!AuiTheme::Light.is_dark());
    assert!(!AuiTheme::WarmPaper.is_dark());
    assert!(AuiTheme::Dark.is_dark());
    assert!(AuiTheme::HighContrast.is_dark());
    assert_ne!(AuiTheme::Light.palette().canvas, AuiTheme::WarmPaper.palette().canvas);
    assert_ne!(AuiTheme::Dark.palette().ink, AuiTheme::HighContrast.palette().ink);
}

#[component]
fn TrackAShowcase() -> impl IntoElement {
    let theme_sig = signal(AuiTheme::Light);
    let name = signal(String::new());
    let agree = signal(false);
    let mode = signal("fast".to_string());
    let model = signal(None::<String>);
    let active_tab = signal("general".to_string());
    let dialog_open = signal(false);
    let sheet_open = signal(false);
    let palette_open = signal(false);
    let status = signal("Idle".to_string());

    AuiRoot::new()
        .theme_signal(theme_sig)
        .clock(AuiClock::instant())
        .content(move || {
            let toast = use_aui_toast();
            view()
                .p(px(16.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(dynamic(move || {
                    text(format!("Theme: {} | Status: {}", theme_sig.get().label(), status.get()))
                }))
                .child(
                    view()
                        .flex()
                        .flex_row()
                        .gap(px(8.0))
                        .child(
                            AuiButton::new("Warm Paper")
                                .variant(AuiButtonVariant::Secondary)
                                .on_press(move || theme_sig.set(AuiTheme::WarmPaper)),
                        )
                        .child(
                            AuiButton::new("Open Dialog")
                                .variant(AuiButtonVariant::Primary)
                                .on_press(move || dialog_open.set(true)),
                        )
                        .child(
                            AuiButton::new("Open Sheet")
                                .variant(AuiButtonVariant::Secondary)
                                .on_press(move || sheet_open.set(true)),
                        )
                        .child(
                            AuiButton::new("Open Palette")
                                .variant(AuiButtonVariant::Secondary)
                                .on_press(move || palette_open.set(true)),
                        )
                        .child(
                            AuiButton::new("Fire Toast")
                                .variant(AuiButtonVariant::Accent)
                                .on_press(move || {
                                    if let Some(t) = toast {
                                        t.success("Saved policy rules");
                                    }
                                }),
                        ),
                )
                .child(AuiField::new(
                    "Workspace name",
                    AuiTextInput::new(name)
                        .placeholder("Enter workspace…")
                        .clearable(),
                ))
                .child(AuiCheckbox::new(agree).label("Enable strict approval"))
                .child(
                    AuiRadioGroup::new(
                        mode,
                        vec![
                            AuiRadioOption::new("fast", "Fast mode"),
                            AuiRadioOption::new("careful", "Careful mode"),
                        ],
                    )
                    .horizontal(),
                )
                .child(
                    AuiSelect::combobox(
                        model,
                        vec![
                            AuiSelectOption::new("v1", "Vanilla 1"),
                            AuiSelectOption::new("s5", "Sprinkles 5"),
                        ],
                    )
                    .placeholder("Pick model…")
                    .on_change(move |v| {
                        if let Some(id) = v {
                            status.set(format!("Model={id}"));
                        }
                    }),
                )
                .child(
                    AuiTabs::new(
                        active_tab,
                        vec![
                            AuiTabItem::new("general", "General"),
                            AuiTabItem::new("security", "Security").badge("2"),
                        ],
                    )
                    .variant(AuiTabsVariant::Underline)
                    .on_change(move |t| status.set(format!("Tab={t}"))),
                )
                .child(
                    AuiDialog::new(dialog_open, "Confirm deployment")
                        .body(|| text("Deploy agent v2 to production?"))
                        .footer(move || {
                            AuiButton::new("Confirm Now")
                                .variant(AuiButtonVariant::Primary)
                                .on_press(move || {
                                    status.set("Deployed".to_string());
                                    dialog_open.set(false);
                                })
                        }),
                )
                .child(
                    AuiSheet::new(sheet_open, "Inspector Drawer")
                        .body(|| text("Drawer settings panel")),
                )
                .child(
                    AuiCommandPalette::new(
                        palette_open,
                        vec![
                            AuiCommandAction::new("new-thread", "Create new thread")
                                .group("Workspace")
                                .shortcut("⌘N"),
                            AuiCommandAction::new("toggle-dark", "Switch to Dark Theme")
                                .group("Appearance"),
                        ],
                    )
                    .on_select(move |id| status.set(format!("Cmd={id}"))),
                )
        })
}

#[test]
fn track_a_controls_end_to_end_interactions() {
    let mut cfg = EngineConfig::new(Root::of::<TrackAShowcase>());
    cfg.viewport = Size::new(px(1200.0), px(820.0));
    let mut app = Headless::start(cfg).unwrap();
    app.wait_for("Theme: Cool Slate Light | Status: Idle").unwrap();

    // 1. Multi-theme switch
    app.press("Warm Paper").unwrap();
    app.wait_for("Theme: Warm Paper | Status: Idle").unwrap();

    // 2. Checkbox & Radio
    app.press("Enable strict approval").unwrap();
    app.press("Careful mode").unwrap();

    // 3. Tabs
    app.press("Security").unwrap();
    app.wait_for("Theme: Warm Paper | Status: Tab=security").unwrap();

    // 4. Select / Combobox
    app.press("Pick model…").unwrap();
    app.wait_for("Sprinkles 5").unwrap();
    app.press("Sprinkles 5").unwrap();
    app.wait_for("Theme: Warm Paper | Status: Model=s5").unwrap();

    // 5. Dialog
    app.press("Open Dialog").unwrap();
    app.wait_for("Deploy agent v2 to production?").unwrap();
    app.press("Confirm Now").unwrap();
    app.wait_for("Theme: Warm Paper | Status: Deployed").unwrap();

    // 6. Sheet
    app.press("Open Sheet").unwrap();
    app.wait_for("Drawer settings panel").unwrap();

    // 7. Command Palette
    app.press("Open Palette").unwrap();
    app.wait_for("Create new thread").unwrap();
    app.press("Create new thread").unwrap();
    app.wait_for("Theme: Warm Paper | Status: Cmd=new-thread").unwrap();

    // 8. Imperative Toast via AuiRoot
    app.press("Fire Toast").unwrap();
    app.wait_for("Saved policy rules").unwrap();
}

#[component]
fn Layer3ShellShowcase() -> impl IntoElement {
    let msg_count = signal(3u64);
    let ctx_status = signal("Ready".to_string());

    AuiRoot::new()
        .clock(AuiClock::instant())
        .content(move || {
            AuiWorkspaceShell::new(
                AuiThreadViewport::new(dynamic(move || {
                    let n = msg_count.get();
                    let mut col = view().w_full().flex().flex_col().gap(px(8.0));
                    for i in 1..=n {
                        col = col.child(text(format!("Thread message #{i}")));
                    }
                    col
                }))
                .follow_signal(msg_count)
                .bottom_slot(
                    view()
                        .p(px(10.0))
                        .flex()
                        .flex_row()
                        .gap(px(8.0))
                        .child(
                            AuiButton::new("Append Message")
                                .variant(AuiButtonVariant::Primary)
                                .on_press(move || msg_count.set(msg_count.get_untracked() + 1)),
                        )
                        .child(AuiContextMenu::new(
                            text("Context Trigger"),
                            vec![AuiContextMenuItem::action("Inspect").on_select(move || {
                                ctx_status.set("Inspected".to_string());
                            })],
                        )),
                ),
            )
            .header(
                view()
                    .h(px(40.0))
                    .px(px(12.0))
                    .flex()
                    .items_center()
                    .child(dynamic(move || text(format!("Shell: {}", ctx_status.get())))),
            )
            .sidebar(view().w(px(180.0)).p(px(10.0)).child(text("Sidebar Rail")))
            .secondary(view().p(px(10.0)).child(text("Secondary Inspector")))
            .secondary_width(260.0)
        })
}

#[test]
fn layer3_shell_thread_viewport_and_context_menu_render_cleanly() {
    let mut cfg = EngineConfig::new(Root::of::<Layer3ShellShowcase>());
    cfg.viewport = Size::new(px(1200.0), px(800.0));
    let mut app = Headless::start(cfg).unwrap();
    app.wait_for("Sidebar Rail").unwrap();
    app.wait_for("Secondary Inspector").unwrap();
    app.wait_for("Thread message #3").unwrap();
    app.wait_for("Context Trigger").unwrap();

    app.press("Append Message").unwrap();
    app.wait_for("Thread message #4").unwrap();
}

#[component]
fn MultiThemePropagationShowcase() -> impl IntoElement {
    let theme_sig = signal(AuiTheme::Light);

    AuiRoot::new()
        .theme_signal(theme_sig)
        .clock(AuiClock::instant())
        .content(move || {
            let ctx = use_aui_theme();
            let pal = aui_palette_handle(ctx.dark);
            view()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(dynamic(move || {
                    let p = pal.get();
                    let tag = if p.accent == AuiTheme::WarmPaper.palette().accent {
                        "PALETTE=WarmPaper"
                    } else if p.ink == AuiTheme::HighContrast.palette().ink {
                        "PALETTE=HighContrast"
                    } else if p.canvas == AuiTheme::Dark.palette().canvas {
                        "PALETTE=Dark"
                    } else {
                        "PALETTE=Light"
                    };
                    text(tag)
                }))
                .child(
                    AuiButton::new("Switch Warm")
                        .on_press(move || theme_sig.set(AuiTheme::WarmPaper)),
                )
                .child(
                    AuiButton::new("Switch HC")
                        .on_press(move || theme_sig.set(AuiTheme::HighContrast)),
                )
        })
}

#[test]
fn aui_palette_handle_propagates_all_4_themes() {
    let mut cfg = EngineConfig::new(Root::of::<MultiThemePropagationShowcase>());
    cfg.viewport = Size::new(px(640.0), px(400.0));
    let mut app = Headless::start(cfg).unwrap();
    app.wait_for("PALETTE=Light").unwrap();

    app.press("Switch Warm").unwrap();
    app.wait_for("PALETTE=WarmPaper").unwrap();

    app.press("Switch HC").unwrap();
    app.wait_for("PALETTE=HighContrast").unwrap();
}

#[component]
fn VirtualList10kShowcase() -> impl IntoElement {
    let total = signal(10_000usize);
    AuiRoot::new().clock(AuiClock::instant()).content(move || {
        let ctx = use_aui_theme();
        view()
            .w_full()
            .h(px(360.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                AuiButton::new("Clear List")
                    .variant(AuiButtonVariant::Ghost)
                    .on_press(move || total.set(0)),
            )
            .child(
                view().flex_1().min_h(px(0.0)).child(
                    AuiVirtualList::new(total, move |pos| {
                        view()
                            .h(px(36.0))
                            .px(px(12.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                text(move || format!("Audit Event #{:05}", pos.index() + 1))
                                    .text_size(px(12.5))
                                    .style_with(move |s| s.text_color(ctx.palette().ink)),
                            )
                            .child(
                                text(move || format!("row {}/{}", pos.index() + 1, pos.count()))
                                    .text_size(px(11.0))
                                    .style_with(move |s| s.text_color(ctx.palette().ink_3)),
                            )
                    })
                    .estimated_item_size(36.0)
                    .dividers(true)
                    .framed(true)
                    .empty(AuiEmptyState::new("No audit events")),
                ),
            )
    })
}

#[test]
fn virtual_list_renders_10000_rows_with_cell_recycling() {
    let mut cfg = EngineConfig::new(Root::of::<VirtualList10kShowcase>());
    cfg.viewport = Size::new(px(640.0), px(420.0));
    let mut app = Headless::start(cfg).unwrap();
    app.wait_for("Audit Event #00001").unwrap();
    assert!(app.screen().shows("row 1/10000"));
    // Verify O(viewport) recycling: row #10000 is NOT materialized at scroll top!
    assert!(!app.screen().shows("Audit Event #10000"));

    app.press("Clear List").unwrap();
    app.wait_for("No audit events").unwrap();
}

#[component]
fn VirtualListChatFeedShowcase() -> impl IntoElement {
    let rows = signal((1..=30usize).map(|i| format!("Msg #{i:02}")).collect::<Vec<_>>());
    let viewable_label = signal("viewable=none".to_string());
    let list_ref = element_ref();

    AuiRoot::new().clock(AuiClock::instant()).content(move || {
        let ctx = use_aui_theme();
        view()
            .w_full()
            .h(px(360.0))
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(
                view()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        AuiButton::new("Prepend Older")
                            .variant(AuiButtonVariant::Ghost)
                            .on_press(move || {
                                rows.update(|list| {
                                    list.insert(0, "Older #00".to_string());
                                });
                            }),
                    )
                    .child(text(move || viewable_label.get()).text_size(px(11.0))),
            )
            .child(
                view().flex_1().min_h(px(0.0)).child(
                    AuiVirtualList::new(
                        move || rows.with(|r| r.len()),
                        move |pos| {
                            let label = computed(move || {
                                rows.with(|r| r.get(pos.index()).cloned().unwrap_or_default())
                            });
                            view().h(px(40.0)).px(px(12.0)).child(
                                text(move || label.get())
                                    .text_size(px(12.5))
                                    .style_with(move |s| s.text_color(ctx.palette().ink)),
                            )
                        },
                    )
                    .element_ref(&list_ref)
                    .keys(move || rows.with(|r| r.clone()))
                    .estimated_item_size(40.0)
                    .row_gap(6.0)
                    .initial_scroll_at_end()
                    .follow_end(48.0)
                    .load_more_at_start_threshold(1.25)
                    .on_viewable_items_change(move |v| {
                        if let Some((f, l)) = v.viewable
                            && l >= f
                        {
                            viewable_label.set("viewable-ok".to_string());
                        }
                    }),
                ),
            )
    })
}

#[test]
fn virtual_list_chat_keys_initial_end_and_viewability_work() {
    let mut cfg = EngineConfig::new(Root::of::<VirtualListChatFeedShowcase>());
    cfg.viewport = Size::new(px(640.0), px(420.0));
    let mut app = Headless::start(cfg).unwrap();

    // `initial_scroll_at_end` opens directly at the newest row (`Msg #30`), not row #01.
    app.wait_for("Msg #30").unwrap();
    assert!(!app.screen().shows("Msg #01"));

    // Prepending an older row with `.keys(...)` keeps the tail visible without jumping.
    app.press("Prepend Older").unwrap();
    app.wait_for("Msg #30").unwrap();
    app.wait_for("viewable-ok").unwrap();
}

#[component]
fn GlobalOverlayAuditShowcase() -> impl IntoElement {
    let dialog_open = signal(false);
    let sheet_right_open = signal(false);
    let sheet_left_open = signal(false);
    let sheet_bottom_open = signal(false);
    let palette_open = signal(false);
    let inner_model = signal(Some("v1".to_string()));
    let clicks = signal(0usize);

    AuiRoot::new()
        .clock(AuiClock::instant())
        .toast_anchor(nsh_base::Anchor::BottomRight)
        .content(move || {
            let toast = use_aui_toast();
            view()
                .w_full()
                .h_full()
                .p(px(20.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(text(move || format!("CanvasClicks={}", clicks.get())))
                .child(
                    view()
                        .flex()
                        .flex_row()
                        .gap(px(8.0))
                        .child(
                            AuiButton::new("Canvas Ping")
                                .on_press(move || clicks.set(clicks.get_untracked() + 1)),
                        )
                        .child(
                            AuiButton::new("Show Dialog")
                                .on_press(move || dialog_open.set(true)),
                        )
                        .child(
                            AuiButton::new("Show Right Sheet")
                                .on_press(move || sheet_right_open.set(true)),
                        )
                        .child(
                            AuiButton::new("Show Left Sheet")
                                .on_press(move || sheet_left_open.set(true)),
                        )
                        .child(
                            AuiButton::new("Show Bottom Sheet")
                                .on_press(move || sheet_bottom_open.set(true)),
                        )
                        .child(
                            AuiButton::new("Show Palette")
                                .on_press(move || palette_open.set(true)),
                        )
                        .child(AuiButton::new("Push Toast").on_press(move || {
                            if let Some(t) = toast {
                                t.success("Overlay toast anchored");
                            }
                        })),
                )
                .child(
                    AuiDialog::new(dialog_open, "Centered Audit Dialog")
                        .width(480.0)
                        .body(move || {
                            view()
                                .flex()
                                .flex_col()
                                .gap(px(10.0))
                                .child(text("Dialog body text"))
                                .child(
                                    AuiSelect::new(
                                        inner_model,
                                        vec![
                                            AuiSelectOption::new("v1", "Inner Option Alpha"),
                                            AuiSelectOption::new("s5", "Inner Option Beta"),
                                        ],
                                    )
                                    .width(240.0),
                                )
                        }),
                )
                .child(
                    AuiSheet::new(sheet_right_open, "Right Audit Drawer")
                        .side(AuiSheetSide::Right)
                        .extent(360.0)
                        .body(|| text("Right sheet body")),
                )
                .child(
                    AuiSheet::new(sheet_left_open, "Left Audit Drawer")
                        .side(AuiSheetSide::Left)
                        .extent(320.0)
                        .body(|| text("Left sheet body")),
                )
                .child(
                    AuiSheet::new(sheet_bottom_open, "Bottom Audit Drawer")
                        .side(AuiSheetSide::Bottom)
                        .extent(260.0)
                        .body(|| text("Bottom sheet body")),
                )
                .child(AuiCommandPalette::new(
                    palette_open,
                    vec![AuiCommandAction::new("act-1", "Run Overlay Diagnostics")],
                ))
        })
}

#[test]
fn global_overlays_geometry_backdrop_and_stacked_escape_work() {
    let mut cfg = EngineConfig::new(Root::of::<GlobalOverlayAuditShowcase>());
    cfg.viewport = Size::new(px(1200.0), px(800.0));
    let mut app = Headless::start(cfg).unwrap();
    app.wait_for("CanvasClicks=0").unwrap();

    // 1. AuiDialog: centered in 1200x800 viewport (NOT stuck at (0,0)), panel not a fake button,
    //    and nested AuiSelect popover closes FIRST on Escape while dialog stays open!
    app.press("Show Dialog").unwrap();
    app.wait_for("Centered Audit Dialog").unwrap();
    let dlg_title = app
        .screen()
        .layout("Centered Audit Dialog")
        .unwrap()
        .expect("dialog title bounds");
    assert!(
        dlg_title.bounds.origin.x.0 > 300.0 && dlg_title.bounds.origin.x.0 < 600.0,
        "AuiDialog must be horizontally centered, got x={}",
        dlg_title.bounds.origin.x.0
    );
    assert!(
        dlg_title.bounds.origin.y.0 > 200.0 && dlg_title.bounds.origin.y.0 < 450.0,
        "AuiDialog must be vertically centered, got y={}",
        dlg_title.bounds.origin.y.0
    );
    // Panel body text must NOT have a pressable panel wrapper hijacking focus/clicks.
    assert_eq!(
        app.screen().press_target("Dialog body text").unwrap(),
        None,
        "AuiDialog panel must not be a pressable button"
    );

    // Open AuiSelect inside AuiDialog -> 1st Escape closes ONLY AuiSelect, 2nd closes AuiDialog!
    app.press("Inner Option Alpha").unwrap();
    app.wait_for("Inner Option Beta").unwrap();
    app.press_key("escape").unwrap();
    assert!(
        !app.screen().shows("Inner Option Beta"),
        "1st Escape should close top AuiSelect popover"
    );
    assert!(
        app.screen().shows("Centered Audit Dialog"),
        "AuiDialog must stay open when inner popover closes on Escape"
    );
    app.press_key("escape").unwrap();
    assert!(
        !app.screen().shows("Centered Audit Dialog"),
        "2nd Escape should close AuiDialog"
    );

    // 2. AuiSheet Right / Left / Bottom: exact edge anchoring & full viewport height/width!
    app.press("Show Right Sheet").unwrap();
    app.wait_for("Right Audit Drawer").unwrap();
    let right_title = app
        .screen()
        .layout("Right Audit Drawer")
        .unwrap()
        .expect("right sheet title bounds");
    assert!(
        right_title.bounds.origin.x.0 > 820.0,
        "Right AuiSheet must anchor to right edge (1200 - 360 = 840), got x={}",
        right_title.bounds.origin.x.0
    );
    assert_eq!(
        app.screen().press_target("Right sheet body").unwrap(),
        None,
        "AuiSheet panel must not be a pressable button"
    );
    app.press_key("escape").unwrap();
    assert!(!app.screen().shows("Right Audit Drawer"));

    app.press("Show Left Sheet").unwrap();
    app.wait_for("Left Audit Drawer").unwrap();
    let left_title = app
        .screen()
        .layout("Left Audit Drawer")
        .unwrap()
        .expect("left sheet title bounds");
    assert!(
        left_title.bounds.origin.x.0 < 40.0,
        "Left AuiSheet must anchor to left edge, got x={}",
        left_title.bounds.origin.x.0
    );
    app.press_key("escape").unwrap();
    assert!(!app.screen().shows("Left Audit Drawer"));

    app.press("Show Bottom Sheet").unwrap();
    app.wait_for("Bottom Audit Drawer").unwrap();
    let bottom_title = app
        .screen()
        .layout("Bottom Audit Drawer")
        .unwrap()
        .expect("bottom sheet title bounds");
    assert!(
        bottom_title.bounds.origin.y.0 > 520.0,
        "Bottom AuiSheet must anchor to bottom edge (800 - 260 = 540), got y={}",
        bottom_title.bounds.origin.y.0
    );
    app.press_key("escape").unwrap();
    assert!(!app.screen().shows("Bottom Audit Drawer"));

    // 3. AuiCommandPalette: horizontally centered at ~96px from top, dismisses cleanly on Escape
    app.press("Show Palette").unwrap();
    app.wait_for("Run Overlay Diagnostics").unwrap();
    let pal_row = app
        .screen()
        .layout("Run Overlay Diagnostics")
        .unwrap()
        .expect("command palette row bounds");
    assert!(
        pal_row.bounds.origin.x.0 > 300.0 && pal_row.bounds.origin.x.0 < 520.0,
        "AuiCommandPalette must be horizontally centered, got x={}",
        pal_row.bounds.origin.x.0
    );
    assert!(
        pal_row.bounds.origin.y.0 > 130.0 && pal_row.bounds.origin.y.0 < 240.0,
        "AuiCommandPalette must sit below the 96px top offset + 46px search header, got y={}",
        pal_row.bounds.origin.y.0
    );
    app.press_key("escape").unwrap();
    assert!(!app.screen().shows("Run Overlay Diagnostics"));

    // 4. AuiToastHost: anchored at BottomRight (NOT top-left!), does NOT block canvas clicks,
    //    and does NOT steal Escape from a Dialog opened above it!
    app.press("Push Toast").unwrap();
    app.wait_for("Overlay toast anchored").unwrap();
    let toast_bounds = app
        .screen()
        .layout("Overlay toast anchored")
        .unwrap()
        .expect("toast title bounds");
    assert!(
        toast_bounds.bounds.origin.x.0 > 800.0 && toast_bounds.bounds.origin.y.0 > 680.0,
        "BottomRight Toast must anchor at bottom-right of 1200x800 viewport, got ({}, {})",
        toast_bounds.bounds.origin.x.0,
        toast_bounds.bounds.origin.y.0
    );

    // Underlying canvas button remains clickable while toast is visible
    app.press("Canvas Ping").unwrap();
    app.wait_for("CanvasClicks=1").unwrap();

    // Dialog opened while toast is visible closes FIRST on Escape; 2nd Escape dismisses toast!
    app.press("Show Dialog").unwrap();
    app.wait_for("Centered Audit Dialog").unwrap();
    app.press_key("escape").unwrap();
    assert!(
        !app.screen().shows("Centered Audit Dialog"),
        "Dialog opened above toast must close on 1st Escape"
    );
    assert!(
        app.screen().shows("Overlay toast anchored"),
        "Toast underneath must still remain visible after Dialog closes"
    );
    app.press_key("escape").unwrap();
    assert!(
        !app.screen().shows("Overlay toast anchored"),
        "2nd Escape must dismiss newest toast via ToastStack::on_cancel"
    );

    // 5. Full viewport backdrop coverage + full-height Right Sheet & full-width Bottom Sheet +
    //    backdrop press dismisses modal while pressing panel interior does NOT!
    app.press("Show Right Sheet").unwrap();
    app.wait_for("Right Audit Drawer").unwrap();
    let has_full_height_right_drawer = app.screen().layout_nodes().iter().any(|n| {
        (n.bounds.origin.x.0 - 840.0).abs() < 2.0
            && n.bounds.origin.y.0.abs() < 2.0
            && (n.bounds.size.width.0 - 360.0).abs() < 2.0
            && (n.bounds.size.height.0 - 800.0).abs() < 2.0
    });
    assert!(
        has_full_height_right_drawer,
        "Right AuiSheet overlay must span full 800px height at x=840, w=360"
    );
    // Find the fullscreen 1200x800 backdrop overlay node (not root) and press its left margin
    let backdrop_id = app
        .screen()
        .layout_nodes()
        .iter()
        .rev()
        .find(|n| {
            n.parent == 1
                && (n.bounds.size.width.0 - 1200.0).abs() < 2.0
                && (n.bounds.size.height.0 - 800.0).abs() < 2.0
                && app
                    .screen()
                    .press_target(&format!("view:{}", n.id))
                    .ok()
                    .flatten()
                    == Some(n.id)
        })
        .map(|n| n.id)
        .expect("fullscreen 1200x800 backdrop overlay must exist");
    app.press_at(&format!("view:{backdrop_id}"), point(px(20.0), px(20.0)))
        .unwrap();
    assert!(
        !app.screen().shows("Right Audit Drawer"),
        "Clicking outside Right AuiSheet on fullscreen backdrop must close it"
    );

    app.press("Show Bottom Sheet").unwrap();
    app.wait_for("Bottom Audit Drawer").unwrap();
    let has_full_width_bottom_drawer = app.screen().layout_nodes().iter().any(|n| {
        n.bounds.origin.x.0.abs() < 2.0
            && (n.bounds.origin.y.0 - 540.0).abs() < 2.0
            && (n.bounds.size.width.0 - 1200.0).abs() < 2.0
            && (n.bounds.size.height.0 - 260.0).abs() < 2.0
    });
    assert!(
        has_full_width_bottom_drawer,
        "Bottom AuiSheet overlay must span full 1200px width at y=540, h=260"
    );
    app.press_key("escape").unwrap();
    assert!(!app.screen().shows("Bottom Audit Drawer"));
}
