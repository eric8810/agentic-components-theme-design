# `aui-nsh`

Production **Agentic UI Standard (AUI)** component library for [Native Shell (NSH)](https://nsh.dev) — built on compiled W3C DTCG design tokens, 90 unified 24×24 SVG vector icons, 120fps native compositor springs, and `nsh-base` headless behaviors.

## Highlights

- **4 Built-in Themes + Custom**: `Cool Slate Light`, `Warm Paper`, `Cool Slate Dark`, `High Contrast`, and `AuiTheme::Custom(AuiPalette)` reactive across 100% of atoms, controls, primitives, and shell components via `AuiRoot`.
- **90 Vector SVG Icons**: Zero Unicode placeholder glyphs; compiled from `tokens/icons.tokens.json`.
- **Native Compositor Motion**: Spring press physics, `.follow()` sliding pills/tabs, `aui_presence` enter/exit transitions, and `AuiClock::instant()` for deterministic headless tests.
- **Layer 1 Controls**: `AuiButton`, `AuiTextInput`, `AuiTextarea`, `AuiCheckbox`, `AuiRadioGroup`, `AuiSwitchControl`, `AuiSegmentedControl`, `AuiSelect` (keyboard-driven combobox), `AuiTabs`, `AuiDialog`, `AuiSheet`, `AuiTooltip`, `AuiContextMenu`, `AuiToastHost`, `AuiCommandPalette` (`⌘K`), `AuiSplitPane`, and `AuiVirtualList` (10,000+ row `O(viewport)` cell recycling).
- **Layer 2 Agent Primitives (25)**: 15 core conversational/HITL/data primitives + 10 next-gen Track B primitives (`AuiMarkdown` with incremental block caching & `syntect`, `AuiCodeDiffEditor` with native `imara-diff`, `AuiTerminalStream` with `vte` ANSI/VT100 parsing, `AuiFileTree`, `AuiPermissionCard`, `AuiTokenBudgetMeter`, `AuiSubagentTree`, `AuiArtifactViewer`, `AuiCitationInspector`, `AuiMultimodalVoiceBar`).
- **Layer 3 Shell**: `AuiWindow`, `AuiRoot`, `AuiThreadViewport` (Pin-to-Bottom growth tracking), and `AuiWorkspaceShell`.

## Feature Flags

| Feature | Default | Enables |
| --- | --- | --- |
| `controls` | Yes | Layer 1 controls (`AuiButton`, `AuiSelect`, `AuiTabs`, `AuiDialog`, `AuiCommandPalette`, `AuiVirtualList`, etc.) |
| `primitives` | Yes | All 25 Layer 2 Agent primitives |
| `workspace` | Yes | `AuiSplitPane`, `AuiFileTree`, `AuiArtifactViewer` |
| `markdown` | No | `nsh-base/highlight` (`syntect` + `two-face`) syntax highlighting in `AuiMarkdown` |
| `math` | No | `nsh-base/math` KaTeX formula rendering in `AuiMarkdown` |
| `code-diff` | No | `nsh-base/editor` + `highlight` powering `AuiCodeDiffEditor::from_texts` & `from_patch` (`imara-diff` + `syntect`) |
| `terminal` | No | `nsh-base/term` (`VtEmulator` / `vte`) ANSI/VT100/256-color/TrueColor parsing in `AuiTerminalStream` |
| `fixtures` | No | Sample creamery/supplier dataset fixtures for demos & prototyping |
| `full` | No | All of the above |

## Quickstart

```rust
use aui_nsh::prelude::*;
use nsh_core::prelude::*;

#[component]
pub fn App() -> impl IntoElement {
    AuiWindow::new("main")
        .title("My Agentic App")
        .size(1280.0, 820.0)
        .content(|| {
            AuiRoot::new()
                .theme(AuiTheme::WarmPaper)
                .clock(AuiClock::live())
                .child(AuiMarkdown::new("### Ready\nStreaming **AUI** on NSH.").stream_words(30))
        })
}
```
