# 组件规范 05 · 数据、检索与参数微调原语（Data, Context & Inspector）

本文件规范 6 个面向 RAG 检索上下文、表格差异、AI 电子表格、实时筛选、可视化洞察与参数检查器的原语：`ContextCards`、`DiffTable`、`RecordsTable`、`FilterTable`、`InsightCards`、`FineTuneCard`。

---

## 1. `ContextCards`（检索知识片段卡片流）

- **ID / Layer / Protocol**：`context-cards` · `primitive` · `#/$defs/ContextChunk`
- **解剖**（最大宽 `380px`，纵向 `gap: 8px`）：
  1. `sectionHeader`：标题（`13px` 字重 `600` `ink.primary`）+ 数量徽标（高 `20px`，`radius.chip`，`bg: surface.inset`，`elevation.hairline`，`11.5px tabular-nums`）。
  2. `chunkCard`（错峰 `100ms fade-up`，`radius.card`，`bg: surface.surface`，`elevation.card`）：
     - `headerBar`（`opticalPadding.cardBar`，下 `1px border.default`）：左文档摘录图标 + 截断片段标题（`13px` 字重 `500`）；右字符数/Token 数（`12px ink.tertiary tabular-nums`）。
     - `excerptBody`：`px: 12px pt: 8px pb: 4px`，`12.5px leading-relaxed ink.secondary`。
     - `sourceChip`（`px: 12px pb: 12px`）：高 `24px` 胶囊（`bg: surface.inset`，`elevation.btn`，`hover: surface.hover`），含 `14×14px` 语义色格式微标（如 `PDF` 红 / `CSV` 绿，`radius: 4px`，`7px bold white`）+ 来源文件名 + 外链箭头图标。

---

## 2. `DiffTable`（可逐行勾选的表格差异提议）

- **ID / Layer / Protocol**：`diff-table` · `primitive` · `#/$defs/TabularDiffProposal`
- **依赖**：`Button`
- **解剖**（最大宽 `380px`，`radius.card`，`bg: surface.surface`，`elevation.card`）：
  1. `headerBar`（`opticalPadding.cardBar`，下 `1px border.default`）：左标题（`12.5px` 字重 `500`）+ 右操作提示（`Click changed rows to toggle`，`11px ink.tertiary`）。
  2. `diffGrid`（`opticalPadding.tableCell`）：
     - **拟删除行（`change = "remove"`）**：勾选包含时整行铺 `semantic.dangerTint`，主列与末列文字转 `semantic.danger`，次列值加删除线（`50% danger` 划线色），标签微降透明至 `0.55`；右侧带 `18×18px` 复选框指示器（`radius: 5px`，勾选红底白勾，取消 `surface.inset + elevation.hairline`）。
     - **拟新增行（`change = "add"`）**：展开动画 `200ms outStrong`，勾选包含时整行铺 `semantic.successTint`，文字 `semantic.success`，右侧绿底白勾；取消勾选时文字退回 `ink.tertiary`、底色回归透明。
     - **不变行（`change = "unchanged"`）**：不可点击，静息展示上下文。
  3. `footer`（`opticalPadding.cardFooter`，最小高 `44px`，上 `1px border.default`）：
     - 待应用态：左等宽统计（`2 removals · 1 addition`），右 `Button(accent, sm)` `Apply N changes`（当总勾选数为 `0` 时禁用）。
     - 已应用态：收敛为 `pop-in 180ms` 绿色确认 Pill（`N edits applied`）并锁定行交互。
- **键盘与无障碍**：可切换行设 `tabIndex={0}`、`role="checkbox"` / `aria-checked`，支持 `Enter` / `Space` 切换勾选，键盘聚焦显示内嵌 `1px accent` 环。

---

## 3. `RecordsTable`（AI 电子表格 / CRM 属性网格）

- **ID / Layer**：`records-table` · `primitive`
- **依赖**：`GlideMenu`、`Switch (sm)`
- **设计定位**：比普通卡片更具建筑精密感——安静的 `surface.surface` 底面、精准的 `border.grid`（78% `border.default`）网格线、固定高 `35px` 紧凑行高，色彩只留给语义标签与 AI 计算态。
- **双模式外壳**：
  - 独立卡片模式：`radius.card`，`1px border.default`，柔和底影 `0 1px 2px rgba(0,0,0,0.06)`，内部限高滚动。
  - **填满模式（`fill = true`，用于 Harness Workspace Mode）**：移除外边框、圆角与阴影，100% 撑满外层圆角窗格，避免“框套框”。
- **核心交互机制**：
  1. **首列固定 + 电子表格行号槽（Spreadsheet Gutter）**：第 1 列水平滚动时 `sticky left: 0`（带微弱右侧分界阴影）；每行最左 `24×24px` 槽位**静息显示等宽行号，悬停或选中该行时原地切换为 `18×18px` 复选框**。
  2. **双向拖拽列宽调整**：表头右侧 `12px` 隐藏热区（`cursor: col-resize`），悬停或拖动时亮起 `2px accent.default` 垂直指示条。
  3. **多标签自动溢出度量（Tag Overflow Measurement）**：按 `palette.tags.tokens.json` 动态混色渲染高 `23px` 标签，根据列宽实时测量可见个数，超出部分自动折叠为 `+N` 灰色芯片（`surface.inset + border.strong`）。
  4. **列属性配置与 AI 富化列（AI Enrichment Column）**：
     - 点击任意表头选中该列（表头叠加 `8% accent` 浅底 + 顶部 `2px accent` 内嵌边条，整列数据单元格叠加 `4% accent` 轻底），弹出 Portaled 属性配置浮窗（配置字段类型 `Text/Multi select/URL/JSON/...`、执行工具 `Model / Web search / User input`、Grounding 开关、引用输入列、提示词模板与运行按钮）。
     - 运行 AI 列时，待解析单元格显示 `Calculating…` + `8px` `accent.default` 呼吸点（`records-pulse 1100ms`），按行逐条解析落值。
  5. **底部固定统计栏（Sticky Footer）**：`bg: surface.inset`，固定展示聚合指标（记录总数、平均值或添加计算项）。
- **跨端降级**：MyGo / GPUI 必须采用**行/列虚拟化（Virtual List / Table）**以支撑数千行流畅 60fps 滚动；悬停表头/行在触控屏自动关闭粘滞态；TUI 降级为经典定宽文本表格。

---

## 4. `FilterTable`（状态胶囊即时筛选表）

- **ID / Layer**：`filter-table` · `primitive`
- **解剖**（最大宽 `420px`）：
  1. `filterBar`：水平可滚状态胶囊行（高 `26px`，`radius.pill`，`gap: 4px`）：
     - 激活态：`bg: surface.surface`、`ink.primary`、`elevation.btn`，计数芯片 `bg: surface.field`。
     - 非激活态：透明底、`ink.secondary`，`hover: surface.hover`，计数文本 `ink.tertiary`。
     - 各状态胶囊前置 `6px` 对应状态圆点（`workflowStatus.{todo, progress, done}`）。
  2. `tableCard`：`radius.card`，`bg: surface.surface`，`elevation.card`，单元格用 `border.grid` 划分；状态列胶囊（高 `23px`，`radius.control`，`px: 7px`）采用与 `RecordsTable` 完全相同的单基色动态混色规则。
  3. **平滑行筛选动画**：不匹配当前筛选条件的行通过 `grid-template-rows: 1fr ↔ 0fr` + `opacity`（`300ms outStrong`）平滑折叠隐藏，避免列表生硬跳动。

---

## 5. `InsightCards`（可交互微型图表洞察轮播）

- **ID / Layer**：`insight-cards` · `primitive`
- **用途**：Agent 输出数据分析结论时，用“一段自然语言摘要 + 一张可擦洗（Scrub）微型图表卡 + 一键追问胶囊”的紧凑轮播结构呈现多条洞察（最大宽 `344px`）。
- **解剖**：
  1. `pagerHeader`：左 `Insights` + 总页数（`tabular-nums`）；右上一页/下一页 `24×24px` 微按钮（`radius.chip`，按压 `0.96`）。
  2. `proseLead`：`12.5px leading-relaxed ink.secondary`，支持内嵌 `@Entity` 色点提及与红/绿等宽增量数字。
  3. `cardStage`（最小高 `278px`，`radius.card`，`bg: surface.surface`，`elevation.hairline`，`p: 12px`）支持三种内置视觉子卡（可扩展）：
     - **双曲线对比卡（Compare）**：顶部双列 KPI（名称点 + `17px` 粗体增幅 + 等宽金额差）+ 内嵌 `166px` 高 `surface.inset` 曲线舞台（Catmull-Rom 平滑重采样，指针滑动显示 `1px ink/26%` 竖向游标与 `overlay.tooltipBg` 浮窗）。
     - **异常波动卡（Anomaly）**：带阈值与 `Spend / Usage` 微型分段切换、红色折线与底部大号花费统计。
     - **占比分配卡（Allocation）**：`20px` 粗体总额 + 高 `36px` 胶囊分段占比条（点击某段选中并高亮 `opacity: 1`，未选降至 `0.58`，下方实时更新该分组解读盒）。
  4. `followUpPill`：底部 `radius.pill` `bg: surface.surface` `elevation.btn` 追问按钮，点击直接触发下一轮对话。
- **跨端降级**：图表渲染层抽象为通用 `SparklineSeries` 数据，Web 可用 Canvas/SVG/Liveline，MyGo / GPUI 用原生路径绘制平滑折线与指针擦洗游标；TUI 降级为 Braille 迷你折线或 ASCII 条形图。

---

## 6. `FineTuneCard`（设计/参数实时微调检查器）

- **ID / Layer**：`fine-tune-card` · `primitive`
- **依赖**：`GlideMenu`
- **用途**：允许用户或 Agent 在卡片内精细调节数值、布局模式与枚举类型（最大宽 `240px`，`radius.card`，`bg: surface.surface`，`elevation.raised`）。
- **解剖**：
  1. `headerBar`（`opticalPadding.cardBar`，下 `1px border.default`）：左对象名；右状态——未编辑时显示 `18×18px` 蓝框星标 + 蓝色扫光 `Adjust`；用户修改任意字段后切为 `pop-in 250ms` 绿色对勾 + `Edited`。
  2. `layoutSection`（`opticalPadding.cardPad`，下 `1px border.default`）：
     - 3 格紧凑图标分段器（`row / col / grid`，`radius.control`，`bg: surface.field`，滑块 `surface.surface + elevation.btn`）。
     - 双列 **可擦洗数值输入（`ScrubField`）**：高 `26px`，`radius.chip`，静息 `bg: surface.field`，被修改后亮起 **`bg: accent.tint` + `1px accent.default` 环**。
       - **Scrub 手势规范**：左侧标签（`role="slider"`，`cursor: ew-resize`）支持水平拖拽调值（每 `2px` 移动增减 `1 step`）、键盘 `↑/↓/←/→` 微调（按住 `Shift` ×10 步进），右侧数字输入框支持直接键入并自动 `clamp(min, max)`。
  3. `typeFooter`（`opticalPadding.cardFooter`）：枚举下拉按钮（高 `26px`，`radius.chip`，`bg: surface.inset`，展开时 `1px accent` 环 + 向上弹出 `GlideMenu` 菜单）。
