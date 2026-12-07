package main

import (
	"testing"

	"github.com/egoist/mygo/ui"
)

func TestAuiHarnessFlows(t *testing.T) {
	app := newHarnessApp()
	tt := ui.NewTester(app.view, 1280, 820)

	if !tt.HasText("Agentic UI") || !tt.HasText("Thought for 2.1 seconds") {
		t.Fatalf("expected initial harness texts, got %q", tt.Texts())
	}

	// 1. Atomic theme switch Dark -> Light via sliding ThemeToggle
	if err := tt.Click("Light"); err != nil {
		t.Fatalf("click Light: %v", err)
	}
	if app.dark {
		t.Fatalf("expected dark=false after clicking Light")
	}

	// 2. Collapse sidebar & toggle theme using compact collapsed rail button
	if err := tt.Click("Collapse sidebar"); err != nil {
		t.Fatalf("collapse sidebar: %v", err)
	}
	if !app.sidebarCollapsed {
		t.Fatalf("expected sidebarCollapsed=true")
	}
	if err := tt.Click("Switch to dark mode"); err != nil {
		t.Fatalf("compact theme toggle: %v", err)
	}
	if !app.dark {
		t.Fatalf("expected dark=true after clicking compact toggle")
	}
	if err := tt.Click("Expand sidebar"); err != nil {
		t.Fatalf("expand sidebar: %v", err)
	}

	// 3. Step through ApprovalCard (Q1 single -> Continue -> Q2 multi-select -> Send)
	if err := tt.Click("Go MyGo Native GPU"); err != nil {
		t.Fatalf("select Q1 option: %v", err)
	}
	if err := tt.Click("Continue"); err != nil {
		t.Fatalf("click Continue: %v", err)
	}
	if err := tt.Click("Dark specular hairline rings"); err != nil {
		t.Fatalf("select Q2 option 1: %v", err)
	}
	if err := tt.Click("IME-safe Enter submit"); err != nil {
		t.Fatalf("select Q2 option 2: %v", err)
	}
	if len(app.turns[1].Approval.Picked[1]) != 2 {
		t.Fatalf("expected 2 multi-select options picked on Q2, got %v", app.turns[1].Approval.Picked[1])
	}
	if err := tt.Click("Send"); err != nil {
		t.Fatalf("submit approval: %v", err)
	}
	if !tt.HasText("Answers sent") {
		t.Fatalf("expected Answers sent badge after submitting approval")
	}
	if app.tasks[1].Status != "completed" {
		t.Fatalf("expected task 2 to become completed after approval, got %q", app.tasks[1].Status)
	}

	// 4. Toggle diff preview chip & sources drawer
	if err := tt.Click("Show diff for tokens_gen.go"); err != nil {
		t.Fatalf("click diff chip: %v", err)
	}
	if !app.turns[1].Tools.PreviewOpen {
		t.Fatalf("expected diff preview to open")
	}
	if err := tt.Click("3 sources"); err != nil {
		t.Fatalf("click sources toggle: %v", err)
	}
	if !app.turns[1].Stream.SourcesOpen {
		t.Fatalf("expected sources drawer to open")
	}
}
