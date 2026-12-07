package main

import (
	"fmt"
	"math"
	"strings"
	"time"

	"aui-harness-mygo/theme"
	"github.com/egoist/mygo/ui"
)

// ── ThinkingState ─────────────────────────────────────────────────────────────

type TraceRow struct {
	Primary   string
	Secondary string
	Mono      bool
	Add, Del  int
}

type ThinkingTrace struct {
	Variant     string // "Steps" | "Search" | "Coding" | "Reasoning"
	Icon        string // optional override, defaults to "✦"
	DoneLabel   string
	Query       string
	Expanded    bool
	Rows        []TraceRow
	ExtraFooter string
}

// ThinkingState renders a strictly left-aligned expandable trace with a 1px vertical guide rail.
func ThinkingState(c *ui.Context, pal theme.Palette, key string, tr *ThinkingTrace) {
	icon := tr.Icon
	if icon == "" {
		icon = "✦"
	}
	dotColors := []ui.Color{pal.Accent, pal.Warning, pal.Success}

	ui.Column(c).Gap(4).MaxWidth(460).FillWidth().AlignItems(ui.Start).Children(func() {
		hdr := ui.ButtonBase(c.Key(key+"-hdr")).Label(tr.DoneLabel).
			Justify(ui.Start).AlignSelf(ui.Start).Padding(4, 6).Gap(6).Radius(theme.RadiusControl)
		if hdr.Hovered() {
			hdr.Background(pal.HoverStrong)
		}
		if hdr.Pressed() {
			hdr.Scale(0.97, 0.97)
		}
		hdr.Children(func() {
			arrow := "▸"
			if tr.Expanded {
				arrow = "▾"
			}
			ui.Text(c, icon).FontSize(12).TextColor(pal.Ink3).Shrink(0)
			ui.Text(c, tr.DoneLabel).FontSize(13).FontWeight(500).TextColor(pal.Ink2).SingleLine()
			ui.Text(c, arrow).FontSize(12).TextColor(pal.Ink3).Shrink(0)
		})
		if hdr.Clicked() {
			tr.Expanded = !tr.Expanded
		}

		if tr.Expanded {
			ui.Row(c).FillWidth().Padding(2, 0, 2, 7).Gap(14).Children(func() {
				ui.Box(c).Width(1).FillHeight().Background(pal.Line)
				ui.Column(c).Gap(4).Grow(1).Children(func() {
					if tr.Query != "" {
						ui.Row(c).Height(24).Gap(8).AlignItems(ui.Center).Children(func() {
							ui.Text(c, "⌕").FontSize(13).TextColor(pal.Ink3).Shrink(0)
							ui.Text(c, tr.Query).FontSize(12.5).TextColor(pal.Ink2).SingleLine()
						})
					}
					for i, r := range tr.Rows {
						ui.Row(c).Height(26).Gap(8).AlignItems(ui.Center).Children(func() {
							if tr.Variant == "Search" {
								ui.Row(c).Size(14, 14).Center().Radius(theme.RadiusPill).
									Background(dotColors[i%len(dotColors)]).Shrink(0).Children(func() {
									ui.Text(c, "◎").FontSize(8).TextColor(ui.RGB(255, 255, 255))
								})
							} else {
								ui.Text(c, "✓").FontSize(11).TextColor(pal.Ink3).Shrink(0)
							}
							ui.Text(c, r.Primary).FontSize(12.5).FontWeight(500).TextColor(pal.Ink).SingleLine()
							if r.Secondary != "" {
								sec := ui.Text(c, r.Secondary).FontSize(11.5).TextColor(pal.Ink3).SingleLine()
								if r.Mono {
									sec.Font("monospace")
								}
							}
							if r.Add > 0 || r.Del > 0 {
								ui.Row(c).Gap(4).Shrink(0).Children(func() {
									ui.Textf(c, "+%d", r.Add).Font("monospace").FontSize(11).TextColor(pal.Success).FontFeatures("tnum")
									if r.Del > 0 {
										ui.Textf(c, "−%d", r.Del).Font("monospace").FontSize(11).TextColor(pal.Danger).FontFeatures("tnum")
									}
								})
							}
						})
					}
					if tr.ExtraFooter != "" {
						ui.Text(c, tr.ExtraFooter).FontSize(12).TextColor(pal.Ink3).Padding(2, 0, 0, 0)
					}
				})
			})
		}
	})
}

// ── StreamingText ─────────────────────────────────────────────────────────────

type CitationSource struct {
	Name   string
	Domain string
	Color  ui.Color
}

type StreamState struct {
	LeadText     string
	TailText     string
	Sources      []CitationSource
	SourcesLabel string
	FollowUps    []string
	SourcesOpen  bool
	Copied       bool
	Vote         string // "" | "up" | "down"
}

// StreamingText renders agent prose + inline citation chip + 4 actions + sources drawer + follow-ups.
func StreamingText(c *ui.Context, pal theme.Palette, key string, st *StreamState, onFollowUp func(string), onRetry func()) {
	ui.Column(c).Gap(8).MaxWidth(630).FillWidth().AlignItems(ui.Start).Children(func() {
		if len(st.Sources) > 0 && st.TailText != "" {
			src0 := st.Sources[0]
			ui.RichText(c,
				ui.Span{Text: st.LeadText + " "},
				ui.Span{
					Text:       src0.Domain,
					Font:       "monospace",
					Size:       11,
					Color:      pal.Ink2,
					Background: pal.Inset,
					Radius:     5,
					PaddingX:   5,
					PaddingY:   1,
				},
				ui.Span{Text: " " + st.TailText},
			).FontSize(13.5).LineHeight(1.6).TextColor(pal.Ink).Selectable()
		} else {
			full := st.LeadText
			if st.TailText != "" {
				full = full + " " + st.TailText
			}
			ui.Text(c, full).FontSize(13.5).LineHeight(1.6).TextColor(pal.Ink).Selectable()
		}

		// 4-action bar + sources drawer toggle
		ui.Row(c).Gap(4).AlignItems(ui.Center).Children(func() {
			miniBtn := func(id, glyph, label string, active bool, onClick func()) {
				b := ui.ButtonBase(c.Key(key+"-"+id)).Label(label).Size(24, 24).Center().Radius(theme.RadiusChip).Shrink(0)
				if active {
					b.Background(pal.Hover)
				} else if b.Hovered() {
					b.Background(pal.HoverStrong)
				}
				if b.Pressed() {
					b.Scale(0.92, 0.92)
				}
				fg := pal.Ink3
				if active {
					fg = pal.Ink
				} else if id == "copy" && st.Copied {
					fg = pal.Success
				} else if b.Hovered() {
					fg = pal.Ink2
				}
				b.Children(func() { ui.Text(c, glyph).FontSize(12).TextColor(fg) })
				if b.Clicked() && onClick != nil {
					onClick()
				}
			}

			copyGlyph := "⧉"
			if st.Copied {
				copyGlyph = "✓"
			}
			miniBtn("copy", copyGlyph, "Copy answer", false, func() {
				st.Copied = !st.Copied
				if st.Copied {
					c.WriteClipboard(strings.TrimSpace(st.LeadText + " " + st.TailText))
				}
			})
			miniBtn("retry", "↻", "Retry response", false, onRetry)
			miniBtn("up", "↑", "Good response", st.Vote == "up", func() {
				if st.Vote == "up" {
					st.Vote = ""
				} else {
					st.Vote = "up"
				}
			})
			miniBtn("down", "↓", "Poor response", st.Vote == "down", func() {
				if st.Vote == "down" {
					st.Vote = ""
				} else {
					st.Vote = "down"
				}
			})

			if len(st.Sources) > 0 {
				srcLabel := st.SourcesLabel
				if srcLabel == "" {
					srcLabel = fmt.Sprintf("%d sources", len(st.Sources))
				}
				toggle := ui.ButtonBase(c.Key(key+"-sources")).Label(srcLabel).
					Height(24).Padding(0, 6).Gap(6).Radius(theme.RadiusChip).Shrink(0)
				if toggle.Hovered() {
					toggle.Background(pal.Hover)
				}
				toggle.Children(func() {
					ui.Row(c).AlignItems(ui.Center).Shrink(0).Children(func() {
						for i, s := range st.Sources {
							dot := ui.Box(c).Size(12, 12).Radius(theme.RadiusPill).Background(s.Color).Border(1.5, pal.Page)
							if i > 0 {
								dot.Margin(0, 0, 0, -4)
							}
						}
					})
					ui.Text(c, srcLabel).FontSize(12).TextColor(pal.Ink2).SingleLine()
				})
				if toggle.Clicked() {
					st.SourcesOpen = !st.SourcesOpen
				}
			}
		})

		if st.SourcesOpen && len(st.Sources) > 0 {
			ApplyElevation(
				ui.Column(c).FillWidth().MaxWidth(420).Padding(4).Radius(theme.RadiusCard).Background(pal.Inset),
				pal.ElevHairline,
			).Children(func() {
				for _, s := range st.Sources {
					ui.Row(c).FillWidth().Padding(5, 6).Gap(8).AlignItems(ui.Center).Radius(theme.RadiusChip).Children(func() {
						ui.Row(c).Size(16, 16).Center().Radius(4).Background(s.Color).Shrink(0).Children(func() {
							ui.Text(c, s.Name[:1]).FontSize(9).FontWeight(600).TextColor(ui.RGB(255, 255, 255))
						})
						ui.Text(c, s.Name).FontSize(12).TextColor(pal.Ink2).SingleLine()
						ui.Spacer(c)
						ui.Text(c, s.Domain).Font("monospace").FontSize(10.5).TextColor(pal.Ink3).SingleLine()
					})
				}
			})
		}

		if len(st.FollowUps) > 0 {
			ui.Column(c).FillWidth().MaxWidth(440).Margin(4, 0, 0, 0).Children(func() {
				ui.Text(c, "Follow-ups").FontSize(12).FontWeight(500).TextColor(pal.Ink2).Margin(0, 0, 2, 0)
				for idx, q := range st.FollowUps {
					fbtn := ui.ButtonBase(c.Key(fmt.Sprintf("%s-fu-%d", key, idx))).Label(q).
						FillWidth().Justify(ui.Start).Padding(7, 6).Gap(8).Radius(7).
						BorderWidth(0, 0, 1, 0).BorderColor(pal.Line)
					if fbtn.Hovered() {
						fbtn.Background(pal.HoverStrong)
					}
					fbtn.Children(func() {
						ui.Text(c, "↳").FontSize(11).TextColor(pal.Ink3).Shrink(0)
						ui.Text(c, q).FontSize(12.5).TextColor(pal.Ink).SingleLine()
						ui.Spacer(c)
					})
					if fbtn.Clicked() && onFollowUp != nil {
						onFollowUp(q)
					}
				}
			})
		}
	})
}

// ── ToolChips ─────────────────────────────────────────────────────────────────

type ToolCall struct {
	ID         string
	Kind       string // "think" | "read" | "write" | "run"
	Label      string
	Chip       string
	Mono       bool
	DetailMono bool
	Detail     []string
	Open       bool
}

type ToolDiff struct {
	File string
	Add  int
	Del  int
}

type DiffLine struct {
	Tone string // "ctx" | "add" | "del"
	Text string
}

type ToolRunState struct {
	Header     string
	Open       bool
	Steps      []*ToolCall
	Diffs      []ToolDiff
	DiffLines  map[string][]DiffLine
	ActiveDiff string
	MoreLabel  string
}

// ToolChips renders left-aligned compact tool rows + file-diff chips + diff preview card.
func ToolChips(c *ui.Context, pal theme.Palette, key string, tr *ToolRunState) {
	ui.Column(c).Gap(6).MaxWidth(440).FillWidth().AlignItems(ui.Start).Children(func() {
		hdr := ui.ButtonBase(c.Key(key+"-hdr")).Label(tr.Header).
			Justify(ui.Start).AlignSelf(ui.Start).Padding(4, 6).Gap(6).Radius(theme.RadiusControl)
		if hdr.Hovered() {
			hdr.Background(pal.HoverStrong)
		}
		hdr.Children(func() {
			caret := "▸"
			if tr.Open {
				caret = "▾"
			}
			ui.Text(c, caret).FontSize(11).TextColor(pal.Ink3).Shrink(0)
			ui.Text(c, tr.Header).FontSize(12.5).TextColor(pal.Ink2).FontFeatures("tnum").SingleLine()
		})
		if hdr.Clicked() {
			tr.Open = !tr.Open
		}

		if !tr.Open {
			return
		}

		for _, s := range tr.Steps {
			row := ui.ButtonBase(c.Key(key+"-step-"+s.ID)).Label(s.Label).
				FillWidth().Justify(ui.Start).Height(28).Padding(0, 6).Gap(8).Radius(theme.RadiusControl)
			if row.Hovered() {
				row.Background(pal.HoverStrong)
			}
			row.Children(func() {
				glyph := "≡"
				switch s.Kind {
				case "think":
					glyph = "✦"
				case "write":
					glyph = "✎"
				case "run":
					glyph = "›_"
				case "read":
					glyph = "▤"
				}
				if row.Hovered() || s.Open {
					if s.Open {
						glyph = "▾"
					} else {
						glyph = "▸"
					}
				}
				ui.Row(c).Size(14, 14).Center().Shrink(0).Children(func() {
					ui.Text(c, glyph).FontSize(11).TextColor(pal.Ink3)
				})
				ui.Text(c, s.Label).FontSize(12.5).FontWeight(500).TextColor(pal.Ink).Shrink(0).SingleLine()
				ApplyElevation(
					ui.Row(c).Height(22).Padding(0, 6).Grow(1).AlignItems(ui.Center).
						Radius(theme.RadiusChip).Background(pal.Field).Clip(),
					pal.ElevHairline,
				).Children(func() {
					chipText := ui.Text(c, s.Chip).FontSize(11.5).TextColor(pal.Ink2).SingleLine()
					if s.Mono {
						chipText.Font("monospace")
					}
				})
			})
			if row.Clicked() {
				s.Open = !s.Open
			}
			if s.Open {
				ui.Row(c).FillWidth().Padding(2, 0, 4, 10).Gap(12).Children(func() {
					ui.Box(c).Width(1).FillHeight().Background(pal.Line)
					ui.Column(c).Gap(2).Grow(1).Children(func() {
						for _, line := range s.Detail {
							col := pal.Ink2
							if strings.HasPrefix(line, "+") {
								col = pal.Success
							}
							t := ui.Text(c, line).FontSize(11.5).TextColor(col)
							if s.DetailMono {
								t.Font("monospace")
							}
						}
					})
				})
			}
		}

		// File-diff chips bar
		if len(tr.Diffs) > 0 {
			ui.Row(c).FillWidth().Wrap().Padding(8, 0, 0, 0).BorderWidth(1, 0, 0, 0).BorderColor(pal.Line).Gap(6).Children(func() {
				for _, d := range tr.Diffs {
					isOpen := tr.ActiveDiff == d.File
					chip := ApplyElevation(
						ui.ButtonBase(c.Key(key+"-diff-"+d.File)).Label("Show diff for "+d.File).
							Height(28).Padding(0, 8).Gap(6).Radius(theme.RadiusChip).Background(pal.Surface).Shrink(0),
						pal.ElevBtn,
					)
					if chip.Hovered() || isOpen {
						chip.Background(pal.Hover)
					}
					if chip.Pressed() {
						chip.Scale(0.96, 0.96)
					}
					chip.Children(func() {
						ui.Text(c, d.File).Font("monospace").FontSize(11.5).TextColor(pal.Ink).SingleLine()
						ui.Textf(c, "+%d", d.Add).Font("monospace").FontSize(11.5).TextColor(pal.Success).FontFeatures("tnum").Shrink(0)
						if d.Del > 0 {
							ui.Textf(c, "−%d", d.Del).Font("monospace").FontSize(11.5).TextColor(pal.Danger).FontFeatures("tnum").Shrink(0)
						}
					})
					if chip.Clicked() {
						if isOpen {
							tr.ActiveDiff = ""
						} else {
							tr.ActiveDiff = d.File
						}
					}
				}
				if tr.MoreLabel != "" {
					ui.Row(c).Height(28).Padding(0, 6).AlignItems(ui.Center).Shrink(0).Children(func() {
						ui.Text(c, tr.MoreLabel).Font("monospace").FontSize(11.5).TextColor(pal.Ink3).SingleLine()
					})
				}
			})
		}

		if tr.ActiveDiff != "" {
			lines := tr.DiffLines[tr.ActiveDiff]
			var addN, delN int
			for _, d := range tr.Diffs {
				if d.File == tr.ActiveDiff {
					addN, delN = d.Add, d.Del
					break
				}
			}
			ApplyElevation(
				ui.Column(c).FillWidth().MaxWidth(340).Radius(theme.RadiusCard).Background(pal.Surface).Clip(),
				pal.ElevOverlay,
			).Children(func() {
				ui.Row(c).FillWidth().Padding(6, 10).BorderWidth(0, 0, 1, 0).BorderColor(pal.Line).AlignItems(ui.Center).Children(func() {
					ui.Text(c, tr.ActiveDiff).Font("monospace").FontSize(11).TextColor(pal.Ink2).SingleLine()
					ui.Spacer(c)
					ui.Row(c).Gap(6).Shrink(0).Children(func() {
						ui.Textf(c, "+%d", addN).Font("monospace").FontSize(11).TextColor(pal.Success).FontFeatures("tnum")
						if delN > 0 {
							ui.Textf(c, "−%d", delN).Font("monospace").FontSize(11).TextColor(pal.Danger).FontFeatures("tnum")
						}
					})
				})
				ui.Column(c).FillWidth().Padding(4, 0).Children(func() {
					for _, dl := range lines {
						bg := ui.Transparent
						fg := pal.Ink2
						sigil := " "
						switch dl.Tone {
						case "add":
							bg, fg, sigil = pal.SuccessTint, pal.Success, "+"
						case "del":
							bg, fg, sigil = pal.DangerTint, pal.Danger, "−"
						}
						ui.Row(c).FillWidth().Padding(2, 10).Gap(8).Background(bg).Children(func() {
							ui.Text(c, sigil).Font("monospace").FontSize(11).TextColor(fg).Shrink(0)
							ui.Text(c, dl.Text).Font("monospace").FontSize(11).TextColor(fg).SingleLine()
						})
					}
				})
			})
		}
	})
}

// ── ApprovalCard ──────────────────────────────────────────────────────────────

type ApprovalQuestion struct {
	Prompt  string
	Multi   bool
	Options []string
}

type ApprovalState struct {
	Questions  []ApprovalQuestion
	Step       int
	Picked     map[int][]int
	Custom     map[int]string
	Submitted  bool
	Dismissed  bool
	Resettable bool
	HoveredOpt int
}

// ApprovalCard renders the HITL multi-step confirmation card with gliding hover, dismiss, custom input, and prev/next.
func ApprovalCard(c *ui.Context, pal theme.Palette, key string, st *ApprovalState, onSubmitted func()) {
	if st.Dismissed {
		if AuiButton(c, pal, key+"-reopen", "Open approval", BtnSecondary, false) {
			st.Dismissed = false
		}
		return
	}

	if st.Submitted {
		ui.Row(c).Gap(12).AlignItems(ui.Center).Children(func() {
			ui.Row(c).Height(26).Padding(0, 10, 0, 4).Gap(6).AlignItems(ui.Center).Shrink(0).
				Radius(theme.RadiusPill).Background(pal.SuccessTint).Children(func() {
				ui.Row(c).Size(18, 18).Center().Radius(theme.RadiusPill).Background(pal.Success).Shrink(0).Children(func() {
					ui.Text(c, "✓").FontSize(11).TextColor(ui.RGB(255, 255, 255))
				})
				ui.Text(c, "Answers sent").FontSize(12.5).FontWeight(500).TextColor(pal.Success).SingleLine()
			})
			if st.Resettable {
				if AuiButton(c, pal, key+"-reset", "Start over", BtnQuiet, false) {
					st.Step = 0
					st.Picked = map[int][]int{}
					st.Custom = map[int]string{}
					st.Submitted = false
					st.Dismissed = false
				}
			}
		})
		return
	}

	if st.Custom == nil {
		st.Custom = map[int]string{}
	}
	if st.Picked == nil {
		st.Picked = map[int][]int{}
	}
	q := st.Questions[st.Step]
	picked := st.Picked[st.Step]
	customVal := st.Custom[st.Step]
	isLast := st.Step == len(st.Questions)-1
	hasAnswer := len(picked) > 0 || strings.TrimSpace(customVal) != ""

	card := ApplyElevation(
		ui.Column(c.Key(key+"-card")).MaxWidth(340).FillWidth().Radius(theme.RadiusCard).Background(pal.Surface).Clip(),
		pal.ElevCard,
	)
	card.Children(func() {
		dismiss := ui.ButtonBase(c.Key(key+"-dismiss")).Label("Dismiss approval").
			Absolute().Top(8).Right(8).Size(26, 26).Center().Radius(theme.RadiusControl).ZIndex(2)
		if dismiss.Hovered() {
			dismiss.Background(pal.Hover)
		}
		if dismiss.Pressed() {
			dismiss.Scale(0.94, 0.94)
		}
		dismiss.Children(func() {
			ui.Text(c, "×").FontSize(14).TextColor(pal.Ink3)
		})
		if dismiss.Clicked() {
			st.Dismissed = true
		}

		ui.Column(c).Padding(12).Gap(8).Children(func() {
			ui.Text(c, q.Prompt).FontSize(14).FontWeight(500).TextColor(pal.Ink).Padding(0, 26, 0, 0)

			// Option rows with gliding hover highlight (ZIndex 0 under ZIndex 1)
			optsBox := ui.Column(c.Key(fmt.Sprintf("%s-opts-%d", key, st.Step))).FillWidth().Gap(2)
			targetHover := st.HoveredOpt
			if targetHover < 0 || targetHover >= len(q.Options) {
				targetHover = -1
			}
			glideY := optsBox.AnimateWith("opt-glide-y", float32(maxInt(targetHover, 0))*32.0, 180*time.Millisecond, easeOutStrong)
			optsBox.Children(func() {
				if targetHover >= 0 {
					ui.Box(c).Absolute().Top(glideY).Left(0).Right(0).Height(30).
						Radius(theme.RadiusControl).Background(pal.Hover).PassThrough().ZIndex(0)
				}
				nextHover := -1
				for idx, opt := range q.Options {
					on := containsInt(picked, idx)
					row := ui.ButtonBase(c.Key(fmt.Sprintf("%s-q%d-o%d", key, st.Step, idx))).
						Label(opt).FillWidth().Justify(ui.Start).Height(30).Padding(0, 8).Gap(8).
						Radius(theme.RadiusControl).ZIndex(1)
					if row.Hovered() {
						nextHover = idx
					}
					row.Children(func() {
						indRadius := theme.RadiusPill
						if q.Multi {
							indRadius = 5
						}
						ind := ui.Row(c).Size(16, 16).Center().Radius(indRadius).Shrink(0)
						if on {
							ind.Background(pal.Ink).Children(func() {
								if q.Multi {
									ui.Text(c, "✓").FontSize(10).TextColor(pal.OnPrimary)
								} else {
									ui.Box(c).Size(6, 6).Radius(theme.RadiusPill).Background(pal.OnPrimary)
								}
							})
						} else {
							ind.Border(1.5, pal.LineStrong)
						}
						labelColor := pal.Ink2
						if on {
							labelColor = pal.Ink
						}
						ui.Text(c, opt).FontSize(13).TextColor(labelColor).SingleLine()
						ui.Spacer(c)
					})
					if row.Clicked() {
						if !q.Multi {
							st.Picked[st.Step] = []int{idx}
							st.Custom[st.Step] = ""
						} else if on {
							st.Picked[st.Step] = removeInt(picked, idx)
						} else {
							st.Picked[st.Step] = append(append([]int{}, picked...), idx)
						}
					}
				}
				st.HoveredOpt = nextHover

				// Borderless custom input row
				ui.Row(c).FillWidth().Padding(4, 8).Radius(theme.RadiusControl).ZIndex(1).Children(func() {
					cv := st.Custom[st.Step]
					in := ui.TextInputBase(c.Key(fmt.Sprintf("%s-custom-%d", key, st.Step)), &cv).
						Placeholder("Something else…").FontSize(13).TextColor(pal.Ink).FillWidth()
					st.Custom[st.Step] = cv
					if in.Submitted() && strings.TrimSpace(cv) != "" {
						if isLast {
							st.Submitted = true
							if onSubmitted != nil {
								onSubmitted()
							}
						} else {
							st.Step++
						}
					}
				})
			})
		})

		// Footer
		ui.Row(c).FillWidth().Padding(10).AlignItems(ui.Center).Children(func() {
			ui.Row(c).Gap(4).AlignItems(ui.Center).Shrink(0).Children(func() {
				if AuiIconButton(c, pal, key+"-prev", "Previous question", "‹", 20, st.Step <= 0) {
					st.Step--
				}
				ui.Textf(c, "%d / %d", st.Step+1, len(st.Questions)).FontSize(12).FontWeight(500).
					TextColor(pal.Ink3).FontFeatures("tnum").SingleLine()
				if AuiIconButton(c, pal, key+"-step-next", "Next question", "›", 20, isLast) {
					st.Step++
				}
			})

			ui.Spacer(c)
			ui.Row(c).Gap(6).Shrink(0).Children(func() {
				if AuiButton(c, pal, key+"-skip", "Skip", BtnGhost, false) {
					if isLast {
						st.Dismissed = true
					} else {
						st.Step++
					}
				}
				cta := "Continue"
				if isLast {
					cta = "Send"
				}
				if AuiButton(c, pal, key+"-next", cta, BtnAccent, !hasAnswer) {
					if isLast {
						st.Submitted = true
						if onSubmitted != nil {
							onSubmitted()
						}
					} else {
						st.Step++
					}
				}
			})
		})
	})
}

// ── RecommendationCard ────────────────────────────────────────────────────────

type RecommendationOption struct {
	Key        string
	Short      string
	Signal     int // 0..3
	Tone       StatusTone
	ConfLabel  string
	CTA        string
	CTAVariant ButtonVariant
}

type RecommendationState struct {
	Title            string
	Selected         int
	AlternativesOpen bool
	Accepted         bool
	Options          []RecommendationOption
}

func confidenceMeter(c *ui.Context, pal theme.Palette, signal int, tone StatusTone) {
	col := pal.Ink3
	switch tone {
	case ToneSuccess:
		col = pal.Success
	case ToneWarning:
		col = pal.Warning
	case ToneAccent:
		col = pal.Accent
	}
	ui.Row(c).Gap(2).AlignItems(ui.End).Shrink(0).Children(func() {
		for bar := 0; bar < 3; bar++ {
			bg := pal.LineStrong
			if bar < signal {
				bg = col
			}
			ui.Box(c).Size(4, 10).Radius(theme.RadiusPill).Background(bg)
		}
	})
}

// RecommendationCard renders the confidence-metered action card with expandable Alternatives drawer.
func RecommendationCard(c *ui.Context, pal theme.Palette, key string, st *RecommendationState) {
	if len(st.Options) == 0 {
		return
	}
	active := st.Options[st.Selected]

	ApplyElevation(
		ui.Column(c).MaxWidth(380).FillWidth().Radius(theme.RadiusCard).Background(pal.Surface).Clip(),
		pal.ElevCard,
	).Children(func() {
		// Card body
		ui.Column(c).FillWidth().Padding(14, 14, 12, 14).Gap(8).Children(func() {
			ui.Text(c, st.Title).FontSize(14).FontWeight(500).TextColor(pal.Ink)

			switch active.Key {
			case "high":
				ui.Row(c).FillWidth().Wrap().Gap(5).AlignItems(ui.Center).MinHeight(44).Children(func() {
					ui.Text(c, "Reorder waffle cones from").FontSize(13).TextColor(pal.Ink2)
					AuiEntityChip(c, pal, "Cone King", pal.Accent)
					ui.Text(c, "with lead time").FontSize(13).TextColor(pal.Ink2)
					AuiValuePill(c, pal, "7 days", ToneSuccess)
				})
			case "review":
				ui.Row(c).FillWidth().Wrap().Gap(5).AlignItems(ui.Center).MinHeight(44).Children(func() {
					ui.Text(c, "Switch vanilla to").FontSize(13).TextColor(pal.Ink2)
					AuiValuePill(c, pal, "Vanilla Madagascar", ToneNeutral)
					ui.Text(c, "for peak season.").FontSize(13).TextColor(pal.Ink2)
				})
			default:
				ui.Row(c).FillWidth().MinHeight(44).AlignItems(ui.Center).Children(func() {
					ui.RichText(c,
						ui.Span{Text: "Fall back to a "},
						ui.Span{Text: "full restock", Weight: 600, Color: pal.Ink},
						ui.Span{Text: " across every SKU."},
					).FontSize(13).LineHeight(1.5).TextColor(pal.Ink2)
				})
			}
		})

		// Expandable Alternatives drawer
		if st.AlternativesOpen {
			ui.Column(c).FillWidth().Padding(8).Gap(2).
				BorderWidth(1, 0, 0, 0).BorderColor(pal.Line).Background(pal.Surface).Children(func() {
				ui.Text(c, "Other options").FontSize(11).FontWeight(500).TextColor(pal.Ink3).Padding(0, 6, 4, 6)
				for idx, opt := range st.Options {
					if idx == st.Selected {
						continue
					}
					row := ui.ButtonBase(c.Key(fmt.Sprintf("%s-alt-%s", key, opt.Key))).Label(opt.Short).
						FillWidth().Justify(ui.Start).Padding(6, 6).Gap(10).Radius(theme.RadiusControl)
					if row.Hovered() {
						row.Background(pal.Hover)
					}
					row.Children(func() {
						confidenceMeter(c, pal, opt.Signal, opt.Tone)
						ui.Text(c, opt.Short).FontSize(12.5).TextColor(pal.Ink).Grow(1).SingleLine()
						ui.Text(c, opt.ConfLabel).FontSize(11).TextColor(pal.Ink3).Shrink(0).SingleLine()
					})
					if row.Clicked() {
						st.Selected = idx
						st.Accepted = false
					}
				}
			})
		}

		// Footer
		ui.Row(c).FillWidth().Padding(10, 12).Gap(10).AlignItems(ui.Center).
			BorderWidth(1, 0, 0, 0).BorderColor(pal.Line).Children(func() {
			ui.Row(c).Gap(8).AlignItems(ui.Center).Shrink(0).Children(func() {
				confidenceMeter(c, pal, active.Signal, active.Tone)
				ui.Text(c, active.ConfLabel).FontSize(12.5).FontWeight(500).TextColor(pal.Ink2).SingleLine()
			})
			ui.Spacer(c)
			ui.Row(c).Gap(6).Shrink(0).Children(func() {
				if AuiButton(c, pal, key+"-alts", "Alternatives", BtnSecondary, false) {
					st.AlternativesOpen = !st.AlternativesOpen
				}
				ctaLabel := active.CTA
				ctaVar := active.CTAVariant
				if st.Accepted {
					ctaLabel = "Accepted"
					ctaVar = BtnSuccess
				}
				if AuiButton(c, pal, key+"-accept", ctaLabel, ctaVar, false) {
					st.Accepted = true
				}
			})
		})
	})
}

// ── TaskRows ──────────────────────────────────────────────────────────────────

type TaskDetail struct {
	Label string
	Meta  string
}

type TaskItem struct {
	ID      string
	Label   string
	Metric  string
	Step    int
	Status  string // "completed" | "running" | "pending" | "failed"
	Open    bool
	Details []TaskDetail
}

// TaskRows renders live tasks in List or Capsules variant with spinning running arc and zero truncation.
func TaskRows(c *ui.Context, pal theme.Palette, key string, tasks []*TaskItem, capsules bool, elapsedSec float64) {
	renderItem := func(t *TaskItem, isLast bool) {
		item := ui.Column(c).FillWidth().Clip()
		if capsules {
			r := float32(22)
			if t.Open {
				r = theme.RadiusWindow
			}
			ApplyElevation(item.Radius(r).Background(pal.Surface), pal.ElevCard)
		} else if !isLast {
			item.BorderWidth(0, 0, 1, 0).BorderColor(pal.Line)
		}

		item.Children(func() {
			btn := ui.ButtonBase(c.Key(key+"-task-"+t.ID)).Label(t.Label).
				FillWidth().Justify(ui.Start).Height(44).Padding(0, 10).Gap(10)
			if btn.Hovered() {
				btn.Background(pal.Inset)
			}
			btn.Children(func() {
				switch t.Status {
				case "completed":
					ui.Row(c).Size(22, 22).Center().Radius(theme.RadiusPill).Background(pal.Success).Shrink(0).Children(func() {
						ui.Text(c, "✓").FontSize(11).TextColor(ui.RGB(255, 255, 255))
					})
				case "failed":
					ui.Row(c).Size(22, 22).Center().Radius(theme.RadiusPill).Background(pal.Danger).Shrink(0).Children(func() {
						ui.Text(c, "×").FontSize(12).TextColor(ui.RGB(255, 255, 255))
					})
				case "running":
					deg := float32(math.Mod(elapsedSec*327.0, 360.0))
					ui.Row(c).Size(24, 24).Center().Radius(theme.RadiusPill).Border(2, pal.Line).Shrink(0).Children(func() {
						ui.Box(c).Absolute().Top(-2).Left(-2).Size(24, 24).Radius(theme.RadiusPill).
							BorderWidth(2, 0, 0, 0).BorderColor(pal.Accent).Rotate(deg).PassThrough()
						ui.Textf(c, "%d", t.Step).FontSize(10.5).FontWeight(600).TextColor(pal.Ink).FontFeatures("tnum")
					})
				default:
					ui.Row(c).Size(24, 24).Center().Radius(theme.RadiusPill).Border(2, pal.Line).Shrink(0).Children(func() {
						ui.Textf(c, "%d", t.Step).FontSize(10.5).FontWeight(600).TextColor(pal.Ink3).FontFeatures("tnum")
					})
				}

				ui.Text(c, t.Label).FontSize(13).FontWeight(500).TextColor(pal.Ink).Grow(1).SingleLine()

				switch t.Status {
				case "completed":
					AuiStatusPill(c, pal, "Completed", ToneSuccess, false)
				case "failed":
					AuiStatusPill(c, pal, "Failed", ToneDanger, false)
				default:
					ui.Text(c, t.Metric).FontSize(12).TextColor(pal.Ink2).FontFeatures("tnum").Shrink(0).SingleLine()
				}

				chev := "⌄"
				if t.Open {
					chev = "⌃"
				}
				ui.Text(c, chev).FontSize(12).TextColor(pal.Ink3).Shrink(0)
			})
			if btn.Clicked() {
				t.Open = !t.Open
			}
			if t.Open {
				ui.Row(c).FillWidth().Padding(0, 12, 10, 21).Gap(12).Children(func() {
					ui.Box(c).Width(1).FillHeight().Background(pal.Line)
					ui.Column(c).Gap(6).Grow(1).Children(func() {
						for _, d := range t.Details {
							ui.Row(c).FillWidth().Children(func() {
								ui.Text(c, d.Label).FontSize(12).TextColor(pal.Ink2)
								ui.Spacer(c)
								ui.Text(c, d.Meta).Font("monospace").FontSize(11.5).TextColor(pal.Ink3).FontFeatures("tnum")
							})
						}
					})
				})
			}
		})
	}

	if capsules {
		ui.Column(c).FillWidth().Gap(8).Children(func() {
			for i, t := range tasks {
				renderItem(t, i == len(tasks)-1)
			}
		})
		return
	}

	ApplyElevation(
		ui.Column(c).FillWidth().Radius(theme.RadiusCard).Background(pal.Surface).Clip(),
		pal.ElevCard,
	).Children(func() {
		for i, t := range tasks {
			renderItem(t, i == len(tasks)-1)
		}
	})
}

// ── ContextCards ──────────────────────────────────────────────────────────────

type ContextChunk struct {
	Title  string
	Chars  string
	Body   string
	Source string
	Badge  string
	Danger bool // true = red PDF badge, false = green CSV badge
}

var defaultContextChunks = []ContextChunk{
	{
		Title:  "Vendor onboarding rule",
		Chars:  "290 characters",
		Body:   "Cold-chain certification must be verified before a new dairy can be added to the reorder workflow.",
		Source: "Dairy Onboarding SOP.pdf",
		Badge:  "PDF",
		Danger: true,
	},
	{
		Title:  "Seasonal demand row",
		Chars:  "1,250 characters",
		Body:   "Q4 velocity table: pistachio +18%, vanilla +6%, rocky road -11%; retire flavors below 40 scoops weekly.",
		Source: "Sales Velocity Export.csv",
		Badge:  "CSV",
		Danger: false,
	},
}

// ContextCards renders the "All chunks 32" retrieved RAG cards with PDF/CSV source badges.
func ContextCards(c *ui.Context, pal theme.Palette) {
	ui.Column(c).FillWidth().Gap(8).Children(func() {
		ui.Row(c).Gap(8).AlignItems(ui.Center).Padding(0, 2).Children(func() {
			ui.Text(c, "All chunks").FontSize(13).FontWeight(600).TextColor(pal.Ink).SingleLine()
			ApplyElevation(
				ui.Row(c).Height(20).Padding(0, 6).Center().Radius(theme.RadiusChip).Background(pal.Inset).Shrink(0),
				pal.ElevHairline,
			).Children(func() {
				ui.Text(c, "32").FontSize(11.5).FontWeight(500).TextColor(pal.Ink2).FontFeatures("tnum").SingleLine()
			})
		})

		for _, chunk := range defaultContextChunks {
			ApplyElevation(
				ui.Column(c).FillWidth().Radius(theme.RadiusCard).Background(pal.Surface).Clip(),
				pal.ElevCard,
			).Children(func() {
				ui.Row(c).FillWidth().Padding(8, 12).Gap(8).AlignItems(ui.Center).
					BorderWidth(0, 0, 1, 0).BorderColor(pal.Line).Children(func() {
					ui.Text(c, "≡").FontSize(11).TextColor(pal.Ink3).Shrink(0)
					ui.Text(c, chunk.Title).FontSize(13).FontWeight(500).TextColor(pal.Ink).Grow(1).SingleLine()
					ui.Text(c, chunk.Chars).FontSize(11.5).TextColor(pal.Ink3).FontFeatures("tnum").Shrink(0).SingleLine()
				})
				ui.Text(c, chunk.Body).FontSize(12.5).LineHeight(1.5).TextColor(pal.Ink2).Padding(8, 12, 8, 12)
				ui.Row(c).Padding(0, 12, 12, 12).Children(func() {
					badgeBg := pal.Success
					if chunk.Danger {
						badgeBg = pal.Danger
					}
					ApplyElevation(
						ui.Row(c).Height(24).Padding(0, 8).Gap(6).AlignItems(ui.Center).Shrink(0).
							Radius(theme.RadiusPill).Background(pal.Inset),
						pal.ElevBtn,
					).Children(func() {
						ui.Row(c).Height(15).Padding(0, 4).Center().Radius(4).Background(badgeBg).Shrink(0).Children(func() {
							ui.Text(c, chunk.Badge).FontSize(7.5).FontWeight(700).TextColor(ui.RGB(255, 255, 255)).SingleLine()
						})
						ui.Text(c, chunk.Source).FontSize(12).FontWeight(500).TextColor(pal.Ink2).SingleLine()
						ui.Text(c, "↗").FontSize(10).TextColor(pal.Ink3).Shrink(0)
					})
				})
			})
		}
	})
}

// ── DiffTable ─────────────────────────────────────────────────────────────────

type DiffTableRow struct {
	Key      string
	Flavor   string
	Category string
	Supplier string
	Removed  bool
}

type DiffTableState struct {
	Rows     []DiffTableRow
	Added    DiffTableRow
	Included map[string]bool
	Applied  bool
}

func newDiffTableState() *DiffTableState {
	return &DiffTableState{
		Rows: []DiffTableRow{
			{Key: "rocky", Flavor: "Rocky Road", Category: "Classic", Supplier: "aurora-scoops", Removed: true},
			{Key: "bubblegum", Flavor: "Bubblegum", Category: "Retro", Supplier: "kumo-creamery", Removed: true},
			{Key: "mint", Flavor: "Mint Chip", Category: "Classic", Supplier: "maple-orbit", Removed: false},
		},
		Added: DiffTableRow{
			Key: "pistachio", Flavor: "Pistachio", Category: "Seasonal", Supplier: "maple-orbit",
		},
		Included: map[string]bool{
			"rocky":     true,
			"bubblegum": true,
			"pistachio": true,
		},
	}
}

func diffCheckMark(c *ui.Context, pal theme.Palette, included bool, tone StatusTone) {
	box := ui.Row(c).Size(18, 18).Center().Radius(5).Shrink(0)
	if included {
		bg := pal.Success
		if tone == ToneDanger {
			bg = pal.Danger
		}
		box.Background(bg).Children(func() {
			ui.Text(c, "✓").FontSize(10.5).FontWeight(700).TextColor(ui.RGB(255, 255, 255))
		})
	} else {
		ApplyElevation(box.Background(pal.Inset), pal.ElevHairline)
	}
}

// DiffTable renders the proposed menu cleanup table with clickable red removal / green addition rows.
func DiffTable(c *ui.Context, pal theme.Palette, key string, st *DiffTableState) {
	removals := 0
	for _, r := range st.Rows {
		if r.Removed && st.Included[r.Key] {
			removals++
		}
	}
	additions := 0
	if st.Included[st.Added.Key] {
		additions = 1
	}
	totalChanges := removals + additions

	dotForCat := func(cat string) ui.Color {
		switch cat {
		case "Classic":
			return pal.Accent
		case "Seasonal":
			return pal.Success
		default:
			return pal.Ink3
		}
	}

	ApplyElevation(
		ui.Column(c).MaxWidth(420).FillWidth().Radius(theme.RadiusCard).Background(pal.Surface).Clip(),
		pal.ElevCard,
	).Children(func() {
		// Card bar
		ui.Row(c).FillWidth().Padding(9, 12).AlignItems(ui.Center).BorderWidth(0, 0, 1, 0).BorderColor(pal.Line).Children(func() {
			ui.Text(c, "Proposed menu cleanup").FontSize(12.5).FontWeight(500).TextColor(pal.Ink).SingleLine()
			ui.Spacer(c)
			if !st.Applied {
				ui.Text(c, "Click changed rows to toggle").FontSize(11).TextColor(pal.Ink3).SingleLine()
			}
		})

		// Table header
		ui.Row(c).FillWidth().Padding(7, 12).Gap(8).BorderWidth(0, 0, 1, 0).BorderColor(pal.Line).Children(func() {
			ui.Text(c, "Flavor").FontSize(12).FontWeight(500).TextColor(pal.Ink3).Width(122)
			ui.Text(c, "Category").FontSize(12).FontWeight(500).TextColor(pal.Ink3).Width(98)
			ui.Text(c, "Supplier").FontSize(12).FontWeight(500).TextColor(pal.Ink3).Grow(1)
		})

		// Existing rows
		for _, r := range st.Rows {
			out := r.Removed && st.Included[r.Key]
			renderCells := func() {
				flavorCol := pal.Ink
				supCol := pal.Ink2
				if out {
					flavorCol = pal.Danger
					supCol = pal.Danger
				}
				ui.Text(c, r.Flavor).FontSize(13).FontWeight(500).TextColor(flavorCol).Width(122).SingleLine()
				ui.Row(c).Width(98).AlignItems(ui.Center).Children(func() {
					pill := ApplyElevation(
						ui.Row(c).Height(22).Padding(0, 8).Gap(5).AlignItems(ui.Center).Shrink(0).
							Radius(theme.RadiusPill).Background(pal.Inset),
						pal.ElevHairline,
					)
					if out {
						pill.Opacity(0.55)
					}
					pill.Children(func() {
						ui.Box(c).Size(6, 6).Radius(theme.RadiusPill).Background(dotForCat(r.Category)).Shrink(0)
						ui.Text(c, r.Category).FontSize(11.5).FontWeight(500).TextColor(pal.Ink2).SingleLine()
					})
				})
				ui.Row(c).Grow(1).AlignItems(ui.Center).Gap(6).Children(func() {
					sup := ui.Text(c, r.Supplier).FontSize(12.5).TextColor(supCol).Grow(1).SingleLine()
					if out {
						sup.Strikethrough()
					}
					if r.Removed {
						diffCheckMark(c, pal, st.Included[r.Key], ToneDanger)
					}
				})
			}

			if r.Removed && !st.Applied {
				rowBtn := ui.ButtonBase(c.Key(key+"-row-"+r.Key)).Label("Toggle "+r.Flavor).
					FillWidth().Justify(ui.Start).Padding(8, 12).Gap(8).
					BorderWidth(0, 0, 1, 0).BorderColor(pal.Line)
				if out {
					rowBtn.Background(pal.DangerTint)
				} else if rowBtn.Hovered() {
					rowBtn.Background(pal.Hover)
				}
				rowBtn.Children(renderCells)
				if rowBtn.Clicked() {
					st.Included[r.Key] = !st.Included[r.Key]
				}
			} else {
				rowBox := ui.Row(c).FillWidth().Padding(8, 12).Gap(8).AlignItems(ui.Center).
					BorderWidth(0, 0, 1, 0).BorderColor(pal.Line)
				if out {
					rowBox.Background(pal.DangerTint)
				}
				rowBox.Children(renderCells)
			}
		}

		// Added row (Pistachio)
		addIncluded := st.Included[st.Added.Key]
		renderAddedCells := func() {
			col := pal.Ink3
			if addIncluded {
				col = pal.Success
			}
			ui.Text(c, st.Added.Flavor).FontSize(13).FontWeight(500).TextColor(col).Width(122).SingleLine()
			ui.Row(c).Width(98).AlignItems(ui.Center).Children(func() {
				ApplyElevation(
					ui.Row(c).Height(22).Padding(0, 8).Gap(5).AlignItems(ui.Center).Shrink(0).
						Radius(theme.RadiusPill).Background(pal.Surface),
					pal.ElevHairline,
				).Children(func() {
					ui.Box(c).Size(6, 6).Radius(theme.RadiusPill).Background(pal.Success).Shrink(0)
					ui.Text(c, st.Added.Category).FontSize(11.5).FontWeight(500).TextColor(pal.Ink2).SingleLine()
				})
			})
			ui.Row(c).Grow(1).AlignItems(ui.Center).Gap(6).Children(func() {
				ui.Text(c, st.Added.Supplier).FontSize(12.5).TextColor(col).Grow(1).SingleLine()
				diffCheckMark(c, pal, addIncluded, ToneSuccess)
			})
		}

		if !st.Applied {
			addBtn := ui.ButtonBase(c.Key(key+"-row-pistachio")).Label("Toggle Pistachio").
				FillWidth().Justify(ui.Start).Padding(8, 12).Gap(8)
			if addIncluded {
				addBtn.Background(pal.SuccessTint)
			} else if addBtn.Hovered() {
				addBtn.Background(pal.Hover)
			}
			addBtn.Children(renderAddedCells)
			if addBtn.Clicked() {
				st.Included[st.Added.Key] = !st.Included[st.Added.Key]
			}
		} else {
			addRow := ui.Row(c).FillWidth().Padding(8, 12).Gap(8).AlignItems(ui.Center)
			if addIncluded {
				addRow.Background(pal.SuccessTint)
			}
			addRow.Children(renderAddedCells)
		}

		// Footer
		ui.Row(c).FillWidth().MinHeight(44).Padding(8, 12).AlignItems(ui.Center).
			BorderWidth(1, 0, 0, 0).BorderColor(pal.Line).Children(func() {
			if st.Applied {
				editWord := "edits"
				if totalChanges == 1 {
					editWord = "edit"
				}
				ui.Row(c).Height(26).Padding(0, 10, 0, 4).Gap(6).AlignItems(ui.Center).Shrink(0).
					Radius(theme.RadiusPill).Background(pal.SuccessTint).Children(func() {
					ui.Row(c).Size(18, 18).Center().Radius(theme.RadiusPill).Background(pal.Success).Shrink(0).Children(func() {
						ui.Text(c, "✓").FontSize(10.5).TextColor(ui.RGB(255, 255, 255))
					})
					ui.Textf(c, "%d %s applied", totalChanges, editWord).FontSize(12.5).FontWeight(500).TextColor(pal.Success).FontFeatures("tnum").SingleLine()
				})
				return
			}

			remWord := "removals"
			if removals == 1 {
				remWord = "removal"
			}
			addWord := "additions"
			if additions == 1 {
				addWord = "addition"
			}
			ui.Textf(c, "%d %s · %d %s", removals, remWord, additions, addWord).
				FontSize(11.5).TextColor(pal.Ink3).FontFeatures("tnum").SingleLine()
			ui.Spacer(c)

			chgWord := "changes"
			if totalChanges == 1 {
				chgWord = "change"
			}
			cta := fmt.Sprintf("Apply %d %s", totalChanges, chgWord)
			if AuiButton(c, pal, key+"-apply", cta, BtnAccent, totalChanges == 0) {
				st.Applied = true
			}
		})
	})
}

// ── InsightCards ──────────────────────────────────────────────────────────────

type InsightState struct {
	Page            int    // 0: Compare, 1: Anomaly, 2: Allocation
	AnomalyMetric   string // "spend" | "usage"
	AllocSelected   string // "VAN" | "CHOC" | "MINT"
	CompareHovering bool
	CompareHoverIdx int
}

func newInsightState() *InsightState {
	return &InsightState{
		Page:          0,
		AnomalyMetric: "spend",
		AllocSelected: "VAN",
	}
}

var (
	compareMintValues      = []float64{-2.9, -3.4, -3.05, -3.86, -3.52, -4.1, -3.82, -4.41}
	comparePistachioValues = []float64{0.22, 0.58, 0.42, 0.91, 0.76, 1.08, 0.96, 1.15}
	anomalySpendValues     = []float64{274, 289, 264, 307, 331, 1210, 1718, 2112}
	anomalyUsageValues     = []float64{18, 19, 17, 21, 22, 58, 81, 96}
)

func catmullRomSmooth(values []float64, perSeg int) []float64 {
	if len(values) < 3 {
		return values
	}
	out := make([]float64, 0, (len(values)-1)*perSeg+1)
	n := len(values)
	for i := 0; i < n-1; i++ {
		p0 := values[maxInt(0, i-1)]
		p1 := values[i]
		p2 := values[i+1]
		p3 := values[minInt(n-1, i+2)]
		for s := 0; s < perSeg; s++ {
			t := float64(s) / float64(perSeg)
			t2 := t * t
			t3 := t2 * t
			v := 0.5 * (2*p1 + (-p0+p2)*t + (2*p0-5*p1+4*p2-p3)*t2 + (-p0+3*p1-3*p2+p3)*t3)
			out = append(out, v)
		}
	}
	out = append(out, values[n-1])
	return out
}

func drawSeriesChart(p *ui.Painter, r ui.Rect, pal theme.Palette, series [][]float64, colors []ui.Color, showGrid bool, hoverFrac float32, hovering bool) {
	padL, padR, padT, padB := float32(10), float32(10), float32(22), float32(16)
	plotW := r.W - padL - padR
	plotH := r.H - padT - padB
	if plotW <= 4 || plotH <= 4 || len(series) == 0 {
		return
	}

	minV, maxV := math.Inf(1), math.Inf(-1)
	for _, s := range series {
		for _, v := range s {
			if v < minV {
				minV = v
			}
			if v > maxV {
				maxV = v
			}
		}
	}
	span := maxV - minV
	if span < 0.001 {
		span = 1
	}
	minV -= span * 0.10
	maxV += span * 0.12
	span = maxV - minV

	if showGrid {
		for i := 0; i < 4; i++ {
			gy := r.Y + padT + plotH*(float32(i)/3.0)
			p.Line(r.X+padL, gy, r.X+r.W-padR, gy, 1, pal.GridLine)
		}
	}

	for si, vals := range series {
		if len(vals) < 2 {
			continue
		}
		pts := make([][2]float32, len(vals))
		for i, v := range vals {
			x := r.X + padL + plotW*(float32(i)/float32(len(vals)-1))
			y := r.Y + padT + plotH*(1-float32((v-minV)/span))
			pts[i] = [2]float32{x, y}
		}
		p.StrokePolyline(pts, 2.25, colors[si%len(colors)])
		// Highlight terminal dot
		last := pts[len(pts)-1]
		p.Fill(ui.Rect{X: last[0] - 3, Y: last[1] - 3, W: 6, H: 6}, colors[si%len(colors)], 3)
	}

	if hovering {
		clamped := hoverFrac
		if clamped < 0 {
			clamped = 0
		} else if clamped > 1 {
			clamped = 1
		}
		cx := r.X + padL + plotW*clamped
		p.Line(cx, r.Y+6, cx, r.Y+r.H-6, 1, pal.LineStrong)
		for si, vals := range series {
			idx := int(math.Round(float64(clamped) * float64(len(vals)-1)))
			if idx < 0 {
				idx = 0
			}
			if idx >= len(vals) {
				idx = len(vals) - 1
			}
			y := r.Y + padT + plotH*(1-float32((vals[idx]-minV)/span))
			p.Fill(ui.Rect{X: cx - 3.5, Y: y - 3.5, W: 7, H: 7}, colors[si%len(colors)], 3.5)
		}
	}
}

type allocSeg struct {
	Code   string
	Label  string
	Pct    float32
	Amount string
}

var allocSegments = []allocSeg{
	{Code: "VAN", Label: "Vanilla", Pct: 72.5, Amount: "$51,785"},
	{Code: "CHOC", Label: "Chocolate", Pct: 22.8, Amount: "$16,278"},
	{Code: "MINT", Label: "Mint", Pct: 4.7, Amount: "$3,357"},
}

// InsightCards renders the 3-page interactive carousel (Compare, Anomaly, Allocation) with native GPU charts.
func InsightCards(c *ui.Context, pal theme.Palette, key string, st *InsightState, onFollowUp func(string)) {
	ui.Column(c).MaxWidth(360).FillWidth().Gap(8).AlignItems(ui.Start).Children(func() {
		// Pager header
		ui.Row(c).FillWidth().AlignItems(ui.Center).Children(func() {
			ui.Row(c).Gap(6).AlignItems(ui.Baseline).Children(func() {
				ui.Text(c, "Insights").FontSize(13).FontWeight(600).TextColor(pal.Ink)
				ui.Text(c, "3").FontSize(13).TextColor(pal.Ink3).FontFeatures("tnum")
			})
			ui.Spacer(c)
			ui.Row(c).Gap(2).Shrink(0).Children(func() {
				if AuiIconButton(c, pal, key+"-prev", "Previous insight", "‹", 24, false) {
					st.Page = (st.Page + 2) % 3
				}
				if AuiIconButton(c, pal, key+"-next", "Next insight", "›", 24, false) {
					st.Page = (st.Page + 1) % 3
				}
			})
		})

		var pill string
		switch st.Page {
		case 0:
			// Compare page
			pill = "Should I rebalance flavors?"
			ui.RichText(c,
				ui.Span{Text: "The worst performer in your "},
				ui.Span{Text: "@Creamery", Weight: 600, Color: pal.Ink},
				ui.Span{Text: " is Rocky Road — down "},
				ui.Span{Text: "-6%", Font: "monospace", Size: 11.5, Color: pal.Danger},
				ui.Span{Text: " or "},
				ui.Span{Text: "-$2,453.44", Font: "monospace", Size: 11.5, Color: pal.Danger},
				ui.Span{Text: "."},
			).FontSize(12.5).LineHeight(1.5).TextColor(pal.Ink2)

			ApplyElevation(
				ui.Column(c).FillWidth().Padding(12).Gap(10).Radius(theme.RadiusCard).Background(pal.Surface),
				pal.ElevHairline,
			).Children(func() {
				ui.Row(c).FillWidth().Gap(16).Children(func() {
					ui.Column(c).Grow(1).Gap(2).Children(func() {
						ui.Row(c).Gap(6).AlignItems(ui.Center).Children(func() {
							ui.Box(c).Size(8, 8).Radius(theme.RadiusPill).Background(pal.Warning).Shrink(0)
							ui.Text(c, "Mint Chip").FontSize(11.5).TextColor(pal.Ink2)
						})
						ui.Text(c, "-4.41%").FontSize(17).FontWeight(600).TextColor(pal.Danger).FontFeatures("tnum")
						ui.Text(c, "-$2,377.66").Font("monospace").FontSize(11.5).TextColor(pal.Danger).FontFeatures("tnum")
					})
					ui.Column(c).Grow(1).Gap(2).Children(func() {
						ui.Row(c).Gap(6).AlignItems(ui.Center).Children(func() {
							ui.Box(c).Size(8, 8).Radius(theme.RadiusPill).Background(pal.Accent).Shrink(0)
							ui.Text(c, "Pistachio").FontSize(11.5).TextColor(pal.Ink2)
						})
						ui.Text(c, "+1.15%").FontSize(17).FontWeight(600).TextColor(pal.Success).FontFeatures("tnum")
						ui.Text(c, "+$617.22").Font("monospace").FontSize(11.5).TextColor(pal.Success).FontFeatures("tnum")
					})
				})

				ApplyElevation(
					ui.Column(c).FillWidth().Radius(theme.RadiusControl).Background(pal.Inset).Clip(),
					pal.ElevHairline,
				).Children(func() {
					mintSmooth := catmullRomSmooth(compareMintValues, 7)
					pistSmooth := catmullRomSmooth(comparePistachioValues, 7)

					ui.Row(c).FillWidth().Padding(6, 10).AlignItems(ui.Center).BorderWidth(0, 0, 1, 0).BorderColor(pal.Line).Children(func() {
						if st.CompareHovering && st.CompareHoverIdx >= 0 && st.CompareHoverIdx < len(mintSmooth) {
							ui.Textf(c, "%.2f%% · +%.2f%%", mintSmooth[st.CompareHoverIdx], pistSmooth[st.CompareHoverIdx]).
								Font("monospace").FontSize(11).TextColor(pal.Ink2).FontFeatures("tnum")
						} else {
							ui.Text(c, "Trend snapshot").FontSize(11).TextColor(pal.Ink3)
						}
						ui.Spacer(c)
						ui.Row(c).Padding(2, 8).Radius(theme.RadiusPill).Background(pal.Field).Shrink(0).Children(func() {
							ui.Text(c, "Snapshot").FontSize(10.5).FontWeight(500).TextColor(pal.Ink2)
						})
					})

					stage := ui.Box(c.Key(key+"-compare-chart")).FillWidth().Height(148)
					px, _, hovered := stage.PointerPosition()
					st.CompareHovering = hovered
					if hovered {
						hf := px / 316.0
						if hf < 0 {
							hf = 0
						} else if hf > 1 {
							hf = 1
						}
						st.CompareHoverIdx = int(math.Round(float64(hf) * float64(len(mintSmooth)-1)))
					}
					stage.Draw(func(p *ui.Painter, r ui.Rect) {
						f := float32(0)
						if hovered && r.W > 0 {
							f = px / r.W
						}
						drawSeriesChart(p, r, pal,
							[][]float64{mintSmooth, pistSmooth},
							[]ui.Color{pal.Warning, pal.Accent},
							false, f, hovered,
						)
					})
				})
			})

		case 1:
			// Anomaly page
			pill = "Get tips on cutting freezer costs"
			ui.RichText(c,
				ui.Span{Text: "Unusually high freezer bill on "},
				ui.Span{Text: "Dec 13", Weight: 600, Color: pal.Ink},
				ui.Span{Text: " — "},
				ui.Span{Text: "+$1,834.66", Font: "monospace", Size: 11.5, Color: pal.Danger},
				ui.Span{Text: " above your average."},
			).FontSize(12.5).LineHeight(1.5).TextColor(pal.Ink2)

			isUsage := st.AnomalyMetric == "usage"
			vals := anomalySpendValues
			thresholdText := "$2,112 threshold"
			if isUsage {
				vals = anomalyUsageValues
				thresholdText = "82 kWh threshold"
			}

			ApplyElevation(
				ui.Column(c).FillWidth().Padding(12).Gap(10).Radius(theme.RadiusCard).Background(pal.Surface),
				pal.ElevHairline,
			).Children(func() {
				ui.Row(c).FillWidth().AlignItems(ui.Center).Children(func() {
					ui.Row(c).Gap(6).AlignItems(ui.Center).Children(func() {
						ui.Text(c, "↑").FontSize(12).FontWeight(700).TextColor(pal.Danger)
						ui.Text(c, "High freezer spend").FontSize(12).FontWeight(500).TextColor(pal.Ink)
					})
					ui.Spacer(c)
					ui.Row(c).Padding(2, 8).Radius(theme.RadiusPill).Background(pal.Field).Shrink(0).Children(func() {
						ui.Text(c, "Snapshot").FontSize(10.5).FontWeight(500).TextColor(pal.Ink2)
					})
				})

				ApplyElevation(
					ui.Column(c).FillWidth().Radius(theme.RadiusControl).Background(pal.Inset).Clip(),
					pal.ElevHairline,
				).Children(func() {
					ui.Row(c).FillWidth().Padding(5, 8).AlignItems(ui.Center).BorderWidth(0, 0, 1, 0).BorderColor(pal.Line).Children(func() {
						ui.Text(c, thresholdText).FontSize(11).TextColor(pal.Ink3).FontFeatures("tnum")
						ui.Spacer(c)
						ui.Row(c).Padding(2).Gap(2).Radius(theme.RadiusPill).Background(pal.Field).Shrink(0).Children(func() {
							for _, m := range []struct{ id, label string }{{"spend", "Spend"}, {"usage", "Usage"}} {
								active := st.AnomalyMetric == m.id
								mb := ui.ButtonBase(c.Key(key+"-anom-"+m.id)).Label(m.label).
									Height(20).Padding(0, 8).Radius(theme.RadiusPill).Shrink(0)
								fg := pal.Ink3
								if active {
									ApplyElevation(mb.Background(pal.Surface), pal.ElevBtn)
									fg = pal.Ink
								} else if mb.Hovered() {
									fg = pal.Ink2
								}
								mb.Children(func() {
									ui.Text(c, m.label).FontSize(10.5).FontWeight(500).TextColor(fg).SingleLine()
								})
								if mb.Clicked() {
									st.AnomalyMetric = m.id
								}
							}
						})
					})

					stage := ui.Box(c.Key(key+"-anom-chart")).FillWidth().Height(148)
					px, _, hovered := stage.PointerPosition()
					stage.Draw(func(p *ui.Painter, r ui.Rect) {
						f := float32(0)
						if hovered && r.W > 0 {
							f = px / r.W
						}
						drawSeriesChart(p, r, pal,
							[][]float64{vals},
							[]ui.Color{pal.Danger},
							true, f, hovered,
						)
					})
				})

				ui.Row(c).Gap(8).AlignItems(ui.Baseline).Children(func() {
					ui.Text(c, "$2,112 spent").FontSize(16.5).FontWeight(600).TextColor(pal.Ink).FontFeatures("tnum")
					ui.Text(c, "+$1,834.66").Font("monospace").FontSize(11.5).TextColor(pal.Danger).FontFeatures("tnum")
					ui.Text(c, "vs 3 months").FontSize(11).TextColor(pal.Ink3)
				})
			})

		default:
			// Allocation page
			pill = "If we look at seasonals, what changes?"
			ui.RichText(c,
				ui.Span{Text: "You're heavily invested in "},
				ui.Span{Text: "@Vanilla", Weight: 600, Color: pal.Ink},
				ui.Span{Text: " — it's "},
				ui.Span{Text: "72.5%", Weight: 600, Color: pal.Ink},
				ui.Span{Text: " of your case."},
			).FontSize(12.5).LineHeight(1.5).TextColor(pal.Ink2)

			activeSeg := allocSegments[0]
			for _, seg := range allocSegments {
				if seg.Code == st.AllocSelected {
					activeSeg = seg
					break
				}
			}
			segColor := func(code string) ui.Color {
				switch code {
				case "VAN":
					return pal.Warning
				case "CHOC":
					return pal.LineStrong
				default:
					return pal.Line
				}
			}

			ApplyElevation(
				ui.Column(c).FillWidth().Padding(12).Gap(10).Radius(theme.RadiusCard).Background(pal.Surface),
				pal.ElevHairline,
			).Children(func() {
				ui.Row(c).Gap(6).AlignItems(ui.Center).Children(func() {
					ui.Row(c).Size(15, 15).Center().Radius(theme.RadiusPill).Background(pal.Warning).Shrink(0).Children(func() {
						ui.Text(c, "V").FontSize(8.5).FontWeight(700).TextColor(ui.RGB(255, 255, 255))
					})
					ui.Text(c, "Vanilla allocation").FontSize(12).FontWeight(500).TextColor(pal.Ink)
				})

				ui.Text(c, activeSeg.Amount).FontSize(20).FontWeight(600).TextColor(pal.Ink).FontFeatures("tnum")

				// Interactive 3-segment proportional bar
				ui.Row(c).FillWidth().Height(36).Padding(2).Gap(2).Radius(theme.RadiusPill).Background(pal.Field).Children(func() {
					for _, seg := range allocSegments {
						sel := st.AllocSelected == seg.Code
						sb := ui.ButtonBase(c.Key(key+"-seg-"+seg.Code)).Label(fmt.Sprintf("%s %.1f%%", seg.Label, seg.Pct)).
							FillHeight().Grow(seg.Pct).Radius(theme.RadiusPill).Background(segColor(seg.Code))
						if !sel {
							sb.Opacity(0.58)
						}
						if sb.Pressed() {
							sb.Scale(0.98, 0.98)
						}
						if sb.Clicked() {
							st.AllocSelected = seg.Code
						}
					}
				})

				// Legend pills
				ui.Row(c).Wrap().Gap(6).Children(func() {
					for _, seg := range allocSegments {
						sel := st.AllocSelected == seg.Code
						lb := ui.ButtonBase(c.Key(key+"-leg-"+seg.Code)).Label(seg.Code).
							Height(22).Padding(0, 7).Gap(5).Radius(theme.RadiusPill).Shrink(0)
						fg := pal.Ink2
						if sel {
							lb.Background(pal.Field)
							fg = pal.Ink
						} else if lb.Hovered() {
							lb.Background(pal.Hover)
							fg = pal.Ink
						}
						lb.Children(func() {
							ui.Box(c).Size(6, 6).Radius(theme.RadiusPill).Background(segColor(seg.Code)).Shrink(0)
							ui.Textf(c, "%s %.1f%%", seg.Code, seg.Pct).FontSize(11).TextColor(fg).FontFeatures("tnum").SingleLine()
						})
						if lb.Clicked() {
							st.AllocSelected = seg.Code
						}
					}
				})

				ApplyElevation(
					ui.Column(c).FillWidth().Padding(10).Gap(4).Radius(theme.RadiusControl).Background(pal.Inset),
					pal.ElevHairline,
				).Children(func() {
					titleCol := pal.Ink2
					if activeSeg.Code == "VAN" {
						titleCol = pal.Warning
					}
					ui.Text(c, activeSeg.Label).FontSize(11.5).FontWeight(500).TextColor(titleCol)
					ui.Text(c, "Contribution snapshot across current inventory value. Segment selection changes the inspected group without moving the card.").
						FontSize(11).LineHeight(1.45).TextColor(pal.Ink3)
				})
			})
		}

		// Follow-up pill below insight card
		if AuiButton(c, pal, key+"-pill", pill, BtnSecondary, false) && onFollowUp != nil {
			onFollowUp(pill)
		}
	})
}

// ── SelectionActions ──────────────────────────────────────────────────────────

type SelectionState struct {
	Lead      string
	Original  string
	Rewrite   string
	Mode      string // "idle" | "thinking" | "result"
	Action    string
	Prompt    string
	Expanded  bool
	StartedAt time.Time
}

func newSelectionState() *SelectionState {
	return &SelectionState{
		Lead:     "Pistachio holds the top slot all weekend. ",
		Original: "Churn it first thing Saturday so the batch has time to firm up before the afternoon rush.",
		Rewrite:  "Churn pistachio first thing Saturday so the batch has time to fully firm before the afternoon rush.",
		Mode:     "idle",
		Action:   "Improve",
	}
}

func rewriteForAction(action, base string) string {
	switch action {
	case "Shorten":
		return "Churn pistachio early Saturday so it firms before the afternoon rush."
	case "Change tone":
		return "Kick off Saturday by churning pistachio so every scoop firms up ahead of the afternoon crowd."
	case "Fix grammar":
		return "Churn pistachio first thing on Saturday so the batch has time to firm up before the afternoon rush."
	case "Improve", "":
		return "Churn pistachio first thing Saturday so the batch has time to fully firm before the afternoon rush."
	default:
		return "Churn pistachio first thing Saturday (" + action + ") so the batch is firm before the afternoon rush."
	}
}

// SelectionActions renders a highlighted passage with a floating pill toolbar beneath.
func SelectionActions(c *ui.Context, pal theme.Palette, key string, st *SelectionState, live bool) {
	if st.Mode == "thinking" {
		if !live || time.Since(st.StartedAt) >= 650*time.Millisecond {
			st.Mode = "result"
		} else {
			c.After(60 * time.Millisecond)
		}
	}

	runAction := func(act string) {
		st.Action = act
		st.Rewrite = rewriteForAction(act, st.Original)
		st.Expanded = false
		st.StartedAt = time.Now()
		if live {
			st.Mode = "thinking"
		} else {
			st.Mode = "result"
		}
	}

	shownHighlight := st.Original
	if st.Mode == "result" {
		shownHighlight = st.Rewrite
	}

	ui.Column(c).MaxWidth(480).FillWidth().Gap(10).AlignItems(ui.Start).Children(func() {
		// Passage with highlighted span
		ui.RichText(c,
			ui.Span{Text: st.Lead},
			ui.Span{
				Text:       shownHighlight,
				Color:      pal.Ink,
				Background: pal.AccentTint,
				Radius:     4,
				PaddingX:   3,
				PaddingY:   1,
			},
		).FontSize(13.5).LineHeight(1.65).TextColor(pal.Ink)

		// Floating elevated pill toolbar
		bar := ApplyElevation(
			ui.Row(c).Height(36).Padding(4).Gap(3).AlignItems(ui.Center).
				Radius(theme.RadiusPill).Background(pal.Surface),
			pal.ElevOverlay,
		)

		bar.Children(func() {
			switch st.Mode {
			case "thinking":
				busyLabel := "Editing…"
				switch st.Action {
				case "Improve":
					busyLabel = "Improving…"
				case "Shorten":
					busyLabel = "Shortening…"
				case "Change tone":
					busyLabel = "Changing tone…"
				}
				ui.Row(c).Padding(0, 10).Gap(6).AlignItems(ui.Center).Children(func() {
					ui.Text(c, "◌").FontSize(12).TextColor(pal.Ink3)
					ui.Text(c, busyLabel).FontSize(12.5).TextColor(pal.Ink2).SingleLine()
				})

			case "result":
				if AuiButtonWithIcon(c, pal, key+"-keep", "✓", "Keep", BtnPrimary, false) {
					st.Original = st.Rewrite
					st.Prompt = ""
					st.Mode = "idle"
				}
				if AuiButtonWithIcon(c, pal, key+"-discard", "×", "Discard", BtnQuiet, false) {
					st.Prompt = ""
					st.Mode = "idle"
				}
				ui.Box(c).Size(1, 16).Background(pal.Line).Margin(0, 2)
				if AuiIconButton(c, pal, key+"-retry", "Try again", "↻", 28, false) {
					runAction(st.Action)
				}

			default: // idle
				hasPrompt := strings.TrimSpace(st.Prompt) != ""
				if !st.Expanded {
					ui.Row(c).Width(136).Height(28).Padding(0, 8).AlignItems(ui.Center).Children(func() {
						in := ui.TextInputBase(c.Key(key+"-edit-in"), &st.Prompt).
							Placeholder("Describe edits").FontSize(12.5).TextColor(pal.Ink).FillWidth()
						if in.Submitted() && strings.TrimSpace(st.Prompt) != "" {
							runAction(strings.TrimSpace(st.Prompt))
						}
					})
				}

				if hasPrompt && !st.Expanded {
					sendBtn := ui.ButtonBase(c.Key(key+"-send-edit")).Label("Send edit instruction").
						Size(28, 28).Center().Radius(theme.RadiusPill).Background(pal.Ink).Shrink(0)
					if sendBtn.Pressed() {
						sendBtn.Scale(0.94, 0.94)
					}
					sendBtn.Children(func() {
						ui.Text(c, "↑").FontSize(13).FontWeight(600).TextColor(pal.OnPrimary)
					})
					if sendBtn.Clicked() {
						runAction(strings.TrimSpace(st.Prompt))
					}
				} else {
					if !st.Expanded {
						ui.Box(c).Size(1, 16).Background(pal.LineStrong).Margin(0, 2)
					}
					// Primary actions
					if AuiButtonWithIcon(c, pal, key+"-explain", "?", "Explain", BtnQuiet, false) {
						// Explain is a subtle no-op / quick tooltip in baseline, or can explain
					}
					if AuiButtonWithIcon(c, pal, key+"-improve", "✦", "Improve", BtnQuiet, false) {
						runAction("Improve")
					}
					// Expanded extra actions
					if st.Expanded {
						if AuiButtonWithIcon(c, pal, key+"-shorten", "✂", "Shorten", BtnQuiet, false) {
							runAction("Shorten")
						}
						if AuiButtonWithIcon(c, pal, key+"-tone", "☺", "Tone", BtnQuiet, false) {
							runAction("Change tone")
						}
						if AuiButtonWithIcon(c, pal, key+"-grammar", "¶", "Grammar", BtnQuiet, false) {
							runAction("Fix grammar")
						}
					}
					ui.Box(c).Size(1, 16).Background(pal.Line).Margin(0, 2)
					chevGlyph := "›"
					chevLabel := "Show more actions"
					if st.Expanded {
						chevGlyph = "‹"
						chevLabel = "Show fewer actions"
					}
					if AuiIconButton(c, pal, key+"-more", chevLabel, chevGlyph, 28, false) {
						st.Expanded = !st.Expanded
					}
				}
			}
		})
	})
}

// ── AgentScreen ───────────────────────────────────────────────────────────────

type AgentScreenState struct {
	AgentName     string
	URL           string
	ModalOpen     bool
	Recording     bool
	RecordStarted time.Time
}

func newAgentScreenState() *AgentScreenState {
	return &AgentScreenState{
		AgentName: "Browser agent",
		URL:       "city.gov/parking/appeals/A4471902",
	}
}

func formatMMSS(sec int) string {
	if sec < 0 {
		sec = 0
	}
	return fmt.Sprintf("%02d:%02d", sec/60, sec%60)
}

func fauxBrowserWindow(c *ui.Context, pal theme.Palette, url string, large bool) {
	ui.Column(c).Fill().Background(pal.Surface).Children(func() {
		// macOS traffic lights + tab strip
		ui.Row(c).FillWidth().Padding(6, 10).Gap(8).AlignItems(ui.Center).
			Background(pal.Inset).BorderWidth(0, 0, 1, 0).BorderColor(pal.Line).Children(func() {
			ui.Row(c).Gap(5).Shrink(0).Children(func() {
				ui.Box(c).Size(8, 8).Radius(theme.RadiusPill).Background(pal.Danger)
				ui.Box(c).Size(8, 8).Radius(theme.RadiusPill).Background(pal.Warning)
				ui.Box(c).Size(8, 8).Radius(theme.RadiusPill).Background(pal.Success)
			})
			ui.Row(c).Height(20).Padding(0, 8).Gap(6).AlignItems(ui.Center).
				Radius(6).Background(pal.Surface).Border(1, pal.Line).Children(func() {
				ui.Box(c).Size(8, 8).Radius(3).Background(pal.AccentTint)
				ui.Box(c).Size(54, 6).Radius(3).Background(pal.LineStrong)
			})
		})

		// URL bar
		ui.Row(c).FillWidth().Padding(5, 10).Gap(8).AlignItems(ui.Center).
			BorderWidth(0, 0, 1, 0).BorderColor(pal.Line).Children(func() {
			ui.Text(c, "‹").FontSize(12).TextColor(pal.Ink3).Shrink(0)
			ui.Text(c, "›").FontSize(12).TextColor(pal.Ink3).Shrink(0)
			ui.Row(c).Grow(1).Padding(3, 8).Radius(theme.RadiusPill).Background(pal.Field).Clip().Children(func() {
				fs := float32(9.5)
				if large {
					fs = 11.5
				}
				ui.Text(c, url).Font("monospace").FontSize(fs).TextColor(pal.Ink3).SingleLine()
			})
		})

		// Portal skeleton content
		pad := float32(12)
		rowGap := float32(9)
		if large {
			pad = 22
			rowGap = 14
		}
		ui.Column(c).Grow(1).FillWidth().Padding(pad).Gap(rowGap).Children(func() {
			ui.Row(c).FillWidth().Gap(8).AlignItems(ui.Center).Children(func() {
				ui.Row(c).Size(18, 18).Center().Radius(4).Background(pal.AccentTint).Shrink(0).Children(func() {
					ui.Text(c, "c").FontSize(10).FontWeight(700).TextColor(pal.Accent)
				})
				ui.Box(c).Size(56, 6).Radius(3).Background(pal.LineStrong)
				ui.Spacer(c)
				ApplyElevation(ui.Box(c).Size(48, 16).Radius(8).Background(pal.Inset), pal.ElevBtn)
			})

			ui.Row(c).FillWidth().Padding(8).Gap(8).AlignItems(ui.Center).Radius(8).Background(pal.Inset).Children(func() {
				ApplyElevation(ui.Box(c).Height(12).Grow(1).Radius(6).Background(pal.Surface), pal.ElevHairline)
				ui.Box(c).Size(38, 12).Radius(6).Background(pal.Accent)
			})

			barWidths := []float32{96, 128, 84, 110}
			if large {
				barWidths = []float32{220, 310, 190, 260, 240}
			}
			for _, bw := range barWidths {
				ui.Row(c).FillWidth().Gap(10).AlignItems(ui.Center).Children(func() {
					ui.Box(c).Size(22, 22).Radius(theme.RadiusPill).Background(pal.AccentTint).Shrink(0)
					ui.Column(c).Gap(5).Grow(1).Children(func() {
						ui.Box(c).Size(bw, 6).Radius(3).Background(pal.LineStrong)
						ui.Box(c).Size(bw*0.65, 5).Radius(3).Background(pal.Line)
					})
				})
			}
		})
	})
}

// AgentScreen renders the right-pane framed FauxWindow card + Open CTA + REC indicator.
func AgentScreen(c *ui.Context, pal theme.Palette, key string, st *AgentScreenState, live bool) {
	if st.Recording && live {
		c.After(250 * time.Millisecond)
	}
	recSecs := 0
	if st.Recording {
		recSecs = int(time.Since(st.RecordStarted).Seconds())
	}

	ui.Column(c).FillWidth().Gap(10).Children(func() {
		frame := ApplyElevation(
			ui.Column(c.Key(key+"-frame")).FillWidth().Height(206).
				Radius(theme.RadiusWindow).Background(pal.Inset).Clip(),
			pal.ElevCard,
		)
		frame.Children(func() {
			fauxBrowserWindow(c, pal, st.URL, false)

			// Resting cursor badge
			ui.Text(c, "↖").Absolute().Left(78).Top(134).FontSize(18).TextColor(pal.Ink).PassThrough().ZIndex(1)

			// REC badge when recording while collapsed
			if st.Recording {
				ui.Row(c).Absolute().Top(10).Right(10).Height(22).Padding(0, 8, 0, 6).Gap(5).
					AlignItems(ui.Center).Radius(theme.RadiusPill).Background(pal.DangerTint).ZIndex(2).Children(func() {
					ui.Box(c).Size(7, 7).Radius(theme.RadiusPill).Background(pal.Danger).Shrink(0)
					ui.Textf(c, "REC %s", formatMMSS(recSecs)).Font("monospace").FontSize(10.5).FontWeight(600).TextColor(pal.Danger).FontFeatures("tnum")
				})
			}

			// Centered Open pill button (visible on hover & always accessible cleanly in bottom-right / center)
			overlay := ui.Row(c).Absolute().Top(0).Right(0).Bottom(0).Left(0).Center().ZIndex(2)
			if frame.Hovered() {
				overlay.Background(ui.RGBA(17, 19, 24, 0.22))
			}
			overlay.Children(func() {
				if AuiButtonWithIcon(c, pal, key+"-open", "⤢", "Open", BtnAccent, false) {
					st.ModalOpen = true
				}
			})
		})

		ui.Row(c).FillWidth().AlignItems(ui.Center).Padding(0, 2).Children(func() {
			ui.Text(c, st.AgentName+"'s screen").FontSize(13).FontWeight(500).TextColor(pal.Ink).SingleLine()
			ui.Spacer(c)
			if st.Recording {
				ui.Textf(c, "REC %s", formatMMSS(recSecs)).Font("monospace").FontSize(11).TextColor(pal.Danger).FontFeatures("tnum")
			}
		})
	})
}

// AgentScreenModal renders the full-window DialogBase viewer for an open AgentScreen.
func AgentScreenModal(c *ui.Context, pal theme.Palette, st *AgentScreenState, live bool) {
	if st == nil || !st.ModalOpen {
		return
	}
	if st.Recording && live {
		c.After(250 * time.Millisecond)
	}
	recSecs := 0
	if st.Recording {
		recSecs = int(time.Since(st.RecordStarted).Seconds())
	}

	ui.DialogBase(c.Key("agent-screen-dialog"), &st.ModalOpen, func(backdrop, panel ui.Element) {
		backdrop.Background(ui.RGBA(0, 0, 0, 0.62)).Padding(24)
		ApplyElevation(
			panel.Width(760).MaxWidth(880).Radius(16).Background(pal.Surface).Padding(0, 8, 8, 8).Clip(),
			pal.ElevOverlay,
		).Children(func() {
			// Title bar
			ui.Row(c).FillWidth().Height(44).Padding(0, 6).Gap(8).AlignItems(ui.Center).Children(func() {
				ui.Text(c, st.AgentName).FontSize(13).FontWeight(600).TextColor(pal.Ink).SingleLine()
				if st.Recording {
					ui.Row(c).Height(22).Padding(0, 8, 0, 6).Gap(6).AlignItems(ui.Center).Shrink(0).
						Radius(theme.RadiusPill).Background(pal.DangerTint).Children(func() {
						ui.Box(c).Size(7, 7).Radius(theme.RadiusPill).Background(pal.Danger).Shrink(0)
						ui.Text(c, formatMMSS(recSecs)).Font("monospace").FontSize(11.5).FontWeight(600).TextColor(pal.Danger).FontFeatures("tnum")
					})
				}
				ui.Spacer(c)
				if st.Recording {
					if AuiButtonWithIcon(c, pal, "agent-end-rec", "■", "End", BtnDanger, false) {
						st.Recording = false
					}
				} else {
					if AuiButtonWithIcon(c, pal, "agent-teach", "◉", "Teach a task", BtnSecondary, false) {
						st.Recording = true
						st.RecordStarted = time.Now()
					}
				}
				if AuiIconButton(c, pal, "agent-collapse", "Collapse", "⤡", 28, false) {
					st.ModalOpen = false
				}
			})

			// Large faux browser surface
			ui.Column(c).FillWidth().Height(460).Radius(theme.RadiusControl).Background(pal.Inset).Border(1, pal.Line).Clip().Children(func() {
				fauxBrowserWindow(c, pal, st.URL, true)
			})
		})
	})
}

// ── PromptBar ─────────────────────────────────────────────────────────────────

type modelOption struct {
	Key  string
	Name string
	Tag  string
}

var harnessModels = []modelOption{
	{Key: "sprinkles-5", Name: "Sprinkles 5", Tag: "Flagship"},
	{Key: "vanilla-1", Name: "Vanilla 1", Tag: "Basic"},
	{Key: "freezer-burn", Name: "Freezer Burn 0.4", Tag: "Stale"},
}

type promptMenuItem struct {
	Name  string
	Desc  string
	Glyph string
}

var atSources = []promptMenuItem{
	{Name: "Add photos & files", Desc: "Upload from your computer", Glyph: "📎"},
	{Name: "Scoop Data", Desc: "Sales & churn metrics", Glyph: "◔"},
	{Name: "Flavor records", Desc: "60 makers, tags, links", Glyph: "▤"},
	{Name: "Web search", Desc: "Real-time news and info", Glyph: "◎"},
	{Name: "Figma", Desc: "Design-to-code workflows", Glyph: "❖"},
	{Name: "Slack", Desc: "Read and manage Slack", Glyph: "#"},
	{Name: "Gmail", Desc: "Read and manage Gmail", Glyph: "✉"},
}

var slashCommands = []promptMenuItem{
	{Name: "/compare", Desc: "Flavor vs. last summer", Glyph: "/"},
	{Name: "/churn-plan", Desc: "Draft a churn schedule", Glyph: "/"},
	{Name: "/restock", Desc: "Build a reorder list", Glyph: "/"},
	{Name: "/draft-email", Desc: "Write a supplier email", Glyph: "/"},
	{Name: "/summarize", Desc: "Digest the thread so far", Glyph: "/"},
}

type PromptBarState struct {
	Draft       string
	PlusOpen    bool
	ModelOpen   bool
	ModelIdx    int
	HoveredMenu int
	HoveredMod  int
}

func detectPromptMenu(draft string, plusOpen bool) string {
	if plusOpen {
		return "at"
	}
	if strings.HasSuffix(draft, "@") {
		return "at"
	}
	trimmed := strings.TrimRight(draft, " ")
	if strings.HasSuffix(draft, "/") || (strings.HasPrefix(trimmed, "/") && !strings.Contains(draft, " ")) {
		return "slash"
	}
	return ""
}

// PromptBar renders the tall borderless composer inside a Surface card with @ / popovers and model picker.
func PromptBar(c *ui.Context, pal theme.Palette, key string, st *PromptBarState, placeholder string, onSend func(string)) {
	menuKind := detectPromptMenu(st.Draft, st.PlusOpen)

	ui.Column(c).FillWidth().Gap(8).Children(func() {
		// Upward @ / slash popover menu
		if menuKind != "" {
			items := slashCommands
			if menuKind == "at" {
				items = atSources
			}
			pop := ApplyElevation(
				ui.Column(c.Key(key+"-pmenu")).FillWidth().Padding(4).Radius(theme.RadiusCard).Background(pal.Surface),
				pal.ElevRaised,
			)
			hIdx := st.HoveredMenu
			if hIdx < 0 || hIdx >= len(items) {
				hIdx = 0
			}
			glideY := pop.AnimateWith("pmenu-y", float32(hIdx)*32.0, 160*time.Millisecond, easeOutStrong)
			pop.Children(func() {
				ui.Box(c).Absolute().Top(4+glideY).Left(4).Right(4).Height(30).
					Radius(theme.RadiusChip).Background(pal.Hover).PassThrough().ZIndex(0)
				nextH := -1
				for i, it := range items {
					r := ui.ButtonBase(c.Key(fmt.Sprintf("%s-pm-%s", key, it.Name))).Label(it.Name).
						FillWidth().Justify(ui.Start).Height(30).Padding(0, 8).Gap(8).
						Radius(theme.RadiusChip).ZIndex(1)
					if r.Hovered() {
						nextH = i
					}
					r.Children(func() {
						ui.Text(c, it.Glyph).FontSize(12).TextColor(pal.Ink3).Shrink(0)
						nameEl := ui.Text(c, it.Name).FontSize(12.5).FontWeight(500).TextColor(pal.Ink).SingleLine()
						if menuKind == "slash" {
							nameEl.Font("monospace")
						}
						ui.Text(c, it.Desc).FontSize(11.5).TextColor(pal.Ink3).SingleLine()
						ui.Spacer(c)
					})
					if r.Clicked() {
						if menuKind == "slash" {
							st.Draft = it.Name + " "
						} else {
							st.Draft = strings.TrimSuffix(st.Draft, "@") + "@" + it.Name + " "
						}
						st.PlusOpen = false
					}
				}
				if nextH >= 0 {
					st.HoveredMenu = nextH
				}
			})
		}

		// Upward model dropdown
		if st.ModelOpen {
			mpop := ApplyElevation(
				ui.Column(c.Key(key+"-mmenu")).Width(210).Padding(4).Radius(theme.RadiusCard).Background(pal.Surface),
				pal.ElevRaised,
			)
			targetMod := st.ModelIdx
			if st.HoveredMod >= 0 && st.HoveredMod < len(harnessModels) {
				targetMod = st.HoveredMod
			}
			glideY := mpop.AnimateWith("mmenu-y", float32(targetMod)*30.0, 160*time.Millisecond, easeOutStrong)
			mpop.Children(func() {
				ui.Box(c).Absolute().Top(4+glideY).Left(4).Right(4).Height(30).
					Radius(theme.RadiusChip).Background(pal.Hover).PassThrough().ZIndex(0)
				nextH := -1
				for idx, m := range harnessModels {
					mr := ui.ButtonBase(c.Key(fmt.Sprintf("%s-mod-%s", key, m.Key))).Label(m.Name).
						FillWidth().Justify(ui.Start).Height(30).Padding(0, 8).Gap(8).
						Radius(theme.RadiusChip).ZIndex(1)
					if mr.Hovered() {
						nextH = idx
					}
					mr.Children(func() {
						ui.Text(c, m.Name).FontSize(12.5).FontWeight(500).TextColor(pal.Ink).SingleLine()
						ui.Spacer(c)
						ui.Text(c, m.Tag).FontSize(11).TextColor(pal.Ink3).Shrink(0)
						check := " "
						if idx == st.ModelIdx {
							check = "✓"
						}
						ui.Text(c, check).FontSize(12).TextColor(pal.Ink).Shrink(0)
					})
					if mr.Clicked() {
						st.ModelIdx = idx
						st.ModelOpen = false
					}
				}
				st.HoveredMod = nextH
			})
		}

		// Composer Surface card
		ApplyElevation(
			ui.Column(c).FillWidth().Radius(18).Background(pal.Surface).Padding(12, 14, 10, 14).Gap(12),
			pal.ElevCard,
		).Children(func() {
			in := ui.TextInputBase(c.Key(key+"-input"), &st.Draft).
				Placeholder(placeholder).FontSize(14).TextColor(pal.Ink).FillWidth().MinHeight(26)

			ui.Row(c).FillWidth().AlignItems(ui.Center).Gap(6).Children(func() {
				// + Sources trigger
				if AuiIconButton(c, pal, key+"-plus", "Add sources", "+", 28, false) {
					st.PlusOpen = !st.PlusOpen
					st.ModelOpen = false
				}

				// Quiet model selector
				mBtn := ui.ButtonBase(c.Key(key+"-model-btn")).Label(harnessModels[st.ModelIdx].Name).
					Height(28).Padding(0, 8).Gap(5).Radius(theme.RadiusControl).Shrink(0)
				if mBtn.Hovered() || st.ModelOpen {
					mBtn.Background(pal.Hover)
				}
				mBtn.Children(func() {
					ui.Text(c, harnessModels[st.ModelIdx].Name).FontSize(12).FontWeight(500).TextColor(pal.Ink2).SingleLine()
					ui.Text(c, "⌄").FontSize(11).TextColor(pal.Ink3)
				})
				if mBtn.Clicked() {
					st.ModelOpen = !st.ModelOpen
					st.PlusOpen = false
				}

				ui.Spacer(c)

				// 28x28 rounded-control send button
				canSend := strings.TrimSpace(st.Draft) != ""
				sendBg, sendFg := pal.LineStrong, pal.Ink3
				if canSend {
					sendBg, sendFg = pal.Ink, pal.OnPrimary
				}
				sBtn := ui.ButtonBase(c.Key(key+"-send")).Label("Send").
					Size(28, 28).Center().Radius(theme.RadiusControl).Background(sendBg).Shrink(0).Disabled(!canSend)
				if canSend && sBtn.Pressed() {
					sBtn.Scale(0.94, 0.94)
				}
				sBtn.Children(func() {
					ui.Text(c, "↑").FontSize(14).FontWeight(600).TextColor(sendFg)
				})
				if (sBtn.Clicked() || in.Submitted()) && canSend {
					text := strings.TrimSpace(st.Draft)
					st.Draft = ""
					st.PlusOpen = false
					st.ModelOpen = false
					if onSend != nil {
						onSend(text)
					}
				}
			})
		})
	})
}

func maxInt(a, b int) int {
	if a > b {
		return a
	}
	return b
}

func minInt(a, b int) int {
	if a < b {
		return a
	}
	return b
}
