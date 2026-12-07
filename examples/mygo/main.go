// AUI Example for MyGo Native UI (pure-Go GPU rendering, no webview).
// Consumes tokens generated from tokens/*.tokens.json via scripts/generate-tokens.py.
package main

import (
	"fmt"
	"log"
	"strings"
	"time"

	"aui-example-mygo/theme"
	"github.com/egoist/mygo"
	"github.com/egoist/mygo/ui"
)

type Turn struct {
	ID       int
	User     bool
	Text     string
	Stream   *StreamState
	Trace    *ThinkingTrace
	Tools    *ToolRunState
	Approval *ApprovalState
}

type HarnessApp struct {
	dark             bool
	sidebarCollapsed bool
	capsules         bool
	grounding        bool
	modelIndex       int
	modelMenuOpen    bool
	activeSession    string
	hoveredNav       int
	draft            string
	startedAt        time.Time
	liveClock        bool
	turns            []*Turn
	tasks            []*TaskItem
	nextID           int
}

type modelOption struct {
	Name string
	Tag  string
}

var models = []modelOption{
	{Name: "AUI Pro", Tag: "Flagship"},
	{Name: "AUI Fast", Tag: "Balanced"},
	{Name: "AUI Mini", Tag: "Edge"},
}

var sampleSources = []CitationSource{
	{Name: "Core DTCG Tokens", Domain: "tokens/core.json", Color: ui.RGB(2, 133, 255)},
	{Name: "Elevation Fallbacks", Domain: "tokens/shadows.json", Color: ui.RGB(25, 154, 77)},
	{Name: "Agent UI Protocol", Domain: "schemas/agent-protocol", Color: ui.RGB(239, 114, 13)},
}

func newHarnessApp() *HarnessApp {
	return &HarnessApp{
		dark:          true,
		grounding:     true,
		activeSession: "Token Architecture Audit",
		hoveredNav:    -1,
		startedAt:     time.Now(),
		liveClock:     false,
		nextID:        2,
		turns: []*Turn{
			{ID: 1, User: true, Text: "Audit our AUI tokens and stage a cross-platform approval check."},
			{
				ID:   2,
				User: false,
				Trace: &ThinkingTrace{
					DoneLabel: "Thought for 2.1 seconds",
					Expanded:  false,
					Rows: []TraceRow{
						{Primary: "Loaded W3C DTCG tokens via ui.Oklch", Secondary: "5 files"},
						{Primary: "Verified dark-mode surface ladder", Secondary: "L(page) < L(surface)", Mono: true},
						{Primary: "Compiled MyGo theme", Secondary: "tokens_gen.go", Mono: true, Add: 120, Del: 0},
					},
				},
				Stream: &StreamState{
					Text:    "All cool-slate OKLCH surfaces, solid hairline borders, tight 6/8/10/14px radii, and 1–2 layer GPU shadow fallbacks are live from tokens_gen.go.",
					Sources: sampleSources,
					FollowUps: []string{
						"/diff Inspect staged tool calls & file diff",
						"/approve Launch HITL confirmation card",
					},
				},
				Tools: &ToolRunState{
					Header: "2 tool calls, 1 staged diff",
					Open:   true,
					Steps: []*ToolCall{
						{ID: "r1", Kind: "read", Label: "Read tokens", Chip: "tokens/theme.dark.tokens.json", Detail: []string{"Loaded 30 semantic OKLCH colors"}},
						{ID: "w1", Kind: "write", Label: "Write theme", Chip: "theme/tokens_gen.go", Detail: []string{"+ Surface: ui.Oklch(0.2600, 0.0060, 271.191)"}},
					},
					DiffFile: "tokens_gen.go",
					DiffAdd:  18,
					DiffDel:  2,
					DiffLines: []DiffLine{
						{Tone: "ctx", Text: "ElevCard: Elevation{"},
						{Tone: "del", Text: "  BorderColor: ui.RGBA(0, 0, 0, 0.2),"},
						{Tone: "add", Text: "  BorderColor: ui.RGBA(255, 255, 255, 0.11),"},
						{Tone: "ctx", Text: "}"},
					},
				},
				Approval: &ApprovalState{
					Questions: []ApprovalQuestion{
						{
							Prompt:  "Which target should receive the next token export?",
							Multi:   false,
							Options: []string{"Vue 3 + CSS Variables", "Go MyGo Native GPU", "Rust NSH Multi-Backend"},
						},
						{
							Prompt:  "Enable cross-platform guardrails?",
							Multi:   true,
							Options: []string{"Dark specular hairline rings", "1–2 layer GPU shadow fallback", "IME-safe Enter submit"},
						},
					},
					Picked: map[int][]int{},
					Custom: map[int]string{},
				},
			},
		},
		tasks: []*TaskItem{
			{
				ID: "k1", Label: "Compile DTCG tokens", Metric: "3 targets", Status: "completed",
				Details: []TaskDetail{{Label: "Vue CSS + TS", Meta: "100%"}, {Label: "MyGo ui.Oklch", Meta: "100%"}},
			},
			{
				ID: "k2", Label: "Validate dark-mode contrast", Metric: "30 pairs", Step: 2, Status: "running",
				Details: []TaskDetail{{Label: "ink on page", Meta: "14.2:1"}, {Label: "accent.ink on tint", Meta: "6.4:1"}},
			},
			{
				ID: "k3", Label: "Verify TUI fallback", Metric: "NSH cells", Step: 3, Status: "pending",
				Details: []TaskDetail{{Label: "Braille spinner + borders", Meta: "queued"}},
			},
		},
	}
}

func (a *HarnessApp) palette() theme.Palette {
	if a.dark {
		return theme.CoolSlateDark()
	}
	return theme.CoolSlateLight()
}

func (a *HarnessApp) sendPromptText(raw string) {
	text := strings.TrimSpace(raw)
	if text == "" {
		return
	}
	a.draft = ""
	a.modelMenuOpen = false
	a.nextID++
	a.turns = append(a.turns, &Turn{ID: a.nextID, User: true, Text: text})
	a.nextID++
	a.turns = append(a.turns, &Turn{
		ID:   a.nextID,
		User: false,
		Trace: &ThinkingTrace{
			DoneLabel: "Thought for 0.8 seconds",
			Expanded:  false,
			Rows: []TraceRow{
				{Primary: "Routed via " + models[a.modelIndex].Name},
				{Primary: "Validated AUI protocol block", Secondary: "Draft 2020-12", Mono: true},
			},
		},
		Stream: &StreamState{
			Text:    fmt.Sprintf("Processed %q on %s via pure-Go GPU native UI with AUI Cool Slate tokens.", text, models[a.modelIndex].Name),
			Sources: sampleSources,
		},
	})
}

func (a *HarnessApp) view(c *ui.Context) {
	pal := a.palette()
	uiTheme := pal.ToUITheme()
	c.SetTheme(&uiTheme)

	ui.Row(c).Fill().Background(pal.Canvas).Padding(10, 10, 10, 0).Gap(10).Children(func() {
		a.sidebar(c, pal)
		a.mainPane(c, pal)
		a.sidePane(c, pal)
	})
}

func (a *HarnessApp) sidebar(c *ui.Context, pal theme.Palette) {
	targetW := float32(224)
	if a.sidebarCollapsed {
		targetW = 52
	}
	sb := ui.Column(c.Key("sidebar-rail")).FillHeight().Clip().Padding(2, 8, 8, 8).Gap(6)
	w := sb.AnimateWith("sidebar-w", targetW, 280*time.Millisecond, easeLink)
	sb.Width(w).Children(func() {
		ui.Row(c).Height(40).AlignItems(ui.Center).Padding(0, 4).Children(func() {
			if !a.sidebarCollapsed {
				ui.Row(c).Gap(8).AlignItems(ui.Center).Children(func() {
					ui.Row(c).Size(22, 22).Center().Radius(6).Background(pal.Ink).Shrink(0).Children(func() {
						ui.Text(c, "A").FontSize(11).FontWeight(600).TextColor(pal.OnPrimary)
					})
					ui.Text(c, "Agentic UI").FontSize(13.5).FontWeight(600).TextColor(pal.Ink).SingleLine()
				})
				ui.Spacer(c)
			}
			toggleIcon := "←"
			toggleLabel := "Collapse sidebar"
			if a.sidebarCollapsed {
				toggleIcon = "→"
				toggleLabel = "Expand sidebar"
			}
			btn := ui.ButtonBase(c.Key("toggle-sidebar")).Label(toggleLabel).
				Size(28, 28).Center().Radius(theme.RadiusControl)
			if btn.Hovered() {
				btn.Background(pal.HoverStrong)
			}
			if btn.Pressed() {
				btn.Scale(0.94, 0.94)
			}
			btn.Children(func() { ui.Text(c, toggleIcon).FontSize(13).TextColor(pal.Ink3) })
			if btn.Clicked() {
				a.sidebarCollapsed = !a.sidebarCollapsed
			}
		})

		sessions := []string{"Token Architecture Audit", "Approval Flow Prototype", "Cross-Engine Diff Review"}
		activeIdx := 0
		for i, s := range sessions {
			if a.activeSession == s {
				activeIdx = i
			}
		}

		navGroup := ui.Column(c.Key("sidebar-nav")).FillWidth().Gap(2)
		rowW := float32(208)
		if a.sidebarCollapsed {
			rowW = 36
		}
		targetHighlightIdx := activeIdx
		if a.hoveredNav >= 0 && a.hoveredNav < len(sessions) {
			targetHighlightIdx = a.hoveredNav
		}
		glideY := navGroup.AnimateWith("nav-glide-y", float32(targetHighlightIdx)*34.0, 220*time.Millisecond, easeOutStrong)

		navGroup.Children(func() {
			// Single gliding highlight pill painted UNDER foreground rows (ZIndex 0 < ZIndex 1)
			ui.Box(c).Absolute().Top(glideY).Left(0).Size(rowW, 32).
				Radius(theme.RadiusControl).Background(pal.HoverStrong).PassThrough().ZIndex(0)

			nextHover := -1
			for i, s := range sessions {
				active := a.activeSession == s
				padX := float32(6)
				if a.sidebarCollapsed {
					padX = 8
				}
				row := ui.ButtonBase(c.Key("nav-"+s)).Label(s).
					Width(rowW).Height(32).Justify(ui.Start).Padding(0, padX).Gap(7).
					Radius(theme.RadiusControl).Clip().ZIndex(1)
				if row.Hovered() {
					nextHover = i
				}
				row.Children(func() {
					ink := pal.Ink2
					if active {
						ink = pal.Ink
					}
					ui.Row(c).Size(18, 18).Center().Shrink(0).Children(func() {
						ui.Text(c, "◈").FontSize(13).TextColor(ink)
					})
					if !a.sidebarCollapsed {
						ui.Text(c, s).FontSize(12.5).FontWeight(500).TextColor(ink).SingleLine()
						ui.Spacer(c)
					}
				})
				if row.Clicked() {
					a.activeSession = s
				}
			}
			a.hoveredNav = nextHover
		})

		ui.Spacer(c)
		// Theme toggle remains accessible even when collapsed (compact icon button)
		ui.Row(c).Width(rowW).Padding(10, 0, 0, 0).BorderWidth(1, 0, 0, 0).BorderColor(pal.Line).Center().Children(func() {
			AuiThemeToggle(c, pal, &a.dark, a.sidebarCollapsed)
		})
	})
}

func (a *HarnessApp) mainPane(c *ui.Context, pal theme.Palette) {
	elapsed := time.Since(a.startedAt).Seconds()
	ui.Column(c).Grow(1).FillHeight().Radius(theme.RadiusWindow).
		Background(pal.Page).Border(1, pal.Line).Clip().Children(func() {
		// TabBar (44px)
		ui.Row(c).Height(44).Padding(0, 12).Gap(8).AlignItems(ui.Center).
			BorderWidth(0, 0, 1, 0).BorderColor(pal.Line).Children(func() {
			ui.Row(c).Height(28).Width(184).Padding(0, 10).AlignItems(ui.Center).
				Radius(7).Background(pal.HoverStrong).Children(func() {
				ui.Text(c, a.activeSession).FontSize(12.5).FontWeight(500).TextColor(pal.Ink).SingleLine()
			})
			AuiChip(c, pal, "MyGo GPU", true)
			ui.Spacer(c)
			LoadingState(c, pal, "Live", elapsed, a.liveClock)
		})

		// Thread viewport + floating PromptBar over soft bottom fade gradient
		ui.Column(c).Grow(1).FillWidth().Clip().Children(func() {
			ui.Scroll(c).Grow(1).FillWidth().Children(func() {
				// Bottom padding reserves room for floating PromptBar so last card rests cleanly above it
				ui.Column(c).FillWidth().Padding(22, 24, 146, 24).Gap(20).Children(func() {
					for _, turn := range a.turns {
						if turn.User {
							ui.Row(c).FillWidth().Children(func() {
								ui.Spacer(c)
								ApplyElevation(
									ui.Row(c).Padding(8, 14).Radius(12).Background(pal.Field).MaxWidth(520),
									pal.ElevHairline,
								).Children(func() {
									ui.Text(c, turn.Text).FontSize(13).TextColor(pal.Ink).Selectable()
								})
							})
							continue
						}

						ui.Column(c).Gap(14).MaxWidth(640).FillWidth().AlignItems(ui.Start).Children(func() {
							if turn.Trace != nil {
								ThinkingState(c, pal, fmt.Sprintf("trace-%d", turn.ID), turn.Trace)
							}
							if turn.Stream != nil {
								StreamingText(
									c,
									pal,
									fmt.Sprintf("stream-%d", turn.ID),
									turn.Stream,
									func(q string) { a.sendPromptText(q) },
									nil,
								)
							} else if turn.Text != "" {
								ui.Text(c, turn.Text).FontSize(13.5).TextColor(pal.Ink).Selectable()
							}
							if turn.Tools != nil {
								ToolChips(c, pal, fmt.Sprintf("tools-%d", turn.ID), turn.Tools)
							}
							if turn.Approval != nil {
								ApprovalCard(c, pal, fmt.Sprintf("approval-%d", turn.ID), turn.Approval, func() {
									a.tasks[1].Status = "completed"
									a.tasks[2].Status = "running"
								})
							}
						})
					}
				})
			})

			// Soft gradient fade (linear-gradient(to top, page 64%, transparent)) — no hard cut line
			ui.Box(c).Absolute().Left(0).Right(0).Bottom(0).Height(138).PassThrough().
				LinearGradient(ui.LinearGradient{
					Angle: 0,
					Stops: []ui.GradientStop{
						{Color: pal.Page, At: 0},
						{Color: pal.Page, At: 0.64},
						{Color: pal.Page.Alpha(0), At: 1},
					},
				})

			// Floating Docked PromptBar (clean borderless TextInputBase inside Surface card)
			ui.Column(c).Absolute().Left(0).Right(0).Bottom(0).Padding(0, 20, 16, 20).Gap(8).Children(func() {
				// Upward @ / slash popover menu
				if menuKind := detectTriggerMenu(a.draft); menuKind != "" {
					ApplyElevation(
						ui.Column(c).FillWidth().Padding(4).Radius(theme.RadiusCard).Background(pal.Surface),
						pal.ElevRaised,
					).Children(func() {
						type menuItem struct{ name, desc string }
						items := []menuItem{
							{"/approve", "Trigger HITL approval flow"},
							{"/diff", "Inspect staged tool calls & diffs"},
							{"/audit", "Run token compliance summary"},
						}
						if menuKind == "at" {
							items = []menuItem{
								{"@tokens.json", "W3C DTCG single source"},
								{"@agent-protocol", "StreamEvent & ContentBlock"},
							}
						}
						for _, it := range items {
							r := ui.ButtonBase(c.Key("pmenu-"+it.name)).Label(it.name).
								FillWidth().Justify(ui.Start).Height(30).Padding(0, 8).Gap(8).Radius(theme.RadiusChip)
							if r.Hovered() {
								r.Background(pal.Hover)
							}
							r.Children(func() {
								ui.Text(c, it.name).Font("monospace").FontSize(12).FontWeight(500).TextColor(pal.Ink)
								ui.Text(c, it.desc).FontSize(11.5).TextColor(pal.Ink3).SingleLine()
								ui.Spacer(c)
							})
							if r.Clicked() {
								a.draft = it.name + " "
							}
						}
					})
				}

				// Upward model dropdown menu
				if a.modelMenuOpen {
					ApplyElevation(
						ui.Column(c).Width(188).Padding(4).Radius(theme.RadiusCard).Background(pal.Surface),
						pal.ElevRaised,
					).Children(func() {
						for idx, m := range models {
							mr := ui.ButtonBase(c.Key("model-opt-"+m.Name)).Label(m.Name).
								FillWidth().Justify(ui.Start).Height(30).Padding(0, 8).Gap(8).Radius(theme.RadiusChip)
							if mr.Hovered() {
								mr.Background(pal.Hover)
							}
							mr.Children(func() {
								ui.Text(c, m.Name).FontSize(12.5).FontWeight(500).TextColor(pal.Ink)
								ui.Spacer(c)
								ui.Text(c, m.Tag).FontSize(11).TextColor(pal.Ink3)
								check := " "
								if idx == a.modelIndex {
									check = "✓"
								}
								ui.Text(c, check).FontSize(12).TextColor(pal.Ink)
							})
							if mr.Clicked() {
								a.modelIndex = idx
								a.modelMenuOpen = false
							}
						}
					})
				}

				ApplyElevation(
					ui.Column(c).FillWidth().Radius(18).Background(pal.Surface).Padding(10, 12, 9, 12).Gap(8),
					pal.ElevCard,
				).Children(func() {
					// Borderless TextInputBase — eliminates inner double-box!
					in := ui.TextInputBase(c.Key("prompt-input"), &a.draft).
						Placeholder("Ask the agent, type @source or /command…").
						FontSize(13.5).TextColor(pal.Ink).FillWidth()
					ui.Row(c).FillWidth().AlignItems(ui.Center).Gap(8).Children(func() {
						// Quiet model dropdown trigger
						mBtn := ui.ButtonBase(c.Key("model-trigger")).Label(models[a.modelIndex].Name).
							Height(28).Padding(0, 8).Gap(5).Radius(theme.RadiusControl)
						if mBtn.Hovered() || a.modelMenuOpen {
							mBtn.Background(pal.Hover)
						}
						mBtn.Children(func() {
							ui.Text(c, models[a.modelIndex].Name).FontSize(12).FontWeight(500).TextColor(pal.Ink2)
							ui.Text(c, "⌄").FontSize(11).TextColor(pal.Ink3)
						})
						if mBtn.Clicked() {
							a.modelMenuOpen = !a.modelMenuOpen
						}

						ui.Spacer(c)

						// 28x28 rounded-control send button matching Baseline PromptBar
						canSend := strings.TrimSpace(a.draft) != ""
						sendBg, sendFg := pal.LineStrong, pal.Ink3
						if canSend {
							sendBg, sendFg = pal.Ink, pal.OnPrimary
						}
						sBtn := ui.ButtonBase(c.Key("send-btn")).Label("Send").
							Size(28, 28).Center().Radius(theme.RadiusControl).Background(sendBg).Disabled(!canSend)
						if canSend && sBtn.Pressed() {
							sBtn.Scale(0.94, 0.94)
						}
						sBtn.Children(func() {
							ui.Text(c, "↑").FontSize(14).FontWeight(600).TextColor(sendFg)
						})
						if (sBtn.Clicked() || in.Submitted()) && canSend {
							a.sendPromptText(a.draft)
						}
					})
				})
			})
		})
	})
}

func (a *HarnessApp) sidePane(c *ui.Context, pal theme.Palette) {
	elapsed := time.Since(a.startedAt).Seconds()
	ui.Column(c).Width(340).FillHeight().Radius(theme.RadiusWindow).
		Background(pal.Page).Border(1, pal.Line).Clip().Children(func() {
		ui.Row(c).Height(44).Padding(0, 12).AlignItems(ui.Center).
			BorderWidth(0, 0, 1, 0).BorderColor(pal.Line).Children(func() {
			ui.Text(c, "Tasks & Foundations").FontSize(13).FontWeight(600).TextColor(pal.Ink)
			ui.Spacer(c)
			modeLabel := "List"
			if a.capsules {
				modeLabel = "Capsules"
			}
			if AuiButton(c, pal, "toggle-task-mode", modeLabel, BtnQuiet, false) {
				a.capsules = !a.capsules
			}
		})

		ui.Scroll(c).Grow(1).FillWidth().Children(func() {
			ui.Column(c).FillWidth().Padding(14).Gap(14).Children(func() {
				TaskRows(c, pal, a.tasks, a.capsules, elapsed)

				ApplyElevation(
					ui.Column(c).FillWidth().Radius(theme.RadiusCard).Background(pal.Surface).Clip(),
					pal.ElevCard,
				).Children(func() {
					ui.Row(c).Padding(10, 12).AlignItems(ui.Center).BorderWidth(0, 0, 1, 0).BorderColor(pal.Line).Children(func() {
						ui.Text(c, "AUI Atoms").FontSize(13).FontWeight(600).TextColor(pal.Ink)
						ui.Spacer(c)
						AuiEntityChip(c, pal, "Cool Slate", pal.Accent)
					})
					ui.Column(c).Padding(12).Gap(10).Children(func() {
						ui.Row(c).Wrap().Gap(6).Children(func() {
							AuiStatusPill(c, pal, "Completed", ToneSuccess, true)
							AuiStatusPill(c, pal, "Review", ToneWarning, true)
							AuiStatusPill(c, pal, "Failed", ToneDanger, true)
							AuiStatusPill(c, pal, "Active", ToneAccent, true)
						})
						ui.Row(c).Wrap().Gap(6).Children(func() {
							AuiButton(c, pal, "atom-primary", "Primary", BtnPrimary, false)
							AuiButton(c, pal, "atom-accent", "Accent", BtnAccent, false)
							AuiButton(c, pal, "atom-secondary", "Secondary", BtnSecondary, false)
							AuiButton(c, pal, "atom-ghost", "Ghost", BtnGhost, false)
						})
						ui.Row(c).FillWidth().AlignItems(ui.Center).Padding(8, 0, 0, 0).BorderWidth(1, 0, 0, 0).BorderColor(pal.Line).Children(func() {
							ui.Text(c, "Grounding").FontSize(13).TextColor(pal.Ink2)
							ui.Spacer(c)
							ui.Switch(c.Key("grounding-switch"), &a.grounding).Label("Grounding")
						})
						ui.Row(c).FillWidth().AlignItems(ui.Center).Padding(8, 0, 0, 0).BorderWidth(1, 0, 0, 0).BorderColor(pal.Line).Children(func() {
							ui.Text(c, "Radii scale").FontSize(13).TextColor(pal.Ink2)
							ui.Spacer(c)
							ui.Text(c, "6 / 8 / 10 / 14").Font("monospace").FontSize(12.5).FontWeight(500).TextColor(pal.Ink).FontFeatures("tnum")
						})
					})
				})
			})
		})
	})
}

func detectTriggerMenu(draft string) string {
	trimmed := strings.TrimRight(draft, " ")
	if strings.HasSuffix(draft, "/") || strings.HasPrefix(trimmed, "/") && !strings.Contains(draft, " ") {
		return "slash"
	}
	if strings.HasSuffix(draft, "@") {
		return "at"
	}
	return ""
}

func main() {
	app := newHarnessApp()
	app.liveClock = true
	mygo.App.WhenReady(func() {
		mygo.NewWindow(mygo.WindowOptions{
			Title:   "AUI · MyGo Native GPU Harness",
			Width:   1280,
			Height:  820,
			Content: ui.View(app.view),
		})
	})
	if err := mygo.App.Run(); err != nil {
		log.Fatal(err)
	}
}
