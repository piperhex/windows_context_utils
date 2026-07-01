import {
  ApiOutlined,
  AppstoreOutlined,
  BlockOutlined,
  DesktopOutlined,
  FileAddOutlined,
  FileOutlined,
  FolderOutlined,
  SendOutlined,
  ShopOutlined,
  WindowsOutlined
} from "@ant-design/icons";
import type { ReactNode } from "react";
import { targetOptions } from "./constants";
import type { ContextItem, ContextItemInput, TargetKind } from "./types";

export function createBlankForm(): ContextItemInput {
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

export function formFromItem(item: ContextItem): ContextItemInput {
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

export function isEditableShell(item: ContextItem | undefined): boolean {
  return Boolean(
    item &&
      item.itemType === "shell" &&
      item.canEdit &&
      targetOptions.some((option) => option.kind === item.targetKind)
  );
}

export function tokenFor(kind: TargetKind): string {
  return targetOptions.find((option) => option.kind === kind)?.token ?? "%1";
}

export function targetScopeKey(item: ContextItem): string {
  return JSON.stringify([item.targetKind, item.targetValue, item.targetLabel]);
}

export function buildLocalPreview(form: ContextItemInput): string {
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

export function normalizeFormValue(form: ContextItemInput): ContextItemInput {
  return {
    ...form,
    label: form.label.trim(),
    targetValue: normalizeExtension(form.targetValue),
    executablePath: form.executablePath.trim(),
    arguments: (form.arguments || "{target}").trim(),
    icon: form.icon.trim()
  };
}

export function validateFormValue(form: ContextItemInput): string | null {
  if (!form.label.trim()) return "请输入菜单名称";
  if (!form.executablePath.trim()) return "请选择程序或输入命令";
  if (form.targetKind === "extension" && !form.targetValue.trim()) return "请输入扩展名";
  return null;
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

export function itemIcon(item: ContextItem): ReactNode {
  if (item.iconDataUrl) {
    return <img src={item.iconDataUrl} alt="" loading="lazy" />;
  }
  return fallbackIconForItem(item);
}

export function detailValue(value: string, mono = false): ReactNode {
  return <span className={mono ? "breakable mono" : "breakable"}>{value}</span>;
}
