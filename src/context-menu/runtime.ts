declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

export function isTauriRuntime(): boolean {
  return typeof window.__TAURI_INTERNALS__ === "object" && window.__TAURI_INTERNALS__ !== null;
}

export function desktopRequiredMessage(): string {
  return "普通浏览器只能预览界面。请用 npm run tauri:dev 启动桌面应用后读写右键菜单。";
}
