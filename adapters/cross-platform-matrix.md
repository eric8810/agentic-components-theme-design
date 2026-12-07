# 跨平台渲染能力矩阵与降级总览（Cross-Platform Matrix）

本总览对照 **Web (Vue 3 / CSS)**、**Go (MyGo Native GPU)**、**Rust (GPUI / gpui-component)** 与 **Rust NSH 多端后端（GPUI Desktop / Mobile / Web / TUI）** 的底层图形能力，确保各端在不牺牲系统一致性的前提下做出确定、优雅的工程降级。

---

## 1. 基础视觉与物理能力对照表

| 设计维度 | Web / Vue 3 (CSS / Tailwind v4) | Go · MyGo (`egoist/mygo` GPU) | Rust · GPUI (`gpui-kit` / `gpui-component`) | Rust · NSH TUI (Character Cells) |
| --- | --- | --- | --- | --- |
| **原生色彩空间** | 原生 `oklch()` + `color-mix()` | 原生支持 `ui.Oklch(l, c, h)` 及 sRGB/P3 | 原生 `Hsla` / `Rgba`（消费 `$extensions.aui.hsla`） | TrueColor ANSI 24-bit RGB（消费 `srgbHex`）或 256 色回退 |
| **表面层级区分** | 背景色 + 实色 1px 边 + 多层柔影 | 背景色 + 1px 描边 + 1~2 层 GPU 阴影 | `bg(theme.surface)` + `border_1()` + `Vec<BoxShadow>` | 背景色差 + Unicode 细线框 `┌─┐│└─┘`（圆角 `╭─╮╰─╯`） |
| **阴影栈还原** | 完整 5~6 层 `shadow-plugin` 平滑叠层 | 使用 `shadows.tokens.json` 的 `nativeFallback`（1~2 层） | `BoxShadow` 数组（推荐用 `nativeFallback` 1~2 层降 GPU 过绘） | 无阴影；改用边框线型（细线 `─` vs 粗/双线 `━`）区分浮层 |
| **深色高光外环** | `0 0 0 1px oklch(1 0 0 / 0.11..0.15)` | 1px 白色低 alpha 描边（`alpha: 0.11..0.15`） | `border_color(hsla(0., 0., 1., 0.11..0.15))` | 边框前景色提亮至 `border.strong` |
| **动态标签混色** | CSS `color-mix(in srgb, ...)` | 封装 `MixSRGB(base, weight, surface)` 辅助函数 | `base.blend(...)` 或线性 sRGB/HSLA 插值函数 | 文本前景色取基色，背景保持默认或微弱反色 |
| **布局引擎** | CSS Flexbox + CSS Grid | 声明式立即模式 `ui.Column` / `ui.Row` / `ui.Box` | Taffy Flexbox + Grid（`Styled` 链式 API） | 约束矩形切分（Constraint Layout） |
| **排版与数字** | Inter (`cv11`,`ss01`) + JetBrains Mono + `tabular-nums` | 系统/打包字体 + 等宽字形度量 | `cosmic-text`/`swash` 排版 + OpenType 特性 | 终端等宽栅格（天然等宽数字） |
| **平滑折叠展开** | `grid-template-rows: 0fr ↔ 1fr`（`300–400ms`） | 每帧高度插值 + `Clip` 裁切容器 | 动画状态驱动高度插值 + `overflow_hidden()` | 即时展开/收起，用 `▸` / `▾` 提示状态 |
| **GlideMenu 滑块** | 共享绝对定位 `<span>` + `top/height 220ms` | 父容器维护 `animY/animH/animA` 先画底层圆角矩形 | 缓存子项 `Bounds<Pixels>` 并插值绘制背景滑块 | 禁用滑行；当前选中/焦点行整行反色高亮 |
| **文本扫光 Shimmer** | `background-clip: text` 线性渐变位移动画 | 文字渐变 Shader 或降级为 `ink-3 ↔ ink` 呼吸脉冲 | 自定义文字渲染或降级为 `opacity / lightness` 脉冲 | 静态高亮或周期性切换亮度（dim ↔ normal） |
| **流式尾迹 StreamText** | 末尾 6 字符 `filter: blur(1.6px)` + `mask-image` | 末尾 6 字符逐字 alpha 衰减（`0.95→0.20`）+ 实心光标 | 末尾 6 字符 `TextRun` 逐字降低 alpha + 实心光标 | 直接流式追加字符 + 末尾块状光标 `▍` |
| **庆祝 Shader (`glimm`)** | WebGL Canvas 一次性扫光 | 省略或降级为 `300ms` 边框高光脉冲 | 省略或降级为 `300ms` 边框/背景极轻渐变扫光 | 省略 |
| **Portals / 浮层** | Vue `<Teleport to="body">` | 顶层 Overlay Layer / 独立无边框 Popup 窗口 | GPUI `deferred(...)` / `Anchored` 浮层队列 | 居中模态字符框覆盖渲染 |
| **主题原子切换** | `.theme-switching` 冻结过渡 + 双 `rAF` 恢复 | 直接 `c.SetTheme(next)` 单帧重绘（天然无过渡闪烁） | `cx.set_global(Theme)` + `cx.refresh_windows()` 单帧重绘 | 全屏缓冲区单帧重绘 |

---

## 2. 全部组件跨平台支持分级矩阵

等级说明：`Full`（全量还原）· `Adapted`（原生等效适配）· `Simplified`（受介质约束简化）· `Unsupported`（不适用，提供文案/外链替代）。

| 层级 | 组件 | Web / Vue | Go · MyGo | Rust · GPUI | NSH Mobile | NSH TUI |
| --- | --- | --- | --- | --- | --- | --- |
| Atom | `Button`, `Chip`, `EntityChip`, `ValuePill`, `StatusPill`, `TextRow` | Full | Full | Full | Full | Simplified |
| Atom | `Switch`, `SegmentedControl`, `ProgressRing` | Full | Full | Full | Full | Simplified |
| Atom | `Shimmer`, `StreamText` | Full | Adapted | Adapted | Adapted | Simplified |
| Behavior | `GlideMenu` | Full | Full | Full | Simplified *(触控无 hover)* | Simplified |
| Primitive | `LoadingState` (Drive / Dots / Orbit) | Full | Full | Full | Full | Simplified *(Braille)* |
| Primitive | `ThinkingState` | Full | Full | Full | Full | Simplified *(缩进树)* |
| Primitive | `StreamingText` | Full | Adapted | Adapted | Full | Simplified |
| Primitive | `ApprovalCard` | Full | Full | Full | Full | Simplified *(数字键选择)* |
| Primitive | `RecommendationCard` | Full | Full | Full | Full | Simplified |
| Primitive | `SelectionActions` | Full | Adapted | Adapted | Adapted *(长按弹条)* | Simplified *(底栏动作)* |
| Primitive | `ToolChips` | Full | Adapted *(点开 Diff)* | Adapted | Adapted | Simplified |
| Primitive | `TaskRows` | Full | Full | Full | Full | Simplified |
| Primitive | `CodeBlock` (Code & Diff) | Full | Adapted *(实色红边)* | Full | Full | Full *(原生强项)* |
| Primitive | `AgentScreen` | Full | Adapted *(帧纹理)* | Adapted *(帧纹理)* | Adapted | Unsupported *(输出链接)* |
| Primitive | `Flowchart` | Full | Adapted *(原生 Canvas)* | Adapted *(原生 Canvas)* | Simplified *(只读/列表)* | Simplified *(文本 DAG)* |
| Primitive | `PromptBar`, `ChatComposer`, `SearchList` | Full | Adapted *(无 WebGL)* | Adapted *(无 WebGL)* | Full | Simplified |
| Primitive | `SidebarNav` | Full | Full | Full | Adapted *(抽屉 Sheet)* | Simplified *(快捷键开关)* |
| Primitive | `ContextCards`, `DiffTable`, `FilterTable` | Full | Full | Full | Adapted *(横滑表)* | Simplified |
| Primitive | `RecordsTable` | Full | Adapted *(虚拟滚动)* | Full *(虚拟表)* | Simplified *(卡片视图)* | Simplified |
| Primitive | `InsightCards`, `FineTuneCard` | Full | Adapted *(矢量折线/拖拽)* | Adapted | Adapted *(滑块替代 Scrub)* | Simplified |
| Harness | `AgentHarness` (4 Modes) | Full | Full | Full | Adapted *(单栏+BottomSheet)* | Simplified *(分屏/切焦)* |

---

## 3. 令牌编译与单源驱动建议（Single Source of Truth）

各端适配仓库建议直接将本仓库的 `tokens/*.tokens.json` 作为唯一数据源，通过极简脚本在构建期生成对应语言的强类型常量，避免人工抄写颜色值漂移：

- **Web / Vue**：生成 `aui-tokens.css`（`:root` / `.dark` / `@theme inline`）+ `tokens.ts`。
- **Go / MyGo**：生成 `theme/tokens_gen.go`（`Theme` 结构体，直接输出 `ui.Oklch(...)` 与 `ShadowSpec`）。
- **Rust / GPUI & NSH**：生成 `src/theme/tokens_gen.rs`（`ThemePalette` 结构体，直接输出 `hsla(h, s, l, a)`、`Pixels`、`BoxShadow`）。
