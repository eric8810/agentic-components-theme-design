package main

import (
	"fmt"
	"strings"
	"time"

	"aui-harness-mygo/theme"
	"github.com/egoist/mygo/ui"
)

type ScenarioID string

const (
	ScenAppeal      ScenarioID = "appeal"
	ScenTodos       ScenarioID = "todos"
	ScenWorkload    ScenarioID = "workload"
	ScenOffboarding ScenarioID = "offboarding"
	ScenFindTicket  ScenarioID = "find-ticket"
	ScenSuppliers   ScenarioID = "suppliers"
	ScenRestock     ScenarioID = "restock"
	ScenEdits       ScenarioID = "edits"
	ScenRewrite     ScenarioID = "rewrite"
	ScenSurfer      ScenarioID = "surfer"
)

type SuggestionItem struct {
	ID    ScenarioID
	Label string
	Glyph string
}

var suggestionPool = []SuggestionItem{
	{ID: ScenAppeal, Label: "Appeal my parking ticket", Glyph: "◎"},
	{ID: ScenSuppliers, Label: "Show me our supplier records", Glyph: "⊞"},
	{ID: ScenTodos, Label: "What urgent to-dos need my attention this morning?", Glyph: "☑"},
	{ID: ScenWorkload, Label: "Prep a summary of my workload", Glyph: "▤"},
	{ID: ScenFindTicket, Label: "Find the ticket about the flavor page redesign", Glyph: "⌕"},
	{ID: ScenRestock, Label: "Draft the batch restock function", Glyph: "⟨⟩"},
	{ID: ScenRewrite, Label: "Tighten this launch note", Glyph: "✎"},
}

type RecentItem struct {
	ID     ScenarioID
	Label  string
	Prompt string
}

var recentChats = []RecentItem{
	{ID: ScenAppeal, Label: "Parking ticket appeal", Prompt: "Appeal my parking ticket — citation #A4471902."},
	{ID: ScenSuppliers, Label: "Supplier records", Prompt: "Show me our supplier records."},
	{ID: ScenTodos, Label: "Urgent to-dos this morning", Prompt: "What urgent to-dos need my attention this morning?"},
	{ID: ScenFindTicket, Label: "Flavor page ticket", Prompt: "There was a ticket about redesigning the flavor page — can you find it?"},
	{ID: ScenWorkload, Label: "Workload summary", Prompt: "Prep a summary of my workload."},
	{ID: ScenOffboarding, Label: "Off-board a supplier", Prompt: "I need your approval before I off-board a supplier."},
	{ID: ScenRestock, Label: "Batch restock function", Prompt: "Draft the batch restock function."},
	{ID: ScenEdits, Label: "Propose flavor edits", Prompt: "Propose edits to the flavor list."},
	{ID: ScenSurfer, Label: "Subway surfing", Prompt: "Can you audit the launch plan—and put Subway Surfers underneath so my attention span stays on payroll?"},
}

type keywordRule struct {
	ID    ScenarioID
	Words []string
}

var scenarioKeywords = []keywordRule{
	{ScenAppeal, []string{"appeal", "parking", "citation", "contest", "dispute", "fine", "browser"}},
	{ScenTodos, []string{"todo", "to-do", "urgent", "morning", "attention", "task"}},
	{ScenWorkload, []string{"summary", "summarize", "workload", "overview", "recap", "digest"}},
	{ScenOffboarding, []string{"approve", "approval", "off-board", "offboard", "confirm", "sign off"}},
	{ScenFindTicket, []string{"find", "search", "ticket", "where", "look up", "locate"}},
	{ScenSuppliers, []string{"supplier", "records", "vendor", "table", "maker", "grid"}},
	{ScenRestock, []string{"restock", "code", "function", "batch", "script", "reorder"}},
	{ScenEdits, []string{"edit", "diff", "change", "propose", "update the", "flavor list"}},
	{ScenRewrite, []string{"rewrite", "tighten", "reword", "shorten", "note", "copy"}},
	{ScenSurfer, []string{"subway", "surfer", "surfing", "attention span", "payroll"}},
}

func matchScenario(text string) ScenarioID {
	lower := strings.ToLower(text)
	for _, rule := range scenarioKeywords {
		for _, w := range rule.Words {
			if strings.Contains(lower, w) {
				return rule.ID
			}
		}
	}
	return ScenWorkload
}

func scenarioPaneTitle(id ScenarioID) string {
	switch id {
	case ScenAppeal:
		return "Agent"
	case ScenTodos:
		return "Tasks"
	case ScenFindTicket:
		return "Context"
	default:
		return ""
	}
}

func scenarioHasPane(id ScenarioID) bool {
	return scenarioPaneTitle(id) != ""
}

func scenarioIsWorkspace(id ScenarioID) bool {
	return id == ScenSuppliers
}

type Msg struct {
	ID         int
	User       bool
	Text       string
	ScenarioID ScenarioID
	CreatedAt  time.Time

	// Per-scenario interactive state
	Trace            *ThinkingTrace
	Stream           *StreamState
	Insights         *InsightState
	Tools            *ToolRunState
	Approval         *ApprovalState
	OffboardStage    string // "form" | "thinking" | "done"
	OffboardSentAt   time.Time
	Recommendation   *RecommendationState
	Tasks            []*TaskItem
	DiffTable        *DiffTableState
	Selection        *SelectionState
	AgentScreen      *AgentScreenState
	Workspace        *RecordsTableState
}

type Chat struct {
	ID           int
	Title        string
	Messages     []*Msg
	ClosedPaneID int
	ReplayCount  int
}

func newAssistantMsg(id int, scen ScenarioID) *Msg {
	m := &Msg{
		ID:         id,
		User:       false,
		ScenarioID: scen,
		CreatedAt:  time.Now(),
	}
	initScenarioState(m)
	return m
}

func initScenarioState(m *Msg) {
	m.CreatedAt = time.Now()
	switch m.ScenarioID {
	case ScenAppeal:
		m.AgentScreen = newAgentScreenState()
		m.Trace = &ThinkingTrace{
			Variant:   "Steps",
			Icon:      "◎",
			DoneLabel: "Filed the appeal",
			Expanded:  true,
			Rows: []TraceRow{
				{Primary: "Opening the city parking portal"},
				{Primary: "Locating citation #A4471902"},
				{Primary: "Filling out the appeal form"},
				{Primary: "Attaching evidence", Secondary: "2 photos · permit"},
			},
		}

	case ScenTodos:
		m.Tasks = []*TaskItem{
			{
				ID: "verify", Label: "Verified vendor records", Metric: "12 suppliers", Status: "completed",
				Details: []TaskDetail{{Label: "Matched tax and contact IDs", Meta: "12/12"}, {Label: "Flagged stale records", Meta: "0"}},
			},
			{
				ID: "index", Label: "Build reorder task list", Metric: "7 SKUs", Step: 2, Status: "running",
				Details: []TaskDetail{{Label: "Reading POS export", Meta: "3 files"}, {Label: "Scoring stockout risk", Meta: "68%"}},
			},
			{
				ID: "draft", Label: "Draft supplier emails", Metric: "2 messages", Step: 3, Status: "pending",
				Details: []TaskDetail{{Label: "Cone supplier follow-up", Meta: "draft"}, {Label: "Pistachio reorder note", Meta: "draft"}},
			},
		}
		m.Recommendation = &RecommendationState{
			Title:    "Want me to place this restock order?",
			Selected: 0,
			Options: []RecommendationOption{
				{Key: "high", Short: "Reorder from Cone King · 7-day lead", Signal: 3, Tone: ToneSuccess, ConfLabel: "High confidence", CTA: "Accept", CTAVariant: BtnAccent},
				{Key: "review", Short: "Switch to Vanilla Madagascar", Signal: 2, Tone: ToneWarning, ConfLabel: "Needs review", CTA: "Configure", CTAVariant: BtnPrimary},
				{Key: "none", Short: "Full restock across every SKU", Signal: 0, Tone: ToneNeutral, ConfLabel: "No signal", CTA: "Accept full restock", CTAVariant: BtnPrimary},
			},
		}

	case ScenWorkload:
		m.Stream = &StreamState{
			LeadText:     "Pistachio is your fastest-growing flavor — sales are up 23% this month and margins beat vanilla by 8 points.",
			TailText:     "Stone-fruit flavors are trending in the same range.",
			SourcesLabel: "10 sources",
			Sources: []CitationSource{
				{Name: "Scoop Data", Domain: "scoopdata.io", Color: ui.RGB(31, 122, 95)},
				{Name: "Trends Index", Domain: "trends.google.com", Color: ui.RGB(47, 111, 236)},
				{Name: "Market Basket", Domain: "marketbasket.io", Color: ui.RGB(229, 109, 36)},
			},
			FollowUps: []string{
				"Which flavors sell best in winter",
				"Compare gelato and soft serve margins",
			},
		}
		m.Insights = newInsightState()

	case ScenOffboarding:
		m.OffboardStage = "form"
		m.Approval = &ApprovalState{
			Resettable: false,
			HoveredOpt: -1,
			Questions: []ApprovalQuestion{
				{Prompt: "How many flavors should we launch?", Multi: false, Options: []string{"Three (core line)", "Five (full case)", "Just one hero"}},
				{Prompt: "Which mix-ins should we stock?", Multi: true, Options: []string{"Chocolate chips", "Waffle bits", "Sprinkles"}},
				{Prompt: "Which market do we enter first?", Multi: false, Options: []string{"Food trucks", "Grocery freezers", "Scoop shops"}},
			},
			Picked: map[int][]int{},
			Custom: map[int]string{},
		}

	case ScenFindTicket:
		m.Trace = &ThinkingTrace{
			Variant:     "Search",
			DoneLabel:   "Searched the web",
			Query:       "best waffle cone supplier",
			Expanded:    true,
			ExtraFooter: "+7 more",
			Rows: []TraceRow{
				{Primary: "Joy Cone", Secondary: "joycone.com"},
				{Primary: "WebstaurantStore", Secondary: "webstaurantstore.com"},
				{Primary: "The Konery", Secondary: "thekonery.com"},
			},
		}

	case ScenSuppliers:
		m.Workspace = newRecordsTableState()

	case ScenRestock:
		m.Tools = &ToolRunState{
			Header:    "4 tool calls, 2 messages",
			Open:      true,
			MoreLabel: "+2 more",
			Steps: []*ToolCall{
				{
					ID: "think", Kind: "think", Label: "Thinking", Chip: "Planning the churn schedule…", Mono: false, DetailMono: false,
					Detail: []string{"Weekend demand carries pistachio, so it churns first.", "Batch capacity leaves two evening freezer windows."},
				},
				{
					ID: "write", Kind: "write", Label: "Write 204 lines", Chip: "ChurnSchedule.tsx", Mono: true, DetailMono: true,
					Detail: []string{"+ const windows = slots.filter((s) => s.temp <= -12)", `+ return schedule(windows, { hero: "pistachio" })`},
				},
				{
					ID: "run", Kind: "run", Label: "Rebuild and verify", Chip: "npm run freeze", Mono: true, DetailMono: true,
					Detail: []string{"✓ built in 1.2s", "✓ 34 checks passed"},
				},
				{
					ID: "read", Kind: "read", Label: "Read image", Chip: "flavor-chart.png", Mono: true, DetailMono: false,
					Detail: []string{"1280 × 720 · line chart, three summers.", "Mint chip trends up 12% through July."},
				},
			},
			Diffs: []ToolDiff{
				{File: "flavors.css", Add: 13, Del: 0},
				{File: "ChurnSchedule.tsx", Add: 74, Del: 41},
				{File: "menu.ts", Add: 8, Del: 2},
			},
			DiffLines: map[string][]DiffLine{
				"flavors.css": {
					{Tone: "ctx", Text: ".scoop-card {"},
					{Tone: "del", Text: "  gap: 14px;"},
					{Tone: "add", Text: "  gap: 12px;"},
					{Tone: "add", Text: "  container-type: inline-size;"},
					{Tone: "ctx", Text: "}"},
				},
				"ChurnSchedule.tsx": {
					{Tone: "ctx", Text: "const slots = coldSlots(week);"},
					{Tone: "del", Text: "const windows = slots;"},
					{Tone: "add", Text: "const windows = slots.filter("},
					{Tone: "add", Text: "  (s) => s.temp <= -12,"},
					{Tone: "add", Text: ");"},
				},
				"menu.ts": {
					{Tone: "del", Text: `export const hero = "mint-chip";`},
					{Tone: "add", Text: `export const hero = "pistachio";`},
				},
			},
		}

	case ScenEdits:
		m.DiffTable = newDiffTableState()

	case ScenRewrite:
		m.Selection = newSelectionState()

	case ScenSurfer:
		// Uses LoadingState Surfer variant + CreatedAt elapsed timer
	}
}

// renderAssistantMessage renders the primitive composition for each of the 10 scenarios.
func (a *HarnessApp) renderAssistantMessage(c *ui.Context, pal theme.Palette, msg *Msg) {
	key := fmt.Sprintf("msg-%d", msg.ID)

	ui.Column(c).FillWidth().Gap(14).AlignItems(ui.Start).Children(func() {
		switch msg.ScenarioID {
		case ScenAppeal:
			ui.Text(c, "Spinning up a browser — you can watch it work in the panel on the right, or click in to take a look.").
				FontSize(13.5).LineHeight(1.6).TextColor(pal.Ink2).MaxWidth(620)
			if msg.Trace != nil {
				ThinkingState(c, pal, key+"-appeal-trace", msg.Trace)
			}
			ui.Text(c, "Done — the appeal for citation #A4471902 is submitted. The city portal returned confirmation PA-6621 and it's now under review; you'll hear back within 14 days. I attached the two curb-sign photos and your resident permit as evidence.").
				FontSize(13.5).LineHeight(1.6).TextColor(pal.Ink).MaxWidth(620).Selectable()

		case ScenTodos:
			ui.Text(c, "Three things are time-sensitive. I put the checklist in the side panel, ordered by how soon they’ll bite — and there’s one call worth making first.").
				FontSize(13.5).LineHeight(1.6).TextColor(pal.Ink2).MaxWidth(620)
			if msg.Recommendation != nil {
				RecommendationCard(c, pal, key+"-rec", msg.Recommendation)
			}

		case ScenWorkload:
			if msg.Stream != nil {
				StreamingText(c, pal, key+"-stream", msg.Stream, func(q string) {
					a.sendInActiveChat(q, matchScenario(q))
				}, func() {
					initScenarioState(msg)
				})
			}
			if msg.Insights != nil {
				InsightCards(c, pal, key+"-insights", msg.Insights, func(q string) {
					a.sendInActiveChat(q, matchScenario(q))
				})
			}

		case ScenOffboarding:
			ui.Text(c, "Before I archive the vendor, confirm a few details. Single questions advance on their own; multi-selects wait for the arrow.").
				FontSize(13.5).LineHeight(1.6).TextColor(pal.Ink2).MaxWidth(620)
			if msg.Approval != nil {
				ApprovalCard(c, pal, key+"-approval", msg.Approval, func() {
					msg.OffboardSentAt = time.Now()
					if a.liveClock {
						msg.OffboardStage = "thinking"
					} else {
						msg.OffboardStage = "done"
					}
				})
			}
			if msg.OffboardStage == "thinking" {
				if time.Since(msg.OffboardSentAt) >= 1100*time.Millisecond {
					msg.OffboardStage = "done"
				} else {
					LoadingState(c, pal, "Archiving vendor", "Dots", time.Since(msg.OffboardSentAt).Seconds(), a.liveClock)
				}
			}
			if msg.OffboardStage == "done" {
				ui.Text(c, "Done — I archived Fjord Dairy, moved its 3 open orders to Northwind Creamery, and flagged the cold-chain certificate for renewal. Nothing else in the workflow references the vendor.").
					FontSize(13.5).LineHeight(1.6).TextColor(pal.Ink).MaxWidth(620).Selectable()
			}

		case ScenFindTicket:
			if msg.Trace != nil {
				ThinkingState(c, pal, key+"-search-trace", msg.Trace)
			}
			ui.Text(c, "Found it — the flavor page redesign ticket, plus the two docs it references. The retrieved chunks are in the side panel.").
				FontSize(13.5).LineHeight(1.6).TextColor(pal.Ink2).MaxWidth(620)

		case ScenSuppliers:
			ui.Text(c, "The grid’s on the left. Ask me to filter, enrich, or add a column — I’ll update the table live and show my work here.").
				FontSize(13.5).LineHeight(1.6).TextColor(pal.Ink2).MaxWidth(620)

		case ScenRestock:
			ui.Text(c, "I planned it out and staged the edits. Click a file chip to preview its diff — nothing runs until you say so.").
				FontSize(13.5).LineHeight(1.6).TextColor(pal.Ink2).MaxWidth(620)
			if msg.Tools != nil {
				ToolChips(c, pal, key+"-tools", msg.Tools)
			}

		case ScenEdits:
			ui.Text(c, "I staged the changes as a reviewable draft — nothing is applied yet. Sweep through and approve what looks right.").
				FontSize(13.5).LineHeight(1.6).TextColor(pal.Ink2).MaxWidth(620)
			if msg.DiffTable != nil {
				DiffTable(c, pal, key+"-diff", msg.DiffTable)
			}

		case ScenRewrite:
			ui.Text(c, "Select any passage and hand it to me. I highlighted a line below — pick an action or describe the edit.").
				FontSize(13.5).LineHeight(1.6).TextColor(pal.Ink2).MaxWidth(620)
			if msg.Selection != nil {
				SelectionActions(c, pal, key+"-sel", msg.Selection, a.liveClock)
			}

		case ScenSurfer:
			elapsed := time.Since(msg.CreatedAt).Seconds()
			if a.liveClock && elapsed >= 18.0 {
				ui.Text(c, "All done. Thanks for locking in with me.").
					FontSize(13.5).LineHeight(1.6).TextColor(pal.Ink2).MaxWidth(620)
			} else {
				LoadingState(c, pal, "Subway surfing", "Surfer", elapsed, a.liveClock)
			}
		}
	})
}

// renderPaneBody renders the right-hand artifact pane content for appeal, todos, and find-ticket.
func (a *HarnessApp) renderPaneBody(c *ui.Context, pal theme.Palette, msg *Msg) {
	elapsed := time.Since(a.startedAt).Seconds()
	key := fmt.Sprintf("pane-%d", msg.ID)

	switch msg.ScenarioID {
	case ScenAppeal:
		if msg.AgentScreen != nil {
			AgentScreen(c, pal, key+"-agent", msg.AgentScreen, a.liveClock)
		}
	case ScenTodos:
		ui.Column(c).FillWidth().Gap(20).Children(func() {
			if msg.Tasks != nil {
				TaskRows(c, pal, key+"-tasks", msg.Tasks, false, elapsed)
			}
			ContextCards(c, pal)
		})
	case ScenFindTicket:
		ContextCards(c, pal)
	}
}
