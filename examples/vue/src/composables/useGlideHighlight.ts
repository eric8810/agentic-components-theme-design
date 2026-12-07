import { ref, type Ref } from "vue";

export function useGlideHighlight(
  containerRef: Ref<HTMLElement | null>,
  rowSelector = "[data-menu-row]",
) {
  const box = ref<{ top: number; height: number; left: number; width: number } | null>(null);
  const visible = ref(false);

  function measureRow(row: HTMLElement) {
    const container = containerRef.value;
    if (!container || !container.contains(row)) return;
    const cRect = container.getBoundingClientRect();
    const rRect = row.getBoundingClientRect();
    box.value = {
      top: rRect.top - cRect.top,
      height: rRect.height,
      left: rRect.left - cRect.left,
      width: rRect.width,
    };
    visible.value = true;
  }

  function moveTo(target: EventTarget | null) {
    const container = containerRef.value;
    if (!(target instanceof Element) || !container) return;
    const row = target.closest(rowSelector);
    if (!(row instanceof HTMLElement)) return;
    measureRow(row);
  }

  function moveToIndex(index: number) {
    const container = containerRef.value;
    if (!container) return;
    const rows = container.querySelectorAll<HTMLElement>(rowSelector);
    const row = rows[index];
    if (row) measureRow(row);
    else visible.value = false;
  }

  function hide() {
    visible.value = false;
  }

  function onBlurCapture(event: FocusEvent) {
    if (!containerRef.value?.contains(event.relatedTarget as Node | null)) {
      visible.value = false;
    }
  }

  return { box, visible, moveTo, moveToIndex, hide, onBlurCapture };
}
