import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { App as AntApp, Card, Layout } from "antd";
import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { ContextItemEditor } from "./ContextItemEditor";
import { ContextItemListPanel } from "./ContextItemListPanel";
import { CreateContextItemModal } from "./CreateContextItemModal";
import { SettingsPage } from "./SettingsPage";
import { Sidebar } from "./Sidebar";
import { ManagerToolbar, SettingsToolbar } from "./Toolbar";
import { type FilterId, targetOptions } from "./constants";
import { desktopRequiredMessage, isTauriRuntime } from "./runtime";
import type { ActiveView, ContextItem, ContextItemInput, TargetScopeFilter } from "./types";
import {
  buildLocalPreview,
  createBlankForm,
  formFromItem,
  isEditableShell,
  normalizeFormValue,
  targetScopeKey,
  validateFormValue
} from "./utils";

const { Content } = Layout;

export function ContextMenuManager(): ReactNode {
  const { message, modal } = AntApp.useApp();
  const runtimeNoticeShownRef = useRef(false);
  const selectedIdRef = useRef("");
  const editorScrollRef = useRef<HTMLDivElement>(null);
  const createFormScrollRef = useRef<HTMLDivElement>(null);
  const [items, setItems] = useState<ContextItem[]>([]);
  const [selectedId, setSelectedId] = useState("");
  const [activeView, setActiveView] = useState<ActiveView>("manager");
  const [filterId, setFilterId] = useState<FilterId>("all");
  const [targetScope, setTargetScope] = useState<TargetScopeFilter>("all");
  const [query, setQuery] = useState("");
  const [loading, setLoading] = useState(false);
  const [form, setForm] = useState<ContextItemInput>(() => createBlankForm());
  const [dirty, setDirty] = useState(false);
  const [createModalOpen, setCreateModalOpen] = useState(false);
  const [newForm, setNewForm] = useState<ContextItemInput>(() => createBlankForm());
  const [newDirty, setNewDirty] = useState(false);

  useEffect(() => {
    selectedIdRef.current = selectedId;
  }, [selectedId]);

  useEffect(() => {
    const frame = window.requestAnimationFrame(() => {
      if (!editorScrollRef.current) return;
      editorScrollRef.current.scrollTop = 0;
      editorScrollRef.current.scrollLeft = 0;
    });

    return () => window.cancelAnimationFrame(frame);
  }, [selectedId]);

  useEffect(() => {
    if (!createModalOpen) return;

    const frame = window.requestAnimationFrame(() => {
      if (!createFormScrollRef.current) return;
      createFormScrollRef.current.scrollTop = 0;
      createFormScrollRef.current.scrollLeft = 0;
    });

    return () => window.cancelAnimationFrame(frame);
  }, [createModalOpen]);

  const selectedItem = useMemo(() => items.find((item) => item.id === selectedId), [items, selectedId]);
  const previewCommand = useMemo(() => buildLocalPreview(form), [form]);
  const newPreviewCommand = useMemo(() => buildLocalPreview(newForm), [newForm]);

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

  const scopeSelectOptions = useMemo(
    () => [
      { value: "all", label: `全部范围 (${items.length})` },
      ...scopeOptions.map((option) => ({
        value: option.key,
        label: `${option.label} (${option.count})`
      }))
    ],
    [items.length, scopeOptions]
  );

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

  const updateNewForm = useCallback((patch: Partial<ContextItemInput>) => {
    setNewForm((current) => ({ ...current, ...patch }));
    setNewDirty(true);
  }, []);

  const chooseItem = useCallback((item: ContextItem) => {
    setSelectedId(item.id);
    selectedIdRef.current = item.id;
    setForm(formFromItem(item));
    setDirty(false);
  }, []);

  const createNewItem = useCallback(() => {
    setNewForm(createBlankForm());
    setNewDirty(false);
    setCreateModalOpen(true);
  }, []);

  const resetForm = useCallback(() => {
    const item = items.find((entry) => entry.id === selectedId);
    setForm(item ? formFromItem(item) : createBlankForm());
    setDirty(false);
  }, [items, selectedId]);

  const resetNewForm = useCallback(() => {
    setNewForm(createBlankForm());
    setNewDirty(false);
  }, []);

  const saveFormValue = useCallback(
    async (
      input: ContextItemInput,
      options: {
        currentItem?: ContextItem;
        onNormalized: (normalized: ContextItemInput) => void;
        onSaved?: (savedItem: ContextItem) => void;
      }
    ): Promise<boolean> => {
      if (!requireTauriRuntime()) return false;

      if (options.currentItem && !isEditableShell(options.currentItem)) {
        notify("这个系统项不能用普通命令表单保存", "error");
        return false;
      }

      const normalized = normalizeFormValue(input);
      const validationError = validateFormValue(normalized);

      if (validationError) {
        notify(validationError, "error");
        return false;
      }

      options.onNormalized(normalized);

      try {
        const saved = await invoke<ContextItem>("save_context_item", { input: normalized });
        const nextItems = await loadItems(saved.id);
        const savedItem = nextItems.find((item) => item.id === saved.id) ?? saved;
        setSelectedId(saved.id);
        selectedIdRef.current = saved.id;
        options.onSaved?.(savedItem);
        notify("已保存", "success");
        return true;
      } catch (error) {
        notify(String(error), "error");
        return false;
      }
    },
    [loadItems, notify, requireTauriRuntime]
  );

  const saveItem = useCallback(async () => {
    if (!requireTauriRuntime()) return;

    if (selectedItem && !isEditableShell(selectedItem)) {
      notify("这个系统项不能用普通命令表单保存", "error");
      return;
    }

    const saved = await saveFormValue(form, {
      currentItem: selectedItem,
      onNormalized: setForm,
      onSaved: (savedItem) => {
        setForm(formFromItem(savedItem));
      }
    });

    if (saved) {
      setDirty(false);
    }
  }, [form, notify, requireTauriRuntime, saveFormValue, selectedItem]);

  const saveNewItem = useCallback(async () => {
    const saved = await saveFormValue(newForm, {
      onNormalized: setNewForm
    });

    if (saved) {
      setCreateModalOpen(false);
      setNewForm(createBlankForm());
      setNewDirty(false);
    }
  }, [newForm, saveFormValue]);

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

  const chooseProgramFor = useCallback(
    async (currentIcon: string, update: (patch: Partial<ContextItemInput>) => void) => {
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

      update({
        executablePath: path,
        icon: currentIcon || path
      });
    },
    [requireTauriRuntime]
  );

  const chooseIconFor = useCallback(
    async (update: (patch: Partial<ContextItemInput>) => void) => {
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

      update({ icon: path });
    },
    [requireTauriRuntime]
  );

  const chooseProgram = useCallback(() => {
    void chooseProgramFor(form.icon, updateForm);
  }, [chooseProgramFor, form.icon, updateForm]);

  const chooseIcon = useCallback(() => {
    void chooseIconFor(updateForm);
  }, [chooseIconFor, updateForm]);

  const chooseNewProgram = useCallback(() => {
    void chooseProgramFor(newForm.icon, updateNewForm);
  }, [chooseProgramFor, newForm.icon, updateNewForm]);

  const chooseNewIcon = useCallback(() => {
    void chooseIconFor(updateNewForm);
  }, [chooseIconFor, updateNewForm]);

  const selectManagerFilter = useCallback((nextFilterId: FilterId) => {
    setActiveView("manager");
    setFilterId(nextFilterId);
  }, []);

  return (
    <>
      <Layout className="app-shell">
        <Sidebar
          activeView={activeView}
          disabledCount={disabledCount}
          filterId={filterId}
          itemCount={items.length}
          managedCount={managedCount}
          onSelectManagerFilter={selectManagerFilter}
          onSelectSettings={() => setActiveView("settings")}
        />

        <Layout className="main-area">
          {activeView === "settings" ? (
            <>
              <SettingsToolbar />
              <SettingsPage notify={notify} requireTauriRuntime={requireTauriRuntime} />
            </>
          ) : (
            <>
              <ManagerToolbar
                loading={loading}
                query={query}
                onCreate={createNewItem}
                onQueryChange={setQuery}
                onRefresh={() => void loadItems()}
              />

              <Content className="workspace">
                <ContextItemListPanel
                  filteredItems={filteredItems}
                  loading={loading}
                  scopeSelectOptions={scopeSelectOptions}
                  selectedId={selectedId}
                  targetScope={targetScope}
                  onChooseItem={chooseItem}
                  onTargetScopeChange={(scope) => setTargetScope(scope)}
                />

                <Card className="editor-panel" styles={{ body: { padding: 0, minHeight: 0 } }}>
                  <ContextItemEditor
                    dirty={dirty}
                    editorScrollRef={editorScrollRef}
                    form={form}
                    previewCommand={previewCommand}
                    selectedItem={selectedItem}
                    onChangeForm={updateForm}
                    onChooseIcon={chooseIcon}
                    onChooseProgram={chooseProgram}
                    onDelete={deleteItem}
                    onReset={resetForm}
                    onSave={() => void saveItem()}
                    onToggleEnabled={() => void toggleEnabled()}
                  />
                </Card>
              </Content>
            </>
          )}
        </Layout>
      </Layout>

      <CreateContextItemModal
        createFormScrollRef={createFormScrollRef}
        dirty={newDirty}
        form={newForm}
        open={createModalOpen}
        previewCommand={newPreviewCommand}
        onCancel={() => setCreateModalOpen(false)}
        onChangeForm={updateNewForm}
        onChooseIcon={chooseNewIcon}
        onChooseProgram={chooseNewProgram}
        onReset={resetNewForm}
        onSave={() => void saveNewItem()}
      />
    </>
  );
}
