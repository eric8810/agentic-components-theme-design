# 组件规范 02 · Agent 对话与人机协同原语（Agent Conversation & HITL）

本文件规范 6 个直接出现在对话主轴上的高频 AI 原语：`LoadingState`、`ThinkingState`、`StreamingText`、`ApprovalCard`、`RecommendationCard`、`SelectionActions`。

---

## 1. `LoadingState`（像素网格加载态）

- **ID / Layer / Protocol**：`loading-state` · `primitive` · `turn.status`
- **解剖**：水平单行（`gap: 10px`），三段式：
  1. `pixelGrid`：3×3 网格，每格 `4×4px`，间距 `1.5px`，填充 `ink.primary`。
  2. `label`：`13px` 字重 `500`，应用 `shimmer-text`（`1400ms linear ∞`）。
  3. `elapsed`：`12px` 等宽体 `ink.tertiary` `tabular-nums`，每 `100ms` 刷新（`<60s` 显示 `4.2s`，`≥60s` 显示 `1m 12.4s`）。
- **变体（Variants）**：
  - `Drive`（默认）：方格 `radius: 1px`，V 形波前向右推进，单元延迟 `(col + |row - 1|) * 90ms`，周期 `650ms`（周期短于总扫掠，始终呈现双波前）。
  - `Dots`：同 `Drive` 波前，圆点 `radius.pill`。
  - `Orbit`：方格，绕外圈 8 格顺时针巡航 `[0,1,2,5,8,7,6,3]`，延迟 `k * 110ms`，中心格静默 `opacity: 0.07`，周期 `950ms`。
  - `Media` *(由原 `Surfer` 抽象泛化)*：在状态行下方 `mt: 8px` 挂载一个 `224px` 宽 `16:9` 圆角 `10px` `elevation.overlay` 媒体陪伴卡片（带加载失败降级占位）。
- **无障碍与降级**：`role="status"`；`reduced-motion` 下网格定格 `opacity: 0.15`，计时器继续运行；TUI 降级为 Braille 旋转符 + 静态文案 + 计时。

---

## 2. `ThinkingState`（可展开思考/工具轨迹）

- **ID / Layer / Protocol**：`thinking-state` · `primitive` · `#/$defs/ThinkingTrace`
- **解剖**：最大宽 `380px` 纵向结构：
  1. `headerButton`：紧凑点击区（`radius.control`，`hover: hoverStrong`），含左图标（`16px`，`working` 时 `ink.secondary`，`settled` 时 `ink.tertiary`，默认 `sparkle`）+ 状态标题（`working` 时扫光 `activeLabel`，`settled` 时淡入 `doneLabel`）+ 右侧 `14px` 折叠箭头（展开旋转 `180°`，`300ms`）。
  2. `traceContainer`：平滑高度折叠容器（`400ms outStrong`），左侧 `ml: 5px, pl: 16px` 伴随一条 `1px border.default` 垂直引导轨（动态贴合展开内容高度，`height 500ms outStrong`）。
  3. `traceRows`：最小行高 `28px`，`radius.chip (6px)`，入场依次 `fade-up 320ms outStrong`（每行错峰 `120ms`）。
- **四大变体**：
  - `Steps`：已完成行显示 `14px` 静默对勾，当前最后运行行显示 `12px` 旋转环（`1.5px border.strong` + `border-t: ink.secondary`，`700ms linear ∞`）。
  - `Reasoning`：多行自然语言推演段落（`12.5px leading-relaxed ink.secondary`）。
  - `Search`：首行展示搜索图标 + 查询词；下方展示带色球（`accent` / `warning` / `success` 循环）的可点击来源链接（带 `animated-underline`）及尾部 `+N more` 计数。
  - `Coding`：工具动作 + 等宽目标文件名 + 绿/红增删统计（`+74 −41` 等宽），点击行切换 `aria-pressed` 选中态（`bg: surface.inset`）。
- **状态机**：`working (自动展开)` → `settled (触发 onSettled，可自动收起)` ↔ `manualExpanded (用户点击覆盖自动状态)`。
- **跨端降级**：MyGo / GPUI 直接动画化轨迹容器高度并绘制 `1px` 竖线；TUI 以树形字符 `├─` / `└─` 折叠展开。

---

## 3. `StreamingText`（带引用、操作与追问的流式回答）

- **ID / Layer / Protocol**：`streaming-text` · `primitive` · `ContentBlock(kind="text")`
- **解剖**：
  1. `body`：`13px`（主线程宽栏可用 `13.5px leading-[1.65]`）`ink.primary`，逐词流入，末尾跟随 `2×12px` 实心光标；遇到内联引用令牌即时以 `pop-in 250ms` 嵌入 `SourceChip`（高 `18px`，`radius: 5px`，`bg: surface.inset`，`elevation.hairline`，`12px` 站点图标 + `10.5px mono` 域名）。
  2. `actionBar`（流结束 `400ms` 淡入）：4 个 `24×24px` 微图标按钮（`copy / retry / thumbs-up / thumbs-down`，`radius.chip`，`ink.tertiary → hover: hoverStrong + ink.secondary`）+ 来源叠加头像按钮（重叠 `-4px` 的 `14px` 圆形图标 + `N sources`）。
  3. `sourcesDrawer`：点击来源按钮后以 `300ms outStrong` 展开 `radius.card` `bg: surface.inset` `elevation.hairline` 来源清单，每行展示图标、站点名（带动画下划线）与右对齐等宽域名。
  4. `followUps`（流结束后逐行错峰 `90ms fade-up`）：小标 `12px ink.secondary` + 底部 `border.default` 分隔的可点击追问建议行（前置回拐箭头图标，`12.5px ink.primary`，`hover: hoverStrong`）。
- **关键约束**：生产模式默认 `loop = false`；未流完时 `actionBar` 与 `followUps` 必须 `opacity: 0` 且不可点击，保持预留流式稳定。

---

## 4. `ApprovalCard`（人机审批多步卡片）

- **ID / Layer / Protocol**：`approval-card` · `primitive` · `#/$defs/ApprovalRequest`
- **依赖**：`Button`、`GlideMenu`
- **解剖**（最大宽 `320px`）：
  1. `cardShell`：`radius.card`，`bg: surface.surface`，`elevation.card`，右上角绝对定位 `28×28px` 关闭按钮（`primitive-icon-button`）。
  2. `questionViewport`（`opticalPadding.cardPad`）：溢出裁剪视口，高度动态动画匹配当前题目高度（`360ms slide`）；内部题栈以 `translateY(-trackY)` 垂直滑动，非当前题 `opacity: 0` 且 `tabIndex: -1`。
  3. `questionBlock`：题干 `14px` 字重 `500` `ink.primary`（右留 `28px` 避让关闭钮）+ 包裹在 `GlideMenu` 中的选项列表：
     - 单选 `radio`：`16px` 圆形指示器（未选 `inset 1.5px border.strong`，选中 `bg: ink.primary` + `6px` 中心点缩放弹入），选中后清空自定义输入并在 **`480ms`** 后自动推进下一题（末题自动提交）。
     - 多选 `check`：`16px` 圆角 `5px` 复选框，不自动推进，等待用户点继续/发送。
     - 自定义行：`Something else…` 透明输入框，有答案时按 `Enter` 直接推进。
  4. `footer`（`opticalPadding.cardFooter`）：
     - 左：上/下切题微按钮（`18×18px`）+ **里程表滚动数字计数器（`RollingDigits`，`1 / 3`，`350ms odometer`）**。
     - 右：`Button(ghost, sm)` `Skip` + `Button(accent, sm)` `Continue / Send`（无有效答案时禁用）。
- **状态机**：`open (答题中)` → `submitted`（收敛为 `pop-in 260ms` 绿色确认 Pill：`bg: semantic.successTint`，实心绿圆勾 + `Answers sent`，可选 `Start over`） / `dismissed`（收敛为 `Open approval` 恢复按钮）。
- **跨端降级**：MyGo / GPUI 若不实现里程表逐位翻滚，可降级为直接更新数字或淡入替换；TUI 渲染为编号单选/多选交互表单。

---

## 5. `RecommendationCard`（带置信度与备选抽屉的推荐卡片）

- **ID / Layer / Protocol**：`recommendation-card` · `primitive` · `#/$defs/RecommendationSet`
- **依赖**：`Button`、`EntityChip`、`ValuePill`
- **解剖**（最大宽 `380px`，`radius.card`，`bg: surface.surface`，`elevation.card`）：
  1. `body`（`opticalPadding.cardPad`）：标题 `14px` 字重 `500` `ink.primary` + 最小高 `48px` 推荐正文（`13px leading-relaxed ink.secondary`，可嵌 `EntityChip` 与 `ValuePill`，切换方案时 `fade-in 180ms`）。
  2. `alternativesDrawer`：点击 `Alternatives` 后在正文与页脚间平滑展开（`300ms link`），顶部 `1px border.default`，列出其余未选方案（3 格置信度条 + 精简摘要 + 置信度标签），点击任意备选即刻提升为主推荐并重置采纳态。
  3. `footer`（`opticalPadding.cardFooter`）：
     - 左：**3 格信号柱置信度计（`Meter`）**（3 根 `4×10px` 胶囊柱，激活柱取语义色 `green/orange/ink-3`，未激活 `border.strong`）+ 置信度文案（`High confidence` / `Needs review` / `No signal`）。
     - 右：`Button(secondary, sm)` `Alternatives` + 主按钮（`accent` 或 `primary`，采纳后变为 `Button(success, sm)` `Accepted`）。

---

## 6. `SelectionActions`（文本选区悬浮改写条）

- **ID / Layer / Protocol**：`selection-actions` · `primitive` · `selection.rewrite / selection.resolve`
- **依赖**：`Button`、`Shimmer`、`StreamText`
- **解剖**：
  1. `highlightedPassage`：选区文字应用 `box-decoration-clone`、`radius: 3px`、背景 `mix(accent, 14%, surface)`（深色模式下 `accent.tint`）。
  2. `floatingBar`：定位在选区末行下方 `8px` 且水平居中于整个选区包围盒（随重排平滑追踪：`transform 320ms inOutStrong`）；外形为高 **`36px`**、内边距 `4px` 的胶囊（`radius.pill`，`bg: surface.surface`，`elevation.overlay`），包裹 `28px` 同心圆角控件。
- **四态状态机（切换时宽度以 `320ms outStrong` 平滑形变）**：
  - `idle`：左侧自然语言输入框（`Describe edits`，宽 `145px`）+ 分隔线 + 主要预设动作（如 `Explain`、`Improve`）+ 折叠展开箭头（展开后滑出 `Shorten`、`Tone`、`Grammar` 并隐藏输入框）；一旦用户输入自定义指令，自动收起预设按钮并滑出圆形深墨发送键。
  - `thinking`：显示 `12px` 旋转环 + `Shimmer`（如 `Improving…`）。
  - `streaming`：选区原文替换为 `StreamText`，同时 `onProgress` 驱动悬浮条实时贴合末行位置。
  - `result`：显示实心深墨 `Keep` 按钮 + `Button(quiet, xs)` `Discard` + 分隔线 + `Try again` 重试图标钮。
- **跨端降级**：MyGo / GPUI 基于选区最后一行 glyph bounds 锚定悬浮面板；宽度切换使用平滑插值；TUI 降级为底部动作命令条。
