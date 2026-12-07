package main

import (
	"image/png"
	"os"
	"path/filepath"
	"testing"

	"github.com/egoist/mygo/ui"
)

func TestHomeEmptyStateAndShuffle(t *testing.T) {
	app := newHarnessApp()
	tt := ui.NewTester(app.view, 1320, 840)

	if !tt.HasText("Hello Shane") || !tt.HasText("What can I help you with?") {
		t.Fatalf("expected Home greeting, got %q", tt.Texts())
	}
	if !tt.HasText("Appeal my parking ticket") || !tt.HasText("Show me our supplier records") {
		t.Fatalf("expected initial suggestions on Home")
	}
	if !tt.HasText("Connect your apps for a better experience") || !tt.HasText("Shuffle suggestions") {
		t.Fatalf("expected secondary links on Home")
	}

	if err := tt.Click("Shuffle suggestions"); err != nil {
		t.Fatalf("click Shuffle suggestions: %v", err)
	}
	if !tt.HasText("Prep a summary of my workload") || !tt.HasText("Draft the batch restock function") {
		t.Fatalf("expected shuffled suggestions after 1st click, got %q", tt.Texts())
	}

	if err := tt.Click("Shuffle suggestions"); err != nil {
		t.Fatalf("click Shuffle suggestions 2nd time: %v", err)
	}
	if !tt.HasText("Tighten this launch note") {
		t.Fatalf("expected wrap-around suggestion 'Tighten this launch note'")
	}
}

func TestMultiTabOpenSwitchAndCloseToHome(t *testing.T) {
	app := newHarnessApp()
	tt := ui.NewTester(app.view, 1320, 840)

	// Open Workload summary in Tab 1
	if err := tt.Click("Workload summary"); err != nil {
		t.Fatalf("click Workload summary: %v", err)
	}
	if !tt.HasText("Pistachio is your fastest-growing flavor") || !tt.HasText("Insights") || !tt.HasText("Mint Chip") {
		t.Fatalf("expected workload StreamingText + InsightCards")
	}

	// Cycle InsightCards pages: Compare -> Anomaly (toggle Usage) -> Allocation (pick CHOC)
	if err := tt.Click("Next insight"); err != nil {
		t.Fatalf("next insight (anomaly): %v", err)
	}
	if !tt.HasText("High freezer spend") || !tt.HasText("$2,112 threshold") {
		t.Fatalf("expected Anomaly card")
	}
	if err := tt.Click("Usage"); err != nil {
		t.Fatalf("toggle anomaly Usage: %v", err)
	}
	if !tt.HasText("82 kWh threshold") {
		t.Fatalf("expected 82 kWh threshold after clicking Usage")
	}
	if err := tt.Click("Next insight"); err != nil {
		t.Fatalf("next insight (allocation): %v", err)
	}
	if !tt.HasText("Vanilla allocation") || !tt.HasText("$51,785") {
		t.Fatalf("expected Allocation card")
	}
	if err := tt.Click("CHOC"); err != nil {
		t.Fatalf("select CHOC allocation segment: %v", err)
	}
	if !tt.HasText("$16,278") {
		t.Fatalf("expected $16,278 after selecting CHOC segment")
	}

	// Open Batch restock function in Tab 2
	if err := tt.Click("Batch restock function"); err != nil {
		t.Fatalf("click Batch restock function: %v", err)
	}
	if len(app.chats) != 2 {
		t.Fatalf("expected 2 open tabs, got %d", len(app.chats))
	}
	if !tt.HasText("4 tool calls, 2 messages") {
		t.Fatalf("expected ToolChips in restock scenario")
	}
	if err := tt.Click("Show diff for ChurnSchedule.tsx"); err != nil {
		t.Fatalf("open diff preview: %v", err)
	}
	if !tt.HasText("const slots = coldSlots(week);") {
		t.Fatalf("expected ChurnSchedule.tsx diff preview lines")
	}

	// Close Tab 2 -> back to Tab 1; close Tab 1 -> back to Home Empty State
	if err := tt.Click("Close tab"); err != nil {
		t.Fatalf("close tab 2: %v", err)
	}
	if len(app.chats) != 1 || app.activeChat().Title != "Workload summary" {
		t.Fatalf("expected to return to Workload summary tab")
	}
	if err := tt.Click("Close tab"); err != nil {
		t.Fatalf("close last tab: %v", err)
	}
	if !tt.HasText("Hello Shane") || !tt.HasText("What can I help you with?") {
		t.Fatalf("expected closing last tab to return to Home empty state")
	}
}

func TestSuppliersSpreadsheetWorkspaceAndPropertyConfig(t *testing.T) {
	app := newHarnessApp()
	tt := ui.NewTester(app.view, 1320, 840)

	if err := tt.Click("Supplier records"); err != nil {
		t.Fatalf("click Supplier records: %v", err)
	}
	if !tt.HasText("Aurora Scoops — Reykjavík") || !tt.HasText("Chat") || !tt.HasText("Sort & filter") {
		t.Fatalf("expected Spreadsheet Workspace mode with RecordsTable and docked Chat")
	}

	// Click Gelato 17 view -> swaps right pane to PropertyConfig Inspector
	if err := tt.Click("Gelato 17"); err != nil {
		t.Fatalf("click Gelato 17 view: %v", err)
	}
	if !tt.HasText("Property configuration") || !tt.HasText("Gelato suppliers") || !tt.HasText("Sprinkles 5") {
		t.Fatalf("expected PropertyConfig inspector for Gelato")
	}
	if err := tt.Click("Toggle Grounding"); err != nil {
		t.Fatalf("toggle Grounding switch: %v", err)
	}
	ws := app.latestWorkspaceMsg(app.activeChat()).Workspace
	if !ws.PropGround {
		t.Fatalf("expected PropertyConfig Grounding to be true")
	}
	if err := tt.Click("Recompute stale fields"); err != nil {
		t.Fatalf("click Recompute stale fields: %v", err)
	}
	if !tt.HasText("Stale fields recomputed") {
		t.Fatalf("expected recomputed feedback")
	}

	// Close PropertyConfig -> returns to docked Chat
	if err := tt.Click("Back to chat"); err != nil {
		t.Fatalf("click Back to chat: %v", err)
	}
	if !tt.HasText("Chat") {
		t.Fatalf("expected docked Chat after closing PropertyConfig")
	}

	// Click '+' New property -> select Text -> adds AI Competitors column with competitor pairs
	if err := tt.Click("New property"); err != nil {
		t.Fatalf("click New property '+': %v", err)
	}
	if err := tt.Click("Text"); err != nil {
		t.Fatalf("select Text property type: %v", err)
	}
	if !ws.AIAdded {
		t.Fatalf("expected AI Competitors column to be added")
	}
	if !tt.HasText("Competitors") || !tt.HasText("Frost & Ladle, Cirrus Scoops") {
		t.Fatalf("expected Competitors column and populated competitor pairs, got %q", tt.Texts())
	}
}

func TestEditsDiffTableToggleAndApply(t *testing.T) {
	app := newHarnessApp()
	tt := ui.NewTester(app.view, 1320, 840)

	if err := tt.Click("Propose flavor edits"); err != nil {
		t.Fatalf("click Propose flavor edits: %v", err)
	}
	if !tt.HasText("Proposed menu cleanup") || !tt.HasText("Apply 3 changes") {
		t.Fatalf("expected DiffTable with Apply 3 changes")
	}

	if err := tt.Click("Toggle Rocky Road"); err != nil {
		t.Fatalf("toggle Rocky Road row: %v", err)
	}
	if !tt.HasText("1 removal · 1 addition") || !tt.HasText("Apply 2 changes") {
		t.Fatalf("expected counts to update to Apply 2 changes")
	}

	if err := tt.Click("Apply 2 changes"); err != nil {
		t.Fatalf("click Apply 2 changes: %v", err)
	}
	if !tt.HasText("2 edits applied") {
		t.Fatalf("expected '2 edits applied' badge")
	}
}

func TestTodosRecommendationAlternativesAndAccept(t *testing.T) {
	app := newHarnessApp()
	tt := ui.NewTester(app.view, 1320, 840)

	if err := tt.Click("Urgent to-dos this morning"); err != nil {
		t.Fatalf("click Urgent to-dos this morning: %v", err)
	}
	if !tt.HasText("Want me to place this restock order?") || !tt.HasText("Verified vendor records") || !tt.HasText("All chunks") {
		t.Fatalf("expected RecommendationCard + right pane TaskRows and ContextCards")
	}

	if err := tt.Click("Alternatives"); err != nil {
		t.Fatalf("click Alternatives: %v", err)
	}
	if !tt.HasText("Other options") || !tt.HasText("Switch to Vanilla Madagascar") {
		t.Fatalf("expected Alternatives drawer options")
	}

	if err := tt.Click("Switch to Vanilla Madagascar"); err != nil {
		t.Fatalf("promote Vanilla Madagascar option: %v", err)
	}
	if !tt.HasText("Needs review") || !tt.HasText("Configure") {
		t.Fatalf("expected promoted option to show Needs review & Configure")
	}

	if err := tt.Click("Configure"); err != nil {
		t.Fatalf("click Configure CTA: %v", err)
	}
	if !tt.HasText("Accepted") {
		t.Fatalf("expected Accepted state after clicking CTA")
	}
}

func TestOffboardingApprovalMultiSelectAndConfirmation(t *testing.T) {
	app := newHarnessApp()
	tt := ui.NewTester(app.view, 1320, 840)

	if err := tt.Click("Off-board a supplier"); err != nil {
		t.Fatalf("click Off-board a supplier: %v", err)
	}
	if !tt.HasText("How many flavors should we launch?") {
		t.Fatalf("expected Q1 of ApprovalCard")
	}

	if err := tt.Click("Five (full case)"); err != nil {
		t.Fatalf("select Q1 option: %v", err)
	}
	if err := tt.Click("Continue"); err != nil {
		t.Fatalf("advance to Q2: %v", err)
	}

	if !tt.HasText("Which mix-ins should we stock?") {
		t.Fatalf("expected Q2 multi-select prompt")
	}
	if err := tt.Click("Chocolate chips"); err != nil {
		t.Fatalf("pick Chocolate chips: %v", err)
	}
	if err := tt.Click("Sprinkles"); err != nil {
		t.Fatalf("pick Sprinkles: %v", err)
	}
	if err := tt.Click("Continue"); err != nil {
		t.Fatalf("advance to Q3: %v", err)
	}

	if !tt.HasText("Which market do we enter first?") {
		t.Fatalf("expected Q3 prompt")
	}
	if err := tt.Click("Scoop shops"); err != nil {
		t.Fatalf("pick Scoop shops: %v", err)
	}
	if err := tt.Click("Send"); err != nil {
		t.Fatalf("submit approval card: %v", err)
	}

	if !tt.HasText("Answers sent") {
		t.Fatalf("expected 'Answers sent' badge")
	}
	if !tt.HasText("Done — I archived Fjord Dairy") {
		t.Fatalf("expected offboarding confirmation message after Send")
	}
}

func TestRewriteSelectionActionsImproveToKeep(t *testing.T) {
	app := newHarnessApp()
	tt := ui.NewTester(app.view, 1320, 840)

	// Reach 'Tighten this launch note' via Shuffle suggestions
	if err := tt.Click("Shuffle suggestions"); err != nil {
		t.Fatalf("shuffle 1: %v", err)
	}
	if err := tt.Click("Shuffle suggestions"); err != nil {
		t.Fatalf("shuffle 2: %v", err)
	}
	if err := tt.Click("Tighten this launch note"); err != nil {
		t.Fatalf("click Tighten this launch note: %v", err)
	}
	if !tt.HasText("Explain") || !tt.HasText("Improve") {
		t.Fatalf("expected SelectionActions floating toolbar")
	}

	// Expand extra actions
	if err := tt.Click("Show more actions"); err != nil {
		t.Fatalf("expand more actions: %v", err)
	}
	if !tt.HasText("Shorten") || !tt.HasText("Tone") || !tt.HasText("Grammar") {
		t.Fatalf("expected expanded Shorten/Tone/Grammar buttons")
	}

	// Run Improve -> live rewrite -> Keep
	if err := tt.Click("Improve"); err != nil {
		t.Fatalf("click Improve: %v", err)
	}
	if !tt.HasText("fully firm before the afternoon rush") || !tt.HasText("Keep") || !tt.HasText("Discard") {
		t.Fatalf("expected rewritten text + Keep/Discard controls")
	}
	if err := tt.Click("Keep"); err != nil {
		t.Fatalf("click Keep: %v", err)
	}
	if !tt.HasText("fully firm before the afternoon rush") || !tt.HasText("Improve") {
		t.Fatalf("expected Keep to commit rewrite and return toolbar to idle")
	}
}

func TestAppealAgentScreenFindTicketAndSurfer(t *testing.T) {
	app := newHarnessApp()
	tt := ui.NewTester(app.view, 1320, 840)

	// Appeal scenario + AgentScreen modal + Teach a task REC
	if err := tt.Click("Parking ticket appeal"); err != nil {
		t.Fatalf("click Parking ticket appeal: %v", err)
	}
	if !tt.HasText("Browser agent's screen") || !tt.HasText("Filed the appeal") || !tt.HasText("PA-6621") {
		t.Fatalf("expected appeal thread + AgentScreen pane")
	}
	if err := tt.Click("Open"); err != nil {
		t.Fatalf("open AgentScreen modal: %v", err)
	}
	if !tt.HasText("Teach a task") {
		t.Fatalf("expected Teach a task button in AgentScreen modal")
	}
	if err := tt.Click("Teach a task"); err != nil {
		t.Fatalf("start recording: %v", err)
	}
	if !tt.HasText("End") {
		t.Fatalf("expected End stop button when recording")
	}
	if err := tt.Click("Collapse"); err != nil {
		t.Fatalf("collapse AgentScreen modal: %v", err)
	}
	if !tt.HasText("REC 00:00") {
		t.Fatalf("expected REC indicator to persist after collapsing modal")
	}

	// Find-ticket scenario
	if err := tt.Click("Flavor page ticket"); err != nil {
		t.Fatalf("click Flavor page ticket: %v", err)
	}
	if !tt.HasText("Searched the web") || !tt.HasText("best waffle cone supplier") || !tt.HasText("Dairy Onboarding SOP.pdf") {
		t.Fatalf("expected Search ThinkingState + ContextCards pane")
	}

	// Surfer scenario
	if err := tt.Click("Subway surfing"); err != nil {
		t.Fatalf("click Subway surfing: %v", err)
	}
	if !tt.HasText("Subway surfing") {
		t.Fatalf("expected Surfer LoadingState")
	}
}

func TestForkModalAndThemeSwitch(t *testing.T) {
	app := newHarnessApp()
	tt := ui.NewTester(app.view, 1320, 840)

	// Open Fork this modal
	if err := tt.Click("Fork this"); err != nil {
		t.Fatalf("click Fork this: %v", err)
	}
	if !tt.HasText("Fork this harness") || !tt.HasText("git clone https://github.com/slev12397/beautiful-ui.git") {
		t.Fatalf("expected UseThisModal contents")
	}
	if err := tt.Click("Copy instructions"); err != nil {
		t.Fatalf("click Copy instructions: %v", err)
	}
	if !tt.HasText("Copied to clipboard") {
		t.Fatalf("expected Copied to clipboard confirmation")
	}
	if err := tt.Click("Close modal"); err != nil {
		t.Fatalf("close Fork modal: %v", err)
	}
	if app.forkModalOpen {
		t.Fatalf("expected forkModalOpen=false after closing")
	}

	// Theme switch Light -> Dark -> compact toggle in collapsed sidebar -> Light
	if app.dark {
		t.Fatalf("expected initial dark=false")
	}
	if err := tt.Click("Dark"); err != nil {
		t.Fatalf("click Dark theme toggle: %v", err)
	}
	if !app.dark {
		t.Fatalf("expected dark=true after clicking Dark")
	}
	if err := tt.Click("Collapse sidebar"); err != nil {
		t.Fatalf("collapse sidebar: %v", err)
	}
	if !app.sidebarCollapsed {
		t.Fatalf("expected sidebarCollapsed=true")
	}
	if err := tt.Click("Switch to light mode"); err != nil {
		t.Fatalf("click compact theme toggle: %v", err)
	}
	if app.dark {
		t.Fatalf("expected dark=false after clicking compact theme toggle")
	}
	if err := tt.Click("Expand sidebar"); err != nil {
		t.Fatalf("expand sidebar: %v", err)
	}
	if app.sidebarCollapsed {
		t.Fatalf("expected sidebarCollapsed=false after expanding")
	}
}

func TestSidebarSearchWorkspaceMenuAndReplay(t *testing.T) {
	app := newHarnessApp()
	tt := ui.NewTester(app.view, 1320, 840)

	// Workspace menu overlay
	if err := tt.Click("Creamery Ops"); err != nil {
		t.Fatalf("open workspace menu: %v", err)
	}
	if !tt.HasText("Workspace settings") || !tt.HasText("Sign out") {
		t.Fatalf("expected workspace switcher menu items")
	}
	if err := tt.Click("Workspace settings"); err != nil {
		t.Fatalf("close workspace menu via item: %v", err)
	}
	if app.workspaceMenuOpen {
		t.Fatalf("expected workspaceMenuOpen=false after selecting item")
	}

	// Sidebar chat search filtering
	if err := tt.Click("Search chats"); err != nil {
		t.Fatalf("open chat search: %v", err)
	}
	app.searchQuery = "Subway"
	tt.Frame()
	if !tt.HasText("Subway surfing") || tt.HasText("Supplier records") {
		t.Fatalf("expected search filter to show only matching recent chats")
	}
	if err := tt.Click("Close chat search"); err != nil {
		t.Fatalf("close chat search: %v", err)
	}
	if !tt.HasText("Supplier records") {
		t.Fatalf("expected all recents visible after closing search")
	}

	// Replay behavior when re-picking an existing Recent
	if err := tt.Click("Propose flavor edits"); err != nil {
		t.Fatalf("open Propose flavor edits: %v", err)
	}
	if err := tt.Click("Apply 3 changes"); err != nil {
		t.Fatalf("apply edits: %v", err)
	}
	if !tt.HasText("3 edits applied") {
		t.Fatalf("expected applied state")
	}
	if err := tt.Click("Propose flavor edits"); err != nil {
		t.Fatalf("re-pick Propose flavor edits for replay: %v", err)
	}
	if !tt.HasText("Apply 3 changes") {
		t.Fatalf("expected re-picking an existing recent to replay and reset state")
	}
	if app.activeChat().ReplayCount != 1 {
		t.Fatalf("expected ReplayCount=1, got %d", app.activeChat().ReplayCount)
	}

	// Keyword routing check across all 10 scenarios
	cases := map[string]ScenarioID{
		"appeal citation #A4471902": ScenAppeal,
		"urgent morning to-dos":     ScenTodos,
		"workload summary":          ScenWorkload,
		"off-board vendor approval": ScenOffboarding,
		"find flavor page ticket":   ScenFindTicket,
		"show supplier records":     ScenSuppliers,
		"batch restock function":    ScenRestock,
		"propose flavor list edits": ScenEdits,
		"tighten this launch note":  ScenRewrite,
		"subway surfing payroll":    ScenSurfer,
	}
	for input, want := range cases {
		if got := matchScenario(input); got != want {
			t.Fatalf("matchScenario(%q) = %q, want %q", input, got, want)
		}
	}
}

func TestRenderVisualAudit(t *testing.T) {
	dir := os.Getenv("HARNESS_SHOT_DIR")
	if dir == "" {
		return
	}
	save := func(name string, tt *ui.Tester) {
		t.Helper()
		f, err := os.Create(filepath.Join(dir, name+".png"))
		if err != nil {
			t.Fatalf("create %s: %v", name, err)
		}
		defer f.Close()
		if err := png.Encode(f, tt.Image()); err != nil {
			t.Fatalf("encode %s: %v", name, err)
		}
	}

	// 1. Home Light
	app := newHarnessApp()
	tt := ui.NewTester(app.view, 1320, 840)
	save("01-home-light", tt)

	// 2. Suppliers Spreadsheet + Gelato PropertyConfig (Light)
	_ = tt.Click("Supplier records")
	_ = tt.Click("Gelato 17")
	save("02-suppliers-propconfig-light", tt)

	// 3. Suppliers + Competitors AI column (Dark)
	_ = tt.Click("Back to chat")
	_ = tt.Click("New property")
	_ = tt.Click("Text")
	_ = tt.Click("Dark")
	save("03-suppliers-competitors-dark", tt)

	// 4. Workload StreamingText + InsightCards (Dark)
	_ = tt.Click("Workload summary")
	save("04-workload-insights-dark", tt)

	// 5. Todos Recommendation + Alternatives + Right Pane Tasks & Context (Light)
	_ = tt.Click("Light")
	_ = tt.Click("Urgent to-dos this morning")
	_ = tt.Click("Alternatives")
	save("05-todos-rec-tasks-light", tt)

	// 6. Appeal + AgentScreen Modal (Light)
	_ = tt.Click("Parking ticket appeal")
	save("06-appeal-agent-light", tt)
	_ = tt.Click("Open")
	_ = tt.Click("Teach a task")
	save("07-appeal-modal-rec", tt)
	_ = tt.Click("Collapse")

	// 7. DiffTable + SelectionActions + Surfer
	_ = tt.Click("Propose flavor edits")
	save("08-edits-difftable", tt)

	_ = tt.Click("Subway surfing")
	save("09-surfer-loading", tt)

	_ = tt.Click("Fork this")
	save("10-fork-modal", tt)
}
