# 组件规范 01 · 原子组件与核心交互行为（Atoms & Behaviors）

本文件覆盖 AUI Layer 1 的 **11 个不可分基础原子组件**（外加 `Monogram` 子原子）以及 **Layer 1b 核心交互行为原语 `GlideMenu`**。所有更高层的 Agent Primitives 与扩展组件必须优先复用这些原子，而非重复发明局部样式。

---

## 1. `Button`（按钮）

- **ID / Layer**：`button` · `atom`
- **视觉定位**：默认采用**胶囊圆角（`radius.pill`）**与对称内边距，确保上下留白严格相等；同一局部表面最多一个实心主按钮（`primary` / `accent`）。
- **变体矩阵（Variants）**：

| Variant | 背景 Surface | 文字 Ink | 边框 / 阴影 | Hover 变化 | 适用场景 |
| --- | --- | --- | --- | --- | --- |
| `primary` | `ink.primary` | `ink.onPrimary` | `filledButtonHighlight` (`inset 0 1px 0 white/14%`) | `opacity: 0.90` | 卡片/表单唯一深墨主动作 |
| `accent` | `accent.default` | `ink.onAccent` | `filledButtonHighlight` | `accent.ink` | AI 确认、采纳推荐、提交审批 |
| `secondary` | `surface.surface` | `ink.primary` | `elevation.btn` | `surface.inset`（展开态 `surface.hover`） | 次要操作、切换备选、示教按钮 |
| `ghost` | `surface.hoverStrong` | `ink.primary` | 无 | `border.strong` | 轻量中性按钮（如 `Skip`） |
| `success` | `semantic.success` | `ink.onAccent` | `filledButtonHighlight` | 亮度 `0.95` | 已采纳反馈态 |
| `quiet` | 透明 | `ink.primary` | 无 | `surface.hover` | 密集工具栏、SelectionActions 快捷动作 |
| `danger` *(标准补齐)* | `semantic.dangerTint`（或实心 `semantic.danger`） | `semantic.danger`（或 `ink.onAccent`） | 无（实心时带 `filledButtonHighlight`） | 亮度 `0.95` | 删除属性、终止录制 |

- **尺寸矩阵（Sizes）**：
  - `xs`：高度 `28px`，`px: 10px`，`gap: 4px`，`12px` 字重 `400`，`radius.pill`（密集工具条胶囊）
  - `sm`：高度 `27px`，`px: 12px`，`gap: 6px`，`13px` 字重 `500`，`radius.pill`（卡片页脚标准操作胶囊）
  - `md`（默认）：`px: 16px`, `py: 9px`，`gap: 8px`，`14px` 字重 `500`，`radius.pill`
- **交互与状态**：过渡 `150ms ease-out`；按压缩放 `tactile.pressScale (0.96)`；禁用 `opacity: 0.50` 且阻断事件。
- **跨端降级**：原生 GPU 不支持 `inset 0 1px 0` 时可省略顶部高光线；TUI 渲染为 `[ Label ]` 并以反色区分 `primary`/`accent`。

---

## 2. `Chip`（等宽代码芯片）

- **ID / Layer**：`chip` · `atom`
- **用途**：行内嵌入代码标识符、字段名、命令行片段（如 `updated_at`）。
- **解剖**：单行 `code` 容器，`radius.chip (6px)`，`px: 6px`, `py: 2px`，`typography.codeChip (12px mono, line-height 1)`，基线微调 `-1px`。
- **色调变体（`tone`）**：
  - `neutral`（默认）：`bg: surface.inset`，`ink: ink.secondary`
  - `accent`：`bg: accent.tint`，`ink: accent.ink`
  - `orange` (`warning`)：`bg: semantic.warningTint`，`ink: semantic.warning`
- **跨端降级**：全平台 `full` 支持；TUI 使用等宽背景色块或反引号包裹。

---

## 3. `Monogram` 与 `EntityChip`（实体引用芯片）

- **ID / Layer**：`entity-chip` · `atom`
- **用途**：在自然语言流中内联引用具体业务实体（供应商、联系人、记录、工作区），比 `StatusPill` 更柔和（无状态语义点），也区别于 `Chip`（非代码等宽体）。
- **解剖**：
  - `Monogram`：`16×16px` 圆形实色底（默认 `#e08a3c` 或实体主题色），居中显示首字母/单字符图标，`9px` 字重 `600` 白色。
  - `EntityChip`：外包胶囊（`radius.pill`），`bg: surface.field`，`elevation.hairline`，`pl: 3px, pr: 6px, py: 1px`，`gap: 4px`，实体名 `12px` 字重 `500` `ink.primary`。
- **跨端降级**：全平台 `full` 支持；TUI 降级为 `● EntityName`（带 ANSI 实体色点）。

---

## 4. `ValuePill`（行内数值徽标）

- **ID / Layer**：`value-pill` · `atom`
- **用途**：在句中突出日期、周期、数量、状态值（如 `7 days`、`Vanilla Madagascar`），无前置圆点、非等宽字体。
- **解剖**：`radius.pill`，`px: 6px`，`12px` 字重 `500`，带 1px 细环。
- **色调变体（`tone`）**：
  - `neutral`：`bg: surface.field`，`ink: ink.secondary`，`ring: elevation.hairline`
  - `green` / `orange` / `red` / `accent`：`bg: semantic.*Tint`（或 `accent.tint`），`ink: semantic.*`（或 `accent.ink`），`ring: 1px mix(toneColor, 28%, transparent)`。
- **跨端降级**：原生 GPU 用 1px 带 alpha 描边直接还原。

---

## 5. `StatusPill`（状态胶囊）

- **ID / Layer**：`status-pill` · `atom`
- **用途**：显式任务/审批/系统状态标签（Completed / Needs review / Failed / Active）。
- **解剖**：高度 `24px`，`radius.pill`，`px: 10px`，`gap: 6px`，`13px` 字重 `500`；可选前置 `6×6px` 状态圆点（`dot = true`）。
- **色调变体**：`green`、`orange`、`red`、`accent`、`neutral`（前景与圆点取主语义色，背景取对应 `*Tint`；`accent` 前景用 `accent.ink`，圆点用 `accent.default`）。

---

## 6. `ProgressRing`（微型进度环）

- **ID / Layer**：`progress-ring` · `atom`
- **用途**：展示 `0..1` 确定性进度并在圆心嵌套序号或微型图标（默认 `28×28px`，线宽 `2px`）。
- **解剖**：
  - 轨道圆：`stroke: border.default`
  - 进度弧：起始角度 `-90°`（12 点钟方向），`strokeLinecap: round`，色彩取 `orange | green | red | accent`，弧长过渡 `400ms outStrong`。
  - 中心插槽：`12px` 字重 `600` `tabular-nums`。
- **跨端降级**：MyGo / GPUI 使用矢量圆弧路径或 Shader 环形绘制；TUI 使用 8 级块字符或百分比 `[68%]`。

---

## 7. `SegmentedControl`（滑动分段控制器）

- **ID / Layer**：`segmented-control` · `atom`
- **用途**：2–4 个等宽互斥选项的紧凑切换（如视图模式、布局模式、明暗主题）。
- **解剖**：
  - `track`：等宽网格，高度 `32px`，`padding: 2px`，`radius.pill`（或内部紧凑型用 `radius.control`），`bg: mix(border.default, 60%, transparent)` 或 `surface.field`。
  - `thumb`：绝对定位滑动块，`inset-y: 2px`，宽度 `(100% - 4px) / N`，`bg: surface.surface`，`elevation.hairline`（或 `elevation.btn`），位移过渡 `200ms outStrong`。
  - `tab`：`13px` 字重 `500`，激活态 `ink.primary`，未激活 `ink.tertiary`（hover → `ink.secondary`）。
- **无障碍**：容器 `role="tablist"`，子项 `role="tab"` + `aria-selected`，支持左右方向键切换。
- **关联工具模式 `ThemeToggle`**：特化的双格图标版 `SegmentedControl`（高 `36px`，双 `32×32px` 图标按钮 + `32px` 滑块，触发[原子主题切换协议](../02-theme-and-tokens.md#63-原子主题切换协议zero-flicker-theme-swap)）。

---

## 8. `Switch`（胶囊开关）

- **ID / Layer**：`switch` · `atom`
- **用途**：二态布尔设置（含标准尺寸与紧凑配置尺寸）。
- **尺寸规格**：
  - **标准（`md`）**：轨道 `40×24px`，滑块 `20×20px`（`inset: 2px`，位移 `16px`），开启态 `bg: ink.primary`，关闭态 `bg: border.strong`。
  - **紧凑（`sm`，用于属性配置面板）**：轨道 `30×18px`，滑块 `14×14px`（`inset: 2px`，位移 `12px`），开启态 `bg: accent.default`，关闭态 `bg: border.strong`。
- **滑块细节**：纯白圆形 + 微投影 `0 1px 2px rgba(0,0,0,0.20)`，位移动效 `200ms outStrong`（紧凑版 `150ms`）。
- **无障碍**：`role="switch"` + `aria-checked`，`Space`/`Enter` 切换，触感音效 `tick`。

---

## 9. `Shimmer`（扫光处理态标签）

- **ID / Layer**：`shimmer` · `atom`
- **用途**：无压迫感地指示 Agent 正在思考、改写或检索。
- **渲染规范**：线性渐变 `90deg`（`ink.tertiary 35% → ink.primary 50% → ink.tertiary 65%`，或强调态 `accent → accent.ink → accent`），背景宽 `200%`，以 `1800ms linear infinite`（活跃思考态 `1400ms`）从 `150%` 扫至 `-50%`。
- **跨端降级**：
  - Web/Vue：CSS `background-clip: text`。
  - MyGo / GPUI：支持文字渐变 Shader 时还原；无文字遮罩能力时降级为 `ink.tertiary ↔ ink.primary` 正弦平滑脉冲（周期 `1400ms`）。
  - `reduced-motion` / TUI：静态 `ink.secondary` 文本。

---

## 10. `StreamText`（字符流揭示原子）

- **ID / Layer**：`stream-text` · `atom`
- **用途**：可嵌入任意文本容器的通用流式字符揭示器（用于 `SelectionActions` 局部改写、简短回复等）。
- **数据契约**：
  - `text: string`（目标文本或实时累加文本）
  - `charsPerTick?: number`（默认 `2`）、`tickMs?: number`（默认 `9`）
  - `blurTail?: number`（默认 `6`，尾部柔焦字符数）
  - `caret?: boolean`（默认 `true`）
  - 回调：`onProgress()`（每次步进触发，用于外层悬浮条跟随重排）、`onDone()`
- **视觉细节**：
  - 尾部 `blurTail` 字符施加 `blur(1.6px)` + 横向渐变遮罩（`100% @ 20% → 20% @ 100%`）。
  - 光标：`2px` 宽、`1.05em` 高、`radius: 1px`、`bg: ink.primary`；**流式进行中保持常亮不闪烁**，定稿后按 `1000ms step-end` 闪烁。
- **跨端降级**：
  - MyGo / GPUI：若单字符模糊开销大，改为**尾部 6 字符逐字透明度衰减**（如 `0.95 → 0.80 → 0.65 → 0.50 → 0.35 → 0.20`）+ 实心光标，视觉同样顺滑。
  - `reduced-motion`：关闭模糊尾迹与光标闪烁。

---

## 11. `TextRow`（键值摘要行）

- **ID / Layer**：`text-row` · `atom`
- **用途**：卡片/检查器中最常用的“左标签—右数值(+次要元信息)”行原语。
- **解剖**：最小高 `44px`，`py: 8px`，`gap: 16px`，左右 `space-between`：
  - `label`：`14px` `ink.secondary`
  - `value`：`14px` 字重 `500` `ink.primary` `tabular-nums`
  - `meta`（可选）：`13px` `ink.tertiary`（基线对齐在 value 右侧 `gap: 8px`）
- **组合规则**：多行纵向排布时用 `1px border.default` 分隔线连接。

---

## 12. `GlideMenu`（滑动高亮指示器行为原语）

- **ID / Layer**：`glide-menu` · `behavior`
- **核心价值**：Beautiful UI 最具辨识度的微交互特征之一。在菜单、侧栏、审批选项列表中，**所有行共享一个底层高亮滑块**，悬停或键盘聚焦切换行时，滑块平滑滑行并自适应目标行高度，消除逐行背景硬切闪烁。
- **解剖与算法**：
  1. 容器相对定位，持有共享高亮层（`pointer-events: none`，默认 `inset-x: 0`，`radius.control (8px)` 或 `radius.chip (6px)`，`bg: surface.hover` 或 `surface.hoverStrong`）。
  2. 监听子项（标记 `data-menu-row` 或等效索引）的 `pointerEnter` 与 `focusCapture`，计算目标相对容器的 `{ top, height }`。
  3. 高亮层以 `top 220ms outStrong, height 220ms outStrong, opacity 150ms ease` 平滑移动到目标行。
  4. 指针离开容器或焦点移出容器时，`opacity → 0`；当滑块可见时，列表中原本的“静态选中底色”应临时透明（`group-hover/glide:bg-transparent`）避免出现双重底块。
- **跨端实现契约**：
  - **Vue**：封装为 `<GlideMenu>` + `useGlideHighlight()` composable。
  - **MyGo**：在父容器状态中保存 `animTop`, `animHeight`, `animAlpha` 弹簧/缓动插值值，先绘制高亮圆角矩形，再绘制行前景内容。
  - **GPUI / NSH**：缓存各行 `Bounds<Pixels>`，使用 `Animation` / 帧插值在背景层绘制滑块；TUI 降级为当前焦点的静态反色高亮行。
