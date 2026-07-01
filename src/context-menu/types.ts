export type TargetKind = string;
export type Position = "" | "Top" | "Bottom";
export type TargetScopeFilter = "all" | string;
export type ActiveView = "manager" | "settings";
export type ExplorerContextMenuMode = "default" | "classic";
export type NotifyTone = "info" | "success" | "error";
export type Notify = (text: string, tone?: NotifyTone) => void;

export interface RegistryLocation {
  hive: string;
  path: string;
}

export interface ContextItem {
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

export interface ContextItemInput {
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

export interface ExplorerContextMenuSettings {
  classicEnabled: boolean;
  registryPath: string;
}
