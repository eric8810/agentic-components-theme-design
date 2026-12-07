import { ref, onMounted } from "vue";

export type Appearance = "light" | "dark";

const STORAGE_KEY = "aui-vue-harness-theme";

export function useTheme() {
  const appearance = ref<Appearance>("light");

  onMounted(() => {
    try {
      const saved = localStorage.getItem(STORAGE_KEY);
      const next: Appearance = saved === "dark" ? "dark" : "light";
      appearance.value = next;
      document.documentElement.classList.toggle("dark", next === "dark");
    } catch {
      document.documentElement.classList.remove("dark");
    }
  });

  function setAppearance(next: Appearance) {
    if (appearance.value === next) return;
    appearance.value = next;
    const root = document.documentElement;
    root.classList.add("aui-theme-switching");
    root.classList.toggle("dark", next === "dark");
    requestAnimationFrame(() =>
      requestAnimationFrame(() => root.classList.remove("aui-theme-switching")),
    );
    try {
      localStorage.setItem(STORAGE_KEY, next);
    } catch {
      // ignore storage failure
    }
  }

  return { appearance, setAppearance };
}
