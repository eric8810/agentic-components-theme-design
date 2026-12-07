//! Headless end-to-end tests covering all 20 views of the AUI NSH Component Gallery.

use nsh_core::prelude::{Size, px};
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start() -> Headless {
    let mut cfg = EngineConfig::new(Root::of::<aui_example_nsh::TestApp>());
    cfg.viewport = Size::new(px(1360.0), px(900.0));
    let mut app = Headless::start(cfg).unwrap();
    app.wait_for("Live NSH Compositor Preview").unwrap();
    app
}

#[test]
fn system_pages_overview_foundations_icons_motion_and_atoms() {
    let mut app = start();
    assert!(app.screen().shows("Agent Primitives"));
    assert!(app.screen().shows("Vector SVG Icons"));

    // Foundations
    app.press("Foundations").unwrap();
    app.wait_for("Surfaces & Hairline Borders").unwrap();
    assert!(app.screen().shows("Single-Hue Tag & Status Derivation"));
    assert!(app.screen().shows("Multi-Layer Elevation Stack"));

    // Icons (all 65 vector icons)
    app.press("Icons").unwrap();
    app.wait_for("Complete Vector Icon Catalog").unwrap();
    assert!(app.screen().shows("AuiIcon::Sparkle"));
    app.press("BrandCone").unwrap();
    app.wait_for("AuiIcon::BrandCone").unwrap();

    // Motion & Overlays
    app.press("Motion & Overlays").unwrap();
    app.wait_for("Compositor Entrances & Press Physics").unwrap();
    assert!(app.screen().shows("Native Overlays (Popover & HoverCard)"));
    app.press("Open native Popover").unwrap();
    app.wait_for("Anchored NSH Overlay").unwrap();

    // Atoms (all 12 reusable atoms)
    app.press("Atoms").unwrap();
    app.wait_for("AuiButton & AuiIconButton").unwrap();
    assert!(app.screen().shows("AuiGlideMenu"));
    assert!(app.screen().shows("AuiCodeBlock"));
    app.press("Primary").unwrap();
    app.wait_for("AuiButton(Primary) pressed").unwrap();
}

#[test]
fn conversation_primitives_loading_thinking_streaming_tools_and_prompt() {
    let mut app = start();

    // LoadingState
    app.press("LoadingState >> nth=0").unwrap();
    app.wait_for("Side-by-Side Pixel Matrices").unwrap();
    app.press("Surfer").unwrap();
    app.wait_for("Running long batch…").unwrap();

    // ThinkingState
    app.press("ThinkingState").unwrap();
    app.wait_for("Staged Reasoning Trace").unwrap();
    app.press("Coding").unwrap();
    app.wait_for("on_settled() fired for Coding").unwrap();

    // StreamingText
    app.press("StreamingText").unwrap();
    app.wait_for("Live Word-by-Word Prose Stream").unwrap();
    app.press("10 sources").unwrap();
    app.wait_for("Scoop Data").unwrap();
    app.press("Which flavors sell best in winter").unwrap();
    app.wait_for("on_follow_up(\"Which flavors sell best in winter\")").unwrap();

    // ToolChips
    app.press("ToolChips").unwrap();
    app.wait_for("4 tool calls, 2 messages").unwrap();
    assert!(app.screen().shows("ChurnSchedule.tsx"));

    // PromptBar
    app.press("PromptBar").unwrap();
    app.wait_for("Agent Prompt Composer").unwrap();
    app.press("Compact").unwrap();
    app.wait_for("Agent Prompt Composer").unwrap();
}

#[test]
fn decision_primitives_approval_recommendation_tasks_diff_and_selection() {
    let mut app = start();

    // ApprovalCard
    app.press("ApprovalCard >> nth=0").unwrap();
    app.wait_for("How many flavors should we launch?").unwrap();
    app.press("Three (core line)").unwrap();
    app.wait_for("Which mix-ins should we stock?").unwrap();
    app.press("Chocolate chips").unwrap();
    app.press("Next").unwrap();
    app.wait_for("Which market do we enter first?").unwrap();
    app.press("Scoop shops").unwrap();
    app.wait_for("Approved -> Q1=[0], Q2=[0], Q3=[2]").unwrap();

    // RecommendationCard
    app.press("RecommendationCard").unwrap();
    app.wait_for("Want me to place this restock order?").unwrap();
    app.press("Alternatives").unwrap();
    app.wait_for("Switch to Vanilla Madagascar").unwrap();
    app.press("Accept").unwrap();
    app.wait_for("Accepted").unwrap();

    // TaskRows
    app.press("TaskRows").unwrap();
    app.wait_for("Verified vendor records").unwrap();
    app.press("List").unwrap();
    app.wait_for("Build reorder task list").unwrap();

    // DiffTable
    app.press("DiffTable").unwrap();
    app.wait_for("Proposed menu cleanup").unwrap();
    app.press("Rocky Road").unwrap();
    app.wait_for("Apply 2 changes").unwrap();
    app.press("Apply 2 changes").unwrap();
    app.wait_for("Applied").unwrap();

    // SelectionActions
    app.press("SelectionActions").unwrap();
    app.wait_for("Improve").unwrap();
    app.press("Improve").unwrap();
    app.wait_for("Keep").unwrap();
    app.press("Keep").unwrap();
}

#[test]
fn artifact_and_shell_primitives_insights_context_agent_records_and_sidebar() {
    let mut app = start();

    // InsightCards
    app.press("InsightCards >> nth=0").unwrap();
    app.wait_for("Pistachio vs. Mint Chip").unwrap();

    // ContextCards
    app.press("ContextCards").unwrap();
    app.wait_for("Vendor onboarding rule").unwrap();
    assert!(app.screen().shows("Dairy Onboarding SOP.pdf"));

    // AgentScreen
    app.press("AgentScreen").unwrap();
    app.wait_for("cityportal.gov/parking/appeals/A4471902").unwrap();
    assert!(app.screen().shows("Citation #A4471902"));

    // RecordsTable
    app.press("RecordsTable").unwrap();
    app.wait_for("Aurora Scoops — Reykjavík").unwrap();
    assert!(app.screen().shows("60 suppliers"));
    app.press("Gelato").unwrap();
    app.wait_for("17 suppliers").unwrap();

    // SidebarNav
    app.press("SidebarNav").unwrap();
    app.wait_for("Framed SidebarNav Specimen").unwrap();
    app.press("Parking ticket appeal").unwrap();
    app.wait_for("on_select_recent(\"appeal\", \"Parking ticket appeal\")").unwrap();
}

#[test]
fn v1_expansion_track_a_and_track_b_pages_and_command_palette() {
    let mut app = start();

    // 1. Forms & Inputs (Track A)
    app.press("Forms & Inputs").unwrap();
    app.wait_for("AuiField, AuiTextInput & AuiTextarea").unwrap();
    app.press("Balanced").unwrap();

    // 2. Overlays & Feedback (Track A: Dialog + Toast + CommandPalette)
    app.press("Overlays & Feedback").unwrap();
    app.wait_for("AuiToastHost & use_aui_toast()").unwrap();
    app.press("Success Toast").unwrap();
    app.wait_for("Saved 4 diff hunks cleanly").unwrap();
    app.press("Open Dialog").unwrap();
    app.wait_for("Promote release v1.0?").unwrap();
    app.press("Promote Release").unwrap();
    app.wait_for("Dialog confirmed: Promote Release").unwrap();

    // 3. Layout & Surfaces (Track A: SplitPane + EmptyState)
    app.press("Layout & Surfaces").unwrap();
    app.wait_for("AuiSplitPane (nsh_base::ResizablePanelGroup)").unwrap();
    assert!(app.screen().shows("No active alerts"));

    // 4. Markdown & Citations (Track B)
    app.press("Markdown & Citations").unwrap();
    app.wait_for("Release Readiness Audit").unwrap();
    app.press("Open source").unwrap();
    app.wait_for("Open source: spec/06-aui-nsh-production-design.md").unwrap();

    // 5. Terminal & Permissions (Track B)
    app.press("Terminal & Permissions").unwrap();
    app.wait_for("AuiTerminalStream").unwrap();
    app.press("Allow once").unwrap();
    app.wait_for("Permission decision: AllowedOnce").unwrap();

    // 6. Workspace & CodeDiff (Track B)
    app.press("Workspace & CodeDiff").unwrap();
    app.wait_for("AuiArtifactViewer (v1 / v2 · Preview / Source / Diff)").unwrap();
    app.press("Accept Hunk >> nth=0").unwrap();
    app.wait_for("Write 1 hunks").unwrap();

    // 7. Swarm, Budget & Voice (Track B)
    app.press("Swarm, Budget & Voice").unwrap();
    app.wait_for("Production Upgrade Swarm").unwrap();
    app.press("Start Voice").unwrap();
    app.wait_for("End").unwrap();

    // 8. Global Command Palette Jump + Theme switch
    app.press("Jump").unwrap();
    app.wait_for("Theme: Warm Paper").unwrap();
    app.press("Theme: Warm Paper").unwrap();
    app.wait_for("Warm Paper").unwrap();
}
