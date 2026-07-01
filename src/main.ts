import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { createIcons, icons } from "lucide";
import "./styles.css";

type TargetKind =
  | "allFiles"
  | "allFilesystemObjects"
  | "folder"
  | "folderBackground"
  | "desktopBackground"
  | "drive"
  | "extension";

type Position = "" | "Top" | "Bottom";

interface RegistryLocation {
  hive: string;
  path: string;
}

interface ContextItem {
  id: string;
  label: string;
  targetKind: TargetKind;
  targetValue: string;
  targetLabel: string;
  registryPath: string;
  location: RegistryLocation;
  verbKey: string;
  command: string;
  executablePath: string;
  arguments: string;
  icon: string;
  position: Position;
  extended: boolean;
  disabled: boolean;
  managed: boolean;
}

interface ContextItemInput {
  location?: RegistryLocation | null;
  label: string;
  targetKind: TargetKind;
  targetValue: string;
  executablePath: string;
  arguments: string;
  icon: string;
  position: Position;
  extended: boolean;
  disabled: boolean;
}

interface Toast {
  id: number;
  tone: "info" | "success" | "error";
  text: string;
}

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

const targetOptions: Array<{ kind: TargetKind; label: string; token: string }> = [
  { kind: "allFiles", label: "任意文件", token: "%1" },
  { kind: "extension", label: "指定扩展名", token: "%1" },
  { kind: "folder", label: "文件夹", token: "%1" },
  { kind: "folderBackground", label: "文件夹空白处", token: "%V" },
  { kind: "desktopBackground", label: "桌面空白处", token: "%V" },
  { kind: "drive", label: "磁盘", token: "%1" },
  { kind: "allFilesystemObjects", label: "文件和文件夹", token: "%1" }
];

const filters = [
  { id: "all", label: "全部", icon: "list-filter" },
  { id: "managed", label: "本工具", icon: "badge-check" },
  { id: "files", label: "文件", icon: "file" },
  { id: "folders", label: "文件夹", icon: "folder" },
  { id: "places", label: "空白处", icon: "panel-top" },
  { id: "disabled", label: "已禁用", icon: "eye-off" }
] as const;

const appRoot = document.querySelector<HTMLDivElement>("#app");

if (!appRoot) {
  throw new Error("App root not found");
}

const app = appRoot;

let items: ContextItem[] = [];
let selectedId = "";
let filterId: (typeof filters)[number]["id"] = "all";
let query = "";
let loading = false;
let form: ContextItemInput = createBlankForm();
let previewCommand = "";
let dirty = false;
let toasts: Toast[] = [];
let toastId = 1;
let runtimeNoticeShown = false;

function isTauriRuntime(): boolean {
  return typeof window.__TAURI_INTERNALS__ === "object" && window.__TAURI_INTERNALS__ !== null;
}

function desktopRequiredMessage(): string {
  return "普通浏览器只能预览界面。请用 npm run tauri:dev 启动桌面应用后读写右键菜单。";
}

function requireTauriRuntime(): boolean {
  if (isTauriRuntime()) return true;
  showToast(desktopRequiredMessage(), "info");
  return false;
}

function createBlankForm(): ContextItemInput {
  return {
    location: null,
    label: "用程序打开",
    targetKind: "allFiles",
    targetValue: "",
    executablePath: "",
    arguments: "{target}",
    icon: "",
    position: "",
    extended: false,
    disabled: false
  };
}

function formFromItem(item: ContextItem): ContextItemInput {
  return {
    location: item.location,
    label: item.label,
    targetKind: item.targetKind,
    targetValue: item.targetValue,
    executablePath: item.executablePath,
    arguments: item.arguments || "{target}",
    icon: item.icon,
    position: item.position,
    extended: item.extended,
    disabled: item.disabled
  };
}

function selectedItem(): ContextItem | undefined {
  return items.find((item) => item.id === selectedId);
}

function tokenFor(kind: TargetKind): string {
  return targetOptions.find((option) => option.kind === kind)?.token ?? "%1";
}

function filteredItems(): ContextItem[] {
  const lowered = query.trim().toLowerCase();
  return items
    .filter((item) => {
      if (filterId === "managed" && !item.managed) return false;
      if (filterId === "files" && !["allFiles", "extension", "allFilesystemObjects"].includes(item.targetKind)) return false;
      if (filterId === "folders" && !["folder", "drive", "allFilesystemObjects"].includes(item.targetKind)) return false;
      if (filterId === "places" && !["folderBackground", "desktopBackground"].includes(item.targetKind)) return false;
      if (filterId === "disabled" && !item.disabled) return false;

      if (!lowered) return true;
      const haystack = [
        item.label,
        item.targetLabel,
        item.command,
        item.registryPath,
        item.executablePath,
        item.icon
      ]
        .join(" ")
        .toLowerCase();
      return haystack.includes(lowered);
    })
    .sort((a, b) => {
      if (a.disabled !== b.disabled) return Number(a.disabled) - Number(b.disabled);
      if (a.managed !== b.managed) return Number(b.managed) - Number(a.managed);
      return a.label.localeCompare(b.label, "zh-Hans-CN");
    });
}

function escapeHtml(value: string): string {
  return value.replace(/[&<>"']/g, (char) => {
    const map: Record<string, string> = {
      "&": "&amp;",
      "<": "&lt;",
      ">": "&gt;",
      '"': "&quot;",
      "'": "&#39;"
    };
    return map[char] ?? char;
  });
}

function render(): void {
  const visibleItems = filteredItems();
  const selected = selectedItem();
  const managedCount = items.filter((item) => item.managed).length;
  const disabledCount = items.filter((item) => item.disabled).length;

  app.innerHTML = `
    <main class="shell">
      <aside class="sidebar">
        <div class="brand">
          <div class="brand-mark"><i data-lucide="mouse-pointer-click"></i></div>
          <div>
            <h1>右键菜单管理器</h1>
            <span>Windows Explorer</span>
          </div>
        </div>
        <nav class="filter-list" aria-label="筛选">
          ${filters
            .map(
              (filter) => `
                <button class="filter-button ${filter.id === filterId ? "active" : ""}" data-filter="${filter.id}" type="button">
                  <i data-lucide="${filter.icon}"></i>
                  <span>${filter.label}</span>
                </button>
              `
            )
            .join("")}
        </nav>
        <div class="stats">
          <div>
            <strong>${items.length}</strong>
            <span>条目</span>
          </div>
          <div>
            <strong>${managedCount}</strong>
            <span>本工具</span>
          </div>
          <div>
            <strong>${disabledCount}</strong>
            <span>禁用</span>
          </div>
        </div>
      </aside>

      <section class="content">
        <header class="toolbar">
          <div class="search-box">
            <i data-lucide="search"></i>
            <input id="search" type="search" placeholder="搜索菜单、命令、注册表路径" value="${escapeHtml(query)}" />
          </div>
          <div class="toolbar-actions">
            <button class="icon-button" id="refresh" title="刷新" type="button">
              <i data-lucide="${loading ? "loader-circle" : "refresh-cw"}"></i>
            </button>
            <button class="primary-button" id="new-item" type="button">
              <i data-lucide="plus"></i>
              <span>新建</span>
            </button>
          </div>
        </header>

        <div class="workspace">
          <section class="list-panel" aria-label="右键菜单条目">
            <div class="list-head">
              <span>菜单项</span>
              <span>${visibleItems.length}</span>
            </div>
            <div class="item-list">
              ${
                visibleItems.length
                  ? visibleItems.map(renderItemButton).join("")
                  : `<div class="empty-state"><i data-lucide="inbox"></i><span>没有匹配条目</span></div>`
              }
            </div>
          </section>

          <section class="editor-panel" aria-label="编辑菜单项">
            ${renderEditor(selected)}
          </section>
        </div>
      </section>

      <div class="toast-region">
        ${toasts.map((toast) => `<div class="toast ${toast.tone}">${escapeHtml(toast.text)}</div>`).join("")}
      </div>
    </main>
  `;

  createIcons({ icons });
  bindEvents();
}

function renderItemButton(item: ContextItem): string {
  const selected = item.id === selectedId;
  const icon = item.targetKind === "extension" || item.targetKind === "allFiles" ? "file" : item.targetKind.includes("Background") ? "panel-top" : "folder";
  return `
    <button class="item-button ${selected ? "selected" : ""}" data-id="${escapeHtml(item.id)}" type="button">
      <span class="item-icon"><i data-lucide="${icon}"></i></span>
      <span class="item-body">
        <span class="item-title">${escapeHtml(item.label || item.verbKey)}</span>
        <span class="item-subtitle">${escapeHtml(item.targetLabel)} · ${escapeHtml(item.verbKey)}</span>
      </span>
      <span class="item-badges">
        ${item.managed ? `<span class="badge managed">托管</span>` : `<span class="badge">外部</span>`}
        ${item.disabled ? `<span class="badge muted">禁用</span>` : ""}
      </span>
    </button>
  `;
}

function renderEditor(selected: ContextItem | undefined): string {
  const targetKindOptions = targetOptions
    .map(
      (option) => `
        <option value="${option.kind}" ${form.targetKind === option.kind ? "selected" : ""}>
          ${option.label}
        </option>
      `
    )
    .join("");

  return `
    <form id="editor-form" class="editor-form">
      <div class="editor-head">
        <div>
          <h2>${selected ? "编辑菜单项" : "新建菜单项"}</h2>
          <span>${selected ? escapeHtml(selected.registryPath) : "HKCU\\Software\\Classes"}</span>
        </div>
        <div class="editor-actions">
          <button class="ghost-button" id="toggle-enabled" type="button" ${selected ? "" : "disabled"}>
            <i data-lucide="${form.disabled ? "eye" : "eye-off"}"></i>
            <span>${form.disabled ? "启用" : "禁用"}</span>
          </button>
          <button class="danger-button" id="delete-item" type="button" ${selected ? "" : "disabled"}>
            <i data-lucide="trash-2"></i>
            <span>删除</span>
          </button>
        </div>
      </div>

      <div class="form-grid">
        <label class="field">
          <span>菜单名称</span>
          <input name="label" value="${escapeHtml(form.label)}" placeholder="例如：用 VS Code 打开" />
        </label>

        <label class="field">
          <span>目标范围</span>
          <select name="targetKind">${targetKindOptions}</select>
        </label>

        <label class="field ${form.targetKind === "extension" ? "" : "hidden"}" id="extension-field">
          <span>扩展名</span>
          <input name="targetValue" value="${escapeHtml(form.targetValue)}" placeholder=".txt" />
        </label>

        <label class="field">
          <span>位置</span>
          <select name="position">
            <option value="" ${form.position === "" ? "selected" : ""}>默认</option>
            <option value="Top" ${form.position === "Top" ? "selected" : ""}>顶部</option>
            <option value="Bottom" ${form.position === "Bottom" ? "selected" : ""}>底部</option>
          </select>
        </label>
      </div>

      <label class="field wide">
        <span>程序或命令</span>
        <div class="input-with-button">
          <input name="executablePath" value="${escapeHtml(form.executablePath)}" placeholder="C:\\Program Files\\App\\app.exe" />
          <button class="icon-button" id="browse-program" title="选择程序" type="button">
            <i data-lucide="folder-open"></i>
          </button>
        </div>
      </label>

      <label class="field wide">
        <span>参数</span>
        <input name="arguments" value="${escapeHtml(form.arguments)}" placeholder="{target}" />
      </label>

      <label class="field wide">
        <span>图标</span>
        <div class="input-with-button">
          <input name="icon" value="${escapeHtml(form.icon)}" placeholder="留空使用程序图标" />
          <button class="icon-button" id="browse-icon" title="选择图标" type="button">
            <i data-lucide="image"></i>
          </button>
        </div>
      </label>

      <div class="toggles">
        <label class="toggle">
          <input name="extended" type="checkbox" ${form.extended ? "checked" : ""} />
          <span>Shift 扩展菜单</span>
        </label>
        <label class="toggle">
          <input name="disabled" type="checkbox" ${form.disabled ? "checked" : ""} />
          <span>禁用</span>
        </label>
      </div>

      <div class="preview">
        <div>
          <span>命令预览</span>
          <code>${escapeHtml(previewCommand || buildLocalPreview())}</code>
        </div>
        <span>${escapeHtml(tokenFor(form.targetKind))}</span>
      </div>

      <footer class="form-footer">
        <button class="ghost-button" id="reset-form" type="button" ${dirty ? "" : "disabled"}>
          <i data-lucide="rotate-ccw"></i>
          <span>还原</span>
        </button>
        <button class="primary-button" id="save-item" type="submit">
          <i data-lucide="save"></i>
          <span>保存</span>
        </button>
      </footer>
    </form>
  `;
}

function bindEvents(): void {
  document.querySelectorAll<HTMLButtonElement>("[data-filter]").forEach((button) => {
    button.addEventListener("click", () => {
      filterId = button.dataset.filter as (typeof filters)[number]["id"];
      render();
    });
  });

  document.querySelectorAll<HTMLButtonElement>("[data-id]").forEach((button) => {
    button.addEventListener("click", () => {
      selectedId = button.dataset.id ?? "";
      const item = selectedItem();
      if (item) {
        form = formFromItem(item);
        dirty = false;
        updatePreview();
      }
      render();
    });
  });

  document.querySelector<HTMLInputElement>("#search")?.addEventListener("input", (event) => {
    query = (event.target as HTMLInputElement).value;
    render();
  });

  document.querySelector<HTMLButtonElement>("#refresh")?.addEventListener("click", () => {
    void loadItems();
  });

  document.querySelector<HTMLButtonElement>("#new-item")?.addEventListener("click", () => {
    selectedId = "";
    form = createBlankForm();
    dirty = false;
    updatePreview();
    render();
  });

  const editorForm = document.querySelector<HTMLFormElement>("#editor-form");
  editorForm?.addEventListener("input", syncFormFromDom);
  editorForm?.addEventListener("change", syncFormFromDom);
  editorForm?.addEventListener("submit", (event) => {
    event.preventDefault();
    void saveItem();
  });

  document.querySelector<HTMLButtonElement>("#browse-program")?.addEventListener("click", () => {
    void chooseProgram();
  });

  document.querySelector<HTMLButtonElement>("#browse-icon")?.addEventListener("click", () => {
    void chooseIcon();
  });

  document.querySelector<HTMLButtonElement>("#toggle-enabled")?.addEventListener("click", () => {
    void toggleEnabled();
  });

  document.querySelector<HTMLButtonElement>("#delete-item")?.addEventListener("click", () => {
    void deleteItem();
  });

  document.querySelector<HTMLButtonElement>("#reset-form")?.addEventListener("click", () => {
    const item = selectedItem();
    form = item ? formFromItem(item) : createBlankForm();
    dirty = false;
    updatePreview();
    render();
  });
}

function syncFormFromDom(): void {
  const editorForm = document.querySelector<HTMLFormElement>("#editor-form");
  if (!editorForm) return;

  const previousTargetKind = form.targetKind;
  const data = new FormData(editorForm);
  form = {
    ...form,
    label: String(data.get("label") ?? ""),
    targetKind: String(data.get("targetKind") ?? "allFiles") as TargetKind,
    targetValue: String(data.get("targetValue") ?? ""),
    executablePath: String(data.get("executablePath") ?? ""),
    arguments: String(data.get("arguments") ?? ""),
    icon: String(data.get("icon") ?? ""),
    position: String(data.get("position") ?? "") as Position,
    extended: data.get("extended") === "on",
    disabled: data.get("disabled") === "on"
  };
  dirty = true;
  updatePreview();

  if (previousTargetKind !== form.targetKind) {
    render();
    return;
  }

  refreshPreviewDom();
  const resetButton = document.querySelector<HTMLButtonElement>("#reset-form");
  if (resetButton) {
    resetButton.disabled = false;
  }
}

function buildLocalPreview(): string {
  const executable = form.executablePath.trim();
  const quoted = executable.includes(" ") && !executable.startsWith('"') ? `"${executable}"` : executable;
  const args = (form.arguments || "{target}")
    .replaceAll("{target}", `"${tokenFor(form.targetKind)}"`)
    .replaceAll("{targetRaw}", tokenFor(form.targetKind))
    .replaceAll("{all}", "%*")
    .trim();
  return `${quoted}${args ? ` ${args}` : ""}`.trim();
}

function updatePreview(): void {
  previewCommand = buildLocalPreview();
}

function refreshPreviewDom(): void {
  const previewCode = document.querySelector<HTMLElement>(".preview code");
  const previewToken = document.querySelector<HTMLElement>(".preview > span");
  if (previewCode) {
    previewCode.textContent = previewCommand;
  }
  if (previewToken) {
    previewToken.textContent = tokenFor(form.targetKind);
  }
}

function showToast(text: string, tone: Toast["tone"] = "info"): void {
  const toast: Toast = { id: toastId++, tone, text };
  toasts = [...toasts, toast].slice(-3);
  render();
  window.setTimeout(() => {
    toasts = toasts.filter((item) => item.id !== toast.id);
    render();
  }, 3200);
}

async function loadItems(): Promise<void> {
  loading = true;
  render();
  try {
    if (!isTauriRuntime()) {
      items = [];
      selectedId = "";
      form = createBlankForm();
      dirty = false;
      updatePreview();
      if (!runtimeNoticeShown) {
        runtimeNoticeShown = true;
        showToast(desktopRequiredMessage(), "info");
      }
      return;
    }

    items = await invoke<ContextItem[]>("list_context_items");
    if (items.length && !selectedItem()) {
      selectedId = items[0].id;
      form = formFromItem(items[0]);
    }
    if (!items.length) {
      selectedId = "";
      form = createBlankForm();
    }
    dirty = false;
    updatePreview();
  } catch (error) {
    showToast(String(error), "error");
  } finally {
    loading = false;
    render();
  }
}

async function saveItem(): Promise<void> {
  if (!requireTauriRuntime()) return;

  normalizeForm();

  if (!form.label.trim()) {
    showToast("请输入菜单名称", "error");
    return;
  }
  if (!form.executablePath.trim()) {
    showToast("请选择程序或输入命令", "error");
    return;
  }
  if (form.targetKind === "extension" && !form.targetValue.trim()) {
    showToast("请输入扩展名", "error");
    return;
  }

  try {
    const saved = await invoke<ContextItem>("save_context_item", { input: form });
    await loadItems();
    selectedId = saved.id;
    const item = selectedItem();
    form = item ? formFromItem(item) : formFromItem(saved);
    dirty = false;
    showToast("已保存", "success");
    render();
  } catch (error) {
    showToast(String(error), "error");
  }
}

async function deleteItem(): Promise<void> {
  if (!requireTauriRuntime()) return;

  const item = selectedItem();
  if (!item) return;

  const confirmed = window.confirm(`删除“${item.label || item.verbKey}”？`);
  if (!confirmed) return;

  try {
    await invoke("delete_context_item", { location: item.location });
    selectedId = "";
    await loadItems();
    showToast("已删除", "success");
  } catch (error) {
    showToast(String(error), "error");
  }
}

async function toggleEnabled(): Promise<void> {
  if (!requireTauriRuntime()) return;

  const item = selectedItem();
  if (!item) return;

  try {
    await invoke("set_context_item_enabled", {
      location: item.location,
      enabled: item.disabled
    });
    await loadItems();
    showToast(item.disabled ? "已启用" : "已禁用", "success");
  } catch (error) {
    showToast(String(error), "error");
  }
}

async function chooseProgram(): Promise<void> {
  if (!requireTauriRuntime()) return;

  const path = await open({
    multiple: false,
    directory: false,
    filters: [
      { name: "可执行文件", extensions: ["exe", "bat", "cmd", "ps1", "lnk"] },
      { name: "所有文件", extensions: ["*"] }
    ]
  });
  if (typeof path !== "string") return;

  form = {
    ...form,
    executablePath: path,
    icon: form.icon || path
  };
  dirty = true;
  updatePreview();
  render();
}

async function chooseIcon(): Promise<void> {
  if (!requireTauriRuntime()) return;

  const path = await open({
    multiple: false,
    directory: false,
    filters: [
      { name: "图标来源", extensions: ["ico", "exe", "dll"] },
      { name: "所有文件", extensions: ["*"] }
    ]
  });
  if (typeof path !== "string") return;

  form = {
    ...form,
    icon: path
  };
  dirty = true;
  updatePreview();
  render();
}

function normalizeForm(): void {
  form = {
    ...form,
    label: form.label.trim(),
    targetValue: normalizeExtension(form.targetValue),
    executablePath: form.executablePath.trim(),
    arguments: (form.arguments || "{target}").trim(),
    icon: form.icon.trim()
  };
}

function normalizeExtension(value: string): string {
  const trimmed = value.trim();
  if (!trimmed) return "";
  return trimmed.startsWith(".") ? trimmed : `.${trimmed}`;
}

render();
void loadItems();
