# 平台实现指南 · Rust GPUI & NSH（`gpui-kit` / `longbridge/nsh`）

**GPUI**（Zed 的 Rust GPU 加速 UI 框架）及其生态组件库 **`gpui-kit` / `gpui-component`**，以及构建在其之上的跨端原生外壳 **NSH (`longbridge/nsh`)**，构成了一套覆盖 **Desktop GPU（GPUI）、iOS/Android 原生视图、Web HTML、甚至终端字符栅格（TUI）** 的统一架构。

本指南说明如何将 AUI 标准系统性映射到 **GPUI** 与 **NSH**。

---

## 1. 设计令牌映射：零损耗接入 `gpui::Hsla` 与 `ActiveTheme`

GPUI 核心色值类型为归一化 `[0.0..1.0]` 的 `gpui::Hsla`。本标准在 `tokens/theme.{light,dark}.tokens.json` 的 `$extensions.aui.hsla` 中已直接预计算好四元组 `[h, s, l, a]`，可直接编译为 Rust 常量并接入 `gpui-component` 的 `Theme` / `ActiveTheme`：

```rust
use gpui::{hsla, px, BoxShadow, Hsla, Pixels, Point};

#[derive(Clone, Debug)]
pub struct AuiPalette {
    // Surfaces
    pub page: Hsla,
    pub canvas: Hsla,
    pub surface: Hsla,
    pub inset: Hsla,
    pub field: Hsla,
    pub hover: Hsla,
    pub hover_strong: Hsla,

    // Ink
    pub ink: Hsla,
    pub ink_2: Hsla,
    pub ink_3: Hsla,
    pub on_primary: Hsla,
    pub on_accent: Hsla,

    // Borders
    pub line: Hsla,
    pub line_strong: Hsla,
    pub line_soft: Hsla,
    pub grid_line: Hsla,

    // Accent & Semantics
    pub accent: Hsla,
    pub accent_ink: Hsla,
    pub accent_tint: Hsla,
    pub success: Hsla,
    pub success_tint: Hsla,
    pub warning: Hsla,
    pub warning_tint: Hsla,
    pub danger: Hsla,
    pub danger_tint: Hsla,

    // Dark-mode specular ring alpha (None in light mode -> uses line / line_strong)
    pub card_ring: Hsla,
    pub raised_ring: Hsla,
    pub overlay_ring: Hsla,
}

impl AuiPalette {
    pub fn cool_slate_dark() -> Self {
        Self {
            page: hsla(0.6111, 0.0578, 0.0961, 1.0),
            canvas: hsla(0.6111, 0.0491, 0.1161, 1.0),
            surface: hsla(0.6250, 0.0563, 0.1448, 1.0),
            inset: hsla(0.6111, 0.0454, 0.1271, 1.0),
            field: hsla(0.6250, 0.0476, 0.1765, 1.0),
            hover: hsla(0.6250, 0.0485, 0.1726, 1.0),
            hover_strong: hsla(0.6333, 0.0471, 0.2021, 1.0),
            ink: hsla(0.5833, 0.0983, 0.9535, 1.0),
            ink_2: hsla(0.6042, 0.0468, 0.6631, 1.0),
            ink_3: hsla(0.6111, 0.0400, 0.4410, 1.0),
            on_primary: hsla(0.6111, 0.0491, 0.1161, 1.0),
            on_accent: hsla(0.0, 0.0, 1.0, 1.0),
            line: hsla(0.6000, 0.0511, 0.1898, 1.0),
            line_strong: hsla(0.6111, 0.0465, 0.2392, 1.0),
            line_soft: hsla(0.6000, 0.0588, 0.1606, 1.0),
            grid_line: hsla(0.6000, 0.0511, 0.1898, 0.78),
            accent: hsla(0.5867, 1.0, 0.6190, 1.0),
            accent_ink: hsla(0.5813, 1.0, 0.7467, 1.0),
            accent_tint: hsla(0.5867, 1.0, 0.6190, 0.16),
            success: hsla(0.4037, 0.5123, 0.4849, 1.0),
            success_tint: hsla(0.4037, 0.5123, 0.4849, 0.14),
            warning: hsla(0.0744, 0.9105, 0.5996, 1.0),
            warning_tint: hsla(0.0744, 0.9105, 0.5996, 0.14),
            danger: hsla(0.9944, 0.8103, 0.6474, 1.0),
            danger_tint: hsla(0.9944, 0.8103, 0.6474, 0.14),
            card_ring: hsla(0.0, 0.0, 1.0, 0.11),
            raised_ring: hsla(0.0, 0.0, 1.0, 0.13),
            overlay_ring: hsla(0.0, 0.0, 1.0, 0.15),
        }
    }
}

/// 对应 shadows.tokens.json 的 nativeFallback (1..2 层 GPUI BoxShadow)
pub fn shadow_card_dark() -> Vec<BoxShadow> {
    vec![
        BoxShadow { color: hsla(0.0, 0.0, 0.0, 0.20), offset: Point { x: px(0.), y: px(1.) }, blur_radius: px(2.), spread_radius: px(0.) },
        BoxShadow { color: hsla(0.0, 0.0, 0.0, 0.20), offset: Point { x: px(0.), y: px(2.) }, blur_radius: px(6.), spread_radius: px(0.) },
    ]
}
```

### 扩展 Trait：`AuiStyled` 统一卡片与海拔语法
借助 Rust Extension Trait，把 AUI 的几何与海拔规则收敛成一句链式调用，防止卡片漏环或双边框：
```rust
pub trait AuiStyled: gpui::Styled + Sized {
    fn aui_card(self, t: &AuiPalette, shadows: Vec<BoxShadow>) -> Self {
        self.bg(t.surface)
            .rounded(px(10.0)) // radius.card
            .border_1()
            .border_color(t.card_ring)
            .shadow(shadows)
    }

    fn aui_window_pane(self, t: &AuiPalette) -> Self {
        self.bg(t.page)
            .rounded(px(14.0)) // radius.window
            .border_1()
            .border_color(t.line)
            .overflow_hidden()
    }
}
```

---

## 2. GPUI 状态与流式协议映射

1. **强类型协议反序列化**：
   - 将 `schemas/agent-protocol.schema.json` 映射为 `#[serde(tag = "type")] pub enum StreamEvent` 与 `#[serde(tag = "kind")] pub enum ContentBlock`。
   - 后台 Tokio/Smol 任务通过异步通道推送 `StreamEvent`，驱动 `Entity<ThreadStore>` 更新并调用 `cx.notify()`。
2. **两层拆分（对齐 `gpui-base` + `gpui-component`）**：
   - `aui-gpui-base`：承载无样式状态机（`ApprovalFlowState`、`ThinkingTraceState`、`GlideHighlightState`、`PinToBottomScrollHandle`、`ScrubFieldState`），并绑定 AccessKit 语义角色与 GPUI `KeyContext` 动作。
   - `aui-gpui-components`：绑定 `AuiPalette`、圆角、阴影与动效渲染。
3. **关键原语 GPUI 渲染技巧**：
   - **原子主题切换**：更新 `Global` 中的 `AuiTheme` 并调用 `cx.refresh_windows()`，GPUI 立即全树重绘，无中间色差闪烁。
   - **Portaled 浮层**：`ToolChips` Diff 预览、`WorkspaceMenu`、`RecordsTable` 属性浮窗使用 GPUI `deferred(...).with_priority(...)` + `anchored()` 渲染在窗口顶层，避开滚动容器裁切。
   - **`StreamText` 尾迹**：使用 `StyledText::with_runs(...)` 将最后 6 个字符切分为独立 `TextRun`，逐步降低 `Hsla.a`（`0.95 → 0.20`），避免全行重测与高开销高斯模糊。
   - **`RecordsTable` 与 `CodeBlock` 虚拟化**：利用 GPUI `uniform_list`（`35px` 固定行高与 `RecordsTable` 完美契合）实现数万行 120fps 零卡顿滚动。
   - **`SidebarNav` 恒定树裁切**：外层 `div().w(px(animated_width)).overflow_hidden()` 包裹固定 `w(px(224.))` 内树，天然复刻 Web 端图标中心锁定 `x = 26px` 零抖动效果。

---

## 3. NSH（`longbridge/nsh`）多渲染后端适配策略

NSH 的独特价值在于**同一套组件状态逻辑（Rust 或动态加载的 TSX 模块）可同时编译/渲染到 GPUI Desktop、Mobile Native、Web HTML 与 TUI 终端**。为保证 AUI 标准在 NSH 全后端一致落地，遵循以下分层契约：

```mermaid
flowchart TB
  Spec["AUI Token & Protocol Core<br/>(tokens/*.json + agent-protocol.schema.json)"]
  Logic["NSH Shared Component Logic & State Machines<br/>(Thinking / Approval / ToolChips / PromptBar / Harness)"]
  Spec --> Logic
  Logic --> B1["NSH → GPUI Backend<br/>完整桌面体验 (Full / Adapted)"]
  Logic --> B2["NSH → Web HTML Backend<br/>映射到 CSS Custom Properties (Full)"]
  Logic --> B3["NSH → Mobile Native Backend<br/>抽屉侧栏 + BottomSheet Artifact + 长按选区条"]
  Logic --> B4["NSH → TUI Character Backend<br/>Unicode 细线框 + Braille 加载 + ANSI 24-bit 语义色"]
```

### NSH 0.8+ 实测原生能力与范例映射
- **原生 `Hsla` 与 `cssVars` 双轨支持**：`nsh-core` 0.8.1 的色彩模块直接沿用 GPUI 的 `const fn hsla(h, s, l, a)`、`AdaptiveColor { light, dark }` 与 `BoxShadow`；同时 `nsh.json` 可直接指向 `theme.json`（shadcn `cssVars` 格式，原生支持 `oklch(...)` 及自定义 token 如 `theme().color("aui-surface")`）。
- **无界面 UI 集成测试与全量控件展台**：借助 `nsh-testing::Headless` 与 `nsh-engine::EngineConfig` 可通过 `cargo test` 无窗口验证交互流、主题切换与全量 20 视图，见纯 Rust 组件展示台 [`examples/nsh/`](../examples/nsh/src/lib.rs) 与完整 `IceCreamHarness` [`examples/nsh-harness/`](../examples/nsh-harness/src/lib.rs)。
- **Window Model v2 显式窗口声明**：NSH 0.8.1 中 `run_app` 宿主窗口默认不可见（`visible_at_launch() == false`），桌面根组件需通过 `nsh_core::element::desktop::window()` 显式声明可见窗口并配置 `set_quit_mode(QuitMode::LastWindowClosed)`。

### NSH TUI 后端专属映射规约（保持 AUI “克制仪感”）
当 NSH 渲染至终端字符栅格时，依然贯彻 AUI 的八大不变量：
- **色彩克制**：常规文本与边框保持中性灰阶（24-bit RGB 取自 `theme.dark.tokens.json` 的 `srgbHex`），仅在状态点、Diff `+`/`−`、主操作焦点使用 `accent` / `success` / `warning` / `danger`。
- **细线圆角框**：卡片使用单线圆角盒字符 `╭─╮│╰─╯`（`border.default`），聚焦面板边框切换为 `accent.default`，替代阴影。
- **过程折叠语法**：`ThinkingState`、`ToolChips`、`TaskRows` 统一用 `▾` / `▸` + `│` 左侧细竖线呈现层级，快捷键 `Space` 折叠/展开。
- **像素加载器替代**：`LoadingState` 的 3×3 像素网格映射为等宽 Braille 旋转动画 `⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏` + 状态文本 + 实时 `4.2s` 计时器。
- **不可表达原语处理**：`AgentScreen` 渲染为紧凑状态盒 `[AgentScreen · Live · 00:42] Press 'o' to open stream in browser`。

---

## 4. 可复用资产层：`crates/aui-nsh`（NSH 0.8.1 原生合成器动效与矢量实现）

本仓库已将 NSH 端的完整 AUI 标准沉淀为独立可复用 Rust Crate [`crates/aui-nsh/`](../crates/aui-nsh/src/lib.rs)，任何 NSH 应用只需添加 `aui-nsh = { path = "..." }` 即可直接消费全部主题、55+ 矢量图标、合成器动效与 15 个 1:1 原语。

### 核心工程范式（对齐 `longbridge/nsh/examples/gallery-rs`）
1. **单源编译产出（零漂移）**：`scripts/generate-tokens.py` 直接将 `tokens/{core,theme.light,theme.dark,palette.tags,shadows,icons,motion}.tokens.json` 编译为 `crates/aui-nsh/src/generated/{theme_gen,icons_gen,motion_gen}.rs`（包含 6 层 `BoxShadow`、`Spring` 物理参数、`Easing::Bezier` 与全部 24×24 SVG `d` 路径）。
2. **零额外依赖的高清矢量图标（`src/icons.rs`）**：利用 `nsh_core::canvas::svg_path(d)` 首次解析并 `OnceLock` 缓存 `Path`，通过 `Painter::stroke_style_from_view(SvgPaint::CurrentColor)` 直接绘制到原生 `CGContext`，主题与 Hover 变色零重绘且完全杜绝 Unicode 占位符号。
3. **120fps 原生合成器动效与 `AuiClock` 双态测试（`src/motion.rs`）**：
   - `AnimatedValue` + `.bind_scale` / `.bind_opacity` / `.bind_translate_x` / `.bind_translate_y` / `.bind_rotate` 驱动 `aui_press`、`aui_fade_up`、`aui_pop_in`、`aui_home_reveal`（`blur(17px -> 0)` + `translateY(28px -> 0)`）、`aui_rolling_digit`、`aui_pixel_wavefront`、`aui_equalizer` 与 `aui_glide_menu`。
   - `ElementRef::animate_layout(LayoutTransition::spring(spring_control()))` 驱动 `aui_collapsible` 临界阻尼高度展开。
   - `overlay().anchor(&anchor)` + `.backdrop_blur(px(2.0))` 驱动 `aui_popover`、`aui_hover_card` 与 `AgentScreen` / `UseThisModal` 模态层。
   - `AuiClock::live()`（`time_scale = 1.0`）播放完整分镜故事板，`AuiClock::instant()`（`time_scale = 0.0`）让 `nsh-testing::Headless` 全量 10 场景端到端测试在 `0.08s` 内确定性通过。

