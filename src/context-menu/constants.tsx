import {
  ApiOutlined,
  AppstoreOutlined,
  CheckCircleOutlined,
  CodeOutlined,
  FileAddOutlined,
  FilterOutlined,
  SendOutlined,
  StopOutlined,
  WindowsOutlined
} from "@ant-design/icons";
import type { TargetKind } from "./types";

export const targetOptions: Array<{ kind: TargetKind; label: string; token: string }> = [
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

export const filters = [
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

export type FilterId = (typeof filters)[number]["id"];
