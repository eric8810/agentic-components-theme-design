# 组件规范 04 · 输入栏与导航原语（Composer & Navigation）

本文件规范 4 个负责人类输入、命令触发、空间导航与快速检索的核心原语：`PromptBar`、`ChatComposer`、`SidebarNav`、`SearchList`。

---

## 1. `PromptBar`（全功能 Agent 提示词输入栏）

- **ID / Layer / Protocol**：`prompt-bar` · `primitive` · `#/$defs/PromptSubmission`
- **外观变体**：
  - `Rounded`（默认）：紧凑单行 `radius.window (14px)`；多行/Hero `tall` 模式 `radius.composerTall (22px)`。
  - `Pill`：单行无附件时 `radius.pill`；出现附件或换行展开时平滑过渡至 `24px` 防止胶囊拉伸畸变，内部按钮同步切圆角为 `radius.pill`。
- **解剖（由下至上）**：
  1. `composerShell`：`bg: surface.surface`，`1px border.default`（`focus-within` 切至 `border.strong`），`elevation.card`，内边距紧凑态 `6px`、高态 `14px`。
  2. `attachmentStrip`（有附件时出现）：换行胶囊/芯片列表（高 `26px`，`bg: surface.field`，`elevation.hairline`，`pop-in 200ms`），含文件图标、截断文件名（`max-w: 144px`）与 `24px` 移除钮。
  3. `adaptiveGrid`（核心自适应布局）：
     - **单行态（`!wide`）**：5 列水平排布 `[28px 加号 | 1fr 输入框 | auto 模型切换 | 28px 听写 | 28px 发送]`。
     - **自动折行态（`wide`，当文本含换行、测量宽度超出行内可用宽度、或处于 `tall` Hero 模式时）**：输入框跨全宽独占第 1 行（高 `28px..100px` 自增长，超 `100px` 内部滚动），底行排布 `[加号 | 模型切换 | 留白 | 听写 | 发送]`。
  4. `sendButton`：`28×28px`，禁用态 `bg: border.strong` + `ink.secondary`，可发送态 `bg: ink.primary` + `surface.surface`（按压缩放 `0.94`）。
  5. `dictationButton`：`28×28px`，非录音显示麦克风图标；录音态切至 `bg: accent.tint` + `accent.ink`，居中渲染 3 根 `2.5px` 竖条执行 `eq-bounce`（`900ms`，错峰 `150ms`），占位符切为 `Listening…`。
  6. **向上生长弹层菜单（Anchor to Top Edge）**：
     - `@` 数据源/附件菜单与 `/` 斜杠命令菜单：宽与输入栏对齐，`bottom: calc(100% + 8px)`，`radius.card`，`bg: surface.surface`，`elevation.raised`，`pop-in 180ms`；内含 `GlideMenu` 滑动高亮、`36px` 行高、右侧可选内联 `Connect / Connected` 状态触发器、底部 `1px border.default` 搜索提示栏。
     - 模型选择菜单：动态测量锚定在模型按钮正上方 `8px`，宽 `176px`，行高 `30px`，含模型名 + `tag`（如 `Flagship`）+ 选中对勾。
  7. `celebrationLayer` *(可选增强)*：切换旗舰模型时可在容器内底层（`-z-10`）播放一次性轻盈光谱扫光（Web 可用 Shader，**`reduced-motion` 及原生 GPU 引擎默认降级省略或以 300ms 轻柔边框脉冲替代**，绝不阻塞交互）。
- **键盘协议**：
  - 菜单打开时：`ArrowUp` / `ArrowDown` 循环移动高亮（同步驱动 Glide 滑块），`Enter` / `Tab` 确认补全，`Escape` 关闭菜单。
  - 菜单关闭时：`Enter`（非 `Shift` 且**非 IME `isComposing`**）发送，`Shift+Enter` 换行。

---

## 2. `ChatComposer`（嵌入式多标签小型聊天面板）

- **ID / Layer**：`chat-composer` · `primitive`
- **用途**：用于侧边插件、画布浮窗或嵌入式上下文助手的自包含小型聊天卡片（高 `288px`，最大宽 `380px`，`radius.window (14px)`，`bg: surface.surface`，`elevation.card`）。
- **解剖**：
  1. `header`（下 `1px border.default`，`p: 6px`）：左侧紧凑上下文 Tab 胶囊（`radius.chip`，激活态 `bg: surface.field`，未激活 `opacity: 0.50 → hover 0.75`）；右侧 3 个 `24×24px` 图标按钮（新建 / 历史 / 更多）。
  2. `threadViewport`（`flex-1 overflow-y-auto`）：右对齐用户消息气泡（`bg: surface.field`，`radius: 12px`，`px: 12px py: 6px`）+ 分段式结构化回复块（`label + sub + for {time}` 标题行 + 正文；正在解析中的块呈现 `opacity: 0.55, scale: 0.985` 的柔和过渡态，定稿后恢复 `1.0`）。
  3. `inlineComposer`（底部固定 `p: 6px`）：`radius.control`，`border.default`（聚焦 `border.strong`），`bg: surface.field`，`p: 10px`，单行输入 + 右下 `28×28px` 发送按钮。

---

## 3. `SidebarNav`（可折叠工作区与会话侧边栏）

- **ID / Layer**：`sidebar-nav` · `primitive`
- **核心依赖**：`GlideMenu` + 语义 `IconKey`（彻底解耦商用 `@central-icons-react`）
- **核心几何法则（Persistent Tree Clipping）**：
  - 侧边栏并非在展开/收起时重建两套 DOM，而是**一棵恒定 `224px` 宽的导航树被外层容器在 `224px ↔ 52px` 间平滑裁切**（`280ms link`）。
  - 所有主轨图标中心恒定位于 **`x = 26px`**（`mx: 8px + px: 8px + 20px/2`），因此收起与展开全程**图标零横向抖动**。
  - 收起态变化：行宽 `208px → 36px`；所有文字与徽标（`.sidebar-copy`）在 `180ms` 内左移 `8px` 并淡出且禁用指针；Glide 滑块宽度同步缩至 `36px`；顶部工作区切换钮与收起钮淡出，展开钮原位淡入。
- **解剖**：
  1. `workspaceHeader`（高 `40px`）：工作区图标 + 名称 + 下拉箭头（点击弹出 Portaled `WorkspaceMenu`，宽 `256px`，`radius.window`，`elevation.overlay`，内含工作区勾选、新建/设置/邀请与登出项）+ 右侧收起/展开按钮。
  2. `primaryNavGroup`（`GlideMenu` 组）：`New chat`、主导航项（行高 `32px`，`radius.control`，可带右侧等宽计数如 `3/10`）。
  3. `recentsSection`（可滚动区）：
     - 标题行高 `32px`，含 `Chats` 标题与右侧搜索图标钮；触发搜索时，**搜索输入框从右侧 `28px` 向左平滑伸展至 `100%`**（`180ms link`），同时 `Chats` 标签左移淡出；支持 `Escape` 或清除钮复原。
     - 最近会话列表（`GlideMenu` 组），单行截断 `14px` 字重 `500`，命中搜索为空时展示 `No chats found`。
  4. `footerCTA`（顶部 `1px border.default` 分隔）：高 `32px` 全宽 `bg: surface.hoverStrong` 按钮（如设置/升级/导出）。
- **跨端降级**：移动端/窄屏收起为模态左侧抽屉（Sheet）；TUI 支持快捷键切换显示/隐藏窄会话列表。

---

## 4. `SearchList`（实时过滤命令搜索面板）

- **ID / Layer**：`search-list` · `primitive`
- **依赖**：`GlideMenu`
- **解剖**（最大宽 `288px`，`radius.card`，`bg: surface.surface`，`elevation.raised`）：
  1. `searchInputBar`（高 `40px`，下 `1px border.default`，`px: 12px`，`gap: 8px`）：`14px` 搜索图标 + 透明输入域（`13px`）+ 有内容时淡入 `24px` 圆形清除按钮。
  2. `resultsList`（`p: 4px`）：包裹在 `GlideMenu`（滑块 `radius.chip`，`bg: surface.hover`）中的结果行（行高 `32px`，`px: 8px`，`13px ink.primary`）。
  3. `emptyState`（无匹配结果时展示，`py: 32px` 居中）：`32×32px` 圆角 `8px` `bg: surface.inset` `elevation.hairline` 图标盒 + 标题 `No results found`（`13px` 字重 `500`）+ 引导语（`12px ink.tertiary`）。
- **键盘协议**：支持 `↑`/`↓` 导航结果、`Enter` 触发选中、`Escape` 清空或关闭。
