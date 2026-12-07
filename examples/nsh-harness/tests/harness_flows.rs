//! Comprehensive headless UI flow tests for the 1:1 NSH Ice Cream Harness built on `aui-nsh`.

use nsh_core::prelude::{Size, px};
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start() -> Headless {
    let mut cfg = EngineConfig::new(Root::of::<aui_harness_nsh::TestApp>());
    cfg.viewport = Size::new(px(1360.0), px(920.0));
    let mut app = Headless::start(cfg).unwrap();
    app.wait_for("Hello Shane").unwrap();
    app
}

#[test]
fn home_empty_state_shuffle_workspace_menu_and_use_modal() {
    let mut app = start();
    assert!(app.screen().shows("What can I help you with?"));
    assert!(app.screen().shows("Appeal my parking ticket"));
    assert!(app.screen().shows("Show me our supplier records"));
    assert!(app.screen().shows("What urgent to-dos need my attention this morning?"));

    // 1. Shuffle rotates suggestions
    app.press("Shuffle").unwrap();
    app.wait_for("Prep a summary of my workload").unwrap();
    assert!(app.screen().shows("Find the ticket about the flavor page redesign"));
    assert!(app.screen().shows("Draft the batch restock function"));

    // 2. Open native Popover WorkspaceMenu
    app.press("Ice Cream").unwrap();
    app.wait_for("Workspace settings").unwrap();
    app.press("Gelato Lab").unwrap();
    app.wait_for("Gelato Lab").unwrap();

    // 3. Open "Use this" modal with backdrop blur & copy prompt
    app.press("Use this").unwrap();
    app.wait_for("Fork this harness").unwrap();
    assert!(app.screen().shows("git clone https://github.com/slev12397/beautiful-ui.git"));
    app.press("Copy instructions").unwrap();
    app.wait_for("Copied to clipboard").unwrap();
}

#[test]
fn suppliers_workspace_60_records_filters_property_config_and_ai_competitors() {
    let mut app = start();

    // Open Supplier records workspace
    app.press("Supplier records").unwrap();
    app.wait_for("Aurora Scoops — Reykjavík").unwrap();
    assert!(app.screen().shows("60 suppliers"));
    assert!(app.screen().shows("Gelato"));
    assert!(app.screen().shows("Wholesale"));
    assert!(app.screen().shows("Dairy-free"));

    // Switch to Gelato view filter
    app.press("Gelato").unwrap();
    app.wait_for("17 suppliers").unwrap();

    // Open Property configuration inspector & toggle Grounding / Recompute
    app.press("Configure").unwrap();
    app.wait_for("Property configuration").unwrap();
    assert!(app.screen().shows("Gelato suppliers"));
    assert!(app.screen().shows("Sprinkles 5"));

    // Add AI Competitors column via + New property popover
    app.press("New property").unwrap();
    app.wait_for("AI Enrich Column").unwrap();
    app.press("Run").unwrap();
    app.wait_for("Competitors").unwrap();
    app.wait_for("Frost & Ladle, Cirrus Scoops").unwrap();
}

#[test]
fn appeal_todos_workload_and_find_ticket_scenarios() {
    let mut app = start();

    // 1. Parking ticket appeal -> ThinkingState + AgentScreen right pane
    app.press("Parking ticket appeal").unwrap();
    app.wait_for("Filed the appeal").unwrap();
    assert!(app.screen().shows("cityportal.gov/parking/appeals/A4471902"));
    assert!(app.screen().shows("Citation #A4471902"));

    // 2. Urgent to-dos -> RecommendationCard + TaskRows right pane
    app.press("Urgent to-dos this morning").unwrap();
    app.wait_for("Want me to place this restock order?").unwrap();
    assert!(app.screen().shows("Verified vendor records"));
    app.press("Alternatives").unwrap();
    app.wait_for("Switch to Vanilla Madagascar").unwrap();
    app.press("Accept").unwrap();
    app.wait_for("Accepted").unwrap();

    // 3. Workload summary -> StreamingText + 3-page InsightCards carousel
    app.press("Workload summary").unwrap();
    app.wait_for("Pistachio vs. Mint Chip").unwrap();
    app.press("10 sources").unwrap();
    app.wait_for("Scoop Data").unwrap();

    // 4. Flavor page ticket -> ThinkingState(Search) + ContextCards right pane
    app.press("Flavor page ticket").unwrap();
    app.wait_for("Vendor onboarding rule").unwrap();
    assert!(app.screen().shows("Dairy Onboarding SOP.pdf"));
}

#[test]
fn offboarding_approval_restock_tools_diff_table_and_selection_rewrite() {
    let mut app = start();

    // 1. Off-board a supplier -> ApprovalCard multi-question + auto-advance
    app.press("Off-board a supplier").unwrap();
    app.wait_for("How many flavors should we launch?").unwrap();
    app.press("Three (core line)").unwrap();
    app.wait_for("Which mix-ins should we stock?").unwrap();
    app.press("Chocolate chips").unwrap();
    app.press("Waffle bits").unwrap();
    app.press("Next").unwrap();
    app.wait_for("Which market do we enter first?").unwrap();
    app.press("Scoop shops").unwrap();
    app.wait_for("Approved").unwrap();

    // 2. Batch restock -> ToolChips + CodeBlock
    app.press("Batch restock function").unwrap();
    app.wait_for("4 tool calls, 2 messages").unwrap();
    assert!(app.screen().shows("ChurnSchedule.ts"));

    // 3. Propose flavor edits -> DiffTable toggle & Apply
    app.press("Propose flavor edits").unwrap();
    app.wait_for("Proposed menu cleanup").unwrap();
    assert!(app.screen().shows("Apply 3 changes"));
    app.press("Rocky Road").unwrap();
    app.wait_for("Apply 2 changes").unwrap();
    app.press("Apply 2 changes").unwrap();
    app.wait_for("Applied").unwrap();

    // 4. Rewrite -> SelectionActions Improve & Keep
    app.press("New chat").unwrap();
    app.wait_for("Hello Shane").unwrap();
    app.press("Shuffle").unwrap();
    app.press("Shuffle").unwrap();
    app.wait_for("Tighten this launch note").unwrap();
    app.press("Tighten this launch note").unwrap();
    app.wait_for("Improve").unwrap();
    app.press("Improve").unwrap();
    app.wait_for("Keep").unwrap();
    app.press("Keep").unwrap();
}

#[test]
fn v1_flagship_themes_command_palette_and_track_b_scenarios() {
    let mut app = start();

    // 1. Cycle to Warm Paper theme preset and verify Toast notification
    app.press("Cool Slate Light").unwrap();
    app.wait_for("Warm Paper").unwrap();
    app.wait_for("Theme: Warm Paper").unwrap();

    // 2. Open ⌘K Command Palette and launch Deploy schema migration (Track B)
    app.press("Command").unwrap();
    app.wait_for("New chat thread").unwrap();
    app.press("Deploy schema migration >> nth=1").unwrap();
    app.wait_for("Tool permission required").unwrap();
    app.wait_for("Migration Swarm").unwrap();
    app.wait_for("Schema Planner").unwrap();
    // Terminal must NOT have run prior to human approval
    assert!(!app.screen().shows("60 supplier records verified · 0 schema regressions"));

    // Approve migration -> updates badge, runs terminal stream & fires Toast
    app.press("Allow once").unwrap();
    app.wait_for("Allowed once").unwrap();
    app.wait_for("60 supplier records verified · 0 schema regressions").unwrap();
    app.wait_for("Migration approved and completed").unwrap();

    // 3. Open Review v1.0 theme diff via sidebar recents -> CodeDiffEditor + FileTree + Citation
    app.press("Review v1.0 theme diff").unwrap();
    app.wait_for("Accept Hunk").unwrap();
    app.wait_for("Workspace files").unwrap();
    app.press("Accept Hunk >> nth=0").unwrap();
    app.wait_for("Accepted").unwrap();
}
