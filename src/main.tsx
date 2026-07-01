import {
  ApiOutlined,
  AppstoreOutlined,
  BlockOutlined,
  CheckCircleOutlined,
  CodeOutlined,
  DeleteOutlined,
  DesktopOutlined,
  EyeInvisibleOutlined,
  EyeOutlined,
  FileAddOutlined,
  FileOutlined,
  FilterOutlined,
  FolderOpenOutlined,
  FolderOutlined,
  InboxOutlined,
  PictureOutlined,
  PlusOutlined,
  ReloadOutlined,
  RollbackOutlined,
  SaveOutlined,
  SearchOutlined,
  SendOutlined,
  ShopOutlined,
  StopOutlined,
  ToolOutlined,
  WindowsOutlined
} from "@ant-design/icons";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import {
  App as AntApp,
  Button,
  Card,
  Checkbox,
  ConfigProvider,
  Descriptions,
  Empty,
  Form,
  Input,
  Layout,
  List,
  Menu,
  Select,
  Space,
  Spin,
  Tag,
  Tooltip,
  Typography
} from "antd";
import "antd/dist/reset.css";
import { type ReactNode, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import "./styles.css";

type TargetKind = string;
type Position = "" | "Top" | "Bottom";
type TargetScopeFilter = "all" | string;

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
  iconDataUrl: string;
  position: Position;
  extended: boolean;
  disabled: boolean;
  managed: boolean;
  itemType: string;
  typeLabel: string;
  sourceLabel: string;
  canEdit: boolean;
  canDelete: boolean;
  canToggle: boolean;
  filePath: string;
  guid: string;
  notes: string;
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

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

const { Header, Sider, Content } = Layout;
const { Text, Title } = Typography;

const targetOptions: Array<{ kind: TargetKind; label: string; token: string }> = [
  { kind: "allFiles", label: "任意文件", token: "%1" },
  { kind: "extension", label: "指定扩展名", token: "%1" },
  { kind: "folderClass", label: "文件夹", token: "%1" },
  { kind: "folder", label: "目录", token: "%1" },
  { kind: "folderBackground", label: "目录空白处", token: "%V" },
  { kind: "desktopBackground", label: "桌面空白处", token: "%V" },
  { kind: "drive", label: "磁盘", token: "%1" },
  { kind: "allFilesystemObjects", label: "文件和文件夹", token: "%1" },
  { kind: "computer", label: "此电脑", token: "%1" },
  { kind: "recycleBin", label: "回收站", token: "%1" },
  { kind: "library", label: "库", token: "%1" },
  { kind: "libraryBackground", label: "库空白处", token: "%V" },
  { kind: "userLibraryFolder", label: "用户库", token: "%1" },
  { kind: "lnkFile", label: "快捷方式", token: "%1" },
  { kind: "uwpShortcut", label: "UWP 快捷方式", token: "%1" },
  { kind: "exeFile", label: "EXE 文件", token: "%1" },
  { kind: "unknownType", label: "未知类型", token: "%1" }
];

const filters = [
  { id: "all", label: "全部", icon: <FilterOutlined /> },
  { id: "shell", label: "Shell", icon: <CodeOutlined /> },
  { id: "shellex", label: "ShellEx", icon: <ApiOutlined /> },
  { id: "newMenu", label: "新建", icon: <FileAddOutlined /> },
  { id: "sendTo", label: "发送到", icon: <SendOutlined /> },
  { id: "openWith", label: "打开方式", icon: <AppstoreOutlined /> },
  { id: "winX", label: "Win+X", icon: <WindowsOutlined /> },
  { id: "managed", label: "本工具", icon: <CheckCircleOutlined /> },
  { id: "disabled", label: "已禁用", icon: <StopOutlined /> }
] as const;

type FilterId = (typeof filters)[number]["id"];

function isTauriRuntime(): boolean {
  return typeof window.__TAURI_INTERNALS__ === "object" && window.__TAURI_INTERNALS__ !== null;
}

function desktopRequiredMessage(): string {
  return "普通浏览器只能预览界面。请用 npm run tauri:dev 启动桌面应用后读写右键菜单。";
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
  const supportedKind = targetOptions.some((option) => option.kind === item.targetKind)
    ? item.targetKind
    : "allFiles";

  return {
    location: item.location,
    label: item.label,
    targetKind: supportedKind,
    targetValue: item.targetValue,
    executablePath: item.executablePath,
    arguments: item.arguments || "{target}",
    icon: item.icon,
    position: item.position,
    extended: item.extended,
    disabled: item.disabled
  };
}

function isEditableShell(item: ContextItem | undefined): boolean {
  return Boolean(
    item &&
      item.itemType === "shell" &&
      item.canEdit &&
      targetOptions.some((option) => option.kind === item.targetKind)
  );
}

function tokenFor(kind: TargetKind): string {
  return targetOptions.find((option) => option.kind === kind)?.token ?? "%1";
}

function targetScopeKey(item: ContextItem): string {
  return JSON.stringify([item.targetKind, item.targetValue, item.targetLabel]);
}

function buildLocalPreview(form: ContextItemInput): string {
  const executable = form.executablePath.trim();
  const quoted = executable.includes(" ") && !executable.startsWith('"') ? `"${executable}"` : executable;
  const args = (form.arguments || "{target}")
    .replaceAll("{target}", `"${tokenFor(form.targetKind)}"`)
    .replaceAll("{targetRaw}", tokenFor(form.targetKind))
    .replaceAll("{all}", "%*")
    .trim();
  return `${quoted}${args ? ` ${args}` : ""}`.trim();
}

function normalizeExtension(value: string): string {
  const trimmed = value.trim();
  if (!trimmed) return "";
  return trimmed.startsWith(".") ? trimmed : `.${trimmed}`;
}

function normalizeFormValue(form: ContextItemInput): ContextItemInput {
  return {
    ...form,
    label: form.label.trim(),
    targetValue: normalizeExtension(form.targetValue),
    executablePath: form.executablePath.trim(),
    arguments: (form.arguments || "{target}").trim(),
    icon: form.icon.trim()
  };
}

function fallbackIconForItem(item: ContextItem): ReactNode {
  if (item.itemType === "shellex") return <ApiOutlined />;
  if (item.itemType === "shellNew") return <FileAddOutlined />;
  if (item.itemType === "sendTo") return <SendOutlined />;
  if (item.itemType === "openWith") return <AppstoreOutlined />;
  if (item.itemType === "winX" || item.itemType === "winXGroup") return <WindowsOutlined />;
  if (item.itemType === "blockedGuid") return <BlockOutlined />;
  if (item.itemType === "commandStore") return <ShopOutlined />;
  if (item.targetKind.includes("Background")) return <DesktopOutlined />;
  if (["folder", "folderClass", "drive", "library", "allFilesystemObjects"].includes(item.targetKind)) {
    return <FolderOutlined />;
  }
  return <FileOutlined />;
}

function itemIcon(item: ContextItem): ReactNode {
  if (item.iconDataUrl) {
    return <img src={item.iconDataUrl} alt="" loading="lazy" />;
  }
  return fallbackIconForItem(item);
}

function detailValue(value: string, mono = false): ReactNode {
  return <span className={mono ? "breakable mono" : "breakable"}>{value}</span>;
}

function ContextMenuManager(): ReactNode {
  const { message, modal } = AntApp.useApp();
  const runtimeNoticeShownRef = useRef(false);
  const selectedIdRef = useRef("");
  const [items, setItems] = useState<ContextItem[]>([]);
  const [selectedId, setSelectedId] = useState("");
  const [filterId, setFilterId] = useState<FilterId>("all");
  const [targetScope, setTargetScope] = useState<TargetScopeFilter>("all");
  const [query, setQuery] = useState("");
  const [loading, setLoading] = useState(false);
  const [form, setForm] = useState<ContextItemInput>(() => createBlankForm());
  const [dirty, setDirty] = useState(false);

  useEffect(() => {
    selectedIdRef.current = selectedId;
  }, [selectedId]);

  const selectedItem = useMemo(() => items.find((item) => item.id === selectedId), [items, selectedId]);

  const previewCommand = useMemo(() => buildLocalPreview(form), [form]);

  const scopeOptions = useMemo(() => {
    const options = new Map<string, { key: string; label: string; count: number; order: number }>();

    items.forEach((item) => {
      const key = targetScopeKey(item);
      const fixedIndex = targetOptions.findIndex((option) => option.kind === item.targetKind);
      const order = fixedIndex >= 0 ? fixedIndex : Number.MAX_SAFE_INTEGER;
      const existing = options.get(key);
      if (existing) {
        existing.count += 1;
        return;
      }
      options.set(key, {
        key,
        label: item.targetLabel || item.targetKind,
        count: 1,
        order
      });
    });

    return [...options.values()].sort((a, b) => {
      if (a.order !== b.order) return a.order - b.order;
      return a.label.localeCompare(b.label, "zh-Hans-CN");
    });
  }, [items]);

  const filteredItems = useMemo(() => {
    const lowered = query.trim().toLowerCase();
    return items
      .filter((item) => {
        if (filterId === "shell" && item.itemType !== "shell" && item.itemType !== "commandStore") return false;
        if (filterId === "shellex" && item.itemType !== "shellex" && item.itemType !== "blockedGuid") return false;
        if (filterId === "newMenu" && item.itemType !== "shellNew") return false;
        if (filterId === "sendTo" && item.itemType !== "sendTo") return false;
        if (filterId === "openWith" && item.itemType !== "openWith") return false;
        if (filterId === "winX" && item.itemType !== "winX" && item.itemType !== "winXGroup") return false;
        if (filterId === "managed" && !item.managed) return false;
        if (filterId === "disabled" && !item.disabled) return false;
        if (targetScope !== "all" && targetScopeKey(item) !== targetScope) return false;

        if (!lowered) return true;
        const haystack = [
          item.label,
          item.typeLabel,
          item.sourceLabel,
          item.targetLabel,
          item.command,
          item.registryPath,
          item.executablePath,
          item.filePath,
          item.guid,
          item.icon,
          item.notes
        ]
          .join(" ")
          .toLowerCase();
        return haystack.includes(lowered);
      })
      .sort((a, b) => {
        if (a.disabled !== b.disabled) return Number(a.disabled) - Number(b.disabled);
        if (a.managed !== b.managed) return Number(b.managed) - Number(a.managed);
        if (a.itemType !== b.itemType) return a.itemType.localeCompare(b.itemType, "zh-Hans-CN");
        return a.label.localeCompare(b.label, "zh-Hans-CN");
      });
  }, [filterId, items, query, targetScope]);

  const managedCount = useMemo(() => items.filter((item) => item.managed).length, [items]);
  const disabledCount = useMemo(() => items.filter((item) => item.disabled).length, [items]);

  const notify = useCallback(
    (text: string, tone: "info" | "success" | "error" = "info") => {
      void message.open({ type: tone, content: text });
    },
    [message]
  );

  const requireTauriRuntime = useCallback(() => {
    if (isTauriRuntime()) return true;
    notify(desktopRequiredMessage(), "info");
    return false;
  }, [notify]);

  const loadItems = useCallback(
    async (preferredSelectedId?: string): Promise<ContextItem[]> => {
      setLoading(true);
      try {
        if (!isTauriRuntime()) {
          setItems([]);
          setSelectedId("");
          selectedIdRef.current = "";
          setTargetScope("all");
          setForm(createBlankForm());
          setDirty(false);
          if (!runtimeNoticeShownRef.current) {
            runtimeNoticeShownRef.current = true;
            notify(desktopRequiredMessage(), "info");
          }
          return [];
        }

        const nextItems = await invoke<ContextItem[]>("list_context_items");
        const preferred = preferredSelectedId ?? selectedIdRef.current;
        const nextSelectedId = nextItems.some((item) => item.id === preferred) ? preferred : nextItems[0]?.id ?? "";
        const nextSelectedItem = nextItems.find((item) => item.id === nextSelectedId);

        setItems(nextItems);
        setSelectedId(nextSelectedId);
        selectedIdRef.current = nextSelectedId;
        setTargetScope((current) =>
          current !== "all" && !nextItems.some((item) => targetScopeKey(item) === current) ? "all" : current
        );
        setForm(nextSelectedItem ? formFromItem(nextSelectedItem) : createBlankForm());
        setDirty(false);
        return nextItems;
      } catch (error) {
        notify(String(error), "error");
        return [];
      } finally {
        setLoading(false);
      }
    },
    [notify]
  );

  useEffect(() => {
    void loadItems();
  }, [loadItems]);

  const updateForm = useCallback((patch: Partial<ContextItemInput>) => {
    setForm((current) => ({ ...current, ...patch }));
    setDirty(true);
  }, []);

  const chooseItem = useCallback((item: ContextItem) => {
    setSelectedId(item.id);
    selectedIdRef.current = item.id;
    setForm(formFromItem(item));
    setDirty(false);
  }, []);

  const createNewItem = useCallback(() => {
    setSelectedId("");
    selectedIdRef.current = "";
    setForm(createBlankForm());
    setDirty(false);
  }, []);

  const resetForm = useCallback(() => {
    const item = items.find((entry) => entry.id === selectedId);
    setForm(item ? formFromItem(item) : createBlankForm());
    setDirty(false);
  }, [items, selectedId]);

  const saveItem = useCallback(async () => {
    if (!requireTauriRuntime()) return;

    if (selectedItem && !isEditableShell(selectedItem)) {
      notify("这个系统项不能用普通命令表单保存", "error");
      return;
    }

    const normalized = normalizeFormValue(form);

    if (!normalized.label.trim()) {
      notify("请输入菜单名称", "error");
      return;
    }
    if (!normalized.executablePath.trim()) {
      notify("请选择程序或输入命令", "error");
      return;
    }
    if (normalized.targetKind === "extension" && !normalized.targetValue.trim()) {
      notify("请输入扩展名", "error");
      return;
    }

    setForm(normalized);

    try {
      const saved = await invoke<ContextItem>("save_context_item", { input: normalized });
      const nextItems = await loadItems(saved.id);
      const savedItem = nextItems.find((item) => item.id === saved.id) ?? saved;
      setForm(formFromItem(savedItem));
      setSelectedId(saved.id);
      selectedIdRef.current = saved.id;
      setDirty(false);
      notify("已保存", "success");
    } catch (error) {
      notify(String(error), "error");
    }
  }, [form, loadItems, notify, requireTauriRuntime, selectedItem]);

  const deleteItem = useCallback(() => {
    if (!requireTauriRuntime()) return;
    if (!selectedItem) return;
    if (!selectedItem.canDelete) {
      notify("这个条目不支持在此删除", "info");
      return;
    }

    modal.confirm({
      title: `删除“${selectedItem.label || selectedItem.verbKey}”？`,
      content: selectedItem.registryPath,
      okText: "删除",
      okButtonProps: { danger: true },
      cancelText: "取消",
      async onOk() {
        try {
          await invoke("delete_context_item", { location: selectedItem.location });
          setSelectedId("");
          selectedIdRef.current = "";
          await loadItems();
          notify("已删除", "success");
        } catch (error) {
          notify(String(error), "error");
          throw error;
        }
      }
    });
  }, [loadItems, modal, notify, requireTauriRuntime, selectedItem]);

  const toggleEnabled = useCallback(async () => {
    if (!requireTauriRuntime()) return;
    if (!selectedItem) return;
    if (!selectedItem.canToggle) {
      notify("这个条目不支持启停", "info");
      return;
    }

    try {
      await invoke("set_context_item_enabled", {
        location: selectedItem.location,
        enabled: selectedItem.disabled
      });
      await loadItems(selectedItem.id);
      notify(selectedItem.disabled ? "已启用" : "已禁用", "success");
    } catch (error) {
      notify(String(error), "error");
    }
  }, [loadItems, notify, requireTauriRuntime, selectedItem]);

  const chooseProgram = useCallback(async () => {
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

    updateForm({
      executablePath: path,
      icon: form.icon || path
    });
  }, [form.icon, requireTauriRuntime, updateForm]);

  const chooseIcon = useCallback(async () => {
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

    updateForm({ icon: path });
  }, [requireTauriRuntime, updateForm]);

  const renderListItem = useCallback(
    (item: ContextItem) => (
      <List.Item className="menu-list-row">
        <button
          className={`item-button ${item.id === selectedId ? "selected" : ""}`}
          type="button"
          onClick={() => chooseItem(item)}
        >
          <span className="item-icon">{itemIcon(item)}</span>
          <span className="item-body">
            <span className="item-title">{item.label || item.verbKey}</span>
            <span className="item-subtitle">
              {item.typeLabel} · {item.targetLabel} · {item.sourceLabel}
            </span>
          </span>
          <span className="item-badges">
            {item.managed ? <Tag color="success">托管</Tag> : <Tag>{item.sourceLabel}</Tag>}
            {item.disabled ? <Tag color="warning">禁用</Tag> : null}
          </span>
        </button>
      </List.Item>
    ),
    [chooseItem, selectedId]
  );

  const renderDetails = useCallback(
    (item: ContextItem) => {
      const command = item.command || item.executablePath || item.filePath;
      const detailItems = [
        item.typeLabel && { key: "type", label: "类型", children: detailValue(item.typeLabel) },
        item.targetLabel && { key: "scope", label: "范围", children: detailValue(item.targetLabel) },
        item.sourceLabel && { key: "source", label: "来源", children: detailValue(item.sourceLabel) },
        item.verbKey && { key: "verb", label: "键名", children: detailValue(item.verbKey, true) },
        item.guid && { key: "guid", label: "GUID", children: detailValue(item.guid, true) },
        command && { key: "command", label: "命令", children: detailValue(command, true) },
        item.filePath && { key: "file", label: "文件", children: detailValue(item.filePath, true) },
        item.registryPath && { key: "registry", label: "位置", children: detailValue(item.registryPath, true) },
        { key: "status", label: "状态", children: detailValue(item.disabled ? "已禁用" : "已启用") },
        item.notes && { key: "notes", label: "备注", children: detailValue(item.notes) }
      ].filter(Boolean) as Array<{ key: string; label: string; children: ReactNode }>;

      return (
        <div className="details-panel">
          <div className="editor-head">
            <div>
              <Title level={2}>{item.label || item.verbKey}</Title>
              <Text className="registry-path">{item.registryPath}</Text>
            </div>
            <Space>
              <Button
                disabled={!item.canToggle}
                icon={item.disabled ? <EyeOutlined /> : <EyeInvisibleOutlined />}
                onClick={() => void toggleEnabled()}
              >
                {item.disabled ? "启用" : "禁用"}
              </Button>
              <Button danger disabled={!item.canDelete} icon={<DeleteOutlined />} onClick={deleteItem}>
                删除
              </Button>
            </Space>
          </div>
          <Descriptions bordered column={1} items={detailItems} size="middle" />
        </div>
      );
    },
    [deleteItem, toggleEnabled]
  );

  const renderEditor = () => {
    if (selectedItem && !isEditableShell(selectedItem)) {
      return renderDetails(selectedItem);
    }

    const canToggle = Boolean(selectedItem?.canToggle);
    const canDelete = Boolean(selectedItem?.canDelete);

    return (
      <Form className="editor-form" layout="vertical" onFinish={() => void saveItem()}>
        <div className="editor-head">
          <div>
            <Title level={2}>{selectedItem ? "编辑菜单项" : "新建菜单项"}</Title>
            <Text className="registry-path">{selectedItem ? selectedItem.registryPath : "HKCU\\Software\\Classes"}</Text>
          </div>
          <Space>
            <Button
              disabled={!canToggle}
              icon={form.disabled ? <EyeOutlined /> : <EyeInvisibleOutlined />}
              onClick={() => void toggleEnabled()}
            >
              {form.disabled ? "启用" : "禁用"}
            </Button>
            <Button danger disabled={!canDelete} icon={<DeleteOutlined />} onClick={deleteItem}>
              删除
            </Button>
          </Space>
        </div>

        <div className="form-grid">
          <Form.Item label="菜单名称" required>
            <Input
              placeholder="例如：用 VS Code 打开"
              value={form.label}
              onChange={(event) => updateForm({ label: event.target.value })}
            />
          </Form.Item>
          <Form.Item label="目标范围">
            <Select
              options={targetOptions.map((option) => ({ value: option.kind, label: option.label }))}
              value={form.targetKind}
              onChange={(value) => updateForm({ targetKind: value })}
            />
          </Form.Item>
          {form.targetKind === "extension" ? (
            <Form.Item label="扩展名" required>
              <Input
                placeholder=".txt"
                value={form.targetValue}
                onChange={(event) => updateForm({ targetValue: event.target.value })}
              />
            </Form.Item>
          ) : null}
          <Form.Item label="位置">
            <Select
              options={[
                { value: "", label: "默认" },
                { value: "Top", label: "顶部" },
                { value: "Bottom", label: "底部" }
              ]}
              value={form.position}
              onChange={(value) => updateForm({ position: value as Position })}
            />
          </Form.Item>
        </div>

        <Form.Item label="程序或命令" required>
          <Space.Compact block>
            <Input
              placeholder="C:\\Program Files\\App\\app.exe"
              value={form.executablePath}
              onChange={(event) => updateForm({ executablePath: event.target.value })}
            />
            <Tooltip title="选择程序">
              <Button icon={<FolderOpenOutlined />} onClick={() => void chooseProgram()} />
            </Tooltip>
          </Space.Compact>
        </Form.Item>

        <Form.Item label="参数">
          <Input
            placeholder="{target}"
            value={form.arguments}
            onChange={(event) => updateForm({ arguments: event.target.value })}
          />
        </Form.Item>

        <Form.Item label="图标">
          <Space.Compact block>
            <Input
              placeholder="留空使用程序图标"
              value={form.icon}
              onChange={(event) => updateForm({ icon: event.target.value })}
            />
            <Tooltip title="选择图标">
              <Button icon={<PictureOutlined />} onClick={() => void chooseIcon()} />
            </Tooltip>
          </Space.Compact>
        </Form.Item>

        <Space className="toggles" wrap>
          <Checkbox checked={form.extended} onChange={(event) => updateForm({ extended: event.target.checked })}>
            Shift 扩展菜单
          </Checkbox>
          <Checkbox checked={form.disabled} onChange={(event) => updateForm({ disabled: event.target.checked })}>
            禁用
          </Checkbox>
        </Space>

        <div className="preview">
          <div>
            <span>命令预览</span>
            <code>{previewCommand}</code>
          </div>
          <Tag>{tokenFor(form.targetKind)}</Tag>
        </div>

        <div className="form-footer">
          <Button disabled={!dirty} icon={<RollbackOutlined />} onClick={resetForm}>
            还原
          </Button>
          <Button htmlType="submit" icon={<SaveOutlined />} type="primary">
            保存
          </Button>
        </div>
      </Form>
    );
  };

  return (
    <Layout className="app-shell">
      <Sider className="sidebar" theme="light" width={248}>
        <div className="brand">
          <div className="brand-mark">
            <ToolOutlined />
          </div>
          <div>
            <Title level={1}>右键菜单管理器</Title>
            <Text>Windows Explorer</Text>
          </div>
        </div>

        <Menu
          className="filter-menu"
          items={filters.map((filter) => ({
            key: filter.id,
            icon: filter.icon,
            label: filter.label
          }))}
          mode="inline"
          onClick={({ key }) => setFilterId(key as FilterId)}
          selectedKeys={[filterId]}
        />

        <div className="stats">
          <div>
            <strong>{items.length}</strong>
            <span>条目</span>
          </div>
          <div>
            <strong>{managedCount}</strong>
            <span>本工具</span>
          </div>
          <div>
            <strong>{disabledCount}</strong>
            <span>禁用</span>
          </div>
        </div>
      </Sider>

      <Layout className="main-area">
        <Header className="toolbar">
          <div className="toolbar-filters">
            <Input
              allowClear
              className="search-input"
              placeholder="搜索菜单、类型、范围、命令、注册表路径、GUID"
              prefix={<SearchOutlined />}
              value={query}
              onChange={(event) => setQuery(event.target.value)}
            />
            <Space className="scope-filter" size={8}>
              <Text>目标范围</Text>
              <Select
                className="scope-select"
                options={[
                  { value: "all", label: `全部范围 (${items.length})` },
                  ...scopeOptions.map((option) => ({
                    value: option.key,
                    label: `${option.label} (${option.count})`
                  }))
                ]}
                value={targetScope}
                onChange={setTargetScope}
              />
            </Space>
          </div>
          <Space>
            <Tooltip title="刷新">
              <Button icon={<ReloadOutlined />} loading={loading} onClick={() => void loadItems()} />
            </Tooltip>
            <Button icon={<PlusOutlined />} type="primary" onClick={createNewItem}>
              新建
            </Button>
          </Space>
        </Header>

        <Content className="workspace">
          <Card
            className="list-panel"
            styles={{ body: { padding: 0, minHeight: 0, flex: 1, overflow: "hidden" } }}
            title="菜单项"
            extra={<Text strong>{filteredItems.length}</Text>}
          >
            <Spin spinning={loading}>
              <div className="item-list">
                {filteredItems.length ? (
                  <List dataSource={filteredItems} renderItem={renderListItem} split={false} />
                ) : (
                  <Empty description="没有匹配条目" image={<InboxOutlined className="empty-icon" />} />
                )}
              </div>
            </Spin>
          </Card>

          <Card className="editor-panel" styles={{ body: { padding: 0, minHeight: 0 } }}>
            {renderEditor()}
          </Card>
        </Content>
      </Layout>
    </Layout>
  );
}

function Root(): ReactNode {
  return (
    <ConfigProvider
      theme={{
        token: {
          borderRadius: 8,
          colorPrimary: "#087d8f",
          fontFamily: 'Inter, "Segoe UI", "Microsoft YaHei UI", "Microsoft YaHei", system-ui, sans-serif'
        }
      }}
    >
      <AntApp>
        <ContextMenuManager />
      </AntApp>
    </ConfigProvider>
  );
}

const appRoot = document.querySelector<HTMLDivElement>("#app");

if (!appRoot) {
  throw new Error("App root not found");
}

createRoot(appRoot).render(<Root />);
