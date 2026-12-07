# 06 · `crates/aui-nsh` 生产化与组件体系扩展详细设计（v1.0 Architecture & Expansion Spec）

> **目标**：将已跑通的 [`crates/aui-nsh`](../crates/aui-nsh/src/lib.rs)（v0.1 原型资产库：主题 + 65 矢量图标 + 合成器动效 + 12 原子 + 15 Agent 原语）演进为**可被真实桌面/多端产品直接依赖、可持续扩展至 40+ 组件、零风格漂移、高性能且符合 SemVer 规范的正式 Rust NSH 组件库**。

---

## 1. 现状诊断：为什么 v0.1 还不能直接作为生产库大规模扩展？

v0.1 已经解决了视觉还原、65 矢量 SVG 图标、120fps 原生合成器动效和 `AuiClock` 双态无头测试四大硬骨头，但在向 40+ 通用与 Agent 组件扩展前，必须先根治 5 个结构性短板：

| # | v0.1 现状问题 | 规模化后的后果 | v1.0 根治方案 |
| --- | --- | --- | --- |
| 1 | 几乎所有函数显式传 `dark: Signal<bool>` | API 噪音大；无法支持多品牌/暖色/高对比主题（只能明暗二选一） | 引入 `AuiThemeProvider` + `Signal<AuiTheme>`，组件全部通过上下文 `use_aui_palette()` 隐式订阅，支持任意自定义 `AuiPalette` 主题 |
| 2 | 位置参数函数（5–6 个入参）+ `Option<Box<dyn Fn(...)>>` | 扩一个 `disabled` / `loading` / `tone` 参数就会破坏所有调用方 | 全面升级为 NSH 惯用的 **Fluent Builder + `IntoElement` + `IntoReactive<T>`** 链式 API，公共枚举/结构标 `#[non_exhaustive]` |
| 3 | 5 个原语内置硬编码冰淇淋 Demo 数据（`diff_table`、`recommendation_card`、`insight_cards`、`selection_actions`、`records_table`） | 外部业务无法传入真实数据，也无法绑定 `agent-protocol.schema.json` | 数据与 UI 彻底解耦：组件只接收强类型业务数据 + 事件回调；Ice Cream 演示数据剥离至 `#[cfg(feature = "fixtures")]` 模块 |
| 4 | 未利用 `nsh-base 0.8.1` 内置的无样式行为引擎 | 手写 `CommandPalette` / `Toast` / `Select` / `SplitPane` / `Markdown` / `Terminal` 既重复造轮子，又容易缺失键盘漫游焦点、虚拟滚动、屏幕阅读器与 TUI 降级 | 确立 **`nsh-base`（Headless 行为层）+ `aui-nsh`（AUI 视觉/动效/图标皮肤层）** 双层协作架构，重依赖全部走 Cargo Feature 裁剪 |
| 5 | 缺少机器可校验的扩展门禁 | 后续团队或 AI 新增第 30、50 个组件时容易出现硬编码颜色、双边线、漏测键盘流 | 引入 `manifests/*.manifest.json` + `scripts/validate-manifests.py` + 统一无头测试套件契约 |

---

## 2. 总体架构：`nsh-base`（Headless）× `aui-nsh`（Styled & Agentic）

在深入审查 `nsh-base 0.8.1` 源码后，其设计定位与 Web 生态的 **Radix UI / Base UI**、GPUI 生态的 **`gpui-base`** 完全一致——提供纯 Rust 的无样式行为原语（键盘焦点、虚拟化、Markdown AST、VT 终端仿真、拖拽分栏数学、Sonner Toast 生命周期），**刻意不包含任何视觉样式**。

因此 `aui-nsh` v1.0 的核心定位非常清晰：**成为 NSH 生态的 "Beautiful UI × shadcn / gpui-component"**。

```mermaid
flowchart TB
  T["Layer 0 · Single-Source Tokens<br/>tokens/*.tokens.json -> scripts/generate-tokens.py -> crates/aui-nsh/src/generated/"]
  NB["nsh-core + nsh-base 0.8.1 (Headless Engine)<br/>Focus/Roving · Overlay · VirtualList · Command · ToastStack · TextView · Resizable · Tree · DiffView · Terminal"]
  F["aui-nsh::foundation<br/>AuiRoot / AuiTheme / AuiPalette / AuiClock / 65+ AuiIcon / Compositor Motion"]
  C["aui-nsh::controls (Track A · 通用产品控件 · 24 个)<br/>Button · Input · Textarea · Select · Combobox · Checkbox · Radio · Switch · Tabs · Dialog · Sheet · Popover · Tooltip · Toast · CommandPalette · SplitPane · ScrollArea · Tree · Skeleton ..."]
  P["aui-nsh::primitives (Track B · Agent 原生原语 · 25 个)<br/>现有 15 原语（数据受控重构） + 新增 10 原语（RichMarkdown · TerminalStream · ArtifactViewer · SubagentTree · FileTree · CodeDiffEditor · MultimodalVoiceBar · CitationInspector · TokenBudgetMeter · PermissionPolicyCard）"]
  H["aui-nsh::shell (Layer 3 · 应用壳层组合件)<br/>AuiDesktopWindow · AuiWorkspaceShell · AuiThreadViewport (Pin-to-Bottom) · AuiPaneHeader"]

  T --> F
  NB --> F
  NB --> C
  NB --> P
  F --> C
  F --> P
  C --> P
  P --> H
  C --> H
```

### 与 `nsh-base` 的职责边界（Build vs. Wrap 决策表）

| 能力类别 | 策略 | 底层复用 `nsh-base` / `nsh-core` | `aui-nsh` 负责补充的价值 |
| --- | --- | --- | --- |
| **表单与选择**：`Select` / `Combobox` / `Checkbox` / `RadioGroup` / `Tabs` / `Slider` | **Wrap + Skin** | `nsh_base::{Select, Combobox, Checkbox, RadioGroup, Tabs, Slider}`（含 `listbox` 键盘导航、`roving` 焦点与无障碍角色） | AUI 8px/6px 同心圆角、Cool Slate 色阶、`GlideMenu` 滑块、`0.96` 按压弹簧、`AuiIcon` 勾选/箭头 |
| **弹层与反馈**：`Dialog` / `Sheet` / `Tooltip` / `Toast` / `CommandPalette` / `ContextMenu` | **Wrap + Skin** | `nsh_base::{Sheet, Tooltip, ToastStack, ToastManager, Command, ContextMenu}` + `nsh_core::overlay()` | `shadow_overlay` 5 层柔影、`overlay_ring` 暗色白环、`backdrop_blur(2px)`、`aui_pop_in` 弹簧与全局命令式 `use_aui_toast()` API |
| **布局与数据**：`SplitPane` / `FileTree` / `VirtualTable` | **Wrap + Skin** | `nsh_base::{ResizablePanelGroup, Tree, DataTable}` + `nsh_core::virtual_list` | `1px border.default` 细线拖拽手柄（悬停亮 `accent`）、文件树缩进参考线与 Git/AI 状态点 |
| **重内容渲染**：`RichMarkdown` / `CodeDiffEditor` / `TerminalStream` | **Wrap + Feature-Gate** | `nsh_base::{TextView, DiffView, Terminal}`（分别对应 `highlight`/`math`/`editor`/`term` feature） | 对话级克制字号阶梯（H1–H3 仅 15/14/13.5px）、流式未闭合围栏防闪烁、内联 `EntityChip`/`SourceChip` 注入、Hunk 级 Accept/Reject 胶囊 |
| **品牌标识性微交互**：`LoadingState` / `ThinkingState` / `ApprovalCard` / `GlideMenu` / `AuiIcon` | **Native Build** | `nsh_core::{Canvas, AnimatedValue, LayoutTransition}` | 100% 保留 AUI 独有的像素矩阵波前、滚轮数字、高斯模糊 4 拍入场与 65 矢量 SVG 图标 |

---

## 3. Crate 目录结构与 Cargo Feature 裁剪设计

为避免只用基础按钮/表单的轻量应用被迫编译 `syntect`、`ropey`、`imara-diff`、`vte`、`ratex` 等重依赖，`crates/aui-nsh` 采用**按需裁剪 Feature 体系**：

### 3.1 `crates/aui-nsh/Cargo.toml` Feature 矩阵

| Feature | 默认开启 | 引入的 `nsh-base` 能力 | 解锁模块与组件 |
| --- | --- | --- | --- |
| `controls` | **是** | `nsh-base` 核心（无重依赖） | 全部 Layer 1 通用基础控件（24 个）与 `Toast` / `Dialog` / `CommandPalette` |
| `primitives` | **是** | 同上 | 全部 15 个核心 Agent 原语 + `SubagentTree` / `TokenBudgetMeter` / `PermissionPolicyCard` / `CitationInspector` / `MultimodalVoiceBar` |
| `workspace` | **是** | `nsh-base` 核心（`resizable`/`tree`/`dock`） | `AuiSplitPane`、`AuiFileTree`、`AuiArtifactViewer`、`AuiWorkspaceShell` |
| `markdown` | 否 | `nsh-base/highlight` (`syntect`) | `AuiMarkdown`（流式富文本 + 语法高亮代码块） |
| `math` | 否 | `markdown` + `nsh-base/math` (`ratex`) | `AuiMarkdown` 行内/块级 KaTeX 数学公式渲染 |
| `code-diff` | 否 | `nsh-base/editor` (`imara-diff`, `ropey`) | `AuiCodeDiffEditor`（Unified/Split 块级 Hunk 审阅） |
| `terminal` | 否 | `nsh-base/term` (`vte`) | `AuiTerminalStream`（真 ANSI/VT 实时终端流） |
| `fixtures` | 否 | 无 | 演示数据集（Ice Cream 60 供应商、示例对话/审批/Diff），供 Gallery/Harness/测试复用 |
| `full` | 否 | 以上全部 | 全功能一键开启（Gallery / IDE / Coding Agent 宿主直接用） |

### 3.2 模块布局规划

```text
crates/aui-nsh/
├── Cargo.toml
├── theme.json
└── src/
    ├── lib.rs                 # 统一 prelude + 清晰分层导出
    ├── generated/             # scripts/generate-tokens.py 单源产物（只读）
    │   ├── theme_gen.rs       # 内置 CoolSlate Light/Dark + 阴影 + 圆角 + 标签色
    │   ├── icons_gen.rs       # 65+ 矢量 SVG 路径（扩展至 ~90 个覆盖终端/文件树/表单）
    │   └── motion_gen.rs      # 弹簧、曲线、波前延迟、故事板节拍
    ├── foundation/            # Layer 0 & 1b 运行时基础
    │   ├── theme.rs           # AuiTheme(Light/Dark/Custom), AuiThemeHandle, use_aui_palette()
    │   ├── root.rs            # AuiRoot (Theme + Clock + ToastHost + DialogHost + Keymap)
    │   ├── clock.rs           # AuiClock (live / scaled / instant)
    │   ├── icons.rs           # AuiIcon 缓存绘制器 + 旋转箭头
    │   ├── motion.rs          # Press / FadeUp / PopIn / HomeReveal / Collapsible / Shimmer / Odometer
    │   ├── overlay.rs         # Popover / HoverCard / Modal Backdrop / Scrim
    │   └── behavior.rs        # GlideMenu / PinToBottomScroll / RovingList
    ├── controls/              # Layer 1 通用产品级控件（Track A，一组件一文件）
    │   ├── button.rs          # AuiButton / AuiIconButton / AuiButtonGroup
    │   ├── input.rs           # AuiTextInput / AuiTextarea / AuiSearchInput / AuiField
    │   ├── select.rs          # AuiSelect / AuiCombobox
    │   ├── choice.rs          # AuiCheckbox / AuiRadioGroup / AuiSwitch / AuiSegmentedControl
    │   ├── badge.rs           # AuiChip / AuiEntityChip / AuiValuePill / AuiTagPill / AuiStatusPill / AuiKbd
    │   ├── feedback.rs        # AuiProgressRing / AuiProgressBar / AuiEqualizer / AuiSkeleton / AuiDivider / AuiEmptyState
    │   ├── tabs.rs            # AuiTabs (Pill / Underline + 滑动指示条)
    │   ├── overlay_ui.rs      # AuiDialog / AuiSheet / AuiTooltip / AuiContextMenu
    │   ├── toast.rs           # AuiToastHost + use_aui_toast() 命令式通知队列
    │   ├── command.rs         # AuiCommandPalette (⌘K 全局命令面板)
    │   ├── split_pane.rs      # AuiSplitPane (基于 nsh_base::ResizablePanelGroup)
    │   ├── code_block.rs      # AuiCodeBlock
    │   └── theme_toggle.rs    # AuiThemeToggle
    ├── primitives/            # Layer 2 Agent 原生原语（现有 15 + 扩展 10）
    │   ├── ...                # 现有 15 个原语（数据受控 Builder 化）
    │   ├── rich_markdown.rs   # [feature = "markdown"]
    │   ├── terminal_stream.rs # [feature = "terminal"]
    │   ├── code_diff_editor.rs# [feature = "code-diff"]
    │   ├── file_tree.rs       # [feature = "workspace"]
    │   ├── artifact_viewer.rs # [feature = "workspace"]
    │   ├── subagent_tree.rs
    │   ├── permission_card.rs
    │   ├── citation_inspector.rs
    │   ├── token_budget.rs
    │   └── voice_bar.rs
    ├── shell/                 # Layer 3 桌面窗口与多窗格壳层助手
    │   ├── window.rs          # AuiWindow (封装 NSH v2 desktop::window + QuitMode + 居中)
    │   └── workspace.rs       # AuiWorkspaceShell (左侧栏 + 主舞台 + 右检视抽屉)
    ├── compat.rs              # v0.1 函数式 API 兼容转发层（平滑过渡，不破现有代码）
    └── fixtures/              # [feature = "fixtures"] 冰淇淋/通用测试样例数据
```

---

## 4. 公共 API 规范（Rust 工程契约）

这是确保库扩大到 40+ 组件后依然**一眼可读、零心智负担、向后兼容**的核心约定。

### 4.1 统一入口：`AuiRoot` 消除全树透传参数
应用只需在根部挂载一次 `AuiRoot`，即可向整个组件树注入 **主题（支持动态切换与自定义调色板）+ 时钟 + Toast 队列 + 全局快捷键**：

```rust
use aui_nsh::prelude::*;

#[component]
pub fn App() -> impl IntoElement {
    AuiWindow::new("main")
        .title("My Agent App")
        .size(1360.0, 860.0)
        .quit_on_last_window_closed()
        .content(|| {
            AuiRoot::new()
                .theme(AuiTheme::system()) // 支持 Light / Dark / System / Custom(AuiPalette)
                .clock(AuiClock::live())
                .toast_anchor(AuiToastAnchor::BottomRight)
                .child(my_workspace())
        })
}
```

内部任何后代组件都通过 Hook 读取状态，**不再接收 `dark: Signal<bool>` 参数**：
- `use_aui_theme() -> AuiThemeHandle`（含 `.palette()`, `.is_dark()`, `.set_mode(...)`, `.set_custom_palette(...)`）
- `use_aui_toast() -> AuiToastHandle`（含 `.info(...)`, `.success(...)`, `.warning(...)`, `.error(...)`, `.custom(AuiToastSpec)`）
- `use_aui_clock() -> AuiClock`

### 4.2 组件 Builder 六大铁律（Idiomatic NSH Rust API）

1. **结构体 Builder + `impl IntoElement`**：
   - 每个组件提供一个公开结构 `AuiXxx`（以及对应的 `aui_xxx()` 便捷构造器），实现 `IntoElement`。
   - 必填参数放在 `new(...)`，所有可选属性用链式方法配置（如 `.variant(...)`、`.size(...)`、`.disabled(...)`、`.icon(...)`）。
2. **响应式属性统一走 `IntoReactive<T>`**：
   - 支持直接传静态值、传 `Signal<T>` 或传派生闭包 `move || ...`，减少调用端样板代码：
     ```rust
     AuiButton::new("Apply changes")
         .variant(AuiButtonVariant::Accent)
         .icon(AuiIcon::Check)
         .disabled(move || selected_count.get() == 0)
         .loading(is_saving)
         .on_press(move || apply_edits())
     ```
3. **事件回调统一零手动 `Box::new`**：
   - 回调方法统一接受泛型 `impl Fn(...) + 'static`（内部转为 `Rc<dyn Fn(...)>` 或 `Callback`），彻底告别调用端写 `Some(Box::new(move |...| ...))`。
4. **受控 / 非受控双模式一致性**：
   - 有状态的交互组件（`AuiTextInput`、`AuiSelect`、`AuiCheckbox`、`AuiTabs`、`AuiDialog`、`AuiSheet`、`AuiCommandPalette`）统一支持：
     - **受控**：`.value(sig)` + `.on_change(f)`（或 `.open(sig)` + `.on_open_change(f)`）
     - **非受控**：`.default_value(...)`（内部自建 `signal`）
5. **槽位组合优先于属性爆炸**：
   - 卡片、弹窗、空状态、Artifact 头部等使用 `.header(...)` / `.footer(...)` / `.leading(...)` / `.trailing(...)` / `.child(...)` 槽位（接收 `impl IntoElement`），避免无限增加配置字段。
6. **SemVer 与可扩展安全**：
   - 所有公共配置枚举（`AuiButtonVariant`、`AuiSize`、`AuiTone`、`AuiIcon`、`AuiToastKind`）和结构体（`ApprovalQuestion`、`DiffRow`、`CommandAction`）一律标注 `#[non_exhaustive]`，或提供 `::new(...)` + 链式 builder。

### 4.3 统一语义枚举词汇表（全库共享，杜绝各组件自创命名）
- **尺寸 `AuiSize`**：`Xs | Sm | Md | Lg`（高度映射严格遵循 `24 / 28 / 32 / 36px`）
- **语义色 `AuiTone`**：`Neutral | Accent | Success | Warning | Danger`
- **圆角语义 `AuiRadius`**：`Micro(4) | Chip(6) | Control(8) | Card(10) | Window(14) | Modal(16) | Pill(9999)`
- **表面语义 `AuiSurface`**：`Page | Canvas | Surface | Inset | Field`

---

## 5. 新组件详细设计清单（Track A 通用控件 + Track B 扩展原语）

### 5.1 Track A · 通用产品控件（首批 14 个核心新控件）

| 组件 | 底层基础 | 核心 API 与视觉约束 | 键盘 / 无障碍 |
| --- | --- | --- | --- |
| **`AuiTextInput` / `AuiTextarea` / `AuiField`** | `nsh_core::input` | `sm(28)/md(32)/lg(36)`、`RADIUS_CONTROL(8)`、前缀/后缀图标、清除按钮、`invalid` 红边 + 下方 `11.5px danger` 错误提示；聚焦改容器描边（无外置 outline） | IME `isComposing` 安全、Label 关联、错误态 `alert` |
| **`AuiCheckbox` / `AuiRadioGroup`** | `nsh_base::{Checkbox, RadioGroup}` | 从 `RecordsTable`/`ApprovalCard` 抽离标准化：`18px`/`16px`、`RADIUS_CHIP`/`RADIUS_PILL`、支持 `Indeterminate` 半选、`0.96` 按压缩放 | `Space`/`Enter`、方向键移动选择、`role=checkbox/radiogroup` |
| **`AuiSelect` / `AuiCombobox`** | `nsh_base::{Select, Combobox}` | 触发器复用 `elevation.btn`；弹层用 `aui_popover_box` + `GlideMenu` 滑块 + 选中右勾；`Combobox` 内嵌顶部搜索框支持过滤 | `↑/↓/Enter/Escape` + Typeahead 首字母跳转 |
| **`AuiTabs`** | `nsh_base::Tabs` | 双变体：`Pill`（滑块胶囊，兼容 `SegmentedControl`）与 `Underline`（底部 `2px` 滑动指示条）；支持图标与计数徽标 | `←/→/Home/End` 切换、`role=tablist/tab/tabpanel` |
| **`AuiDialog`** | `nsh_core::overlay` + `backdrop_blur` | `44px` 顶栏 + 正文 + `cardFooter`（强制最多 1 实心主按钮）、`RADIUS_MODAL(16)`、`shadow_overlay`、`aui_pop_in` 入场 | 焦点锁定、`Escape` 关闭、点击遮罩可选关闭 |
| **`AuiSheet`（侧抽屉 / 底抽屉）** | `nsh_base::Sheet` | 支持 `Left / Right / Bottom` 滑入、`320–440px` 宽、`shadow_overlay` + 接触边 `1px line` | `Escape` 关闭、拖拽手势关闭 |
| **`AuiTooltip`** | `nsh_base::Tooltip` | 使用 `tooltip_bg/tooltip_fg/tooltip_border` 令牌 + `AuiKbd` 快捷键微标（如 `⌘K`）；350ms 延迟，同组连续悬停零延迟 | Focus 触发同步显示 |
| **`AuiToastHost` + `use_aui_toast()`** | `nsh_base::{ToastStack, ToastManager}` | Sonner 风格堆叠、悬停弹簧展开并暂停倒计时、支持撤销按钮（`action`）与 4 种 `AuiTone` | `Escape` 关闭、滑动消除、TUI 降级到状态栏 |
| **`AuiCommandPalette`（`⌘K`）** | `nsh_base::Command` | 居中模态弹层（`560px` 宽、`RADIUS_MODAL`）、分组标题、关键词模糊匹配、右侧 `AuiKbd` 快捷键徽标、虚拟化千级命令不卡顿 | 全局 `⌘K`/`Ctrl+K` 唤起、`↑/↓/PgUp/PgDn/Enter/Esc` |
| **`AuiSplitPane`** | `nsh_base::ResizablePanelGroup` | 水平/垂直可拖拽分栏、min/max 约束、持久化尺寸回调 `on_resize`；`1px` 细线手柄（命中热区 9px，悬停变 `accent`） | `adjustable` 语义、键盘微调 |
| **`AuiKbd` / `AuiDivider` / `AuiSkeleton` / `AuiEmptyState`** | `nsh_core` 原生 | `AuiKbd` 等宽按键胶囊；`AuiSkeleton` 1800ms 低对比微光；`AuiEmptyState` 居中矢量图标 + 标题 + 主次动作 | `reduced-motion` 自动静止 |

### 5.2 Track B · 新一代 Agent 扩展原语（首批 6 个高频 + 二期 4 个）

#### 首批高优先级（最直接赋能 Coding / Research / Desktop Agent 产品）
1. **`AuiMarkdown`**（`feature = "markdown"`，基于 `nsh_base::TextView`）
   - **克制排版覆盖**：严格锁定对话体字号（H1 `15px/600`、H2 `14px/600`、H3 `13.5px/500`、正文 `13.5px/1.6`、引用左 `2px line_strong`），绝不出现博客式巨大标题破坏对话节奏。
   - **流式防闪烁预处理**：内置轻量 `repair_streaming_markdown(raw)`，自动闭合未完成的 ` ``` ` 代码围栏与未闭合行内 `` ` `` / `**`，流式追加时零闪烁。
   - **代码块集成**：代码块自动套用 `AuiCodeBlock` 外框（语言标签 + Copy 按钮 + `syntect` 语法高亮）；支持 `math` feature 开启 KaTeX 公式。
2. **`AuiTerminalStream`**（`feature = "terminal"`，基于 `nsh_base::Terminal` + `vte`）
   - **解剖**：`aui_card_box` 卡片、`36px` 顶栏（`AuiIcon::Terminal` + 等宽命令 + 运行中 `AuiProgressRing` / 结束态 `AuiStatusPill("exit 0" | "exit N")` + `tabular-nums` 耗时 + 复制/折叠钮）+ `surface.inset` 终端区（限高默认 `240px`，支持 Pin-to-Bottom 与"跳到底部"浮钮）。
   - **主题色映射**：将 ANSI 16 色重映射至 `AuiPalette`（保证亮/暗主题下高对比且不刺眼）。
3. **`AuiFileTree`**（`feature = "workspace"`，基于 `nsh_base::Tree` + `GlideMenu`）
   - **解剖**：`28px` 行高、`12px/层` 缩进 + `1px line_soft` 细参考线、文件/文件夹矢量图标、Git/Agent 状态点（`Added/success`、`Modified/warning`、`Deleted/danger`、`Editing/shimmer`）。
4. **`AuiCodeDiffEditor`**（`feature = "code-diff"`，基于 `nsh_base::DiffView`）
   - **解剖**：支持 `Unified / Split` 切换（`AuiTabs(Pill)`）、文件头显示 `+add / -del` 统计胶囊、每个 Hunk 顶部挂 `Accept` / `Reject`（`AuiButton(Xs)`）、底部汇总回调 `on_apply_hunks(Vec<HunkId>)`。
5. **`AuiPermissionCard`**（特化安全审批卡，复用 `AuiCard` + `AuiStatusPill` + `AuiCodeBlock`）
   - **解剖**：顶部风险等级胶囊（`Low/Neutral`、`Medium/Warning`、`High/Danger`）+ 工具名 + 折叠结构化参数预览 + 底部三态动作（`Deny(Ghost)`、`Allow once(Secondary)`、`Always allow(Accent/Danger)`）。
6. **`AuiTokenBudgetMeter`**（上下文与成本微仪表）
   - **解剖**：`4px` 胶囊进度条（`<70% ink_3`、`70–90% warning`、`>90% danger`）+ `AuiTooltip` 展开输入/输出/缓存 Token 与估算成本（全 `tabular-nums`）。

#### 二期扩展（衔接多 Agent 与多模态）
7. **`AuiSubagentTree`**：多子代理树（垂直 `1px line` 轨道 + 角色徽章 + 实时步数/耗时/Token + 点击展开独立 `ToolChips`/`ThinkingState`）。
8. **`AuiArtifactViewer`**：`44px` 头部（版本下拉 `v1/v2` + `Preview/Source/Diff` 分段 + 复制/全屏/关闭）+ 内容区。
9. **`AuiCitationInspector`**：联动 `StreamingText` 的 `SourceChip`，展示高亮匹配句 + 3 格相关性柱 + 跳转原文档按钮。
10. **`AuiMultimodalVoiceBar`**：扩展 `PromptBar` 的图片附件缩略条 + 16 根声波振幅条 + 实时转写字幕。

---

## 6. 现有 15 个原语的受控化重构计划（解除 Demo 耦合）

| 原语 | v0.1 现状 | v1.0 生产改造点 |
| --- | --- | --- |
| `DiffTable` | 硬编码 3 条冰淇淋菜单变更 | 接收 `AuiDiffTable::new(title, rows: Vec<DiffRow>).on_apply(|selected_ids| ...)`；Ice Cream 样本迁入 `fixtures::menu_diff()` |
| `RecommendationCard` | 硬编码香草/开心果补货方案 | 接收 `AuiRecommendationCard::new(proposal).alternatives(vec![...]).on_accept(...).on_decline(...)` |
| `InsightCards` | 硬编码 3 页指标与折线数据 | 接收 `AuiInsightCards::new(pages: Vec<InsightPage>).on_follow_up(...)`（折线图支持任意双系列 `Vec<ChartSeries>`） |
| `SelectionActions` | 硬编码发布说明改写文案 | 接收 `AuiSelectionActions::new(source_text).actions(vec![RewriteAction...]).on_keep(...).on_discard(...)` |
| `RecordsTable` | 硬编码 60 条 `SUPPLIER_RECORDS` 与列结构 | 泛型化/Schema 化 `AuiRecordsTable`（传入 `columns: Vec<TableColumn>`、`rows: Signal<Vec<TableRow>>`、`views`、`on_enrich`）；保留 `fixtures::supplier_records()` |
| 其余 10 个原语 | 已有 Props，但仍需传 `dark` 与 `Box<dyn Fn>` | 移除 `dark` 参数、转 Fluent Builder、回调去 `Box::new`、所有内部表单元素复用 Track A 标准控件（`AuiCheckbox`/`AuiRadioGroup`/`AuiTextInput`） |

---

## 7. 扩展治理与质量门禁（让第 50 个组件也不走样）

1. **矢量图标扩展同步**：新增约 25 个通用产品图标至 [`tokens/icons.tokens.json`](../tokens/icons.tokens.json)（文件夹、展开/折叠树、命令 `⌘`、警告三角、信息圆圈、错误圆叉、过滤漏斗、下载、上传、锁定、剪切、全屏退出、分栏、拖拽点等），通过 `scripts/generate-tokens.py` 自动编译进 `icons_gen.rs`，**严禁手写 Unicode 符号**。
2. **Manifest 机器校验**：新建 `manifests/` 目录存放组件清单，新增 `scripts/validate-manifests.py` 校验 `schemas/component-manifest.schema.json` + 检查 `crates/aui-nsh` 中零裸写十六进制颜色/零禁止占位符。
3. **统一无头测试契约**：每个新增控件/原语必须附带至少 1 个 `nsh-testing::Headless` 测试（在 `AuiClock::instant()` 下验证渲染、点击、键盘导航、受控状态同步与暗色模式），确保整个 `crates/aui-nsh` 测试套件 `< 1s` 跑完。
4. **Gallery 同步收录**：每完成一个 Phase，立即在 [`examples/nsh`](../examples/nsh/src/lib.rs)（Component Gallery）新增对应的交互展台页，实现“设计 → 实现 → 无头测试 → 实机 Gallery 验收”闭环。

---

## 8. 分阶段落地路线图（Phased Implementation Roadmap）

| 阶段 | 核心交付物 | 验收标准 |
| --- | --- | --- |
| **Phase 1 · Foundation & API 底座重构** | `AuiRoot`、`AuiTheme`（支持自定义 `AuiPalette`）、`AuiWindow`、`AuiButton`/`AuiSwitch`/Pills Builder 化、`compat.rs` 兼容层、扩展 `Cargo.toml` features 与 ~25 个新矢量图标 | `examples/nsh` 与 `examples/nsh-harness` 零破坏编译通过；新增自定义主题切换测试通过 |
| **Phase 2 · Track A 核心通用控件（14 个）** | `AuiTextInput`、`AuiTextarea`、`AuiField`、`AuiCheckbox`、`AuiRadioGroup`、`AuiSelect`、`AuiCombobox`、`AuiTabs`、`AuiDialog`、`AuiSheet`、`AuiTooltip`、`AuiToastHost` + `use_aui_toast()`、`AuiCommandPalette`（`⌘K`）、`AuiSplitPane` + `AuiKbd`/`AuiSkeleton`/`AuiDivider`/`AuiEmptyState` | 全部基于 `nsh-base` Headless 引擎 + AUI 皮肤；无头测试覆盖键盘/弹层/受控回传；Gallery 新增 Controls 展台实机验收 |
| **Phase 3 · 现有 15 原语受控化与 `fixtures` 剥离** | 解耦 `DiffTable`、`RecommendationCard`、`InsightCards`、`SelectionActions`、`RecordsTable` 的硬编码数据，统一 15 原语 Builder API 并复用 Phase 2 基础控件 | `crates/aui-nsh` 默认特性下不含任何冰淇淋文案；`examples/nsh-harness` 切至受控新 API 且 6/6 测试全绿 |
| **Phase 4 · Track B 新一代 Agent 原语（首批 6 个）** | `AuiMarkdown`（`markdown`/`math`）、`AuiTerminalStream`（`terminal`）、`AuiFileTree`（`workspace`）、`AuiCodeDiffEditor`（`code-diff`）、`AuiPermissionCard`、`AuiTokenBudgetMeter` | 各 Cargo feature 独立编译矩阵通过；Gallery 覆盖全量 35+ 控件与原语并实机启动验收 |
| **Phase 5 · 二期原语与治理门禁** | `AuiSubagentTree`、`AuiArtifactViewer`、`AuiCitationInspector`、`AuiMultimodalVoiceBar` + `manifests/` + `scripts/validate-manifests.py` | 全库 Manifest 校验通过、CI 一键校验全绿 |
