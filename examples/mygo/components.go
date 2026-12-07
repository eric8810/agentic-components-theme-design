package main

import (
	"fmt"
	"math"
	"strings"
	"time"

	"aui-example-mygo/theme"
	"github.com/egoist/mygo/ui"
)

var (
	easeOutStrong = ui.CubicBezier(0.23, 1, 0.32, 1)
	easeLink      = ui.CubicBezier(0.25, 1, 0.5, 1)
)

type ButtonVariant uint8

const (
	BtnPrimary ButtonVariant = iota
	BtnAccent
	BtnSecondary
	BtnGhost
	BtnSuccess
	BtnQuiet
)

type StatusTone uint8

const (
	ToneNeutral StatusTone = iota
	ToneAccent
	ToneSuccess
	ToneWarning
	ToneDanger
)

// ApplyElevation applies AUI's 1px ring + native 1-2 layer GPU shadow fallback.
func ApplyElevation(el ui.Element, elev theme.Elevation) ui.Element {
	if elev.BorderWidth > 0 {
		el.Border(elev.BorderWidth, elev.BorderColor)
	}
	for _, s := range elev.Shadows {
		el.Shadow(s.X, s.Y, s.Blur, s.Spread, s.Color)
	}
	return el
}

// AuiButton builds a pill-shaped AUI button with scale(0.96) press physics.
func AuiButton(c *ui.Context, pal theme.Palette, key, label string, variant ButtonVariant, disabled bool) bool {
	b := ui.ButtonBase(c.Key(key)).
		Label(label).
		Height(27).
		Padding(0, 12).
		Radius(theme.RadiusPill).
		Shrink(0).
		Disabled(disabled)

	var fg ui.Color
	switch variant {
	case BtnPrimary:
		bg := pal.Ink
		if b.Hovered() && !disabled {
			bg = bg.Alpha(0.9)
		}
		b.Background(bg).InsetShadow(0, 1, 0, 0, ui.RGBA(255, 255, 255, 0.14))
		fg = pal.OnPrimary
	case BtnAccent:
		bg := pal.Accent
		if b.Hovered() && !disabled {
			bg = pal.AccentInk
		}
		b.Background(bg).InsetShadow(0, 1, 0, 0, ui.RGBA(255, 255, 255, 0.14))
		fg = pal.OnAccent
	case BtnSuccess:
		b.Background(pal.Success).InsetShadow(0, 1, 0, 0, ui.RGBA(255, 255, 255, 0.14))
		fg = pal.OnAccent
	case BtnSecondary:
		bg := pal.Surface
		if b.Hovered() && !disabled {
			bg = pal.Inset
		}
		ApplyElevation(b.Background(bg), pal.ElevBtn)
		fg = pal.Ink
	case BtnGhost:
		bg := pal.HoverStrong
		if b.Hovered() && !disabled {
			bg = pal.LineStrong
		}
		b.Background(bg)
		fg = pal.Ink
	case BtnQuiet:
		if b.Hovered() && !disabled {
			b.Background(pal.Hover)
		}
		fg = pal.Ink
	}
	if disabled {
		b.Opacity(0.5)
	} else if b.Pressed() {
		b.Scale(0.96, 0.96)
	}
	b.Children(func() {
		ui.Text(c, label).FontSize(12.5).FontWeight(500).TextColor(fg).SingleLine()
	})
	return b.Clicked()
}

// AuiThemeToggle renders AUI's 2-slot sliding-thumb theme switch (or compact icon button when sidebar is collapsed).
func AuiThemeToggle(c *ui.Context, pal theme.Palette, dark *bool, compact bool) {
	if compact {
		icon := "☾"
		label := "Switch to dark mode"
		if *dark {
			icon = "☀"
			label = "Switch to light mode"
		}
		b := ui.ButtonBase(c.Key("theme-compact")).Label(label).
			Size(36, 32).Center().Radius(theme.RadiusControl)
		if b.Hovered() {
			b.Background(pal.HoverStrong)
		}
		if b.Pressed() {
			b.Scale(0.94, 0.94)
		}
		b.Children(func() {
			ui.Text(c, icon).FontSize(13).TextColor(pal.Ink2)
		})
		if b.Clicked() {
			*dark = !*dark
		}
		return
	}

	targetX := float32(0)
	if *dark {
		targetX = 32
	}
	pill := ui.Row(c.Key("theme-toggle-pill")).Size(68, 36).Padding(2).
		Radius(theme.RadiusPill).Background(pal.Field).AlignItems(ui.Center)
	thumbX := pill.AnimateWith("theme-thumb-x", targetX, 200*time.Millisecond, easeOutStrong)
	pill.Children(func() {
		ApplyElevation(
			ui.Box(c).Absolute().Top(2).Left(2+thumbX).Size(32, 32).Radius(theme.RadiusPill).
				Background(pal.Surface).PassThrough().ZIndex(0),
			pal.ElevBtn,
		)

		lightBtn := ui.ButtonBase(c.Key("theme-light")).Label("Light").Size(32, 32).Center().Radius(theme.RadiusPill).ZIndex(1)
		lightColor := pal.Ink3
		if !*dark {
			lightColor = pal.Ink
		} else if lightBtn.Hovered() {
			lightColor = pal.Ink2
		}
		lightBtn.Children(func() {
			ui.Text(c, "☀").FontSize(13).TextColor(lightColor)
		})
		if lightBtn.Clicked() {
			*dark = false
		}

		darkBtn := ui.ButtonBase(c.Key("theme-dark")).Label("Dark").Size(32, 32).Center().Radius(theme.RadiusPill).ZIndex(1)
		darkColor := pal.Ink3
		if *dark {
			darkColor = pal.Ink
		} else if darkBtn.Hovered() {
			darkColor = pal.Ink2
		}
		darkBtn.Children(func() {
			ui.Text(c, "☾").FontSize(13).TextColor(darkColor)
		})
		if darkBtn.Clicked() {
			*dark = true
		}
	})
}

// AuiStatusPill renders an AUI status pill with optional 6px semantic dot and Shrink(0).
func AuiStatusPill(c *ui.Context, pal theme.Palette, label string, tone StatusTone, dot bool) {
	var bg, fg, dotCol ui.Color
	switch tone {
	case ToneSuccess:
		bg, fg, dotCol = pal.SuccessTint, pal.Success, pal.Success
	case ToneWarning:
		bg, fg, dotCol = pal.WarningTint, pal.Warning, pal.Warning
	case ToneDanger:
		bg, fg, dotCol = pal.DangerTint, pal.Danger, pal.Danger
	case ToneAccent:
		bg, fg, dotCol = pal.AccentTint, pal.AccentInk, pal.Accent
	default:
		bg, fg, dotCol = pal.Inset, pal.Ink2, pal.Ink3
	}
	h := float32(24)
	px := float32(10)
	fs := float32(12)
	if !dot {
		// Compact TaskRows pill (matches baseline h-5.5 px-2 text-[11.5px])
		h, px, fs = 22, 8, 11.5
	}
	ui.Row(c).Height(h).Padding(0, px).Gap(6).AlignItems(ui.Center).Shrink(0).
		Radius(theme.RadiusPill).Background(bg).Children(func() {
		if dot {
			ui.Box(c).Size(6, 6).Radius(theme.RadiusPill).Background(dotCol).Shrink(0)
		}
		ui.Text(c, label).FontSize(fs).FontWeight(500).TextColor(fg).SingleLine()
	})
}

// AuiChip renders a monospace inline token chip (radius.chip = 6).
func AuiChip(c *ui.Context, pal theme.Palette, text string, accent bool) {
	bg, fg := pal.Inset, pal.Ink2
	if accent {
		bg, fg = pal.AccentTint, pal.AccentInk
	}
	ui.Row(c).Padding(2, 6).Radius(theme.RadiusChip).Background(bg).AlignItems(ui.Center).Shrink(0).Children(func() {
		ui.Text(c, text).Font("monospace").FontSize(11.5).TextColor(fg).FontFeatures("tnum").SingleLine()
	})
}

// AuiEntityChip renders a Monogram + inline entity reference pill.
func AuiEntityChip(c *ui.Context, pal theme.Palette, name string, dotColor ui.Color) {
	initial := "?"
	if len(name) > 0 {
		initial = name[:1]
	}
	ApplyElevation(
		ui.Row(c).Height(22).Padding(2, 7, 2, 3).Gap(5).AlignItems(ui.Center).Shrink(0).
			Radius(theme.RadiusPill).Background(pal.Field),
		pal.ElevHairline,
	).Children(func() {
		ui.Row(c).Size(16, 16).Center().Radius(theme.RadiusPill).Background(dotColor).Shrink(0).Children(func() {
			ui.Text(c, initial).FontSize(9).FontWeight(600).TextColor(ui.RGB(255, 255, 255)).SingleLine()
		})
		ui.Text(c, name).FontSize(12).FontWeight(500).TextColor(pal.Ink).SingleLine()
	})
}

// LoadingState draws the AUI 3x3 chevron wavefront pixel grid + live tabular elapsed timer.
func LoadingState(c *ui.Context, pal theme.Palette, label string, elapsedSec float64, live bool) {
	if live {
		c.After(50 * time.Millisecond)
	}
	ui.Row(c).Gap(10).AlignItems(ui.Center).Shrink(0).Children(func() {
		// 3x3 pixel grid (4px cells, 1.5px gap, Drive chevron wavefront 650ms)
		ui.Column(c).Gap(1.5).Shrink(0).Children(func() {
			for r := 0; r < 3; r++ {
				ui.Row(c).Gap(1.5).Children(func() {
					for col := 0; col < 3; col++ {
						delay := float64(col+absInt(r-1)) * 0.09
						phase := math.Mod(math.Max(0, elapsedSec-delay), 0.65) / 0.65
						alpha := float32(0.15)
						if phase >= 0.15 && phase <= 0.45 {
							alpha = 1.0
						} else if phase > 0.45 && phase < 0.65 {
							alpha = 0.45
						}
						ui.Box(c).Size(4, 4).Radius(1).Background(pal.Ink.Alpha(alpha))
					}
				})
			}
		})
		ui.Text(c, label).FontSize(12.5).FontWeight(500).TextColor(pal.Ink2).SingleLine()
		ui.Textf(c, "%.1fs", elapsedSec).Font("monospace").FontSize(11.5).TextColor(pal.Ink3).FontFeatures("tnum").SingleLine()
	})
}

type CitationSource struct {
	Name   string
	Domain string
	Color  ui.Color
}

type StreamState struct {
	Text        string
	Sources     []CitationSource
	FollowUps   []string
	SourcesOpen bool
	Copied      bool
	Vote        string // "" | "up" | "down"
}

// StreamingText renders agent prose + inline citation chip + 4-icon action bar + sources drawer + follow-ups.
func StreamingText(c *ui.Context, pal theme.Palette, key string, st *StreamState, onFollowUp func(string), onRetry func()) {
	ui.Column(c).Gap(8).MaxWidth(630).FillWidth().Children(func() {
		ui.Text(c, st.Text).FontSize(13.5).TextColor(pal.Ink).Selectable()

		// Inline source chip + action row (Copy / Retry / Up / Down + stacked source dots)
		ui.Row(c).Gap(4).AlignItems(ui.Center).Children(func() {
			miniBtn := func(id, glyph, label string, active bool, onClick func()) {
				b := ui.ButtonBase(c.Key(key+"-"+id)).Label(label).Size(24, 24).Center().Radius(theme.RadiusChip)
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
			miniBtn("copy", copyGlyph, "Copy answer", false, func() { st.Copied = !st.Copied })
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
				// Inline citation chip matching Vue's SourceChip
				src0 := st.Sources[0]
				ApplyElevation(
					ui.Row(c).Height(19).Padding(0, 6, 0, 4).Gap(4).AlignItems(ui.Center).
						Radius(5).Background(pal.Inset),
					pal.ElevHairline,
				).Children(func() {
					ui.Box(c).Size(7, 7).Radius(2.5).Background(src0.Color)
					ui.Text(c, src0.Domain).Font("monospace").FontSize(10.5).TextColor(pal.Ink2).SingleLine()
				})

				toggle := ui.ButtonBase(c.Key(key+"-sources")).Label(fmt.Sprintf("%d sources", len(st.Sources))).
					Height(24).Padding(0, 6).Gap(6).Radius(theme.RadiusChip)
				if toggle.Hovered() {
					toggle.Background(pal.Hover)
				}
				toggle.Children(func() {
					ui.Row(c).AlignItems(ui.Center).Children(func() {
						for i, s := range st.Sources {
							dot := ui.Box(c).Size(10, 10).Radius(theme.RadiusPill).Background(s.Color).Border(1.5, pal.Page)
							if i > 0 {
								dot.Margin(0, 0, 0, -3)
							}
						}
					})
					ui.Textf(c, "%d sources", len(st.Sources)).FontSize(12).TextColor(pal.Ink2).SingleLine()
				})
				if toggle.Clicked() {
					st.SourcesOpen = !st.SourcesOpen
				}
			}
		})

		if st.SourcesOpen && len(st.Sources) > 0 {
			ApplyElevation(
				ui.Column(c).FillWidth().Padding(4).Radius(theme.RadiusCard).Background(pal.Inset),
				pal.ElevHairline,
			).Children(func() {
				for _, s := range st.Sources {
					row := ui.Row(c).FillWidth().Padding(5, 6).Gap(8).AlignItems(ui.Center).Radius(theme.RadiusChip)
					row.Children(func() {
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
			ui.Column(c).FillWidth().Margin(4, 0, 0, 0).Children(func() {
				ui.Text(c, "Follow-ups").FontSize(12).FontWeight(500).TextColor(pal.Ink2).Margin(0, 0, 2, 0)
				for idx, q := range st.FollowUps {
					fbtn := ui.ButtonBase(c.Key(fmt.Sprintf("%s-fu-%d", key, idx))).Label(q).
						FillWidth().Justify(ui.Start).Padding(7, 6).Gap(8).Radius(7).
						BorderWidth(0, 0, 1, 0).BorderColor(pal.Line)
					if fbtn.Hovered() {
						fbtn.Background(pal.HoverStrong)
					}
					fbtn.Children(func() {
						ui.Text(c, "↳").FontSize(11).TextColor(pal.Ink3)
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

type TraceRow struct {
	Primary   string
	Secondary string
	Mono      bool
	Add, Del  int
}

type ThinkingTrace struct {
	DoneLabel string
	Expanded  bool
	Rows      []TraceRow
}

// ThinkingState renders a strictly left-aligned expandable trace with a 1px vertical guide rail.
func ThinkingState(c *ui.Context, pal theme.Palette, key string, tr *ThinkingTrace) {
	ui.Column(c).Gap(4).MaxWidth(440).FillWidth().AlignItems(ui.Start).Children(func() {
		// Left-aligned fit-content header (fixes centering bug)
		hdr := ui.ButtonBase(c.Key(key+"-hdr")).Label(tr.DoneLabel).
			Justify(ui.Start).AlignSelf(ui.Start).Padding(4, 6).Gap(6).Radius(theme.RadiusControl)
		if hdr.Hovered() {
			hdr.Background(pal.HoverStrong)
		}
		hdr.Children(func() {
			arrow := "▸"
			if tr.Expanded {
				arrow = "▾"
			}
			ui.Text(c, "✦").FontSize(12).TextColor(pal.Ink3)
			ui.Text(c, tr.DoneLabel).FontSize(13).FontWeight(500).TextColor(pal.Ink2).SingleLine()
			ui.Text(c, arrow).FontSize(12).TextColor(pal.Ink3)
		})
		if hdr.Clicked() {
			tr.Expanded = !tr.Expanded
		}

		if tr.Expanded {
			ui.Row(c).FillWidth().Padding(2, 0, 2, 7).Gap(14).Children(func() {
				ui.Box(c).Width(1).FillHeight().Background(pal.Line)
				ui.Column(c).Gap(4).Grow(1).Children(func() {
					for _, r := range tr.Rows {
						ui.Row(c).Height(24).Gap(8).AlignItems(ui.Center).Children(func() {
							ui.Text(c, "✓").FontSize(11).TextColor(pal.Ink3)
							ui.Text(c, r.Primary).FontSize(12.5).FontWeight(500).TextColor(pal.Ink).SingleLine()
							if r.Secondary != "" {
								sec := ui.Text(c, r.Secondary).FontSize(11.5).TextColor(pal.Ink3).SingleLine()
								if r.Mono {
									sec.Font("monospace")
								}
							}
							if r.Add > 0 || r.Del > 0 {
								ui.Row(c).Gap(4).Children(func() {
									ui.Textf(c, "+%d", r.Add).Font("monospace").FontSize(11).TextColor(pal.Success).FontFeatures("tnum")
									if r.Del > 0 {
										ui.Textf(c, "−%d", r.Del).Font("monospace").FontSize(11).TextColor(pal.Danger).FontFeatures("tnum")
									}
								})
							}
						})
					}
				})
			})
		}
	})
}

type ToolCall struct {
	ID     string
	Kind   string // "read" | "write" | "run"
	Label  string
	Chip   string
	Detail []string
	Open   bool
}

type DiffLine struct {
	Tone string // "ctx" | "add" | "del"
	Text string
}

type ToolRunState struct {
	Header      string
	Open        bool
	Steps       []*ToolCall
	DiffFile    string
	DiffAdd     int
	DiffDel     int
	DiffLines   []DiffLine
	PreviewOpen bool
}

// ToolChips renders left-aligned compact tool rows with monospace chips and a properly colored diff preview.
func ToolChips(c *ui.Context, pal theme.Palette, key string, tr *ToolRunState) {
	ui.Column(c).Gap(6).MaxWidth(440).FillWidth().AlignItems(ui.Start).Children(func() {
		// Left-aligned header (fixes centering bug)
		hdr := ui.ButtonBase(c.Key(key+"-run")).Label(tr.Header).
			Justify(ui.Start).AlignSelf(ui.Start).Padding(4, 6).Gap(6).Radius(theme.RadiusControl)
		if hdr.Hovered() {
			hdr.Background(pal.HoverStrong)
		}
		hdr.Children(func() {
			caret := "▸"
			if tr.Open {
				caret = "▾"
			}
			ui.Text(c, caret).FontSize(11).TextColor(pal.Ink3)
			ui.Text(c, tr.Header).FontSize(12.5).TextColor(pal.Ink2).FontFeatures("tnum").SingleLine()
		})
		if hdr.Clicked() {
			tr.Open = !tr.Open
		}

		if !tr.Open {
			return
		}

		for _, s := range tr.Steps {
			row := ui.ButtonBase(c.Key(key+"-"+s.ID)).Label(s.Label).
				FillWidth().Justify(ui.Start).Height(28).Padding(0, 6).Gap(8).Radius(theme.RadiusControl)
			if row.Hovered() {
				row.Background(pal.HoverStrong)
			}
			row.Children(func() {
				// Hover-swap: monochrome kind glyph at rest, chevron on hover or open
				glyph := "≡"
				if s.Kind == "write" {
					glyph = "✎"
				} else if s.Kind == "run" {
					glyph = "›_"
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
					ui.Text(c, s.Chip).Font("monospace").FontSize(11.5).TextColor(pal.Ink2).SingleLine()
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
							if len(line) > 0 && line[0] == '+' {
								col = pal.Success
							}
							ui.Text(c, line).Font("monospace").FontSize(11.5).TextColor(col)
						}
					})
				})
			}
		}

		// File-diff chip bar
		ui.Row(c).FillWidth().Padding(8, 0, 0, 0).BorderWidth(1, 0, 0, 0).BorderColor(pal.Line).Gap(6).Children(func() {
			chip := ApplyElevation(
				ui.ButtonBase(c.Key(key+"-diffchip")).Label("Show diff for "+tr.DiffFile).
					Height(28).Padding(0, 8).Gap(8).Radius(theme.RadiusChip).Background(pal.Surface),
				pal.ElevBtn,
			)
			if chip.Hovered() || tr.PreviewOpen {
				chip.Background(pal.Hover)
			}
			chip.Children(func() {
				ui.Text(c, tr.DiffFile).Font("monospace").FontSize(11.5).TextColor(pal.Ink).SingleLine()
				ui.Textf(c, "+%d", tr.DiffAdd).Font("monospace").FontSize(11.5).TextColor(pal.Success).FontFeatures("tnum")
				ui.Textf(c, "−%d", tr.DiffDel).Font("monospace").FontSize(11.5).TextColor(pal.Danger).FontFeatures("tnum")
			})
			if chip.Clicked() {
				tr.PreviewOpen = !tr.PreviewOpen
			}
		})

		if tr.PreviewOpen {
			ApplyElevation(
				ui.Column(c).FillWidth().Radius(theme.RadiusCard).Background(pal.Surface).Clip(),
				pal.ElevOverlay,
			).Children(func() {
				ui.Row(c).FillWidth().Padding(6, 10).BorderWidth(0, 0, 1, 0).BorderColor(pal.Line).AlignItems(ui.Center).Children(func() {
					ui.Text(c, tr.DiffFile).Font("monospace").FontSize(11).TextColor(pal.Ink2).SingleLine()
					ui.Spacer(c)
					// Split +add (green) and −del (red) cleanly
					ui.Row(c).Gap(6).Children(func() {
						ui.Textf(c, "+%d", tr.DiffAdd).Font("monospace").FontSize(11).TextColor(pal.Success).FontFeatures("tnum")
						if tr.DiffDel > 0 {
							ui.Textf(c, "−%d", tr.DiffDel).Font("monospace").FontSize(11).TextColor(pal.Danger).FontFeatures("tnum")
						}
					})
				})
				ui.Column(c).FillWidth().Padding(4, 0).Children(func() {
					for _, dl := range tr.DiffLines {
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
							ui.Text(c, sigil).Font("monospace").FontSize(11).TextColor(fg)
							ui.Text(c, dl.Text).Font("monospace").FontSize(11).TextColor(fg)
						})
					}
				})
			})
		}
	})
}

type ApprovalQuestion struct {
	Prompt  string
	Multi   bool
	Options []string
}

type ApprovalState struct {
	Questions []ApprovalQuestion
	Step      int
	Picked    map[int][]int
	Custom    map[int]string
	Submitted bool
	Dismissed bool
}

// ApprovalCard renders the human-in-the-loop multi-step confirmation card with dismiss, prev/next, custom input, and gliding hover.
func ApprovalCard(c *ui.Context, pal theme.Palette, key string, st *ApprovalState, onSubmitted func()) {
	if st.Dismissed {
		if AuiButton(c, pal, key+"-reopen", "Open approval", BtnSecondary, false) {
			st.Dismissed = false
		}
		return
	}

	if st.Submitted {
		ui.Row(c).Gap(12).AlignItems(ui.Center).Children(func() {
			ui.Row(c).Height(26).Padding(0, 10, 0, 4).Gap(6).AlignItems(ui.Center).
				Radius(theme.RadiusPill).Background(pal.SuccessTint).Children(func() {
				ui.Row(c).Size(18, 18).Center().Radius(theme.RadiusPill).Background(pal.Success).Children(func() {
					ui.Text(c, "✓").FontSize(11).TextColor(ui.RGB(255, 255, 255))
				})
				ui.Text(c, "Answers sent").FontSize(12.5).FontWeight(500).TextColor(pal.Success)
			})
			if AuiButton(c, pal, key+"-reset", "Start over", BtnQuiet, false) {
				st.Step = 0
				st.Picked = map[int][]int{}
				st.Custom = map[int]string{}
				st.Submitted = false
				st.Dismissed = false
			}
		})
		return
	}

	if st.Custom == nil {
		st.Custom = map[int]string{}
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
		// Top-right dismiss button
		dismiss := ui.ButtonBase(c.Key(key+"-dismiss")).Label("Dismiss approval").
			Absolute().Top(8).Right(8).Size(26, 26).Center().Radius(theme.RadiusControl)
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
			ui.Column(c).Gap(2).Children(func() {
				for idx, opt := range q.Options {
					on := containsInt(picked, idx)
					row := ui.ButtonBase(c.Key(fmt.Sprintf("%s-q%d-o%d", key, st.Step, idx))).
						Label(opt).FillWidth().Justify(ui.Start).Padding(6, 8).Gap(8).Radius(theme.RadiusControl)
					if row.Hovered() {
						row.Background(pal.Hover)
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
						ui.Text(c, opt).FontSize(13).TextColor(labelColor)
						ui.Spacer(c)
					})
					if row.Clicked() {
						if st.Picked == nil {
							st.Picked = map[int][]int{}
						}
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

				// Custom "Something else…" borderless input row
				ui.Row(c).FillWidth().Padding(4, 8).Radius(theme.RadiusControl).Children(func() {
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

		// Footer (matches Baseline: no divider border-top, includes < step / total >)
		ui.Row(c).FillWidth().Padding(10).AlignItems(ui.Center).Children(func() {
			ui.Row(c).Gap(4).AlignItems(ui.Center).Children(func() {
				prev := ui.ButtonBase(c.Key(key+"-prev")).Label("Previous question").
					Size(20, 20).Center().Radius(5).Disabled(st.Step <= 0)
				if prev.Hovered() && st.Step > 0 {
					prev.Background(pal.Hover)
				}
				if st.Step <= 0 {
					prev.Opacity(0.3)
				}
				prev.Children(func() { ui.Text(c, "‹").FontSize(13).TextColor(pal.Ink3) })
				if prev.Clicked() && st.Step > 0 {
					st.Step--
				}

				ui.Textf(c, "%d / %d", st.Step+1, len(st.Questions)).FontSize(12).FontWeight(500).
					TextColor(pal.Ink3).FontFeatures("tnum")

				next := ui.ButtonBase(c.Key(key+"-step-next")).Label("Next question").
					Size(20, 20).Center().Radius(5).Disabled(isLast)
				if next.Hovered() && !isLast {
					next.Background(pal.Hover)
				}
				if isLast {
					next.Opacity(0.3)
				}
				next.Children(func() { ui.Text(c, "›").FontSize(13).TextColor(pal.Ink3) })
				if next.Clicked() && !isLast {
					st.Step++
				}
			})

			ui.Spacer(c)
			ui.Row(c).Gap(6).Children(func() {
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

// TaskRows renders live tasks in List or Capsules variant with spinning running arc, chevron, and zero truncation.
func TaskRows(c *ui.Context, pal theme.Palette, tasks []*TaskItem, capsules bool, elapsedSec float64) {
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
			btn := ui.ButtonBase(c.Key("task-"+t.ID)).Label(t.Label).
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
					// Rotating indicator ring distinct from static pending state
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

				// Match Vue & avoid 340px triple-truncation: Completed/Failed show compact pill; Running/Pending show metric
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

func absInt(v int) int {
	if v < 0 {
		return -v
	}
	return v
}

func containsInt(xs []int, target int) bool {
	for _, x := range xs {
		if x == target {
			return true
		}
	}
	return false
}

func removeInt(xs []int, target int) []int {
	out := make([]int, 0, len(xs))
	for _, x := range xs {
		if x != target {
			out = append(out, x)
		}
	}
	return out
}
