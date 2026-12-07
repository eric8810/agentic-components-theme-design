package main

import (
	"fmt"
	"math"
	"time"

	"aui-harness-mygo/theme"
	"github.com/egoist/mygo/ui"
)

var (
	easeOutStrong = ui.CubicBezier(0.23, 1, 0.32, 1)
	easeOutExpo   = ui.CubicBezier(0.16, 1, 0.3, 1)
)

type ButtonVariant uint8

const (
	BtnPrimary ButtonVariant = iota
	BtnAccent
	BtnSecondary
	BtnGhost
	BtnSuccess
	BtnQuiet
	BtnDanger
	BtnDangerTint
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
	return AuiButtonWithIcon(c, pal, key, "", label, variant, disabled)
}

// AuiButtonWithIcon builds a pill-shaped AUI button with an optional leading glyph.
func AuiButtonWithIcon(c *ui.Context, pal theme.Palette, key, icon, label string, variant ButtonVariant, disabled bool) bool {
	b := ui.ButtonBase(c.Key(key)).
		Label(label).
		Height(27).
		Padding(0, 12).
		Gap(5).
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
	case BtnDanger:
		bg := pal.Danger
		if b.Hovered() && !disabled {
			bg = bg.Alpha(0.9)
		}
		b.Background(bg).InsetShadow(0, 1, 0, 0, ui.RGBA(255, 255, 255, 0.14))
		fg = pal.OnAccent
	case BtnDangerTint:
		bg := pal.DangerTint
		if b.Hovered() && !disabled {
			bg = pal.Danger.Alpha(0.20)
		}
		b.Background(bg)
		fg = pal.Danger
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
		if icon != "" {
			ui.Text(c, icon).FontSize(12).TextColor(fg).Shrink(0)
		}
		ui.Text(c, label).FontSize(12.5).FontWeight(500).TextColor(fg).SingleLine()
	})
	return b.Clicked()
}

// AuiFullButton builds a full-width 36px rounded-control button (Inspector, Modal CTAs).
func AuiFullButton(c *ui.Context, pal theme.Palette, key, icon, label string, variant ButtonVariant, disabled bool) bool {
	b := ui.ButtonBase(c.Key(key)).
		Label(label).
		FillWidth().
		Height(36).
		Padding(0, 12).
		Gap(8).
		Center().
		Radius(9).
		Disabled(disabled)

	var fg ui.Color
	switch variant {
	case BtnPrimary:
		bg := pal.Ink
		if b.Hovered() && !disabled {
			bg = bg.Alpha(0.92)
		}
		b.Background(bg).InsetShadow(0, 1, 0, 0, ui.RGBA(255, 255, 255, 0.14))
		fg = pal.OnPrimary
	case BtnDangerTint:
		bg := pal.DangerTint
		if b.Hovered() && !disabled {
			bg = pal.Danger.Alpha(0.22)
		}
		b.Background(bg)
		fg = pal.Danger
	default:
		bg := pal.Surface
		if b.Hovered() && !disabled {
			bg = pal.Hover
		}
		ApplyElevation(b.Background(bg), pal.ElevBtn)
		fg = pal.Ink
	}
	if disabled {
		b.Opacity(0.55)
	} else if b.Pressed() {
		b.Scale(0.98, 0.98)
	}
	b.Children(func() {
		if icon != "" {
			ui.Text(c, icon).FontSize(13).TextColor(fg).Shrink(0)
		}
		ui.Text(c, label).FontSize(12.5).FontWeight(500).TextColor(fg).SingleLine()
	})
	return b.Clicked()
}

// AuiIconButton builds a compact square icon button with scale(0.94) press physics.
func AuiIconButton(c *ui.Context, pal theme.Palette, key, label, glyph string, size float32, disabled bool) bool {
	b := ui.ButtonBase(c.Key(key)).
		Label(label).
		Size(size, size).
		Center().
		Radius(theme.RadiusChip).
		Shrink(0).
		Disabled(disabled)
	fg := pal.Ink3
	if disabled {
		b.Opacity(0.32)
	} else {
		if b.Hovered() {
			b.Background(pal.Hover)
			fg = pal.Ink
		}
		if b.Pressed() {
			b.Scale(0.94, 0.94)
		}
	}
	b.Children(func() {
		ui.Text(c, glyph).FontSize(13).TextColor(fg)
	})
	return b.Clicked() && !disabled
}

// AuiSwitch renders the compact AUI pill switch (30x18) with animated sliding thumb.
func AuiSwitch(c *ui.Context, pal theme.Palette, key, label string, on *bool) bool {
	trackBg := pal.LineStrong
	targetX := float32(0)
	if *on {
		trackBg = pal.Accent
		targetX = 12
	}
	b := ui.ButtonBase(c.Key(key)).Label(label).
		Size(30, 18).Radius(theme.RadiusPill).Background(trackBg).Shrink(0)
	thumbX := b.AnimateWith("sw-x", targetX, 160*time.Millisecond, easeOutStrong)
	if b.Pressed() {
		b.Scale(0.96, 0.96)
	}
	b.Children(func() {
		ApplyElevation(
			ui.Box(c).Absolute().Top(2).Left(2+thumbX).Size(14, 14).
				Radius(theme.RadiusPill).Background(ui.RGB(255, 255, 255)).PassThrough(),
			pal.ElevBtn,
		)
	})
	if b.Clicked() {
		*on = !*on
		return true
	}
	return false
}

// AuiThemeToggle renders AUI's 2-slot sliding-thumb theme switch (or compact icon button when collapsed).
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

// AuiEntityChip renders a monogram + inline entity reference pill.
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

// AuiValuePill renders a soft pill value chip used in RecommendationCard.
func AuiValuePill(c *ui.Context, pal theme.Palette, text string, tone StatusTone) {
	bg, fg := pal.Inset, pal.Ink
	switch tone {
	case ToneSuccess:
		bg, fg = pal.SuccessTint, pal.Success
	case ToneWarning:
		bg, fg = pal.WarningTint, pal.Warning
	case ToneAccent:
		bg, fg = pal.AccentTint, pal.AccentInk
	}
	ApplyElevation(
		ui.Row(c).Height(22).Padding(0, 7).AlignItems(ui.Center).Shrink(0).
			Radius(theme.RadiusPill).Background(bg),
		pal.ElevHairline,
	).Children(func() {
		ui.Text(c, text).FontSize(12).FontWeight(500).TextColor(fg).FontFeatures("tnum").SingleLine()
	})
}

// Single-hue OKLCH base colors for RecordsTable category tags (matches RecordsTable.tsx).
var tagBaseColors = map[string]ui.Color{
	"B2B":        ui.Oklch(0.76, 0.13, 70),
	"B2C":        ui.Oklch(0.77, 0.16, 122),
	"Cafe":       ui.Oklch(0.64, 0.19, 27),
	"Catering":   ui.Oklch(0.66, 0.21, 323),
	"Dairy-free": ui.Oklch(0.72, 0.10, 221),
	"Gelato":     ui.Oklch(0.62, 0.18, 293),
	"Imports":    ui.Oklch(0.71, 0.16, 48),
	"Local":      ui.Oklch(0.70, 0.13, 162),
	"Seasonal":   ui.Oklch(0.80, 0.15, 101),
	"Sorbet":     ui.Oklch(0.67, 0.19, 3),
	"Vegan":      ui.Oklch(0.77, 0.16, 122),
	"Wholesale":  ui.Oklch(0.76, 0.13, 70),
}

// AuiTagChip renders a category tag pill using pal.DeriveTagColors.
func AuiTagChip(c *ui.Context, pal theme.Palette, name string) {
	base, ok := tagBaseColors[name]
	if !ok {
		base = pal.Ink3
	}
	fill, border, ink := pal.DeriveTagColors(base)
	ui.Row(c).Height(21).Padding(0, 7).AlignItems(ui.Center).Shrink(0).
		Radius(theme.RadiusChip).Background(fill).Border(1, border).Children(func() {
		ui.Text(c, name).FontSize(11.5).FontWeight(500).TextColor(ink).SingleLine()
	})
}

var orbitOrder = []int{0, 1, 2, 5, 8, 7, 6, 3}

func renderPixelGrid(c *ui.Context, pal theme.Palette, variant string, elapsedSec float64) {
	round := variant == "Dots"
	dur := 0.65
	if variant == "Orbit" {
		dur = 0.95
	}
	ui.Column(c).Gap(1.5).Shrink(0).Children(func() {
		for r := 0; r < 3; r++ {
			ui.Row(c).Gap(1.5).Children(func() {
				for col := 0; col < 3; col++ {
					idx := r*3 + col
					var alpha float32 = 0.15
					if variant == "Orbit" {
						pos := -1
						for k, v := range orbitOrder {
							if v == idx {
								pos = k
								break
							}
						}
						if pos == -1 {
							alpha = 0.07
						} else {
							delay := float64(pos) * 0.11
							phase := math.Mod(math.Max(0, elapsedSec-delay), dur) / dur
							if phase >= 0.10 && phase <= 0.36 {
								alpha = 1.0
							} else if phase > 0.36 && phase < 0.56 {
								alpha = 0.45
							}
						}
					} else {
						delay := float64(col+absInt(r-1)) * 0.09
						phase := math.Mod(math.Max(0, elapsedSec-delay), dur) / dur
						if phase >= 0.15 && phase <= 0.45 {
							alpha = 1.0
						} else if phase > 0.45 && phase < 0.65 {
							alpha = 0.45
						}
					}
					rad := float32(1)
					if round {
						rad = theme.RadiusPill
					}
					ui.Box(c).Size(4, 4).Radius(rad).Background(pal.Ink.Alpha(alpha))
				}
			})
		}
	})
}

func formatElapsed(sec float64) string {
	if sec < 0 {
		sec = 0
	}
	if sec < 60 {
		return fmt.Sprintf("%.1fs", sec)
	}
	mins := int(sec) / 60
	rem := sec - float64(mins*60)
	return fmt.Sprintf("%dm %.1fs", mins, rem)
}

// LoadingState draws the AUI 3x3 pixel-grid loader (Drive, Dots, Orbit, Surfer) + tabular elapsed timer.
func LoadingState(c *ui.Context, pal theme.Palette, label, variant string, elapsedSec float64, live bool) {
	if live {
		c.After(50 * time.Millisecond)
	}
	if variant == "" {
		variant = "Drive"
	}
	if label == "" {
		if variant == "Surfer" {
			label = "Subway surfing"
		} else {
			label = "Churning"
		}
	}

	if variant == "Surfer" {
		ui.Column(c).Gap(8).AlignItems(ui.Start).Children(func() {
			ui.Row(c).Gap(10).AlignItems(ui.Center).Shrink(0).Children(func() {
				renderPixelGrid(c, pal, "Drive", elapsedSec)
				ui.Text(c, label).FontSize(13).FontWeight(500).TextColor(pal.Ink2).SingleLine()
				ui.Text(c, formatElapsed(elapsedSec)).Font("monospace").FontSize(12).TextColor(pal.Ink3).FontFeatures("tnum").SingleLine()
			})

			// Native GPU animated runner card beneath the status line
			ApplyElevation(
				ui.Box(c).Size(224, 126).Radius(theme.RadiusCard).Background(pal.TooltipBg).Clip().Draw(func(p *ui.Painter, r ui.Rect) {
					drawSurferScene(p, r, pal, elapsedSec)
				}),
				pal.ElevOverlay,
			)
		})
		return
	}

	ui.Row(c).Gap(10).AlignItems(ui.Center).Shrink(0).Children(func() {
		renderPixelGrid(c, pal, variant, elapsedSec)
		ui.Text(c, label).FontSize(12.5).FontWeight(500).TextColor(pal.Ink2).SingleLine()
		ui.Text(c, formatElapsed(elapsedSec)).Font("monospace").FontSize(11.5).TextColor(pal.Ink3).FontFeatures("tnum").SingleLine()
	})
}

// drawSurferScene paints a lively pure-Go GPU 3-lane subway runner animation inside the Surfer card.
func drawSurferScene(p *ui.Painter, r ui.Rect, pal theme.Palette, t float64) {
	w, h := r.W, r.H
	// Sky gradient band
	p.FillGradient(ui.Rect{X: r.X, Y: r.Y, W: w, H: h * 0.44}, ui.LinearGradient{
		Angle: 180,
		Stops: []ui.GradientStop{
			{Color: ui.Oklch(0.32, 0.08, 255), At: 0},
			{Color: ui.Oklch(0.45, 0.11, 240), At: 1},
		},
	}, 0)
	// Ground
	horizonY := r.Y + h*0.42
	p.Fill(ui.Rect{X: r.X, Y: horizonY, W: w, H: h * 0.58}, ui.Oklch(0.24, 0.015, 255), 0)

	// City skyline silhouette
	skyCol := ui.Oklch(0.22, 0.03, 255)
	blds := [][3]float32{{0.04, 0.11, 0.24}, {0.16, 0.09, 0.30}, {0.27, 0.10, 0.19}, {0.66, 0.09, 0.27}, {0.77, 0.11, 0.32}, {0.89, 0.08, 0.22}}
	for _, b := range blds {
		bh := h * b[2]
		p.Fill(ui.Rect{X: r.X + w*b[0], Y: horizonY - bh, W: w * b[1], H: bh}, skyCol, 2)
	}

	// 3 perspective rail lanes converging to vanishing point
	vx := r.X + w*0.5
	vy := horizonY
	railCol := ui.RGBA(255, 255, 255, 0.24)
	laneEnds := []float32{0.10, 0.34, 0.66, 0.90}
	for _, lx := range laneEnds {
		p.Line(vx+(lx-0.5)*w*0.18, vy, r.X+w*lx, r.Y+h, 1.5, railCol)
	}

	// Scrolling railroad ties
	for i := 0; i < 6; i++ {
		frac := float32(math.Mod(float64(i)/6.0+t*1.4, 1.0))
		persp := frac * frac
		ty := vy + (r.Y+h-vy)*persp
		halfW := w * (0.10 + 0.38*persp)
		p.Line(vx-halfW, ty, vx+halfW, ty, 1.2, ui.RGBA(255, 255, 255, 0.14*persp+0.04))
	}

	// Oncoming subway car on left lane
	carPhase := float32(math.Mod(t*0.65, 1.0))
	carScale := 0.25 + 0.75*carPhase*carPhase
	carW := 44 * carScale
	carH := 30 * carScale
	carX := vx - (w*0.26)*carScale - carW*0.5
	carY := vy + (r.Y+h-vy-carH)*carPhase*carPhase - 4*carScale
	p.Fill(ui.Rect{X: carX, Y: carY, W: carW, H: carH}, pal.Accent, 4*carScale)
	p.Fill(ui.Rect{X: carX + 4*carScale, Y: carY + 5*carScale, W: carW - 8*carScale, H: 10 * carScale}, ui.RGBA(255, 255, 255, 0.75), 2*carScale)

	// Golden coins on right lane
	coinCol := ui.Oklch(0.84, 0.17, 85)
	for i := 0; i < 3; i++ {
		cp := float32(math.Mod(t*1.1+float64(i)*0.22, 1.0))
		cs := 0.28 + 0.72*cp*cp
		cx := vx + (w*0.24)*cs
		cy := vy + (r.Y+h-vy)*cp*cp - 6*cs
		cr := 4.5 * cs
		p.Fill(ui.Rect{X: cx - cr, Y: cy - cr, W: cr * 2, H: cr * 2}, coinCol, cr)
	}

	// Surfer character hopping along center lane
	laneShift := float32(math.Sin(t*2.4)) * (w * 0.14)
	hop := float32(math.Abs(math.Sin(t*5.0))) * 7
	sx := vx + laneShift
	sy := r.Y + h - 28 - hop
	// Hoverboard
	p.Fill(ui.Rect{X: sx - 13, Y: sy + 14, W: 26, H: 5}, pal.Warning, 2.5)
	// Jacket torso
	p.Fill(ui.Rect{X: sx - 7, Y: sy, W: 14, H: 14}, pal.Danger, 4)
	// Cap / head
	p.Fill(ui.Rect{X: sx - 5, Y: sy - 9, W: 10, H: 9}, ui.RGB(255, 255, 255), 4.5)

	// Subtle live badge top-left
	p.Fill(ui.Rect{X: r.X + 8, Y: r.Y + 8, W: 54, H: 16}, ui.RGBA(0, 0, 0, 0.45), 8)
	p.Fill(ui.Rect{X: r.X + 13, Y: r.Y + 13, W: 6, H: 6}, pal.Success, 3)
	p.Text(r.X+23, r.Y+10, "RUN", 9.5, ui.RGB(255, 255, 255))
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

func containsStr(xs []string, target string) bool {
	for _, x := range xs {
		if x == target {
			return true
		}
	}
	return false
}

func removeStr(xs []string, target string) []string {
	out := make([]string, 0, len(xs))
	for _, x := range xs {
		if x != target {
			out = append(out, x)
		}
	}
	return out
}
