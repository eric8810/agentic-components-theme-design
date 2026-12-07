# 平台实现指南 · Vue 3 / Web（CSS Variables & Tailwind v4）

本指南说明如何在 **Vue 3**（兼容纯 CSS、UnoCSS 或 Tailwind CSS v4）中 100% 还原 AUI 主题、微交互原语与 Agent 协议绑定。

---

## 1. 样式基础设施：双轨兼容（纯 CSS 变量 + 可选 Tailwind v4）

### 1.1 令牌导入（从 `tokens/*.tokens.json` 编译）
将 `theme.light.tokens.json`、`theme.dark.tokens.json`、`core.tokens.json`、`shadows.tokens.json` 输出为一份独立的 `aui-foundation.css`：

```css
:root {
  /* Surfaces */
  --aui-page: oklch(0.985 0.001 286.376);
  --aui-canvas: oklch(0.961 0.002 247.84);
  --aui-surface: oklch(1 0 0);
  --aui-inset: oklch(0.979 0.002 247.839);
  --aui-field: oklch(0.961 0.001 286.375);
  --aui-hover: oklch(0.97 0.002 247.839);
  --aui-hover-strong: oklch(0.933 0.003 247.86);

  /* Ink & Borders */
  --aui-ink: oklch(0.247 0.006 258.361);
  --aui-ink-2: oklch(0.506 0.01 264.477);
  --aui-ink-3: oklch(0.695 0.009 264.505);
  --aui-line: oklch(0.946 0.003 264.542);
  --aui-line-strong: oklch(0.912 0.005 258.326);
  --aui-line-soft: oklch(0.966 0.002 264.542);

  /* Accent & Semantics */
  --aui-accent: oklch(0.626 0.205 254.947);
  --aui-accent-ink: oklch(0.556 0.187 255.617);
  --aui-accent-tint: oklch(0.96 0.019 252.878);
  --aui-success: oklch(0.603 0.155 150.883);
  --aui-success-tint: oklch(0.958 0.017 159.118);
  --aui-warning: oklch(0.689 0.179 49.902);
  --aui-warning-tint: oklch(0.964 0.021 67.581);
  --aui-danger: oklch(0.621 0.192 23.042);
  --aui-danger-tint: oklch(0.956 0.017 17.462);

  /* Radii & Motion */
  --aui-radius-chip: 6px;
  --aui-radius-control: 8px;
  --aui-radius-card: 10px;
  --aui-radius-window: 14px;
  --aui-ease-out-strong: cubic-bezier(0.23, 1, 0.32, 1);
  --aui-ease-link: cubic-bezier(0.16, 1, 0.3, 1);
}

/* 原子切换冻结过渡 */
.aui-theme-switching *,
.aui-theme-switching *::before,
.aui-theme-switching *::after {
  transition: none !important;
}
```

> **Tailwind v4 项目**：只需在同文件内追加 `@theme inline { --color-page: var(--aui-page); ... }`，所有组件即可同时支持语义 CSS 变量和 `bg-page` / `rounded-card` / `shadow-overlay` 工具类。

---

## 2. 核心 Vue 3 Composables（无头行为复用层）

AUI 推荐在 Vue 中将 `Layer 1b` 交互行为沉淀为 4 个零依赖 Composable，供所有原语复用：

### 2.1 `useTheme`（原子无闪烁主题切换）
```ts
import { ref } from "vue";

export function useTheme(storageKey = "aui-theme") {
  const appearance = ref<"light" | "dark">("dark");

  function setTheme(next: "light" | "dark") {
    if (appearance.value === next) return;
    appearance.value = next;
    const root = document.documentElement;
    root.classList.add("aui-theme-switching");
    root.classList.toggle("dark", next === "dark");
    root.dataset.theme = next;
    requestAnimationFrame(() =>
      requestAnimationFrame(() => root.classList.remove("aui-theme-switching")),
    );
    try { localStorage.setItem(storageKey, next); } catch {}
  }

  return { appearance, setTheme };
}
```

### 2.2 `useGlideHighlight`（`GlideMenu` 行为核心）
```ts
import { ref, type Ref } from "vue";

export function useGlideHighlight(containerRef: Ref<HTMLElement | null>, rowSelector = "[data-menu-row]") {
  const box = ref<{ top: number; height: number } | null>(null);
  const visible = ref(false);

  function moveTo(target: EventTarget | null) {
    const container = containerRef.value;
    if (!(target instanceof Element) || !container) return;
    const row = target.closest(rowSelector);
    if (!(row instanceof HTMLElement) || !container.contains(row)) return;
    const cRect = container.getBoundingClientRect();
    const rRect = row.getBoundingClientRect();
    box.value = { top: rRect.top - cRect.top, height: rRect.height };
    visible.value = true;
  }

  function hide() { visible.value = false; }
  function onBlurCapture(event: FocusEvent) {
    if (!containerRef.value?.contains(event.relatedTarget as Node | null)) visible.value = false;
  }

  return { box, visible, moveTo, hide, onBlurCapture };
}
```

### 2.3 `useStreamReveal`（网络分片 → 恒速流式揭示）
- 接收响应式 `sourceText: Ref<string>` 与 `streaming: Ref<boolean>`。
- 内部用 `requestAnimationFrame`（替代 `setInterval`）按 `charsPerTick` 追赶 `sourceText.value.length`，当积压超过 `80` 字符自动提速追平；对外暴露 `visibleStable`、`blurTail`（末尾 6 字符）与 `isActivelyRevealing`。

### 2.4 `usePinToBottom`（Harness 贴底滚动）
- 绑定 `scrollRef` 与 `contentRef`，利用 `ResizeObserver` + `MutationObserver` 追踪流式与 Artifact 高度变化；距底 `< 120px` 时保持 `stick = true`，用户回滚立即释放。

---

## 3. Vue 特色工程约定

1. **Portaled 浮层统一使用 `<Teleport to="body">`**
   - 适用于 `ToolChips` 的 Diff 悬浮预览、`SidebarNav` 的 `WorkspaceMenu`、`RecordsTable` 的列属性浮窗以及全屏 `AgentScreen`，避免祖先元素的 `transform` 或 `overflow: hidden` 破坏 `position: fixed` 坐标系。
2. **受控协议绑定与 Emits 设计**
   - 每个原语直接消费 `schemas/agent-protocol.schema.json` 导出的 TypeScript 类型（如 `defineProps<{ request: ApprovalRequest }>()`），通过强类型 `defineEmits<{ submit: [ApprovalResponse]; dismiss: [] }>()` 向上发送意图。
3. **展开折叠动画**
   - 统一采用 CSS Grid 轨道过渡（`grid-template-rows: 0fr ↔ 1fr` + `opacity`，`300ms var(--aui-ease-out-strong)`），无需借助第三方动画库或手动测量 `scrollHeight`。
4. **图标插件化**
   - 注册一个轻量 `<AuiIcon :name="IconKey" :size="15" />` 组件，默认映射 `lucide-vue-next` 或 `@iconoir/vue`，用户可在应用入口通过 `provide(AUI_ICON_RESOLVER, customMap)` 整体替换图标集。
5. **IME 安全处理**
   - 在 `PromptBar` 与 `ChatComposer` 中严格检查 `@keydown.enter="onEnter"` 内的 `event.isComposing || event.keyCode === 229`，确保中文/日文输入法候选上屏不误触发发送。
