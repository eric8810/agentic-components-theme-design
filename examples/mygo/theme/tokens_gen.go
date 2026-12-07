// Code generated from tokens/*.tokens.json by scripts/generate-tokens.py. DO NOT EDIT.
package theme

import "github.com/egoist/mygo/ui"

const (
	RadiusMicro   float32 = 4
	RadiusChip    float32 = 6
	RadiusControl float32 = 8
	RadiusCard    float32 = 10
	RadiusWindow  float32 = 14
	RadiusPill    float32 = 999
)

type ShadowLayer struct {
	X, Y, Blur, Spread float32
	Color              ui.Color
}

type Elevation struct {
	BorderWidth float32
	BorderColor ui.Color
	Shadows     []ShadowLayer
}

type Palette struct {
	Dark                                                       bool
	Page, Canvas, Surface, Inset, Field, Hover, HoverStrong    ui.Color
	Ink, Ink2, Ink3, OnPrimary, OnAccent                       ui.Color
	Line, LineStrong, LineSoft, GridLine                       ui.Color
	Accent, AccentInk, AccentTint                              ui.Color
	Success, SuccessTint, Warning, WarningTint, Danger, DangerTint ui.Color
	TooltipBg, TooltipFg                                       ui.Color
	ElevHairline, ElevBtn, ElevCard, ElevRaised, ElevOverlay   Elevation
}

func CoolSlateLight() Palette {
	line := ui.Oklch(0.9460, 0.0030, 264.542)
	lineStrong := ui.Oklch(0.9120, 0.0050, 258.326)
	return Palette{
		Dark:        false,
		Page:        ui.Oklch(0.9850, 0.0010, 286.376),
		Canvas:      ui.Oklch(0.9610, 0.0020, 247.840),
		Surface:     ui.Oklch(1.0000, 0.0000, 0.000),
		Inset:       ui.Oklch(0.9790, 0.0020, 247.839),
		Field:       ui.Oklch(0.9610, 0.0010, 286.375),
		Hover:       ui.Oklch(0.9700, 0.0020, 247.839),
		HoverStrong: ui.Oklch(0.9330, 0.0030, 247.860),
		Ink:         ui.Oklch(0.2470, 0.0060, 258.361),
		Ink2:        ui.Oklch(0.5060, 0.0100, 264.477),
		Ink3:        ui.Oklch(0.6950, 0.0090, 264.505),
		OnPrimary:   ui.Oklch(0.9610, 0.0020, 247.840),
		OnAccent:    ui.Oklch(1.0000, 0.0000, 0.000),
		Line:        line,
		LineStrong:  lineStrong,
		LineSoft:    ui.Oklch(0.9660, 0.0020, 264.542),
		GridLine:    ui.Oklch(0.9460, 0.0030, 264.542).Alpha(0.780),
		Accent:      ui.Oklch(0.6260, 0.2050, 254.947),
		AccentInk:   ui.Oklch(0.5560, 0.1870, 255.617),
		AccentTint:  ui.Oklch(0.9600, 0.0190, 252.878),
		Success:     ui.Oklch(0.6030, 0.1550, 150.883),
		SuccessTint: ui.Oklch(0.9580, 0.0170, 159.118),
		Warning:     ui.Oklch(0.6890, 0.1790, 49.902),
		WarningTint: ui.Oklch(0.9640, 0.0210, 67.581),
		Danger:      ui.Oklch(0.6210, 0.1920, 23.042),
		DangerTint:  ui.Oklch(0.9560, 0.0170, 17.462),
		TooltipBg:   ui.Oklch(0.2720, 0.0080, 264.435),
		TooltipFg:   ui.Oklch(0.9760, 0.0020, 247.839),
		ElevHairline: Elevation{BorderWidth: 1, BorderColor: line, Shadows: []ShadowLayer{}},
		ElevBtn:      Elevation{BorderWidth: 1, BorderColor: lineStrong, Shadows: []ShadowLayer{{X: 0, Y: 1, Blur: 3, Spread: 0, Color: ui.RGBA(0, 0, 0, 0.05)}}},
		ElevCard:     Elevation{BorderWidth: 1, BorderColor: line, Shadows: []ShadowLayer{{X: 0, Y: 1, Blur: 3, Spread: 0, Color: ui.RGBA(0, 0, 0, 0.04)}, {X: 0, Y: 6, Blur: 18, Spread: 0, Color: ui.RGBA(0, 0, 0, 0.05)}}},
		ElevRaised:   Elevation{BorderWidth: 1, BorderColor: line, Shadows: []ShadowLayer{{X: 0, Y: 2, Blur: 6, Spread: 0, Color: ui.RGBA(0, 0, 0, 0.05)}, {X: 0, Y: 10, Blur: 20, Spread: 0, Color: ui.RGBA(0, 0, 0, 0.07)}}},
		ElevOverlay:  Elevation{BorderWidth: 1, BorderColor: line, Shadows: []ShadowLayer{{X: 0, Y: 4, Blur: 10, Spread: 0, Color: ui.RGBA(0, 0, 0, 0.06)}, {X: 0, Y: 16, Blur: 36, Spread: 0, Color: ui.RGBA(0, 0, 0, 0.10)}}},
	}
}

func CoolSlateDark() Palette {
	line := ui.Oklch(0.3080, 0.0060, 258.354)
	lineStrong := ui.Oklch(0.3560, 0.0070, 264.474)
	return Palette{
		Dark:        true,
		Page:        ui.Oklch(0.2090, 0.0040, 264.477),
		Canvas:      ui.Oklch(0.2310, 0.0040, 264.487),
		Surface:     ui.Oklch(0.2600, 0.0060, 271.191),
		Inset:       ui.Oklch(0.2430, 0.0040, 264.492),
		Field:       ui.Oklch(0.2930, 0.0060, 271.223),
		Hover:       ui.Oklch(0.2890, 0.0060, 271.220),
		HoverStrong: ui.Oklch(0.3180, 0.0070, 274.747),
		Ink:         ui.Oklch(0.9640, 0.0020, 247.839),
		Ink2:        ui.Oklch(0.7310, 0.0080, 260.731),
		Ink3:        ui.Oklch(0.5410, 0.0100, 264.484),
		OnPrimary:   ui.Oklch(0.2310, 0.0040, 264.487),
		OnAccent:    ui.Oklch(1.0000, 0.0000, 0.000),
		Line:        line,
		LineStrong:  lineStrong,
		LineSoft:    ui.Oklch(0.2780, 0.0060, 258.354),
		GridLine:    ui.Oklch(0.3080, 0.0060, 258.354).Alpha(0.780),
		Accent:      ui.Oklch(0.6800, 0.1730, 253.301),
		AccentInk:   ui.Oklch(0.7880, 0.1130, 248.330),
		AccentTint:  ui.Oklch(0.6800, 0.1730, 253.301).Alpha(0.160),
		Success:     ui.Oklch(0.7050, 0.1540, 153.814),
		SuccessTint: ui.Oklch(0.7050, 0.1540, 153.814).Alpha(0.140),
		Warning:     ui.Oklch(0.7460, 0.1560, 55.642),
		WarningTint: ui.Oklch(0.7460, 0.1560, 55.642).Alpha(0.140),
		Danger:      ui.Oklch(0.6660, 0.1800, 21.433),
		DangerTint:  ui.Oklch(0.6660, 0.1800, 21.433).Alpha(0.140),
		TooltipBg:   ui.Oklch(0.1820, 0.0040, 264.459),
		TooltipFg:   ui.Oklch(0.9640, 0.0020, 247.839),
		ElevHairline: Elevation{BorderWidth: 1, BorderColor: line, Shadows: []ShadowLayer{}},
		ElevBtn:      Elevation{BorderWidth: 1, BorderColor: ui.RGBA(255, 255, 255, 0.10), Shadows: []ShadowLayer{{X: 0, Y: 1, Blur: 2, Spread: 0, Color: ui.RGBA(0, 0, 0, 0.30)}}},
		ElevCard:     Elevation{BorderWidth: 1, BorderColor: ui.RGBA(255, 255, 255, 0.11), Shadows: []ShadowLayer{{X: 0, Y: 1, Blur: 2, Spread: 0, Color: ui.RGBA(0, 0, 0, 0.20)}, {X: 0, Y: 2, Blur: 6, Spread: 0, Color: ui.RGBA(0, 0, 0, 0.20)}}},
		ElevRaised:   Elevation{BorderWidth: 1, BorderColor: ui.RGBA(255, 255, 255, 0.13), Shadows: []ShadowLayer{{X: 0, Y: 2, Blur: 10, Spread: 0, Color: ui.RGBA(0, 0, 0, 0.22)}}},
		ElevOverlay:  Elevation{BorderWidth: 1, BorderColor: ui.RGBA(255, 255, 255, 0.15), Shadows: []ShadowLayer{{X: 0, Y: 8, Blur: 28, Spread: 0, Color: ui.RGBA(0, 0, 0, 0.34)}}},
	}
}

// ToUITheme bridges the AUI Palette onto MyGo's built-in ui.Theme so native
// controls (TextInput, Scrollbar, Focus rings) inherit AUI tokens automatically.
func (p Palette) ToUITheme() ui.Theme {
	return ui.Theme{
		Dark:            p.Dark,
		Background:      p.Canvas,
		Surface:         p.Surface,
		SurfaceHover:    p.Hover,
		SurfacePressed:  p.HoverStrong,
		Border:          p.Line,
		Text:            p.Ink,
		TextMuted:       p.Ink2,
		Accent:          p.Accent,
		AccentHover:     p.AccentInk,
		AccentPressed:   p.AccentInk,
		AccentText:      p.OnAccent,
		Danger:          p.Danger,
		Warning:         p.Warning,
		Success:         p.Success,
		Selection:       p.AccentTint,
		Focus:           p.Accent,
		FocusRingWidth:  2,
		FocusRingOffset: 2,
		Inverse:         p.TooltipBg,
		InverseText:     p.TooltipFg,
		Scrollbar:       p.LineStrong,
		ScrollbarWidth:  6,
		Radius:          RadiusControl,
		Spacing:         4,
		FontSize:        13,
	}
}

// DeriveTagColors implements palette.tags.tokens.json single-hue mixing.
func (p Palette) DeriveTagColors(base ui.Color) (fill, border, ink ui.Color) {
	if p.Dark {
		fill = p.Surface.Mix(base, 0.34)
		border = fill
		ink = ui.RGB(255, 255, 255).Mix(base, 0.86)
		return
	}
	fill = p.Surface.Mix(base, 0.18)
	border = p.Surface.Mix(base, 0.32)
	ink = p.Ink.Mix(base, 0.92)
	return
}
