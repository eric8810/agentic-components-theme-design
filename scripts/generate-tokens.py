#!/usr/bin/env python3
"""
Agentic UI Standard (AUI) — Single-Source Token Compiler

Reads tokens/*.tokens.json and compiles them into strongly-typed, zero-drift
theme artifacts for all three target examples:
  1. examples/vue/src/theme/tokens.gen.css + tokens.gen.ts (and examples/vue-harness/)
  2. examples/mygo/theme/tokens_gen.go (and examples/mygo-harness/)
  3. crates/aui-nsh/theme.json + src/generated/{theme_gen,icons_gen,motion_gen}.rs (shared by examples/nsh/ & examples/nsh-harness/)
"""

from __future__ import annotations

import json
import pathlib
from typing import Any

ROOT = pathlib.Path(__file__).resolve().parent.parent
TOKENS_DIR = ROOT / "tokens"


def load_json(name: str) -> dict[str, Any]:
    return json.loads((TOKENS_DIR / name).read_text(encoding="utf-8"))


def hex_to_rgba_u8(hex_str: str, alpha: float) -> tuple[int, int, int, int]:
    h = hex_str.lstrip("#")
    r, g, b = int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16)
    a = max(0, min(255, round(alpha * 255)))
    return r, g, b, a


def css_shadow_stack(spec: dict[str, Any], ring_color_expr: str | None) -> str:
    parts: list[str] = []
    if spec.get("ring"):
        w = spec["ring"]["widthPx"]
        rc = ring_color_expr or spec["ring"]["color"]
        parts.append(f"0 0 0 {w}px {rc}")
    inset = "inset " if spec.get("inset") else ""
    for layer in spec.get("layers", []):
        parts.append(
            f"{inset}{layer['x']}px {layer['y']}px {layer['blur']}px {layer['spread']}px {layer['color']}"
        )
    return ", ".join(parts) if parts else "none"


def resolve_css_ref(val: str) -> str:
    mapping = {
        "{color.border.default}": "var(--aui-line)",
        "{color.border.strong}": "var(--aui-line-strong)",
    }
    return mapping.get(val, val)


def emit_vue(core: dict, light: dict, dark: dict, tags: dict, shadows: dict, example_name: str = "vue") -> None:
    out_dir = ROOT / "examples" / example_name / "src" / "theme"
    out_dir.mkdir(parents=True, exist_ok=True)

    def color_vars(theme: dict, mode: str) -> list[str]:
        c = theme["color"]
        rows = [
            ("page", c["surface"]["page"]["$value"]),
            ("canvas", c["surface"]["canvas"]["$value"]),
            ("surface", c["surface"]["surface"]["$value"]),
            ("inset", c["surface"]["inset"]["$value"]),
            ("field", c["surface"]["field"]["$value"]),
            ("hover", c["surface"]["hover"]["$value"]),
            ("hover-strong", c["surface"]["hoverStrong"]["$value"]),
            ("ink", c["ink"]["primary"]["$value"]),
            ("ink-2", c["ink"]["secondary"]["$value"]),
            ("ink-3", c["ink"]["tertiary"]["$value"]),
            ("on-primary", c["ink"]["onPrimary"]["$value"]),
            ("on-accent", c["ink"]["onAccent"]["$value"]),
            ("line", c["border"]["default"]["$value"]),
            ("line-strong", c["border"]["strong"]["$value"]),
            ("line-soft", c["border"]["soft"]["$value"]),
            ("grid-line", c["border"]["grid"]["$value"]),
            ("accent", c["accent"]["default"]["$value"]),
            ("accent-ink", c["accent"]["ink"]["$value"]),
            ("accent-tint", c["accent"]["tint"]["$value"]),
            ("success", c["semantic"]["success"]["$value"]),
            ("success-tint", c["semantic"]["successTint"]["$value"]),
            ("warning", c["semantic"]["warning"]["$value"]),
            ("warning-tint", c["semantic"]["warningTint"]["$value"]),
            ("danger", c["semantic"]["danger"]["$value"]),
            ("danger-tint", c["semantic"]["dangerTint"]["$value"]),
            ("tooltip-bg", c["overlay"]["tooltipBg"]["$value"]),
            ("tooltip-fg", c["overlay"]["tooltipFg"]["$value"]),
            ("tooltip-muted", c["overlay"]["tooltipMuted"]["$value"]),
            ("tooltip-border", c["overlay"]["tooltipBorder"]["$value"]),
            ("scrim", c["overlay"]["scrim"]["$value"]),
        ]
        lines = [f"  --aui-{k}: {v};" for k, v in rows]
        elev = shadows["elevation"]
        for key, css_name in [
            ("hairline", "shadow-hairline"),
            ("btn", "shadow-btn"),
            ("card", "shadow-card"),
            ("raised", "shadow-raised"),
            ("overlay", "shadow-overlay"),
            ("insetField", "shadow-inset-field"),
        ]:
            spec = elev[key][mode]
            ring_expr = resolve_css_ref(spec["ring"]["color"]) if spec.get("ring") else None
            lines.append(f"  --aui-{css_name}: {css_shadow_stack(spec, ring_expr)};")
        return lines

    radii = core["radius"]
    motion = core["motion"]
    bez = lambda arr: f"cubic-bezier({arr[0]}, {arr[1]}, {arr[2]}, {arr[3]})"

    css_lines = [
        "/* AUTO-GENERATED from tokens/*.tokens.json by scripts/generate-tokens.py — DO NOT EDIT */",
        ":root {",
        *color_vars(light, "light"),
        f"  --aui-radius-micro: {radii['micro']['$value']['value']}px;",
        f"  --aui-radius-chip: {radii['chip']['$value']['value']}px;",
        f"  --aui-radius-control: {radii['control']['$value']['value']}px;",
        f"  --aui-radius-card: {radii['card']['$value']['value']}px;",
        f"  --aui-radius-window: {radii['window']['$value']['value']}px;",
        f"  --aui-radius-modal: {radii['modal']['$value']['value']}px;",
        f"  --aui-radius-composer-tall: {radii['composerTall']['$value']['value']}px;",
        f"  --aui-radius-pill: {radii['pill']['$value']['value']}px;",
        f"  --aui-ease-out-strong: {bez(motion['easing']['outStrong']['$value'])};",
        f"  --aui-ease-in-out-strong: {bez(motion['easing']['inOutStrong']['$value'])};",
        f"  --aui-ease-link: {bez(motion['easing']['link']['$value'])};",
        f"  --aui-ease-slide: {bez(motion['easing']['slide']['$value'])};",
        "  --aui-shadow-filled-highlight: inset 0 1px 0 rgba(255, 255, 255, 0.14);",
        "  --aui-font-sans: Inter, ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, 'PingFang SC', 'Hiragino Sans GB', 'Microsoft YaHei', sans-serif;",
        "  --aui-font-mono: 'JetBrains Mono', ui-monospace, 'SF Mono', Menlo, Consolas, monospace;",
        "}",
        "",
        ".dark {",
        *color_vars(dark, "dark"),
        "}",
        "",
        ".aui-theme-switching *,",
        ".aui-theme-switching *::before,",
        ".aui-theme-switching *::after {",
        "  transition: none !important;",
        "}",
        "",
    ]
    (out_dir / "tokens.gen.css").write_text("\n".join(css_lines), encoding="utf-8")

    tag_map = {
        k: v["$extensions"]["aui"]["srgbHex"]
        for k, v in tags["tagBase"].items()
        if not k.startswith("$")
    }
    ts_content = (
        "// AUTO-GENERATED from tokens/*.tokens.json by scripts/generate-tokens.py\n"
        f"export const AUI_TAG_BASE = {json.dumps(tag_map, indent=2)} as const;\n"
        f"export const AUI_CORE_METRICS = {{\n"
        f"  radius: {{ chip: {radii['chip']['$value']['value']}, control: {radii['control']['$value']['value']}, card: {radii['card']['$value']['value']}, window: {radii['window']['$value']['value']}, pill: {radii['pill']['$value']['value']} }},\n"
        f"  pressScale: {{ button: {motion['tactile']['pressScale']['$value']}, icon: {motion['tactile']['pressScaleIcon']['$value']}, row: {motion['tactile']['pressScaleRow']['$value']} }},\n"
        f"}} as const;\n"
    )
    (out_dir / "tokens.gen.ts").write_text(ts_content, encoding="utf-8")
    print(f"[GEN] Vue tokens -> examples/{example_name}/src/theme/tokens.gen.{{css,ts}}")


def emit_mygo(core: dict, light: dict, dark: dict, tags: dict, shadows: dict, example_name: str = "mygo") -> None:
    out_dir = ROOT / "examples" / example_name / "theme"
    out_dir.mkdir(parents=True, exist_ok=True)

    def go_color(tok: dict) -> str:
        l, c, h, a = tok["$extensions"]["aui"]["oklch"]
        base = f"ui.Oklch({l:.4f}, {c:.4f}, {h:.3f})"
        if a < 0.999:
            return f"{base}.Alpha({a:.3f})"
        return base

    def go_shadow_list(fb: dict) -> str:
        items = []
        for s in fb.get("shadows", []):
            # parse rgba(r, g, b, a)
            inner = s["color"].replace("rgba(", "").replace(")", "")
            r, g, b, a = [p.strip() for p in inner.split(",")]
            items.append(
                f"{{X: {s['x']}, Y: {s['y']}, Blur: {s['blur']}, Spread: {s['spread']}, Color: ui.RGBA({r}, {g}, {b}, {a})}}"
            )
        return "[]ShadowLayer{" + ", ".join(items) + "}"

    def go_border_color(val: str) -> str:
        if val == "{color.border.default}":
            return "line"
        if val == "{color.border.strong}":
            return "lineStrong"
        inner = val.replace("rgba(", "").replace(")", "")
        r, g, b, a = [p.strip() for p in inner.split(",")]
        return f"ui.RGBA({r}, {g}, {b}, {a})"

    def build_fn(fn_name: str, theme: dict, mode: str) -> str:
        c = theme["color"]
        is_dark = "true" if mode == "dark" else "false"
        elev = shadows["elevation"]

        def elev_lit(k: str) -> str:
            fb = elev[k][mode]["nativeFallback"]
            return (
                f"Elevation{{BorderWidth: {fb['borderWidthPx']}, "
                f"BorderColor: {go_border_color(fb['borderColor'])}, "
                f"Shadows: {go_shadow_list(fb)}}}"
            )

        return f"""func {fn_name}() Palette {{
	line := {go_color(c['border']['default'])}
	lineStrong := {go_color(c['border']['strong'])}
	return Palette{{
		Dark:        {is_dark},
		Page:        {go_color(c['surface']['page'])},
		Canvas:      {go_color(c['surface']['canvas'])},
		Surface:     {go_color(c['surface']['surface'])},
		Inset:       {go_color(c['surface']['inset'])},
		Field:       {go_color(c['surface']['field'])},
		Hover:       {go_color(c['surface']['hover'])},
		HoverStrong: {go_color(c['surface']['hoverStrong'])},
		Ink:         {go_color(c['ink']['primary'])},
		Ink2:        {go_color(c['ink']['secondary'])},
		Ink3:        {go_color(c['ink']['tertiary'])},
		OnPrimary:   {go_color(c['ink']['onPrimary'])},
		OnAccent:    {go_color(c['ink']['onAccent'])},
		Line:        line,
		LineStrong:  lineStrong,
		LineSoft:    {go_color(c['border']['soft'])},
		GridLine:    {go_color(c['border']['grid'])},
		Accent:      {go_color(c['accent']['default'])},
		AccentInk:   {go_color(c['accent']['ink'])},
		AccentTint:  {go_color(c['accent']['tint'])},
		Success:     {go_color(c['semantic']['success'])},
		SuccessTint: {go_color(c['semantic']['successTint'])},
		Warning:     {go_color(c['semantic']['warning'])},
		WarningTint: {go_color(c['semantic']['warningTint'])},
		Danger:      {go_color(c['semantic']['danger'])},
		DangerTint:  {go_color(c['semantic']['dangerTint'])},
		TooltipBg:   {go_color(c['overlay']['tooltipBg'])},
		TooltipFg:   {go_color(c['overlay']['tooltipFg'])},
		ElevHairline: {elev_lit('hairline')},
		ElevBtn:      {elev_lit('btn')},
		ElevCard:     {elev_lit('card')},
		ElevRaised:   {elev_lit('raised')},
		ElevOverlay:  {elev_lit('overlay')},
	}}
}}"""

    radii = core["radius"]
    go_code = f"""// Code generated from tokens/*.tokens.json by scripts/generate-tokens.py. DO NOT EDIT.
package theme

import "github.com/egoist/mygo/ui"

const (
	RadiusMicro   float32 = {radii['micro']['$value']['value']}
	RadiusChip    float32 = {radii['chip']['$value']['value']}
	RadiusControl float32 = {radii['control']['$value']['value']}
	RadiusCard    float32 = {radii['card']['$value']['value']}
	RadiusWindow  float32 = {radii['window']['$value']['value']}
	RadiusPill    float32 = 999
)

type ShadowLayer struct {{
	X, Y, Blur, Spread float32
	Color              ui.Color
}}

type Elevation struct {{
	BorderWidth float32
	BorderColor ui.Color
	Shadows     []ShadowLayer
}}

type Palette struct {{
	Dark                                                       bool
	Page, Canvas, Surface, Inset, Field, Hover, HoverStrong    ui.Color
	Ink, Ink2, Ink3, OnPrimary, OnAccent                       ui.Color
	Line, LineStrong, LineSoft, GridLine                       ui.Color
	Accent, AccentInk, AccentTint                              ui.Color
	Success, SuccessTint, Warning, WarningTint, Danger, DangerTint ui.Color
	TooltipBg, TooltipFg                                       ui.Color
	ElevHairline, ElevBtn, ElevCard, ElevRaised, ElevOverlay   Elevation
}}

{build_fn("CoolSlateLight", light, "light")}

{build_fn("CoolSlateDark", dark, "dark")}

// ToUITheme bridges the AUI Palette onto MyGo's built-in ui.Theme so native
// controls (TextInput, Scrollbar, Focus rings) inherit AUI tokens automatically.
func (p Palette) ToUITheme() ui.Theme {{
	return ui.Theme{{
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
	}}
}}

// DeriveTagColors implements palette.tags.tokens.json single-hue mixing.
func (p Palette) DeriveTagColors(base ui.Color) (fill, border, ink ui.Color) {{
	if p.Dark {{
		fill = p.Surface.Mix(base, 0.34)
		border = fill
		ink = ui.RGB(255, 255, 255).Mix(base, 0.86)
		return
	}}
	fill = p.Surface.Mix(base, 0.18)
	border = p.Surface.Mix(base, 0.32)
	ink = p.Ink.Mix(base, 0.92)
	return
}}
"""
    (out_dir / "tokens_gen.go").write_text(go_code, encoding="utf-8")
    print(f"[GEN] MyGo tokens -> examples/{example_name}/theme/tokens_gen.go")


def emit_nsh(core: dict, light: dict, dark: dict, shadows: dict, example_name: str = "nsh") -> None:
    out_dir = ROOT / "examples" / example_name
    src_dir = out_dir / "src"
    src_dir.mkdir(parents=True, exist_ok=True)

    def nsh_vars(theme: dict) -> dict[str, str]:
        c = theme["color"]
        return {
            # Standard shadcn/nsh_base semantic slots mapped from AUI
            "background": c["surface"]["canvas"]["$value"],
            "foreground": c["ink"]["primary"]["$value"],
            "card": c["surface"]["surface"]["$value"],
            "card-foreground": c["ink"]["primary"]["$value"],
            "popover": c["surface"]["surface"]["$value"],
            "popover-foreground": c["ink"]["primary"]["$value"],
            "primary": c["ink"]["primary"]["$value"],
            "primary-foreground": c["ink"]["onPrimary"]["$value"],
            "secondary": c["surface"]["hoverStrong"]["$value"],
            "secondary-foreground": c["ink"]["primary"]["$value"],
            "muted": c["surface"]["field"]["$value"],
            "muted-foreground": c["ink"]["secondary"]["$value"],
            "accent": c["surface"]["hover"]["$value"],
            "accent-foreground": c["ink"]["primary"]["$value"],
            "destructive": c["semantic"]["danger"]["$value"],
            "border": c["border"]["default"]["$value"],
            "input": c["border"]["strong"]["$value"],
            "ring": c["accent"]["default"]["$value"],
            # Custom AUI semantic tokens accessible via theme().color("...")
            "aui-page": c["surface"]["page"]["$value"],
            "aui-canvas": c["surface"]["canvas"]["$value"],
            "aui-surface": c["surface"]["surface"]["$value"],
            "aui-inset": c["surface"]["inset"]["$value"],
            "aui-field": c["surface"]["field"]["$value"],
            "aui-hover": c["surface"]["hover"]["$value"],
            "aui-hover-strong": c["surface"]["hoverStrong"]["$value"],
            "aui-ink": c["ink"]["primary"]["$value"],
            "aui-ink-2": c["ink"]["secondary"]["$value"],
            "aui-ink-3": c["ink"]["tertiary"]["$value"],
            "aui-line": c["border"]["default"]["$value"],
            "aui-line-strong": c["border"]["strong"]["$value"],
            "aui-accent": c["accent"]["default"]["$value"],
            "aui-accent-ink": c["accent"]["ink"]["$value"],
            "aui-accent-tint": c["accent"]["tint"]["$value"],
            "aui-success": c["semantic"]["success"]["$value"],
            "aui-success-tint": c["semantic"]["successTint"]["$value"],
            "aui-warning": c["semantic"]["warning"]["$value"],
            "aui-warning-tint": c["semantic"]["warningTint"]["$value"],
            "aui-danger": c["semantic"]["danger"]["$value"],
            "aui-danger-tint": c["semantic"]["dangerTint"]["$value"],
        }

    radii = core["radius"]
    theme_json = {
        "cssVars": {
            "theme": {
                "radius": f"{radii['control']['$value']['value']}px",
                "radius-chip": f"{radii['chip']['$value']['value']}px",
                "radius-control": f"{radii['control']['$value']['value']}px",
                "radius-card": f"{radii['card']['$value']['value']}px",
                "radius-window": f"{radii['window']['$value']['value']}px",
                "font-sans": "Inter, system-ui, sans-serif",
                "font-mono": "JetBrains Mono, ui-monospace, monospace",
            },
            "light": nsh_vars(light),
            "dark": nsh_vars(dark),
        }
    }
    (out_dir / "theme.json").write_text(json.dumps(theme_json, indent=2) + "\n", encoding="utf-8")

    def rs_hsla(tok: dict) -> str:
        h, s, l, a = tok["$extensions"]["aui"]["hsla"]
        return f"hsla({h:.4f}, {s:.4f}, {l:.4f}, {a:.3f})"

    def rs_palette_fn(name: str, theme: dict, mode: str) -> str:
        c = theme["color"]
        card_ring = (
            "hsla(0.0, 0.0, 1.0, 0.11)"
            if mode == "dark"
            else rs_hsla(c["border"]["default"])
        )
        btn_ring = (
            "hsla(0.0, 0.0, 1.0, 0.10)"
            if mode == "dark"
            else rs_hsla(c["border"]["strong"])
        )
        return f"""    pub const fn {name}() -> Self {{
        Self {{
            dark: {"true" if mode == "dark" else "false"},
            page: {rs_hsla(c['surface']['page'])},
            canvas: {rs_hsla(c['surface']['canvas'])},
            surface: {rs_hsla(c['surface']['surface'])},
            inset: {rs_hsla(c['surface']['inset'])},
            field: {rs_hsla(c['surface']['field'])},
            hover: {rs_hsla(c['surface']['hover'])},
            hover_strong: {rs_hsla(c['surface']['hoverStrong'])},
            ink: {rs_hsla(c['ink']['primary'])},
            ink_2: {rs_hsla(c['ink']['secondary'])},
            ink_3: {rs_hsla(c['ink']['tertiary'])},
            on_primary: {rs_hsla(c['ink']['onPrimary'])},
            on_accent: {rs_hsla(c['ink']['onAccent'])},
            line: {rs_hsla(c['border']['default'])},
            line_strong: {rs_hsla(c['border']['strong'])},
            card_ring: {card_ring},
            btn_ring: {btn_ring},
            accent: {rs_hsla(c['accent']['default'])},
            accent_ink: {rs_hsla(c['accent']['ink'])},
            accent_tint: {rs_hsla(c['accent']['tint'])},
            success: {rs_hsla(c['semantic']['success'])},
            success_tint: {rs_hsla(c['semantic']['successTint'])},
            warning: {rs_hsla(c['semantic']['warning'])},
            warning_tint: {rs_hsla(c['semantic']['warningTint'])},
            danger: {rs_hsla(c['semantic']['danger'])},
            danger_tint: {rs_hsla(c['semantic']['dangerTint'])},
        }}
    }}"""

    rs_code = f"""//! AUTO-GENERATED from tokens/*.tokens.json by scripts/generate-tokens.py — DO NOT EDIT.
//! Uses NSH / GPUI native `Hsla` colors compiled directly from `$extensions.aui.hsla`.

use nsh_core::prelude::{{hsla, Hsla}};

pub const RADIUS_CHIP: f32 = {radii['chip']['$value']['value']}.0;
pub const RADIUS_CONTROL: f32 = {radii['control']['$value']['value']}.0;
pub const RADIUS_CARD: f32 = {radii['card']['$value']['value']}.0;
pub const RADIUS_WINDOW: f32 = {radii['window']['$value']['value']}.0;
pub const RADIUS_PILL: f32 = 999.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AuiPalette {{
    pub dark: bool,
    pub page: Hsla,
    pub canvas: Hsla,
    pub surface: Hsla,
    pub inset: Hsla,
    pub field: Hsla,
    pub hover: Hsla,
    pub hover_strong: Hsla,
    pub ink: Hsla,
    pub ink_2: Hsla,
    pub ink_3: Hsla,
    pub on_primary: Hsla,
    pub on_accent: Hsla,
    pub line: Hsla,
    pub line_strong: Hsla,
    pub card_ring: Hsla,
    pub btn_ring: Hsla,
    pub accent: Hsla,
    pub accent_ink: Hsla,
    pub accent_tint: Hsla,
    pub success: Hsla,
    pub success_tint: Hsla,
    pub warning: Hsla,
    pub warning_tint: Hsla,
    pub danger: Hsla,
    pub danger_tint: Hsla,
}}

impl AuiPalette {{
{rs_palette_fn("light", light, "light")}

{rs_palette_fn("dark", dark, "dark")}
}}
"""
    (src_dir / "theme_gen.rs").write_text(rs_code, encoding="utf-8")
    print(f"[GEN] NSH tokens  -> examples/{example_name}/theme.json + examples/{example_name}/src/theme_gen.rs")


def parse_rgba_to_nsh_color(rgba_str: str) -> str:
    inner = rgba_str.replace("rgba(", "").replace(")", "")
    r, g, b, a = [float(p.strip()) for p in inner.split(",")]
    # nsh_core::Color::from(rgba(0xRRGGBBAA))
    ru, gu, bu = int(round(r)), int(round(g)), int(round(b))
    au = max(0, min(255, int(round(a * 255.0))))
    hex_u32 = (ru << 24) | (gu << 16) | (bu << 8) | au
    return f"nsh_core::Color::from(nsh_core::prelude::rgba(0x{hex_u32:08X}))"


def to_pascal_case(name: str) -> str:
    return "".join(part.capitalize() for part in name.replace("-", "_").split("_") if part)


def emit_aui_nsh_crate(
    core: dict,
    light: dict,
    dark: dict,
    tags: dict,
    shadows: dict,
    icons: dict,
    motion_doc: dict,
) -> None:
    crate_dir = ROOT / "crates" / "aui-nsh"
    gen_dir = crate_dir / "src" / "generated"
    gen_dir.mkdir(parents=True, exist_ok=True)

    # 1. theme.json for nsh-base integration
    def nsh_vars(theme: dict) -> dict[str, str]:
        c = theme["color"]
        return {
            "background": c["surface"]["canvas"]["$value"],
            "foreground": c["ink"]["primary"]["$value"],
            "card": c["surface"]["surface"]["$value"],
            "card-foreground": c["ink"]["primary"]["$value"],
            "popover": c["surface"]["surface"]["$value"],
            "popover-foreground": c["ink"]["primary"]["$value"],
            "primary": c["ink"]["primary"]["$value"],
            "primary-foreground": c["ink"]["onPrimary"]["$value"],
            "secondary": c["surface"]["hoverStrong"]["$value"],
            "secondary-foreground": c["ink"]["primary"]["$value"],
            "muted": c["surface"]["field"]["$value"],
            "muted-foreground": c["ink"]["secondary"]["$value"],
            "accent": c["surface"]["hover"]["$value"],
            "accent-foreground": c["ink"]["primary"]["$value"],
            "destructive": c["semantic"]["danger"]["$value"],
            "border": c["border"]["default"]["$value"],
            "input": c["border"]["strong"]["$value"],
            "ring": c["accent"]["default"]["$value"],
        }

    radii = core["radius"]
    sizing = core["sizing"]
    theme_json = {
        "cssVars": {
            "theme": {
                "radius": f"{radii['control']['$value']['value']}px",
                "radius-chip": f"{radii['chip']['$value']['value']}px",
                "radius-control": f"{radii['control']['$value']['value']}px",
                "radius-card": f"{radii['card']['$value']['value']}px",
                "radius-window": f"{radii['window']['$value']['value']}px",
                "font-sans": "Inter, system-ui, sans-serif",
                "font-mono": "JetBrains Mono, ui-monospace, monospace",
            },
            "light": nsh_vars(light),
            "dark": nsh_vars(dark),
        }
    }
    theme_json_str = json.dumps(theme_json, indent=2) + "\n"
    (crate_dir / "theme.json").write_text(theme_json_str, encoding="utf-8")
    for ex in ("nsh", "nsh-harness"):
        ex_dir = ROOT / "examples" / ex
        if ex_dir.exists():
            (ex_dir / "theme.json").write_text(theme_json_str, encoding="utf-8")

    # 2. generated/theme_gen.rs
    def rs_hsla(tok: dict) -> str:
        h, s, l, a = tok["$extensions"]["aui"]["hsla"]
        return f"hsla({h:.4f}, {s:.4f}, {l:.4f}, {a:.3f})"

    def rs_shadow_vec(spec: dict) -> str:
        inset = "true" if spec.get("inset") else "false"
        layers = []
        for layer in spec.get("layers", []):
            layers.append(
                "BoxShadow { "
                f"offset_x: px({float(layer['x']):.2f}), "
                f"offset_y: px({float(layer['y']):.2f}), "
                f"blur: px({float(layer['blur']):.2f}), "
                f"spread: px({float(layer['spread']):.2f}), "
                f"color: {parse_rgba_to_nsh_color(layer['color'])}, "
                f"inset: {inset} "
                "}"
            )
        return "vec![" + ", ".join(layers) + "]"

    def rs_palette_fn(name: str, theme: dict, mode: str) -> str:
        c = theme["color"]
        card_ring = (
            "hsla(0.0, 0.0, 1.0, 0.11)"
            if mode == "dark"
            else rs_hsla(c["border"]["default"])
        )
        btn_ring = (
            "hsla(0.0, 0.0, 1.0, 0.10)"
            if mode == "dark"
            else rs_hsla(c["border"]["strong"])
        )
        raised_ring = (
            "hsla(0.0, 0.0, 1.0, 0.13)"
            if mode == "dark"
            else rs_hsla(c["border"]["default"])
        )
        overlay_ring = (
            "hsla(0.0, 0.0, 1.0, 0.15)"
            if mode == "dark"
            else rs_hsla(c["border"]["default"])
        )
        return f"""    pub const fn {name}() -> Self {{
        Self {{
            dark: {"true" if mode == "dark" else "false"},
            page: {rs_hsla(c['surface']['page'])},
            canvas: {rs_hsla(c['surface']['canvas'])},
            surface: {rs_hsla(c['surface']['surface'])},
            inset: {rs_hsla(c['surface']['inset'])},
            field: {rs_hsla(c['surface']['field'])},
            hover: {rs_hsla(c['surface']['hover'])},
            hover_strong: {rs_hsla(c['surface']['hoverStrong'])},
            ink: {rs_hsla(c['ink']['primary'])},
            ink_2: {rs_hsla(c['ink']['secondary'])},
            ink_3: {rs_hsla(c['ink']['tertiary'])},
            on_primary: {rs_hsla(c['ink']['onPrimary'])},
            on_accent: {rs_hsla(c['ink']['onAccent'])},
            line: {rs_hsla(c['border']['default'])},
            line_strong: {rs_hsla(c['border']['strong'])},
            line_soft: {rs_hsla(c['border']['soft'])},
            grid_line: {rs_hsla(c['border']['grid'])},
            card_ring: {card_ring},
            btn_ring: {btn_ring},
            raised_ring: {raised_ring},
            overlay_ring: {overlay_ring},
            accent: {rs_hsla(c['accent']['default'])},
            accent_ink: {rs_hsla(c['accent']['ink'])},
            accent_tint: {rs_hsla(c['accent']['tint'])},
            success: {rs_hsla(c['semantic']['success'])},
            success_tint: {rs_hsla(c['semantic']['successTint'])},
            warning: {rs_hsla(c['semantic']['warning'])},
            warning_tint: {rs_hsla(c['semantic']['warningTint'])},
            danger: {rs_hsla(c['semantic']['danger'])},
            danger_tint: {rs_hsla(c['semantic']['dangerTint'])},
            tooltip_bg: {rs_hsla(c['overlay']['tooltipBg'])},
            tooltip_fg: {rs_hsla(c['overlay']['tooltipFg'])},
            tooltip_muted: {rs_hsla(c['overlay']['tooltipMuted'])},
            tooltip_border: {rs_hsla(c['overlay']['tooltipBorder'])},
            scrim: {rs_hsla(c['overlay']['scrim'])},
        }}
    }}"""

    elev = shadows["elevation"]
    tag_variants = []
    tag_arms = []
    for key, tok in tags["tagBase"].items():
        if key.startswith("$"):
            continue
        v = to_pascal_case(key)
        tag_variants.append(f"    {v},")
        tag_arms.append(f"            AuiTagHue::{v} => {rs_hsla(tok)},")

    theme_rs = f"""//! AUTO-GENERATED from tokens/*.tokens.json by scripts/generate-tokens.py — DO NOT EDIT.
//! Complete AUI theme tokens, elevation shadow stacks, and tag hues for NSH.

use nsh_core::prelude::{{BoxShadow, Hsla, hsla, px}};

pub const RADIUS_MICRO: f32 = {radii['micro']['$value']['value']}.0;
pub const RADIUS_CHIP: f32 = {radii['chip']['$value']['value']}.0;
pub const RADIUS_CONTROL: f32 = {radii['control']['$value']['value']}.0;
pub const RADIUS_CARD: f32 = {radii['card']['$value']['value']}.0;
pub const RADIUS_WINDOW: f32 = {radii['window']['$value']['value']}.0;
pub const RADIUS_MODAL: f32 = {radii['modal']['$value']['value']}.0;
pub const RADIUS_COMPOSER_TALL: f32 = {radii['composerTall']['$value']['value']}.0;
pub const RADIUS_PILL: f32 = 9999.0;

pub const SIDEBAR_EXPANDED_W: f32 = {sizing['sidebarExpanded']['$value']['value']}.0;
pub const SIDEBAR_COLLAPSED_W: f32 = {sizing['sidebarCollapsed']['$value']['value']}.0;
pub const HEADER_BAR_H: f32 = {sizing['headerBar']['$value']['value']}.0;
pub const ARTIFACT_PANE_W: f32 = {sizing['artifactPane']['$value']['value']}.0;
pub const INSPECTOR_PANE_W: f32 = {sizing['inspectorPane']['$value']['value']}.0;
pub const READING_COLUMN_MAX_W: f32 = {sizing['readingColumnMax']['$value']['value']}.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AuiPalette {{
    pub dark: bool,
    pub page: Hsla,
    pub canvas: Hsla,
    pub surface: Hsla,
    pub inset: Hsla,
    pub field: Hsla,
    pub hover: Hsla,
    pub hover_strong: Hsla,
    pub ink: Hsla,
    pub ink_2: Hsla,
    pub ink_3: Hsla,
    pub on_primary: Hsla,
    pub on_accent: Hsla,
    pub line: Hsla,
    pub line_strong: Hsla,
    pub line_soft: Hsla,
    pub grid_line: Hsla,
    pub card_ring: Hsla,
    pub btn_ring: Hsla,
    pub raised_ring: Hsla,
    pub overlay_ring: Hsla,
    pub accent: Hsla,
    pub accent_ink: Hsla,
    pub accent_tint: Hsla,
    pub success: Hsla,
    pub success_tint: Hsla,
    pub warning: Hsla,
    pub warning_tint: Hsla,
    pub danger: Hsla,
    pub danger_tint: Hsla,
    pub tooltip_bg: Hsla,
    pub tooltip_fg: Hsla,
    pub tooltip_muted: Hsla,
    pub tooltip_border: Hsla,
    pub scrim: Hsla,
}}

impl AuiPalette {{
{rs_palette_fn("light", light, "light")}

{rs_palette_fn("dark", dark, "dark")}

    pub fn for_dark(dark: bool) -> Self {{
        if dark {{ Self::dark() }} else {{ Self::light() }}
    }}

    pub fn shadow_btn(self) -> Vec<BoxShadow> {{
        if self.dark {{ {rs_shadow_vec(elev['btn']['dark'])} }} else {{ {rs_shadow_vec(elev['btn']['light'])} }}
    }}

    pub fn shadow_card(self) -> Vec<BoxShadow> {{
        if self.dark {{ {rs_shadow_vec(elev['card']['dark'])} }} else {{ {rs_shadow_vec(elev['card']['light'])} }}
    }}

    pub fn shadow_raised(self) -> Vec<BoxShadow> {{
        if self.dark {{ {rs_shadow_vec(elev['raised']['dark'])} }} else {{ {rs_shadow_vec(elev['raised']['light'])} }}
    }}

    pub fn shadow_overlay(self) -> Vec<BoxShadow> {{
        if self.dark {{ {rs_shadow_vec(elev['overlay']['dark'])} }} else {{ {rs_shadow_vec(elev['overlay']['light'])} }}
    }}

    pub fn shadow_inset_field(self) -> Vec<BoxShadow> {{
        if self.dark {{ {rs_shadow_vec(elev['insetField']['dark'])} }} else {{ {rs_shadow_vec(elev['insetField']['light'])} }}
    }}

    pub fn shadow_filled_highlight() -> Vec<BoxShadow> {{
        {rs_shadow_vec(elev['filledButtonHighlight'])}
    }}
}}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AuiTagHue {{
{chr(10).join(tag_variants)}
}}

impl AuiTagHue {{
    pub const fn base_color(self) -> Hsla {{
        match self {{
{chr(10).join(tag_arms)}
        }}
    }}
}}

pub const STATUS_TODO_BASE: Hsla = {rs_hsla(tags['workflowStatus']['todo'])};
pub const STATUS_PROGRESS_BASE: Hsla = {rs_hsla(tags['workflowStatus']['progress'])};
pub const STATUS_DONE_BASE: Hsla = {rs_hsla(tags['workflowStatus']['done'])};
"""
    (gen_dir / "theme_gen.rs").write_text(theme_rs, encoding="utf-8")

    # 3. generated/icons_gen.rs
    icon_variants = []
    icon_arms = []
    icon_all = []
    vb = float(icons["meta"]["viewBox"])
    for key, spec in icons["icons"].items():
        v = to_pascal_case(key)
        icon_variants.append(f"    {v},")
        icon_all.append(f"    AuiIcon::{v},")
        strokes_lit = ", ".join(json.dumps(s) for s in spec.get("strokes", []))
        fills_lit = ", ".join(json.dumps(f) for f in spec.get("fills", []))
        sw = float(spec.get("strokeWidth", icons["meta"]["defaultStrokeWidth"]))
        icon_arms.append(
            f"            AuiIcon::{v} => IconGlyph {{ "
            f"view_box: {vb:.1f}, stroke_width: {sw:.2f}, "
            f"strokes: &[{strokes_lit}], fills: &[{fills_lit}] }},"
        )

    icons_rs = f"""//! AUTO-GENERATED from tokens/icons.tokens.json by scripts/generate-tokens.py — DO NOT EDIT.
//! Unified 24x24 semantic vector icon catalog compiled to SVG path `d` commands.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconGlyph {{
    pub view_box: f32,
    pub stroke_width: f32,
    pub strokes: &'static [&'static str],
    pub fills: &'static [&'static str],
}}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AuiIcon {{
{chr(10).join(icon_variants)}
}}

impl AuiIcon {{
    pub const ALL: &'static [AuiIcon] = &[
{chr(10).join(icon_all)}
    ];

    pub const fn glyph(self) -> IconGlyph {{
        match self {{
{chr(10).join(icon_arms)}
        }}
    }}
}}
"""
    (gen_dir / "icons_gen.rs").write_text(icons_rs, encoding="utf-8")

    # 4. generated/motion_gen.rs
    springs_rs = []
    for key, sp in motion_doc["springs"].items():
        fn_name = "spring_" + "".join(
            f"_{ch.lower()}" if ch.isupper() else ch for ch in key
        ).lstrip("_")
        springs_rs.append(
            f"pub fn {fn_name}() -> Spring {{\n"
            f"    Spring::new({float(sp['responseMs']):.1f}).damping_ratio({float(sp['dampingRatio']):.2f})\n"
            f"}}\n"
        )

    easings_rs = []
    for key, arr in motion_doc["easings"].items():
        const_name = "EASE_" + "".join(
            f"_{ch}" if ch.isupper() else ch.upper() for ch in key
        ).lstrip("_")
        easings_rs.append(
            f"pub const {const_name}: Easing = Easing::Bezier("
            f"{float(arr[0]):.3f}, {float(arr[1]):.3f}, {float(arr[2]):.3f}, {float(arr[3]):.3f});"
        )

    durs = motion_doc["durationsMs"]
    tac = motion_doc["tactile"]
    pxl = motion_doc["pixelLoader"]
    sb = motion_doc["storyboards"]
    hb = sb["homeEntrance"]["beatsMs"]
    scb = sb["scenarioBeatsMs"]
    st = sb["streaming"]

    motion_rs = f"""//! AUTO-GENERATED from tokens/motion.tokens.json by scripts/generate-tokens.py — DO NOT EDIT.
//! Native NSH compositor springs, cubic-bezier easings, wavefront timings, and storyboard beats.

use nsh_core::prelude::{{Easing, Spring}};

{chr(10).join(springs_rs)}
{chr(10).join(easings_rs)}

pub const DUR_INSTANT_MS: f32 = {float(durs['instant']):.1f};
pub const DUR_FAST_MS: f32 = {float(durs['fast']):.1f};
pub const DUR_NORMAL_MS: f32 = {float(durs['normal']):.1f};
pub const DUR_GLIDE_MS: f32 = {float(durs['glide']):.1f};
pub const DUR_SIDEBAR_MS: f32 = {float(durs['sidebar']):.1f};
pub const DUR_EXPAND_MS: f32 = {float(durs['expand']):.1f};
pub const DUR_MORPH_MS: f32 = {float(durs['morph']):.1f};
pub const DUR_ENTER_MS: f32 = {float(durs['enter']):.1f};
pub const DUR_HERO_REVEAL_MS: f32 = {float(durs['heroReveal']):.1f};
pub const DUR_SPIN_MS: f32 = {float(durs['spin']):.1f};
pub const DUR_CARET_BLINK_MS: f32 = {float(durs['caretBlink']):.1f};
pub const DUR_SHIMMER_FAST_MS: f32 = {float(durs['shimmerFast']):.1f};
pub const DUR_SHIMMER_SLOW_MS: f32 = {float(durs['shimmerSlow']):.1f};
pub const DUR_EQ_BOUNCE_MS: f32 = {float(durs['eqBounce']):.1f};

pub const PRESS_SCALE: f32 = {float(tac['pressScale']):.3f};
pub const PRESS_SCALE_ICON: f32 = {float(tac['pressScaleIcon']):.3f};
pub const PRESS_SCALE_ROW: f32 = {float(tac['pressScaleRow']):.3f};
pub const FADE_UP_OFFSET_PX: f32 = {float(tac['fadeUpOffsetPx']):.1f};
pub const POP_IN_SCALE: f32 = {float(tac['popInScale']):.3f};
pub const HOME_REVEAL_OFFSET_PX: f32 = {float(tac['homeRevealOffsetPx']):.1f};
pub const HOME_REVEAL_BLUR_PX: f32 = {float(tac['homeRevealBlurPx']):.1f};

pub const PIXEL_CYCLE_MS: f32 = {float(pxl['cycleMs']):.1f};
pub const PIXEL_DIM_OPACITY: f32 = {float(pxl['dimOpacity']):.3f};
pub const PIXEL_PEAK_OPACITY: f32 = {float(pxl['peakOpacity']):.3f};
pub const PIXEL_DRIVE_DELAYS_MS: [f32; 9] = [{', '.join(f'{float(x):.1f}' for x in pxl['variants']['drive']['cellDelayMs'])}];
pub const PIXEL_DOTS_DELAYS_MS: [f32; 3] = [{', '.join(f'{float(x):.1f}' for x in pxl['variants']['dots']['cellDelayMs'])}];
pub const PIXEL_ORBIT_DELAYS_MS: [f32; 9] = [{', '.join(f'{float(x):.1f}' for x in pxl['variants']['orbit']['cellDelayMs'])}];

pub const HOME_BEAT_GREETING_MS: u64 = {int(hb['greeting'])};
pub const HOME_BEAT_COMPOSER_MS: u64 = {int(hb['composer'])};
pub const HOME_BEAT_SUGGESTIONS_MS: u64 = {int(hb['suggestions'])};
pub const HOME_BEAT_FOOTER_MS: u64 = {int(hb['footer'])};

pub const STREAM_WORD_REVEAL_MS: u64 = {int(st['wordRevealMs'])};
pub const STREAM_LINE_MS: u64 = {int(st['streamLineMs'])};
pub const THINKING_STEP_MS: u64 = {int(st['thinkingStepMs'])};
pub const TOOL_CHIP_STEP_MS: u64 = {int(st['toolChipStepMs'])};
pub const TASK_ROW_STEP_MS: u64 = {int(st['taskRowStepMs'])};
pub const APPROVAL_AUTO_ADVANCE_MS: u64 = {int(st['approvalAutoAdvanceMs'])};
pub const BROWSER_LOADING_MS: u64 = {int(st['browserLoadingMs'])};
pub const RECORDS_AI_STAGGER_MS: u64 = {int(st['recordsAiStaggerMs'])};
pub const CONTEXT_CHIP_DELAY_MS: u64 = {int(st['contextChipDelayMs'])};
pub const DIFF_TABLE_BEAT2_MS: u64 = {int(st['diffTableBeat2Ms'])};

pub fn scenario_beat_ms(id: &str) -> u64 {{
    match id {{
        "appeal" => {int(scb['appeal'])},
        "todos" => {int(scb['todos'])},
        "workload" => {int(scb['workload'])},
        "offboarding" => {int(scb['offboarding'])},
        "find-ticket" => {int(scb['find-ticket'])},
        "suppliers" => {int(scb['suppliers'])},
        "restock" => {int(scb['restock'])},
        "edits" => {int(scb['edits'])},
        "rewrite" => {int(scb['rewrite'])},
        "surfer" => {int(scb['surfer'])},
        _ => 700,
    }}
}}
"""
    (gen_dir / "motion_gen.rs").write_text(motion_rs, encoding="utf-8")

    mod_rs = """//! Auto-generated AUI standard modules compiled from `tokens/*.tokens.json`.
pub mod icons_gen;
pub mod motion_gen;
pub mod theme_gen;
"""
    (gen_dir / "mod.rs").write_text(mod_rs, encoding="utf-8")
    print("[GEN] aui-nsh crate -> crates/aui-nsh/theme.json + src/generated/{theme_gen,icons_gen,motion_gen}.rs")


def main() -> None:
    core = load_json("core.tokens.json")
    light = load_json("theme.light.tokens.json")
    dark = load_json("theme.dark.tokens.json")
    tags = load_json("palette.tags.tokens.json")
    shadows = load_json("shadows.tokens.json")
    icons = load_json("icons.tokens.json")
    motion_doc = load_json("motion.tokens.json")

    for target in ("vue", "vue-harness"):
        emit_vue(core, light, dark, tags, shadows, target)
    for target in ("mygo", "mygo-harness"):
        emit_mygo(core, light, dark, tags, shadows, target)
    emit_aui_nsh_crate(core, light, dark, tags, shadows, icons, motion_doc)


if __name__ == "__main__":
    main()
