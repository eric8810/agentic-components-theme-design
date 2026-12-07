//! Phase 4 headless integration tests covering all 10 Track B Next-Gen Agent Primitives.

#![cfg(all(feature = "primitives", feature = "workspace"))]

use aui_nsh::prelude::*;
use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

#[test]
fn streaming_markdown_repair_closes_unclosed_code_fence() {
    let raw = "Hello\n```rust\nfn main() {}";
    let fixed = repair_streaming_markdown(raw);
    assert!(fixed.ends_with("\n```"));
    assert_eq!(repair_streaming_markdown("```rs\nok\n```"), "```rs\nok\n```");
    assert_eq!(repair_streaming_markdown("Hello **bold"), "Hello **bold**");
    assert_eq!(repair_streaming_markdown("Use `cargo"), "Use `cargo`");
}

#[test]
fn markdown_incremental_block_splitter_preserves_fences() {
    let raw = "## Title\n\nFirst paragraph.\n\n```rust\nfn a() {}\n\nfn b() {}\n```\n\nTrailing draft";
    let (settled, active) = split_markdown_blocks(raw);
    assert_eq!(settled.len(), 3);
    assert_eq!(settled[0], "## Title");
    assert_eq!(settled[1], "First paragraph.");
    assert!(settled[2].contains("fn a() {}") && settled[2].contains("fn b() {}"));
    assert_eq!(active, "Trailing draft");
}

#[cfg(feature = "terminal")]
#[test]
fn terminal_vt_emulator_parses_ansi_colors_bold_and_cr_overwrite() {
    let spans = parse_ansi_line("\x1b[1;32mOK\x1b[0m \x1b[38;2;12;140;255mblue\x1b[0m");
    assert!(spans.iter().any(|s| s.text == "OK" && s.bold && s.fg == Some(AuiAnsiColor::Indexed(2))));
    assert!(spans.iter().any(|s| s.text == "blue" && s.fg == Some(AuiAnsiColor::Rgb(12, 140, 255))));

    let lines = parse_ansi_stream("step 1\rstep 2\ndone\n", 80);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].iter().map(|s| s.text.as_str()).collect::<String>(), "step 2");
    assert_eq!(lines[1].iter().map(|s| s.text.as_str()).collect::<String>(), "done");
}

#[cfg(feature = "code-diff")]
#[component]
fn NativeDiffShowcase() -> impl IntoElement {
    AuiRoot::new().clock(AuiClock::instant()).child(
        AuiCodeDiffEditor::from_texts(
            "src/theme.rs",
            "pub enum Theme {\n    Light,\n}\n",
            "pub enum Theme {\n    Light,\n    WarmPaper,\n}\n",
        )
        .height(220.0),
    )
}

#[cfg(feature = "code-diff")]
#[test]
fn native_diff_view_computes_stats_and_switches_layout() {
    let mut cfg = EngineConfig::new(Root::of::<NativeDiffShowcase>());
    cfg.viewport = Size::new(px(900.0), px(500.0));
    let mut app = Headless::start(cfg).unwrap();
    app.wait_for("src/theme.rs").unwrap();
    app.wait_for("imara-diff · syntect").unwrap();
    app.wait_for("+1").unwrap();
    app.press("Split").unwrap();
    app.press("Apply changes").unwrap();
    app.wait_for("Patch applied").unwrap();
}

#[component]
fn TrackBShowcase() -> impl IntoElement {
    let log = signal("Idle".to_string());
    let term_lines = signal(vec![
        AuiTermLine::stdout("Compiling aui-nsh v0.2.0"),
        AuiTermLine::success("test result: ok. 12 passed; 0 failed"),
    ]);
    let term_status = signal(AuiTermStatus::Exited(0));
    let selected_file = signal(None::<String>);
    let voice_rec = signal(false);
    let voice_text = signal("Deploy staging build".to_string());
    let attachments = signal(vec![AuiAttachment::image("img-1", "mockup.png")]);

    let tree = vec![AuiFileNode::dir(
        "src",
        "src",
        vec![
            AuiFileNode::file("src/lib.rs", "lib.rs").status(AuiFileStatus::Modified),
            AuiFileNode::file("src/theme.rs", "theme.rs").status(AuiFileStatus::AgentEditing),
        ],
    )];

    let hunks = vec![AuiCodeHunk::new(
        "hunk-1",
        "@@ -12,2 +12,2 @@",
        vec![
            AuiCodeDiffLine::del(12, "let timeout = 5;"),
            AuiCodeDiffLine::add(12, "let timeout = 15;"),
        ],
    )];

    let versions = vec![
        AuiArtifactVersion::new("v1", "rust", "Initial draft", "fn v1() {}", "- old\n+ v1"),
        AuiArtifactVersion::new("v2", "rust", "Polished version", "fn v2() {}", "- v1\n+ v2"),
    ];

    let agents = vec![
        AuiSubagentNode::new("a1", "Researcher", "Gemini Pro", AuiSubagentStatus::Done)
            .summary("Audited 12 APIs")
            .metrics("4.2k tok", "2.1s")
            .steps(vec!["Read theme.rs", "Verified token contrast"]),
        AuiSubagentNode::new("a2", "Coder", "Gemini Pro", AuiSubagentStatus::Running)
            .summary("Writing controls")
            .metrics("8.1k tok", "4.4s"),
    ];

    let cite = AuiCitationMatch::new(
        "c1",
        "spec/06-aui-nsh-production-design.md",
        "All controls read theme reactively via use_aui_theme().",
    )
    .context("Section 4.1", "Root mounting:", "No dark threading.")
    .url("spec/06-aui-nsh-production-design.md");

    AuiRoot::new()
        .clock(AuiClock::instant())
        .child(
            scroll().w_full().h_full().child(
                view()
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .child(dynamic(move || text(format!("TrackB: {}", log.get()))))
                    .child(AuiMarkdown::new(
                        "### Architecture Note\nUses `nsh-base` headless behaviors.",
                    ))
                    .child(AuiTerminalStream::new("cargo test --all", term_lines, term_status))
                    .child(
                        AuiFileTree::new(tree, selected_file)
                            .title("Workspace")
                            .default_expanded(vec!["src"])
                            .on_select(move |p| log.set(format!("File:{p}"))),
                    )
                    .child(
                        AuiCodeDiffEditor::new("src/config.rs", hunks)
                            .on_apply(move |ids| log.set(format!("Hunks:{ids:?}"))),
                    )
                    .child(
                        AuiPermissionCard::new("shell.exec", "Run database migration")
                            .risk(AuiRiskLevel::High)
                            .payload_preview("{\"cmd\": \"migrate --apply\"}")
                            .on_decide(move |d| log.set(format!("Perm:{d:?}"))),
                    )
                    .child(AuiTokenBudgetMeter::new(72_000, 128_000))
                    .child(AuiSubagentTree::new("Swarm Run #4", agents))
                    .child(AuiArtifactViewer::new("router.rs", versions))
                    .child(
                        AuiCitationInspector::new(cite)
                            .on_open_source(move |u| log.set(format!("Open:{u}"))),
                    )
                    .child(
                        AuiMultimodalVoiceBar::new(voice_rec, voice_text, attachments)
                            .on_end(move |t| log.set(format!("Voice:{t}"))),
                    ),
            ),
        )
}

#[test]
fn track_b_all_10_next_gen_primitives_interact_cleanly() {
    let mut cfg = EngineConfig::new(Root::of::<TrackBShowcase>());
    cfg.viewport = Size::new(px(1200.0), px(2800.0));
    let mut app = Headless::start(cfg).unwrap();
    app.wait_for("TrackB: Idle").unwrap();

    // 1. Markdown + Terminal + TokenBudget + SubagentTree rendered
    assert!(app.screen().shows("Architecture Note"));
    assert!(app.screen().shows("cargo test --all"));
    assert!(app.screen().shows("exit 0"));
    assert!(app.screen().shows("Swarm Run #4"));
    assert!(app.screen().shows("56%"));

    // 2. FileTree selection
    app.press("lib.rs").unwrap();
    app.wait_for("TrackB: File:src/lib.rs").unwrap();

    // 3. CodeDiffEditor Accept Hunk + Write
    app.press("Accept Hunk").unwrap();
    app.wait_for("Write 1 hunks").unwrap();
    app.press("Write 1 hunks").unwrap();
    app.wait_for("TrackB: Hunks:[\"hunk-1\"]").unwrap();

    // 4. PermissionCard decision
    app.press("Allow once").unwrap();
    app.wait_for("TrackB: Perm:AllowedOnce").unwrap();

    // 5. ArtifactViewer mode switch
    app.press("Source").unwrap();
    app.wait_for("fn v2() {}").unwrap();

    // 6. CitationInspector open source
    app.press("Open source").unwrap();
    app.wait_for("TrackB: Open:spec/06-aui-nsh-production-design.md")
        .unwrap();

    // 7. VoiceBar start + end
    app.press("Start Voice").unwrap();
    app.wait_for("End").unwrap();
    app.press("End").unwrap();
    app.wait_for("TrackB: Voice:Deploy staging build").unwrap();
}

#[component]
fn ProductionChatControlsShowcase() -> impl IntoElement {
    let thinking_open = signal(false);
    let action_log = signal("Action: none".to_string());

    AuiRoot::new().clock(AuiClock::live()).content(move || {
        provide_aui_markdown_theme();
        let ctx = use_aui_theme();
        let agents = vec![
            AuiSubagentNode::new("sub-42", "Debugger", "DeepSeek V4", AuiSubagentStatus::Done)
                .summary("Root cause verified")
                .metrics("1.4k tok", "1.8s"),
        ];

        view()
            .w_full()
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(text(move || action_log.get()).text_size(px(12.0)))
            .child(
                AuiThinkingState::new()
                    .streaming(false)
                    .open(thinking_open)
                    .done_label("Thought for 1.5s")
                    .rows_reactive(|| vec![ThinkingRow::new("Inspecting historical cache")])
                    .on_toggle(move || thinking_open.set(!thinking_open.get_untracked())),
            )
            .child(
                AuiMarkdown::new("Single-view paragraph with **highlight target** inside.")
                    .single_view(true)
                    .streaming(false)
                    .extensions(|| {
                        vec![AuiMarkdownExtension::pattern(
                            "hit",
                            "(?i)highlight target",
                        )]
                    })
                    .render_custom(move |node| {
                        text(format!("[HIT:{}]", node.text))
                            .text_size(px(13.0))
                            .style_with(move |s| s.text_color(ctx.palette().accent_ink))
                    }),
            )
            .child(
                AuiSubagentTree::new("Delegations", agents)
                    .settled_badge("All done")
                    .action_label("Open Tab")
                    .on_action(move |id| action_log.set(format!("Action: open:{id}"))),
            )
    })
}

#[test]
fn production_controlled_thinking_single_view_markdown_and_subagent_action_work() {
    let mut cfg = EngineConfig::new(Root::of::<ProductionChatControlsShowcase>());
    cfg.viewport = Size::new(px(900.0), px(720.0));
    let mut app = Headless::start(cfg).unwrap();

    // 1. Controlled settled `AuiThinkingState` under `AuiClock::live()` does NOT replay or auto-open.
    app.wait_for("Thought for 1.5s").unwrap();
    assert!(
        !app.screen().shows("Inspecting historical cache"),
        "controlled settled thinking must stay collapsed under live clock"
    );
    app.press("Thought for 1.5s").unwrap();
    app.wait_for("Inspecting historical cache").unwrap();

    // 2. Single-view `AuiMarkdown` applies custom extensions cleanly.
    app.wait_for("[HIT:highlight target]").unwrap();

    // 3. `AuiSubagentTree` action button fires cleanly with agent ID.
    assert!(app.screen().shows("All done"));
    app.press("Open Tab").unwrap();
    app.wait_for("Action: open:sub-42").unwrap();
}

#[component]
fn StreamingLifecyclePolishShowcase() -> impl IntoElement {
    let md_streaming = signal(true);
    let md_done_count = signal(0usize);
    let think_streaming = signal(true);
    let diff_closed = signal(false);

    AuiRoot::new().clock(AuiClock::instant()).content(move || {
        provide_aui_markdown_theme();
        view()
            .w_full()
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(text(move || {
                format!(
                    "MdDone={} | DiffClosed={}",
                    md_done_count.get(),
                    diff_closed.get()
                )
            }))
            .child(
                AuiButton::new("Finish Streams").on_press(move || {
                    md_streaming.set(false);
                    think_streaming.set(false);
                }),
            )
            .child(
                AuiThinkingState::new()
                    .streaming(think_streaming)
                    .active_label("Thinking live...")
                    .done_label("Thought complete")
                    .rows_reactive(|| vec![ThinkingRow::new("Streaming reasoning row")]),
            )
            .child(
                AuiMarkdown::new("Live single-view markdown content.")
                    .single_view(true)
                    .streaming(md_streaming)
                    .on_done(move || md_done_count.set(md_done_count.get_untracked() + 1)),
            )
            .child(
                AuiCodeDiffEditor::new(
                    "patch.rs",
                    vec![AuiCodeHunk::new(
                        "h1",
                        "@@ -1,1 +1,1 @@",
                        vec![
                            AuiCodeDiffLine::del(1, "old();"),
                            AuiCodeDiffLine::add(1, "new();"),
                        ],
                    )],
                )
                .show_footer(false)
                .close_label("Close Diff")
                .on_close(move || diff_closed.set(true)),
            )
    })
}

#[test]
fn single_view_on_done_uncontrolled_thinking_and_hunk_diff_close_work() {
    let mut cfg = EngineConfig::new(Root::of::<StreamingLifecyclePolishShowcase>());
    cfg.viewport = Size::new(px(900.0), px(720.0));
    let mut app = Headless::start(cfg).unwrap();

    // 1. Single-view `AuiMarkdown::on_done` does NOT fire prematurely while streaming=true.
    app.wait_for("MdDone=0 | DiffClosed=false").unwrap();

    // 2. Uncontrolled `AuiThinkingState::streaming(true)` starts open, can be manually toggled
    //    while streaming, and auto-collapses when `streaming` turns false!
    app.wait_for("Streaming reasoning row").unwrap();
    app.press("Thinking live...").unwrap();
    assert!(!app.screen().shows("Streaming reasoning row"));
    app.press("Thinking live...").unwrap();
    app.wait_for("Streaming reasoning row").unwrap();

    app.press("Finish Streams").unwrap();
    app.wait_for("MdDone=1 | DiffClosed=false").unwrap();
    app.wait_for("Thought complete").unwrap();
    assert!(
        !app.screen().shows("Streaming reasoning row"),
        "uncontrolled thinking must auto-collapse when streaming transitions true -> false"
    );

    // 3. `AuiCodeDiffEditor` Hunks path honors `show_footer(false)` and `on_close`.
    assert!(!app.screen().shows("Apply 0 Hunks"));
    app.press("Close Diff").unwrap();
    app.wait_for("MdDone=1 | DiffClosed=true").unwrap();
}
