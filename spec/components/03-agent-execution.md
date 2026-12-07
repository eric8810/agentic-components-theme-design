# 组件规范 03 · Agent 执行、代码与自动化原语（Agent Execution）

本文件规范 5 个呈现 Agent 行动、任务进展、代码产物、远程屏幕与工作流编排的原语：`ToolChips`、`TaskRows`、`CodeBlock`、`AgentScreen`、`Flowchart`。

---

## 1. `ToolChips`（紧凑工具调用行与文件 Diff 芯片）

- **ID / Layer / Protocol**：`tool-chips` · `primitive` · `ContentBlock(kind="tool-run")`
- **解剖**（最大宽 `320px`）：
  1. `runHeader`：折叠切换按钮（`12.5px ink.secondary`，`radius.control`，`hover: hoverStrong`），含旋转箭头（展开 `0°`，收起 `-90°`）+ 等宽计数摘要（如 `4 tool calls, 2 messages`）。
  2. `toolRows`：单行高 `28px`，`radius.control`，`gap: 8px`，`hover: hoverStrong`：
     - 左侧 `16×16px` 图标位：**静息显示工具语义图标（`think/write/run/read`），悬停或展开时淡出并原地替换为展开箭头**（极高的空间利用与直觉反馈）。
     - 动作动词（`12.5px` 字重 `500` `ink.primary`）+ 弹性芯片（高 `22px`，`radius.chip`，`bg: surface.field`，`elevation.hairline`，`11.5px`，可选等宽字体）。
     - 展开明细区：左侧 `1px border.default` 引导竖线 + 多行输出（`11.5px leading-[1.6]`，新增行 `semantic.success`，普通行 `ink.secondary`）。
  3. `diffChipsBar`（顶部 `1px border.default` 分隔）：水平换行的一组文件芯片（高 `28px`，`radius.chip`，`bg: surface.surface`，`elevation.btn`，`11.5px mono`），显示 `filename` + 绿色 `+add` + 红色 `−del`，末尾可附 `+N more` 链接。
  4. `diffPreviewPopover`（Portaled `zIndex.portalOverlay`）：悬停或聚焦任意文件芯片时弹出 `288px` 宽浮窗（`radius.card`，`bg: surface.surface`，`elevation.overlay`，自动检测底部空间不足时向上翻转，`pop-in 160ms outStrong`），展示文件名、统计与带底色（`successTint`/`dangerTint`）的紧凑 Diff 行。
- **跨端降级**：触控端与原生无悬停预览需求时，改为**点击文件芯片打开内联抽屉或右侧代码预览**；TUI 直接内联展开。

---

## 2. `TaskRows`（实时任务进度行）

- **ID / Layer / Protocol**：`task-rows` · `primitive` · `#/$defs/TaskItem`
- **两种外观变体（Variants）**：
  - `Capsules`（默认）：独立浮卡列表（`gap: 8px`），每张卡片 `bg: surface.surface`、`elevation.card`，**折叠态圆角 `22px`（胶囊感），展开态平滑过渡为 `14px`（`radius.window`，`300ms`）**。
  - `List`：合并入单一 `radius.card` `elevation.card` 容器，行间以 `1px border.default` 分隔，圆角为 `0`（适合右侧窄栏停靠）。
- **单行解剖**（头部高 `44px`，`px: 10px`，`gap: 10px`，悬停切至 `surface.inset`）：
  1. `statusBadge`（`24×24px` 占位）：
     - `pending`：静态灰环 + 居中步数序号（`10.5px` 字重 `600` `tabular-nums`）。
     - `running`：`24px` 旋转环（`1100ms linear ∞`，28% 弧长 `ink.tertiary`）+ 居中序号。
     - `failed`：`22px` 实心红圆 + 白色叉号（`pop-in 300ms`）。
     - `completed`：`22px` 实心绿圆 + 白色对勾（`pop-in 300ms`）。
  2. `label`（主标题 `13px` 字重 `500` `ink.primary`，单行截断）+ `metric`（`12.5px ink.secondary tabular-nums`）。
  3. `statusPill`：高 `22px` 胶囊，`completed` 为绿底绿字；`failed` 为红底红字并附带旋转重试图标（`1200ms linear ∞`）；`running` / `pending` 不占 Pill 保持清爽。
  4. `chevron`：`15px` 展开箭头（展开旋转 `180°`）。
- **展开子明细**：采用与 `ThinkingState` 一致的网格语法 `grid-cols-[24px_1fr]`——左侧在状态徽标正下方对齐 `1px border.default` 引导竖线，右侧列出 `{ label, meta(mono) }` 子项（错峰 `100ms fade-up`）。

---

## 3. `CodeBlock`（代码清单与统一 Diff 面板）

- **ID / Layer / Protocol**：`code-block` · `primitive` · `#/$defs/CodeArtifact`
- **容器**：`radius.card`，`bg: surface.surface`，`elevation.card`，头部高 `44px`（`px: 16px`，下 `1px border.default`），正文区 `py: 12px`、`typography.code (12.5px mono, line-height 1.65)`，自动换行。
- **变体一：`Code`（带行号代码清单）**：
  - 头部：左 `15px` 代码文件图标 + 等宽文件名；右 `Copy` 按钮（高 `24px`，`radius.chip`，复制成功后切为 `semantic.success` + 对勾 + `Copied`，`1500ms` 后复原）。
  - 正文：左侧 `20px` 宽行号槽（`11px ink.tertiary`）+ 紧贴槽右缘的 `1px border.default` 连续竖线 + 轻量语法着色。
- **变体二：`Diff`（统一差异视图）**：
  - 头部：右侧替换为等宽统计 `+added`（`semantic.success`）与 `-removed`（`semantic.danger`）。
  - 正文每行特征：
    - `add` 行：整行背景 `semantic.successTint`，最左边缘 **`3px` 实心绿色竖条**，行号绿色。
    - `del` 行：整行背景 `semantic.dangerTint`，最左边缘 **`3px` 红色斜纹（`45deg` 1.5px 间隔斜线）**，行号红色（单列行号槽保留旧行号，新增与上下文显示新行号）。
    - **词级（Piece-level）高亮**：行内具体改动片段施加 `radius: 3px`、`px: 2px`、背景 `mix(green|red, 18%, transparent)`，多行折行时保持 `box-decoration-break: clone`。
- **克制语法着色规范（Token-Driven Highlight）**：
  - 不引入彩虹式 12 色主题，仅用 3 个核心令牌：`关键字/控制流 → accent.ink`，`字符串/数字 → semantic.warning`，`函数调用 → ink.primary (weight 500)`，其余标点与标识符使用 `ink.secondary`。
- **跨端降级**：MyGo / GPUI 无斜纹渐变时，删除行左侧 `3px` 竖条降级为实心 `semantic.danger`；大文件代码接入虚拟滚动与 Tree-sitter/Syntect 映射至同套 3 色语义表。

---

## 4. `AgentScreen`（实时 Agent 屏幕查看器）

- **ID / Layer / Protocol**：`agent-screen` · `primitive` · `#/$defs/AgentScreenSession`
- **依赖**：`Button`
- **解剖与双态布局**：
  1. **静息缩略卡片**（最大宽 `340px`，比例 `2964/1856 ≈ 1.60`，`radius.window (14px)`，`bg: surface.inset`，`elevation.card`，悬停抬升至 `elevation.raised`）：
     - `Loading` 变体：纯黑画布居中 `26px` 白色旋转环 + `Connecting to agent's screen`（`12.5px white/70%`）。
     - `Working` 变体：展示实时视频/图像流（无源时渲染模拟窗口占位）+ 装饰光标；悬停卡片时叠加 `rgba(17,19,24,0.18)` 轻遮罩并浮现居中 `Button(accent, sm)` `Open`。
     - 卡片下方 `mt: 10px` 标题：`{agentName}'s screen`（`13px` 字重 `500`）。
  2. **全屏模态查看器**（Portaled `zIndex.modal (100)`，背景 `overlay.scrim`）：
     - 外框：`radius.modal (16px)`，`bg: surface.surface`，`elevation.overlay`，`p: 8px, pt: 0`。
     - 标题栏（高 `44px`）：左 Agent 名称 + 录制中红色呼吸胶囊（`bg: dangerTint`，`8px` 呼吸红点 `records-pulse` + `MM:SS` 等宽计时）；右 `Teach a task`（`Button(secondary, sm)`，录制态切为红底白块 `End` 胶囊）+ 收起图标钮。
     - 画面视口：`radius.control (8px)`，最大宽 `min(960px, 90vw)`、最大高 `calc(100vh - 150px)` 完整等比 `object-contain` 展示，指针进入视口隐藏系统光标并渲染自定义代理光标。
- **关键状态规则**：录制状态与计时器存活于卡片宿主状态中，**收起全屏查看器后录制仍持续运行**；打开全屏时锁定页面滚动并支持 `Escape` 收起。
- **跨端降级**：MyGo / GPUI 通过纹理贴图帧更新渲染视频/截图流，全屏展开使用独立模态浮层或子窗口；TUI 标记为 `unsupported`，输出会话状态文本与外部浏览器查看链接。

---

## 5. `Flowchart`（工作流节点画布）

- **ID / Layer**：`flowchart` · `primitive`
- **用途**：在点阵画布上展示并微调 Agent 触发器与条件分支工作流。
- **解剖**：
  1. `canvas`：`radius.card`，`bg: surface.page`，`elevation.hairline`，背景铺设 `22×22px` 点阵（`1px` 圆点 `border.strong`）。
  2. `connectors`：SVG/矢量三次贝塞尔曲线层（`strokeWidth: 1.25px`），静息色 `border.strong`，任一端点节点被选中时亮起为 `accent.default`（`150ms`）。控制点张力 $k = \text{clamp}(|y_2 - y_1| \times 0.55,\ 24,\ 84)$。
  3. `nodeStack`：每个节点由上方 `kindBadge`（高 `24px`，`radius.chip`，按 `workflowNode` 基色动态混色 `14% fill / 80% ink`）+ 下方 `nodeCard`（`radius.node (18px)`，`bg: surface.surface`，`elevation.card`，悬停 `elevation.raised`，选中 `1.5px accent.default` 环）构成。
  4. `conditionBody`：支持内联变量芯片（`SourceChip`：`elevation.btn`）与下拉选择芯片（`SelectChip`：`bg: surface.field`，弹出与 `PromptBar` 一致的 `GlideMenu` 风格菜单）。
- **交互**：节点支持指针拖拽（移动阈值 `3px` 区分点击选中与拖拽，并约束在画布边界内留 `8px` 边距，连线实时重算）；内部带 `[data-ui]` 标记的芯片拦截拖拽以便交互。
- **跨端降级**：MyGo / GPUI 在自定义 Canvas 绘制点阵与三次贝塞尔曲线；TUI 降级为缩进文本 DAG 列表。
