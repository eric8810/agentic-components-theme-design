# 05 · 可扩展元规范：如何衍生新组件与新主题（Extensibility Meta-Spec）

本文件解决最核心的工程问题：**当未来需要从这套标准衍生出第 23、30、50 个新组件，或者接入新品牌主题、新渲染引擎时，如何保证人类工程师与 AI Coding Agent 产出的新资产不会发生“风格漂移（Aesthetic Drift）”？**

---

## 1. 新组件准入决策树（Layer Placement Decision Tree）

在编写任何新组件前，先通过以下决策树确定它的层级归属与边界：

```mermaid
flowchart TD
  Q1{"是否不包含任何 AI/业务语义，<br/>可放进任意非 AI 应用？"}
  Q1 -->|是| Q2{"是视觉不可分控件，<br/>还是纯交互/布局行为？"}
  Q2 -->|视觉控件| A["Layer 1: Atom<br/>(例: Badge, Input, Tooltip)"]
  Q2 -->|纯交互行为| B["Layer 1b: Behavior<br/>(例: GlideMenu, PinToBottom)"]
  Q1 -->|否| Q3{"它是一个独立消息块/检视卡片，<br/>还是统筹多窗格的应用壳层？"}
  Q3 -->|独立块/卡片| P["Layer 2: Agent Primitive<br/>(例: TerminalStream, SubagentTree)"]
  Q3 -->|多窗格协调| H["Layer 3: Harness Pattern<br/>(例: MultiAgentSplitHarness)"]
```

### 扩展黄金四问（Design Gate）
1. **能否由现有原子拼装？** 按钮必须复用 `Button`，行内代码必须复用 `Chip`，实体引用必须复用 `EntityChip`，状态标签必须复用 `StatusPill`，菜单悬停必须复用 `GlideMenu`。禁止在 Primitive 内部重写一套私有的 Button 或 Menu。
2. **表面阶梯是否合法？**
   - 坐落在 `page` 上 → 使用 `surface.surface` + `elevation.card` + `radius.card (10px)`。
   - 坐落在 `surface` 卡片内部凹槽 → 使用 `surface.inset` 或 `surface.field` + `elevation.hairline` + 同心内圆角 `R_inner = R_outer - inset`。
   - 脱离文档流悬浮在最上层 → 使用 `surface.surface` + `elevation.overlay` + `zIndex.portalOverlay (50)`。
3. **色彩是否克制？** 是否遵守“每个局部表面最多一个实心主动作按钮”？除了状态圆点、轻量 Pill、焦点环和 Diff 边条之外，是否保持 90% 以上面积为冷灰蓝中性色？
4. **跨端是否可表达？** 该组件在剥离 CSS `filter: blur`、多层 `box-shadow` 与 WebGL Shader 后，核心信息层级和交互闭环在 MyGo / GPUI / NSH 上是否依然成立？

---

## 2. 新组件设计规范清单（Conformance Checklist）

任何新组件进入标准库前，必须逐项通过以下 12 条硬性检查：

- [ ] **Manifest 完备**：编写了可通过 [`schemas/component-manifest.schema.json`](../schemas/component-manifest.schema.json) 校验的 JSON 清单。
- [ ] **零硬编码样式**：所有颜色、圆角、阴影、间距、字号、缓动曲线均引用 `tokens/*.tokens.json` 中的语义路径。
- [ ] **禁止双边线**：已应用 `elevation.{btn,card,raised,overlay}` 的容器不得同时再加 `border: 1px solid border.default`。
- [ ] **同心圆角校验**：容器内边距与内部子项圆角满足 $R_{\text{inner}} \le \max(0, R_{\text{outer}} - \text{inset})$。
- [ ] **光学内边距对齐**：卡片正文、标题栏、页脚优先复用 `opticalPadding.{cardPad, cardBar, cardFooter}`。
- [ ] **等宽数字校验**：所有数字、百分比、行数、计时器、金额均启用 `tabular-nums`。
- [ ] **单点主动作校验**：同一卡片/工具栏内实心主按钮数 $\le 1$。
- [ ] **协议绑定校验**：若为 Agent 原语，已在 `schemas/agent-protocol.schema.json` 中定义其 `ContentBlock` / `StreamEvent` / `UserIntent` 结构，且支持受控外部数据驱动（无写死 Demo 定时器）。
- [ ] **暗色高光环校验**：深色模式下悬浮面使用低透明度白环（`10%–15%`）而非纯黑边框。
- [ ] **全键盘与 IME 安全**：支持 `Tab`/`Enter`/`Space`/`Escape`/方向键；任何输入框发送逻辑必须忽略 IME `isComposing`。
- [ ] **`reduced-motion` 降级**：关闭动画后，真实状态（加载文案、计时器、展开内容）仍完整可读。
- [ ] **跨端矩阵声明**：明确标出 `web`、`gpuNative`（MyGo / GPUI）、`tui`（NSH TUI）三档能力级别与具体降级策略。

---

## 3. 组件声明清单范例（Example Manifest）

下方以蓝图中的新组件 `TerminalStream` 为例，展示符合 `component-manifest.schema.json` 的标准宣言，任何 AI Agent 或团队成员新增组件时均可按此结构起草 RFC：

```json
{
  "id": "terminal-stream",
  "name": "TerminalStream",
  "layer": "primitive",
  "category": "agent-execution",
  "status": "blueprint",
  "summary": "Collapsible real-time command execution console with exit status pill, elapsed timer, and pin-to-bottom ANSI output.",
  "dependencies": ["status-pill", "button"],
  "anatomy": [
    { "part": "root", "role": "Outer framed card", "surface": "color.surface.surface", "radius": "radius.card", "elevation": "elevation.card" },
    { "part": "header", "role": "Command bar with toggle, mono command, status pill, and copy button", "surface": "color.surface.surface" },
    { "part": "viewport", "role": "Scrollable mono output well", "surface": "color.surface.inset", "radius": "radius.control" },
    { "part": "footer", "role": "Optional jump-to-bottom pill when user scrolls up", "optional": true }
  ],
  "variants": {
    "density": ["compact", "expanded"]
  },
  "tokens": {
    "surfaces": ["color.surface.surface", "color.surface.inset", "color.surface.hover"],
    "inks": ["color.ink.primary", "color.ink.secondary", "color.ink.tertiary", "color.semantic.success", "color.semantic.danger"],
    "borders": ["color.border.default"],
    "radii": ["radius.card", "radius.control", "radius.chip", "radius.pill"],
    "elevations": ["elevation.card", "elevation.hairline"],
    "typography": ["typography.scale.code", "typography.scale.codeChip"],
    "motion": ["motion.duration.expand", "motion.easing.outStrong"],
    "icons": ["terminal", "chevron-down", "copy", "check"]
  },
  "states": [
    { "name": "running", "triggers": ["command.started"], "visualDiff": "SpinnerRing active + live elapsed timer + pin-to-bottom stream", "transitionsTo": ["completed", "failed"] },
    { "name": "completed", "triggers": ["command.exited(0)"], "visualDiff": "StatusPill(green, 'exit 0') + frozen elapsed timer", "transitionsTo": ["collapsed"] },
    { "name": "failed", "triggers": ["command.exited(!=0)"], "visualDiff": "StatusPill(red, 'exit N') + stderr tinted lines", "transitionsTo": ["running", "collapsed"] }
  ],
  "accessibility": {
    "role": "region",
    "liveRegion": "polite",
    "keyboard": [
      { "key": "Enter / Space", "action": "Toggle output collapse on header" },
      { "key": "c", "action": "Copy full output when header focused" }
    ],
    "reducedMotion": "Disable expand transition and spinner rotation; keep live text and timer"
  },
  "platformMatrix": {
    "web": { "tier": "full", "degradation": "None" },
    "gpuNative": { "tier": "full", "degradation": "Virtualize lines beyond 500 rows; use 2-layer card shadow" },
    "tui": { "tier": "simplified", "degradation": "Box-drawn border with fold toggle and native ANSI passthrough" }
  }
}
```

---

## 4. 新主题扩展指南（Theme Authoring Workflow）

派生新主题（如企业品牌主题、暖色护眼主题、高对比无障碍主题）的标准步骤：

1. **复制模板**：基于 [`tokens/theme.light.tokens.json`](../tokens/theme.light.tokens.json) 或 [`tokens/theme.dark.tokens.json`](../tokens/theme.dark.tokens.json) 创建 `theme.<name>.tokens.json`，更新 `meta.{id, name, appearance, extends}`。
2. **微调中性色相或强调色**：
   - 改变整体氛围时，平移中性色 OKLCH 色相 `H`（冷灰蓝 `248°–275°` → 暖灰纸 `75°–90°` → 苔藓灰 `140°–160°`），**保持彩度 `C ≤ 0.012`**，切勿让中性背景过分抢色。
   - 替换品牌强调色时，同步校准 `accent.default`、`accent.ink`（确保文本对比度 ≥ 4.5:1）与 `accent.tint`（浅色高明度 `L ≈ 0.96, C ≈ 0.02`；深色 `14%–16%` alpha）。
3. **补全多色空间扩展字段**：运行转换脚本将每个 OKLCH 值精确计算并写入 `$extensions.aui.{srgbHex, alpha, hsla, oklch}`。
4. **Schema 与对比度校验**：使用 `schemas/theme.schema.json` 验证结构完整性，并验证 Light/Dark 表面阶梯单调性及 WCAG 对比度底线。

---

## 5. 给 AI Coding Agent 的标准扩展指令模板

当你希望让 AI 在 Vue、MyGo 或 GPUI/NSH 仓库中新增一个符合本标准的组件时，可直接向它提供以下上下文契约：

1. 读取 `tokens/core.tokens.json`、`tokens/theme.{light,dark}.tokens.json`、`tokens/shadows.tokens.json`。
2. 读取 `spec/01-design-philosophy.md` 与 `spec/05-extensibility-meta-spec.md`。
3. 读取目标平台适配器指南（`adapters/vue-web.md` / `adapters/go-mygo.md` / `adapters/rust-gpui-nsh.md`）。
4. 要求 AI 先产出符合 `schemas/component-manifest.schema.json` 的清单并完成 12 条准入自检，再编写对应目标语言代码。
