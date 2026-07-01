use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RegistryLocation {
    hive: String,
    path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ContextItem {
    id: String,
    label: String,
    target_kind: String,
    target_value: String,
    target_label: String,
    registry_path: String,
    location: RegistryLocation,
    verb_key: String,
    command: String,
    executable_path: String,
    arguments: String,
    icon: String,
    icon_data_url: String,
    position: String,
    extended: bool,
    disabled: bool,
    managed: bool,
    item_type: String,
    type_label: String,
    source_label: String,
    can_edit: bool,
    can_delete: bool,
    can_toggle: bool,
    file_path: String,
    guid: String,
    notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ContextItemInput {
    location: Option<RegistryLocation>,
    label: String,
    target_kind: String,
    target_value: String,
    executable_path: String,
    arguments: String,
    icon: String,
    position: String,
    extended: bool,
    disabled: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ExplorerContextMenuSettings {
    classic_enabled: bool,
    registry_path: String,
}

#[tauri::command]
fn list_context_items() -> Result<Vec<ContextItem>, String> {
    platform::list_context_items()
}

#[tauri::command]
fn save_context_item(input: ContextItemInput) -> Result<ContextItem, String> {
    platform::save_context_item(input)
}

#[tauri::command]
fn delete_context_item(location: RegistryLocation) -> Result<(), String> {
    platform::delete_context_item(location)
}

#[tauri::command]
fn set_context_item_enabled(location: RegistryLocation, enabled: bool) -> Result<(), String> {
    platform::set_context_item_enabled(location, enabled)
}

#[tauri::command]
fn get_explorer_context_menu_settings() -> Result<ExplorerContextMenuSettings, String> {
    platform::get_explorer_context_menu_settings()
}

#[tauri::command]
fn set_explorer_context_menu_classic(
    enabled: bool,
    restart_explorer: bool,
) -> Result<ExplorerContextMenuSettings, String> {
    platform::set_explorer_context_menu_classic(enabled, restart_explorer)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            list_context_items,
            save_context_item,
            delete_context_item,
            set_context_item_enabled,
            get_explorer_context_menu_settings,
            set_explorer_context_menu_classic
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(target_os = "windows")]
mod platform {
    use super::{ContextItem, ContextItemInput, ExplorerContextMenuSettings, RegistryLocation};
    use base64::{engine::general_purpose, Engine as _};
    use std::collections::{BTreeSet, HashMap, HashSet};
    use std::env;
    use std::ffi::c_void;
    use std::fs;
    use std::os::windows::ffi::OsStrExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::ptr;
    use std::thread;
    use std::time::Duration;
    use windows_sys::Win32::Graphics::Gdi::{
        CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC,
        SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HGDIOBJ,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        GetFileAttributesW, SetFileAttributesW, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_NORMAL,
        INVALID_FILE_ATTRIBUTES,
    };
    use windows_sys::Win32::UI::Shell::{
        ExtractIconExW, SHChangeNotify, SHGetFileInfoW, SHCNE_ASSOCCHANGED, SHCNF_IDLIST,
        SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGFI_USEFILEATTRIBUTES,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DestroyIcon, DrawIconEx, PrivateExtractIconsW, DI_NORMAL, HICON,
    };
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE};
    use winreg::RegKey;

    const APP_MARKER: &str = "ContextMenuManager";
    const ICON_SIZE: i32 = 32;
    const CLASSES_ROOT: &str = "Software\\Classes";
    const MANAGED_BY: &str = "ManagedBy";
    const HKCU: &str = "HKCU";
    const HKLM: &str = "HKLM";
    const FILE_LOCATION: &str = "FILE";
    const GUID_LOCATION: &str = "GUID";
    const SHELL_EXTENSIONS_BLOCKED: &str =
        "Software\\Microsoft\\Windows\\CurrentVersion\\Shell Extensions\\Blocked";
    const COMMAND_STORE_SHELL: &str =
        "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\CommandStore\\shell";
    const CLASSIC_CONTEXT_MENU_CLSID: &str = "{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}";
    const CLASSIC_CONTEXT_MENU_PATH: &str =
        "Software\\Classes\\CLSID\\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}";
    const CLASSIC_CONTEXT_MENU_INPROC_PATH: &str =
        "Software\\Classes\\CLSID\\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\\InprocServer32";

    struct RegistryRoot {
        hive: &'static str,
        base_path: &'static str,
        source_label: &'static str,
        key: RegKey,
    }

    #[derive(Clone)]
    struct Scope {
        kind: String,
        value: String,
        shell_path: String,
        label: String,
    }

    pub fn list_context_items() -> Result<Vec<ContextItem>, String> {
        let mut items = Vec::new();
        let mut seen = HashSet::new();
        let blocked_guids = blocked_guid_set();

        for root in class_roots_read() {
            let mut scopes = fixed_scopes();
            scopes.extend(extension_scopes(&root));

            let mut seen_scopes = HashSet::new();
            for scope in scopes {
                if !seen_scopes.insert(normalize_registry_path(&scope.shell_path)) {
                    continue;
                }
                read_shell_scope(&root, &scope, &mut items, &mut seen)?;
                read_shellex_scope(&root, &scope, &blocked_guids, &mut items, &mut seen)?;
            }

            read_shellnew_items(&root, &mut items, &mut seen)?;
            read_openwith_items(&root, &mut items, &mut seen)?;
        }

        read_command_store_items(&mut items, &mut seen)?;
        read_sendto_items(&mut items, &mut seen);
        read_winx_items(&mut items, &mut seen);
        read_guid_blocked_items(&blocked_guids, &mut items, &mut seen);
        attach_icon_data_urls(&mut items);

        Ok(items)
    }

    pub fn save_context_item(input: ContextItemInput) -> Result<ContextItem, String> {
        let normalized = normalize_input(input)?;
        let classes = classes_root_write()?;
        let scope = scope_for_input(&normalized)?;
        let old_location = normalized.location.clone();
        let verb_key = old_location
            .as_ref()
            .filter(|location| location.hive == HKCU)
            .and_then(|location| verb_key_from_path(&location.path))
            .unwrap_or_else(|| build_verb_key(&normalized.label));

        let target_item_path = format!("{}\\{}", scope.shell_path, verb_key);
        let target_full_path = format!("{}\\{}", CLASSES_ROOT, target_item_path);

        if let Some(location) = old_location {
            if location.hive != HKCU {
                return Err("只能编辑当前用户 HKCU 下的普通 Shell 菜单项".to_string());
            }
            ensure_safe_context_key(&location)?;
            if normalize_registry_path(&location.path) != normalize_registry_path(&target_full_path)
            {
                let old_relative = strip_classes_prefix(&location.path)?;
                delete_key_if_exists(&classes, old_relative)?;
            }
        }

        let (item_key, _) = classes
            .create_subkey(&target_item_path)
            .map_err(|error| format!("创建菜单项失败: {error}"))?;

        set_default_string(&item_key, &normalized.label)?;
        set_or_delete(&item_key, "MUIVerb", &normalized.label)?;
        set_or_delete(&item_key, "Icon", &normalized.icon)?;
        set_or_delete(&item_key, "Position", &normalized.position)?;
        set_flag(&item_key, "Extended", normalized.extended)?;
        set_shell_disabled(&item_key, normalized.disabled)?;
        set_or_delete(&item_key, MANAGED_BY, APP_MARKER)?;
        set_or_delete(&item_key, "ContextMenuManagerId", &verb_key)?;
        set_or_delete(
            &item_key,
            "ContextMenuManagerTargetKind",
            &normalized.target_kind,
        )?;
        set_or_delete(
            &item_key,
            "ContextMenuManagerTargetValue",
            &normalized.target_value,
        )?;
        set_or_delete(
            &item_key,
            "ContextMenuManagerExecutablePath",
            &normalized.executable_path,
        )?;
        set_or_delete(
            &item_key,
            "ContextMenuManagerArguments",
            &normalized.arguments,
        )?;

        let command = build_command(&normalized, token_for_kind(&normalized.target_kind));
        let (command_key, _) = item_key
            .create_subkey("command")
            .map_err(|error| format!("创建 command 子项失败: {error}"))?;
        set_default_string(&command_key, &command)?;

        notify_shell();

        let root = RegistryRoot {
            hive: HKCU,
            base_path: CLASSES_ROOT,
            source_label: "当前用户",
            key: classes,
        };
        item_from_shell_key(&root, &scope, &verb_key)
    }

    pub fn delete_context_item(location: RegistryLocation) -> Result<(), String> {
        if location.hive == FILE_LOCATION {
            return Err("文件型菜单项请在资源管理器中删除对应文件".to_string());
        }
        if location.hive == GUID_LOCATION {
            return set_guid_blocked(&location.path, false);
        }
        if location.hive != HKCU {
            return Err("系统级菜单项不在此直接删除".to_string());
        }

        ensure_safe_context_key(&location)?;
        let root = root_for_hive(&location.hive)?;
        delete_key_if_exists(&root, &location.path)?;
        notify_shell();
        Ok(())
    }

    pub fn set_context_item_enabled(
        location: RegistryLocation,
        enabled: bool,
    ) -> Result<(), String> {
        match location.hive.as_str() {
            FILE_LOCATION => {
                set_file_hidden(Path::new(&location.path), !enabled)?;
                notify_shell();
                return Ok(());
            }
            GUID_LOCATION => {
                set_guid_blocked(&location.path, !enabled)?;
                notify_shell();
                return Ok(());
            }
            HKCU | HKLM => {}
            _ => return Err("未知位置类型".to_string()),
        }

        let lower = normalize_registry_path(&location.path);
        if is_shellex_item_path(&lower) {
            set_shellex_enabled(&location, enabled)?;
        } else if is_shellnew_path(&lower) {
            set_shellnew_enabled(&location, enabled)?;
        } else if is_openwith_command_path(&lower) {
            set_openwith_enabled(&location, enabled)?;
        } else {
            set_shell_item_enabled(&location, enabled)?;
        }

        notify_shell();
        Ok(())
    }

    pub fn get_explorer_context_menu_settings() -> Result<ExplorerContextMenuSettings, String> {
        Ok(read_explorer_context_menu_settings())
    }

    pub fn set_explorer_context_menu_classic(
        enabled: bool,
        restart_explorer: bool,
    ) -> Result<ExplorerContextMenuSettings, String> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);

        if enabled {
            let (inproc_key, _) = hkcu
                .create_subkey(CLASSIC_CONTEXT_MENU_INPROC_PATH)
                .map_err(|error| format!("启用经典右键菜单失败，无法创建注册表项: {error}"))?;
            set_default_string(&inproc_key, "")?;
        } else {
            delete_key_if_exists(&hkcu, CLASSIC_CONTEXT_MENU_PATH)?;
        }

        notify_shell();

        if restart_explorer {
            restart_explorer_process()?;
        }

        Ok(read_explorer_context_menu_settings())
    }

    fn class_roots_read() -> Vec<RegistryRoot> {
        let mut roots = Vec::new();
        if let Ok(key) =
            RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(CLASSES_ROOT, KEY_READ)
        {
            roots.push(RegistryRoot {
                hive: HKCU,
                base_path: CLASSES_ROOT,
                source_label: "当前用户",
                key,
            });
        }
        if let Ok(key) =
            RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags(CLASSES_ROOT, KEY_READ)
        {
            roots.push(RegistryRoot {
                hive: HKLM,
                base_path: CLASSES_ROOT,
                source_label: "系统",
                key,
            });
        }
        roots
    }

    fn read_shell_scope(
        root: &RegistryRoot,
        scope: &Scope,
        items: &mut Vec<ContextItem>,
        seen: &mut HashSet<String>,
    ) -> Result<(), String> {
        let Ok(shell_key) = root.key.open_subkey_with_flags(&scope.shell_path, KEY_READ) else {
            return Ok(());
        };

        for child in shell_key.enum_keys().filter_map(Result::ok) {
            let item_relative = format!("{}\\{}", scope.shell_path, child);
            let identity = item_identity(root, &item_relative);
            if !seen.insert(identity) {
                continue;
            }
            if let Ok(item) = item_from_shell_key(root, scope, &child) {
                items.push(item);
            }
        }

        Ok(())
    }

    fn item_from_shell_key(
        root: &RegistryRoot,
        scope: &Scope,
        verb_key: &str,
    ) -> Result<ContextItem, String> {
        let item_relative = format!("{}\\{}", scope.shell_path, verb_key);
        let item_key = root
            .key
            .open_subkey_with_flags(&item_relative, KEY_READ)
            .map_err(|error| format!("读取菜单项失败: {error}"))?;

        let command = root
            .key
            .open_subkey_with_flags(format!("{}\\command", item_relative), KEY_READ)
            .ok()
            .and_then(|key| get_default_string(&key))
            .unwrap_or_default();

        let is_multi_item =
            has_value(&item_key, "SubCommands") || has_value(&item_key, "ExtendedSubCommandsKey");
        let label = read_string(&item_key, "MUIVerb")
            .or_else(|| {
                if is_multi_item {
                    None
                } else {
                    get_default_string(&item_key)
                }
            })
            .unwrap_or_else(|| default_shell_label(verb_key));
        let managed = read_string(&item_key, MANAGED_BY).as_deref() == Some(APP_MARKER);
        let target_kind = read_string(&item_key, "ContextMenuManagerTargetKind")
            .unwrap_or_else(|| scope.kind.clone());
        let target_value = read_string(&item_key, "ContextMenuManagerTargetValue")
            .unwrap_or_else(|| scope.value.clone());
        let stored_executable =
            read_string(&item_key, "ContextMenuManagerExecutablePath").unwrap_or_default();
        let stored_arguments =
            read_string(&item_key, "ContextMenuManagerArguments").unwrap_or_default();
        let (parsed_executable, parsed_arguments) = if stored_executable.is_empty() {
            parse_command(&command)
        } else {
            (String::new(), String::new())
        };
        let executable_path = if stored_executable.is_empty() {
            parsed_executable
        } else {
            stored_executable
        };
        let arguments = if stored_arguments.is_empty() {
            parsed_arguments
        } else {
            stored_arguments
        };
        let icon = read_string(&item_key, "Icon").unwrap_or_default();
        let position = read_string(&item_key, "Position").unwrap_or_default();
        let extended = has_value(&item_key, "Extended");
        let disabled = is_shell_disabled(&item_key);
        let location_path = location_path(root, &item_relative);
        let registry_path = format!("{}\\{}", root.hive, location_path);
        let guid = shell_item_guid(root, &item_relative);
        let file_path = if executable_path.is_empty() {
            guid.as_deref()
                .and_then(|guid| guid_info(guid).1)
                .unwrap_or_default()
        } else {
            executable_path.clone()
        };
        let can_edit =
            root.hive == HKCU && !is_multi_item && is_supported_shell_input_kind(&target_kind);

        Ok(ContextItem {
            id: stable_id(&format!("{}\\{}", root.hive, location_path)),
            label,
            target_kind,
            target_value,
            target_label: scope.label.clone(),
            registry_path: registry_path.clone(),
            location: RegistryLocation {
                hive: root.hive.to_string(),
                path: location_path,
            },
            verb_key: verb_key.to_string(),
            command,
            executable_path,
            arguments,
            icon,
            icon_data_url: String::new(),
            position,
            extended,
            disabled,
            managed,
            item_type: "shell".to_string(),
            type_label: "Shell".to_string(),
            source_label: root.source_label.to_string(),
            can_edit,
            can_delete: root.hive == HKCU,
            can_toggle: true,
            file_path,
            guid: guid.unwrap_or_default(),
            notes: if is_multi_item {
                "多级菜单".to_string()
            } else {
                String::new()
            },
        })
    }

    fn read_shellex_scope(
        root: &RegistryRoot,
        scope: &Scope,
        blocked_guids: &HashSet<String>,
        items: &mut Vec<ContextItem>,
        seen: &mut HashSet<String>,
    ) -> Result<(), String> {
        let base_path = scope_base_path(&scope.shell_path);
        let shellex_path = format!("{base_path}\\ShellEx");
        for part in [
            "ContextMenuHandlers",
            "-ContextMenuHandlers",
            "DragDropHandlers",
            "-DragDropHandlers",
        ] {
            let part_path = format!("{shellex_path}\\{part}");
            let Ok(part_key) = root.key.open_subkey_with_flags(&part_path, KEY_READ) else {
                continue;
            };

            for child in part_key.enum_keys().filter_map(Result::ok) {
                let item_relative = format!("{part_path}\\{child}");
                let identity = item_identity(root, &item_relative);
                if !seen.insert(identity) {
                    continue;
                }
                if let Ok(item) =
                    item_from_shellex_key(root, scope, &item_relative, part, &child, blocked_guids)
                {
                    items.push(item);
                }
            }
        }
        Ok(())
    }

    fn item_from_shellex_key(
        root: &RegistryRoot,
        scope: &Scope,
        item_relative: &str,
        part: &str,
        key_name: &str,
        blocked_guids: &HashSet<String>,
    ) -> Result<ContextItem, String> {
        let item_key = root
            .key
            .open_subkey_with_flags(item_relative, KEY_READ)
            .map_err(|error| format!("读取 ShellEx 项失败: {error}"))?;
        let default_value = get_default_string(&item_key).unwrap_or_default();
        let guid = canonical_guid(&default_value)
            .or_else(|| canonical_guid(key_name))
            .unwrap_or_default();
        if guid.is_empty() && default_value.is_empty() {
            return Err("ShellEx 项没有 GUID".to_string());
        }

        let (guid_label, guid_file_path) = if guid.is_empty() {
            (None, None)
        } else {
            guid_info(&guid)
        };
        let label = guid_label
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| {
                if key_name.eq_ignore_ascii_case(&guid) {
                    default_value.clone()
                } else {
                    key_name.to_string()
                }
            });
        let disabled_by_name = part.starts_with('-');
        let disabled_by_block = !guid.is_empty() && blocked_guids.contains(&normalize_guid(&guid));
        let handler_label = if part.to_ascii_lowercase().contains("dragdrop") {
            "ShellEx 拖放"
        } else {
            "ShellEx 右键"
        };
        let location = location_path(root, item_relative);
        let registry_path = format!("{}\\{}", root.hive, location);

        Ok(ContextItem {
            id: stable_id(&format!("{}\\{}", root.hive, location)),
            label,
            target_kind: if part.to_ascii_lowercase().contains("dragdrop") {
                "dragDrop".to_string()
            } else {
                scope.kind.clone()
            },
            target_value: scope.value.clone(),
            target_label: scope.label.clone(),
            registry_path,
            location: RegistryLocation {
                hive: root.hive.to_string(),
                path: location,
            },
            verb_key: key_name.to_string(),
            command: default_value,
            executable_path: guid_file_path.clone().unwrap_or_default(),
            arguments: String::new(),
            icon: String::new(),
            icon_data_url: String::new(),
            position: String::new(),
            extended: false,
            disabled: disabled_by_name || disabled_by_block,
            managed: false,
            item_type: "shellex".to_string(),
            type_label: handler_label.to_string(),
            source_label: root.source_label.to_string(),
            can_edit: false,
            can_delete: root.hive == HKCU,
            can_toggle: true,
            file_path: guid_file_path.unwrap_or_default(),
            guid,
            notes: if disabled_by_block {
                "GUID 已被系统屏蔽列表禁用".to_string()
            } else {
                String::new()
            },
        })
    }

    fn read_shellnew_items(
        root: &RegistryRoot,
        items: &mut Vec<ContextItem>,
        seen: &mut HashSet<String>,
    ) -> Result<(), String> {
        let mut candidates = BTreeSet::new();
        for name in root.key.enum_keys().filter_map(Result::ok) {
            if name.starts_with('.') || matches!(name.as_str(), "Folder" | "Briefcase") {
                candidates.insert(name);
            }
        }

        for extension in candidates {
            let default_open_mode = root
                .key
                .open_subkey_with_flags(&extension, KEY_READ)
                .ok()
                .and_then(|key| get_default_string(&key))
                .unwrap_or_default();
            let mut prefixes = vec![extension.clone()];
            if !default_open_mode.trim().is_empty() && default_open_mode.len() < 260 {
                prefixes.push(format!("{extension}\\{default_open_mode}"));
            }

            for prefix in prefixes {
                for part in ["ShellNew", "-ShellNew"] {
                    let shellnew_relative = format!("{prefix}\\{part}");
                    let Ok(shellnew_key) = root
                        .key
                        .open_subkey_with_flags(&shellnew_relative, KEY_READ)
                    else {
                        continue;
                    };
                    if !has_shellnew_payload(&shellnew_key) && part == "ShellNew" {
                        continue;
                    }
                    let identity = item_identity(root, &shellnew_relative);
                    if !seen.insert(identity) {
                        continue;
                    }
                    items.push(item_from_shellnew_key(
                        root,
                        &extension,
                        &default_open_mode,
                        &shellnew_relative,
                        part,
                        &shellnew_key,
                    ));
                }
            }
        }

        Ok(())
    }

    fn item_from_shellnew_key(
        root: &RegistryRoot,
        extension: &str,
        default_open_mode: &str,
        shellnew_relative: &str,
        part: &str,
        shellnew_key: &RegKey,
    ) -> ContextItem {
        let label = shellnew_label(root, extension, default_open_mode, shellnew_key);
        let command = read_string(shellnew_key, "Command").unwrap_or_default();
        let icon = read_string(shellnew_key, "IconPath").unwrap_or_default();
        let location = location_path(root, shellnew_relative);
        let registry_path = format!("{}\\{}", root.hive, location);
        ContextItem {
            id: stable_id(&format!("{}\\{}", root.hive, location)),
            label,
            target_kind: "newMenu".to_string(),
            target_value: extension.to_string(),
            target_label: "新建菜单".to_string(),
            registry_path,
            location: RegistryLocation {
                hive: root.hive.to_string(),
                path: location,
            },
            verb_key: part.to_string(),
            command: command.clone(),
            executable_path: parse_command(&command).0,
            arguments: parse_command(&command).1,
            icon,
            icon_data_url: String::new(),
            position: String::new(),
            extended: false,
            disabled: part.starts_with('-'),
            managed: false,
            item_type: "shellNew".to_string(),
            type_label: "新建".to_string(),
            source_label: root.source_label.to_string(),
            can_edit: false,
            can_delete: root.hive == HKCU,
            can_toggle: true,
            file_path: String::new(),
            guid: String::new(),
            notes: extension.to_string(),
        }
    }

    fn read_openwith_items(
        root: &RegistryRoot,
        items: &mut Vec<ContextItem>,
        seen: &mut HashSet<String>,
    ) -> Result<(), String> {
        let Ok(apps_key) = root.key.open_subkey_with_flags("Applications", KEY_READ) else {
            return Ok(());
        };

        for app_name in apps_key.enum_keys().filter_map(Result::ok) {
            if !app_name.contains('.') {
                continue;
            }
            let app_relative = format!("Applications\\{app_name}");
            let Ok(app_key) = root.key.open_subkey_with_flags(&app_relative, KEY_READ) else {
                continue;
            };
            let Ok(shell_key) = root
                .key
                .open_subkey_with_flags(format!("{app_relative}\\shell"), KEY_READ)
            else {
                continue;
            };

            for verb in shell_key.enum_keys().filter_map(Result::ok) {
                let command_relative = format!("{app_relative}\\shell\\{verb}\\command");
                let Ok(command_key) = root.key.open_subkey_with_flags(&command_relative, KEY_READ)
                else {
                    continue;
                };
                let command = get_default_string(&command_key).unwrap_or_default();
                let executable = parse_command(&command).0;
                if executable.is_empty() {
                    continue;
                }
                let identity = item_identity(root, &command_relative);
                if !seen.insert(identity) {
                    continue;
                }
                let friendly_name = read_string(&app_key, "FriendlyAppName")
                    .filter(|name| !name.trim().is_empty())
                    .unwrap_or_else(|| {
                        Path::new(&executable)
                            .file_stem()
                            .and_then(|value| value.to_str())
                            .unwrap_or(&app_name)
                            .to_string()
                    });
                let location = location_path(root, &command_relative);
                let registry_path = format!("{}\\{}", root.hive, location);
                items.push(ContextItem {
                    id: stable_id(&format!("{}\\{}", root.hive, location)),
                    label: friendly_name,
                    target_kind: "openWith".to_string(),
                    target_value: app_name.clone(),
                    target_label: "打开方式".to_string(),
                    registry_path,
                    location: RegistryLocation {
                        hive: root.hive.to_string(),
                        path: location,
                    },
                    verb_key: verb,
                    command: command.clone(),
                    executable_path: executable,
                    arguments: parse_command(&command).1,
                    icon: String::new(),
                    icon_data_url: String::new(),
                    position: String::new(),
                    extended: false,
                    disabled: has_value(&app_key, "NoOpenWith"),
                    managed: false,
                    item_type: "openWith".to_string(),
                    type_label: "打开方式".to_string(),
                    source_label: root.source_label.to_string(),
                    can_edit: false,
                    can_delete: root.hive == HKCU,
                    can_toggle: true,
                    file_path: parse_command(&command).0,
                    guid: String::new(),
                    notes: app_name.clone(),
                });
            }
        }

        Ok(())
    }

    fn read_command_store_items(
        items: &mut Vec<ContextItem>,
        seen: &mut HashSet<String>,
    ) -> Result<(), String> {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let Ok(shell_key) = hklm.open_subkey_with_flags(COMMAND_STORE_SHELL, KEY_READ) else {
            return Ok(());
        };
        let root = RegistryRoot {
            hive: HKLM,
            base_path: "",
            source_label: "系统",
            key: hklm,
        };
        let scope = Scope {
            kind: "commandStore".to_string(),
            value: String::new(),
            shell_path: COMMAND_STORE_SHELL.to_string(),
            label: "CommandStore".to_string(),
        };

        for child in shell_key.enum_keys().filter_map(Result::ok) {
            let item_relative = format!("{}\\{}", COMMAND_STORE_SHELL, child);
            let identity = item_identity(&root, &item_relative);
            if !seen.insert(identity) {
                continue;
            }
            if let Ok(mut item) = item_from_shell_key(&root, &scope, &child) {
                item.item_type = "commandStore".to_string();
                item.type_label = "CommandStore".to_string();
                item.can_edit = false;
                item.can_delete = false;
                items.push(item);
            }
        }
        Ok(())
    }

    fn read_sendto_items(items: &mut Vec<ContextItem>, seen: &mut HashSet<String>) {
        let Some(send_to_path) = env::var_os("APPDATA")
            .map(PathBuf::from)
            .map(|path| path.join("Microsoft\\Windows\\SendTo"))
        else {
            return;
        };
        let Ok(entries) = fs::read_dir(send_to_path) else {
            return;
        };
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path
                .file_name()
                .and_then(|value| value.to_str())
                .is_some_and(|name| name.eq_ignore_ascii_case("desktop.ini"))
            {
                continue;
            }
            let path_string = path.display().to_string();
            let identity = format!("FILE\\{}", normalize_registry_path(&path_string));
            if !seen.insert(identity) {
                continue;
            }
            items.push(file_item("sendTo", "发送到", "sendTo", "发送到", path));
        }
    }

    fn read_winx_items(items: &mut Vec<ContextItem>, seen: &mut HashSet<String>) {
        let Some(winx_path) = env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|path| path.join("Microsoft\\Windows\\WinX"))
        else {
            return;
        };
        let Ok(groups) = fs::read_dir(winx_path) else {
            return;
        };
        for group in groups.filter_map(Result::ok) {
            let group_path = group.path();
            if !group_path.is_dir() {
                continue;
            }
            let group_identity = format!(
                "FILE\\{}",
                normalize_registry_path(&group_path.display().to_string())
            );
            if seen.insert(group_identity) {
                items.push(file_item(
                    "winXGroup",
                    "Win+X 分组",
                    "winX",
                    "Win+X",
                    group_path.clone(),
                ));
            }

            let Ok(links) = fs::read_dir(&group_path) else {
                continue;
            };
            for link in links.filter_map(Result::ok) {
                let link_path = link.path();
                if link_path
                    .extension()
                    .and_then(|value| value.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("lnk"))
                {
                    let identity = format!(
                        "FILE\\{}",
                        normalize_registry_path(&link_path.display().to_string())
                    );
                    if !seen.insert(identity) {
                        continue;
                    }
                    items.push(file_item("winX", "Win+X", "winX", "Win+X", link_path));
                }
            }
        }
    }

    fn file_item(
        item_type: &str,
        type_label: &str,
        target_kind: &str,
        target_label: &str,
        path: PathBuf,
    ) -> ContextItem {
        let path_string = path.display().to_string();
        let label = path
            .file_stem()
            .or_else(|| path.file_name())
            .and_then(|value| value.to_str())
            .unwrap_or(&path_string)
            .to_string();
        let disabled = file_is_hidden(&path).unwrap_or(false);
        ContextItem {
            id: stable_id(&format!("FILE\\{path_string}")),
            label,
            target_kind: target_kind.to_string(),
            target_value: String::new(),
            target_label: target_label.to_string(),
            registry_path: path_string.clone(),
            location: RegistryLocation {
                hive: FILE_LOCATION.to_string(),
                path: path_string.clone(),
            },
            verb_key: path
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or_default()
                .to_string(),
            command: path_string.clone(),
            executable_path: path_string.clone(),
            arguments: String::new(),
            icon: path_string.clone(),
            icon_data_url: String::new(),
            position: String::new(),
            extended: false,
            disabled,
            managed: false,
            item_type: item_type.to_string(),
            type_label: type_label.to_string(),
            source_label: "当前用户文件".to_string(),
            can_edit: false,
            can_delete: false,
            can_toggle: true,
            file_path: path_string,
            guid: String::new(),
            notes: String::new(),
        }
    }

    fn read_guid_blocked_items(
        blocked_guids: &HashSet<String>,
        items: &mut Vec<ContextItem>,
        seen: &mut HashSet<String>,
    ) {
        for guid in blocked_guids {
            let identity = format!("GUID\\{guid}");
            if !seen.insert(identity.clone()) {
                continue;
            }
            let canonical = format!("{{{guid}}}");
            let (label, file_path) = guid_info(&canonical);
            items.push(ContextItem {
                id: stable_id(&identity),
                label: label.unwrap_or_else(|| canonical.clone()),
                target_kind: "blockedGuid".to_string(),
                target_value: canonical.clone(),
                target_label: "GUID 屏蔽".to_string(),
                registry_path: format!("HKCU/HKLM\\{}\\{}", SHELL_EXTENSIONS_BLOCKED, canonical),
                location: RegistryLocation {
                    hive: GUID_LOCATION.to_string(),
                    path: canonical.clone(),
                },
                verb_key: canonical.clone(),
                command: String::new(),
                executable_path: file_path.clone().unwrap_or_default(),
                arguments: String::new(),
                icon: String::new(),
                icon_data_url: String::new(),
                position: String::new(),
                extended: false,
                disabled: true,
                managed: false,
                item_type: "blockedGuid".to_string(),
                type_label: "GUID 屏蔽".to_string(),
                source_label: "系统屏蔽列表".to_string(),
                can_edit: false,
                can_delete: false,
                can_toggle: true,
                file_path: file_path.unwrap_or_default(),
                guid: canonical,
                notes: "Shell Extensions\\Blocked".to_string(),
            });
        }
    }

    fn attach_icon_data_urls(items: &mut [ContextItem]) {
        let mut cache = HashMap::new();
        for item in items {
            for candidate in icon_candidates(item) {
                let cache_key = icon_cache_key(&candidate);
                if !cache.contains_key(&cache_key) {
                    let data_url = icon_data_url_from_source(&candidate).unwrap_or_default();
                    cache.insert(cache_key.clone(), data_url);
                }

                if let Some(data_url) = cache.get(&cache_key).filter(|value| !value.is_empty()) {
                    item.icon_data_url = data_url.clone();
                    break;
                }
            }
        }
    }

    fn icon_candidates(item: &ContextItem) -> Vec<String> {
        let mut candidates = Vec::new();
        for candidate in [&item.icon, &item.executable_path, &item.file_path] {
            push_icon_candidate(&mut candidates, candidate);
        }

        if !item.command.trim().is_empty() {
            let (executable, _) = parse_command(&item.command);
            push_icon_candidate(&mut candidates, &executable);
        }

        if item.target_value.starts_with('.') {
            push_icon_candidate(&mut candidates, &item.target_value);
        }

        candidates
    }

    fn push_icon_candidate(candidates: &mut Vec<String>, candidate: &str) {
        let trimmed = candidate.trim();
        if trimmed.is_empty() {
            return;
        }
        let key = icon_cache_key(trimmed);
        if candidates
            .iter()
            .all(|existing| icon_cache_key(existing) != key)
        {
            candidates.push(trimmed.to_string());
        }
    }

    fn icon_cache_key(source: &str) -> String {
        if let Some((path, index)) = parse_icon_location(source) {
            return format!(
                "{}#{index}",
                normalize_registry_path(&expand_environment_vars(&path))
            );
        }
        source.trim().to_ascii_lowercase()
    }

    fn icon_data_url_from_source(source: &str) -> Option<String> {
        let hicon = icon_handle_from_source(source)?;
        let data_url = hicon_to_data_url(hicon);
        unsafe {
            DestroyIcon(hicon);
        }
        data_url
    }

    fn icon_handle_from_source(source: &str) -> Option<HICON> {
        let (path, index) = parse_icon_location(source)?;
        let expanded = expand_environment_vars(&path);
        let expanded = expanded.trim();
        if expanded.is_empty() {
            return None;
        }

        if expanded.starts_with('.') {
            return shell_file_icon(expanded, true);
        }

        extract_icon_from_file(expanded, index).or_else(|| {
            let use_file_attributes = !Path::new(expanded).exists();
            shell_file_icon(expanded, use_file_attributes)
        })
    }

    fn extract_icon_from_file(path: &str, index: i32) -> Option<HICON> {
        let wide = wide_string(path);
        unsafe {
            let mut icon: HICON = ptr::null_mut();
            let mut icon_id = 0;
            let extracted = PrivateExtractIconsW(
                wide.as_ptr(),
                index,
                ICON_SIZE,
                ICON_SIZE,
                &mut icon,
                &mut icon_id,
                1,
                0,
            );
            if extracted != u32::MAX && !icon.is_null() {
                return Some(icon);
            }

            let mut fallback_icon: HICON = ptr::null_mut();
            let extracted =
                ExtractIconExW(wide.as_ptr(), index, &mut fallback_icon, ptr::null_mut(), 1);
            if extracted > 0 && !fallback_icon.is_null() {
                return Some(fallback_icon);
            }
        }
        None
    }

    fn shell_file_icon(path: &str, use_file_attributes: bool) -> Option<HICON> {
        let wide = wide_string(path);
        let mut info: SHFILEINFOW = unsafe { std::mem::zeroed() };
        let flags = SHGFI_ICON
            | SHGFI_LARGEICON
            | if use_file_attributes {
                SHGFI_USEFILEATTRIBUTES
            } else {
                0
            };
        let attributes = if use_file_attributes {
            FILE_ATTRIBUTE_NORMAL
        } else {
            0
        };

        let result = unsafe {
            SHGetFileInfoW(
                wide.as_ptr(),
                attributes,
                &mut info,
                std::mem::size_of::<SHFILEINFOW>() as u32,
                flags,
            )
        };
        if result == 0 || info.hIcon.is_null() {
            None
        } else {
            Some(info.hIcon)
        }
    }

    fn hicon_to_data_url(hicon: HICON) -> Option<String> {
        let rgba = hicon_to_rgba(hicon)?;
        let mut png_bytes = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut png_bytes, ICON_SIZE as u32, ICON_SIZE as u32);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().ok()?;
            writer.write_image_data(&rgba).ok()?;
        }
        Some(format!(
            "data:image/png;base64,{}",
            general_purpose::STANDARD.encode(png_bytes)
        ))
    }

    fn hicon_to_rgba(hicon: HICON) -> Option<Vec<u8>> {
        let pixel_count = (ICON_SIZE * ICON_SIZE) as usize;
        let buffer_len = pixel_count * 4;

        unsafe {
            let screen_dc = GetDC(ptr::null_mut());
            if screen_dc.is_null() {
                return None;
            }

            let memory_dc = CreateCompatibleDC(screen_dc);
            if memory_dc.is_null() {
                ReleaseDC(ptr::null_mut(), screen_dc);
                return None;
            }

            let mut bitmap_info: BITMAPINFO = std::mem::zeroed();
            bitmap_info.bmiHeader = BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: ICON_SIZE,
                biHeight: -ICON_SIZE,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            };

            let mut bits: *mut c_void = ptr::null_mut();
            let bitmap = CreateDIBSection(
                screen_dc,
                &bitmap_info,
                DIB_RGB_COLORS,
                &mut bits,
                ptr::null_mut(),
                0,
            );
            ReleaseDC(ptr::null_mut(), screen_dc);

            if bitmap.is_null() || bits.is_null() {
                DeleteDC(memory_dc);
                return None;
            }

            let old_bitmap = SelectObject(memory_dc, bitmap as HGDIOBJ);
            let drawn = DrawIconEx(
                memory_dc,
                0,
                0,
                hicon,
                ICON_SIZE,
                ICON_SIZE,
                0,
                ptr::null_mut(),
                DI_NORMAL,
            );
            let bgra = std::slice::from_raw_parts(bits as *const u8, buffer_len).to_vec();

            if !old_bitmap.is_null() {
                SelectObject(memory_dc, old_bitmap);
            }
            DeleteObject(bitmap as HGDIOBJ);
            DeleteDC(memory_dc);

            if drawn == 0 {
                return None;
            }

            let mut rgba = Vec::with_capacity(buffer_len);
            let mut has_alpha = false;
            for pixel in bgra.chunks_exact(4) {
                let alpha = pixel[3];
                has_alpha |= alpha != 0;
                rgba.extend_from_slice(&[pixel[2], pixel[1], pixel[0], alpha]);
            }

            if !has_alpha {
                for pixel in rgba.chunks_exact_mut(4) {
                    if pixel[0] != 0 || pixel[1] != 0 || pixel[2] != 0 {
                        pixel[3] = 255;
                    }
                }
            }

            Some(rgba)
        }
    }

    fn parse_icon_location(source: &str) -> Option<(String, i32)> {
        let mut value = source.trim();
        if let Some(stripped) = value.strip_prefix('@') {
            value = stripped.trim();
        }
        if value.is_empty() {
            return None;
        }

        if let Some(quoted) = value.strip_prefix('"') {
            let end_quote = quoted.find('"')?;
            let path = quoted[..end_quote].trim().to_string();
            let rest = quoted[end_quote + 1..].trim();
            let index = rest
                .strip_prefix(',')
                .and_then(|value| value.trim().parse::<i32>().ok())
                .unwrap_or(0);
            return (!path.is_empty()).then_some((path, index));
        }

        let (path, index) = if let Some(comma) = value.rfind(',') {
            match value[comma + 1..].trim().parse::<i32>() {
                Ok(index) => (&value[..comma], index),
                Err(_) => (value, 0),
            }
        } else {
            (value, 0)
        };
        let path = path.trim().trim_matches('"').to_string();
        (!path.is_empty()).then_some((path, index))
    }

    fn expand_environment_vars(value: &str) -> String {
        let chars: Vec<char> = value.chars().collect();
        let mut expanded = String::new();
        let mut index = 0;

        while index < chars.len() {
            if chars[index] != '%' {
                expanded.push(chars[index]);
                index += 1;
                continue;
            }

            let Some(end_offset) = chars[index + 1..].iter().position(|char| *char == '%') else {
                expanded.push(chars[index]);
                index += 1;
                continue;
            };
            let end = index + 1 + end_offset;
            let name: String = chars[index + 1..end].iter().collect();
            if name.is_empty() {
                expanded.push('%');
            } else if let Ok(value) = env::var(&name) {
                expanded.push_str(&value);
            } else {
                expanded.push('%');
                expanded.push_str(&name);
                expanded.push('%');
            }
            index = end + 1;
        }

        expanded
    }

    fn wide_string(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn fixed_scopes() -> Vec<Scope> {
        vec![
            scope("allFiles", "*\\shell", "任意文件"),
            scope("folderClass", "Folder\\shell", "文件夹"),
            scope("folder", "Directory\\shell", "目录"),
            scope(
                "folderBackground",
                "Directory\\Background\\shell",
                "目录空白处",
            ),
            scope(
                "desktopBackground",
                "DesktopBackground\\Shell",
                "桌面空白处",
            ),
            scope("drive", "Drive\\shell", "磁盘"),
            scope(
                "allFilesystemObjects",
                "AllFilesystemObjects\\shell",
                "文件和文件夹",
            ),
            scope(
                "computer",
                "CLSID\\{20D04FE0-3AEA-1069-A2D8-08002B30309D}\\shell",
                "此电脑",
            ),
            scope(
                "recycleBin",
                "CLSID\\{645FF040-5081-101B-9F08-00AA002F954E}\\shell",
                "回收站",
            ),
            scope("library", "LibraryFolder\\shell", "库"),
            scope(
                "libraryBackground",
                "LibraryFolder\\Background\\shell",
                "库空白处",
            ),
            scope("userLibraryFolder", "UserLibraryFolder\\shell", "用户库"),
            scope("lnkFile", "lnkfile\\shell", "快捷方式"),
            scope(
                "uwpShortcut",
                "Launcher.ImmersiveApplication\\shell",
                "UWP 快捷方式",
            ),
            scope("exeFile", "SystemFileAssociations\\.exe\\shell", "EXE 文件"),
            scope("unknownType", "Unknown\\shell", "未知类型"),
        ]
    }

    fn scope(kind: &str, shell_path: &str, label: &str) -> Scope {
        Scope {
            kind: kind.to_string(),
            value: String::new(),
            shell_path: shell_path.to_string(),
            label: label.to_string(),
        }
    }

    fn extension_scopes(root: &RegistryRoot) -> Vec<Scope> {
        let mut scopes = Vec::new();
        let mut seen = HashSet::new();

        if let Ok(system_file_associations) = root
            .key
            .open_subkey_with_flags("SystemFileAssociations", KEY_READ)
        {
            for name in system_file_associations.enum_keys().filter_map(Result::ok) {
                let shell_path = format!("SystemFileAssociations\\{}\\shell", name);
                if root
                    .key
                    .open_subkey_with_flags(&shell_path, KEY_READ)
                    .is_ok()
                    && seen.insert(normalize_registry_path(&shell_path))
                {
                    scopes.push(typed_scope_from_association(&name, shell_path));
                }
            }
        }

        for name in root.key.enum_keys().filter_map(Result::ok) {
            if !name.starts_with('.') {
                continue;
            }
            let shell_path = format!("{}\\shell", name);
            if root
                .key
                .open_subkey_with_flags(&shell_path, KEY_READ)
                .is_ok()
                && seen.insert(normalize_registry_path(&shell_path))
            {
                scopes.push(Scope {
                    kind: "extension".to_string(),
                    value: name.clone(),
                    shell_path,
                    label: format!("扩展名 {name}"),
                });
            }
        }

        scopes
    }

    fn typed_scope_from_association(name: &str, shell_path: String) -> Scope {
        if name.starts_with('.') {
            Scope {
                kind: "extension".to_string(),
                value: name.to_string(),
                shell_path,
                label: format!("扩展名 {name}"),
            }
        } else if name.starts_with("Directory.") {
            Scope {
                kind: "directoryType".to_string(),
                value: name.to_string(),
                shell_path,
                label: format!("目录类型 {name}"),
            }
        } else {
            Scope {
                kind: "perceivedType".to_string(),
                value: name.to_string(),
                shell_path,
                label: format!("感知类型 {name}"),
            }
        }
    }

    fn scope_for_input(input: &ContextItemInput) -> Result<Scope, String> {
        match input.target_kind.as_str() {
            "allFiles" => Ok(scope("allFiles", "*\\shell", "任意文件")),
            "folderClass" => Ok(scope("folderClass", "Folder\\shell", "文件夹")),
            "folder" => Ok(scope("folder", "Directory\\shell", "目录")),
            "folderBackground" => Ok(scope(
                "folderBackground",
                "Directory\\Background\\shell",
                "目录空白处",
            )),
            "desktopBackground" => Ok(scope(
                "desktopBackground",
                "DesktopBackground\\Shell",
                "桌面空白处",
            )),
            "drive" => Ok(scope("drive", "Drive\\shell", "磁盘")),
            "allFilesystemObjects" => Ok(scope(
                "allFilesystemObjects",
                "AllFilesystemObjects\\shell",
                "文件和文件夹",
            )),
            "computer" => Ok(scope(
                "computer",
                "CLSID\\{20D04FE0-3AEA-1069-A2D8-08002B30309D}\\shell",
                "此电脑",
            )),
            "recycleBin" => Ok(scope(
                "recycleBin",
                "CLSID\\{645FF040-5081-101B-9F08-00AA002F954E}\\shell",
                "回收站",
            )),
            "library" => Ok(scope("library", "LibraryFolder\\shell", "库")),
            "libraryBackground" => Ok(scope(
                "libraryBackground",
                "LibraryFolder\\Background\\shell",
                "库空白处",
            )),
            "userLibraryFolder" => Ok(scope(
                "userLibraryFolder",
                "UserLibraryFolder\\shell",
                "用户库",
            )),
            "lnkFile" => Ok(scope("lnkFile", "lnkfile\\shell", "快捷方式")),
            "uwpShortcut" => Ok(scope(
                "uwpShortcut",
                "Launcher.ImmersiveApplication\\shell",
                "UWP 快捷方式",
            )),
            "exeFile" => Ok(scope(
                "exeFile",
                "SystemFileAssociations\\.exe\\shell",
                "EXE 文件",
            )),
            "unknownType" => Ok(scope("unknownType", "Unknown\\shell", "未知类型")),
            "extension" => {
                let extension = normalize_extension(&input.target_value)?;
                Ok(Scope {
                    kind: input.target_kind.clone(),
                    value: extension.clone(),
                    shell_path: format!("SystemFileAssociations\\{}\\shell", extension),
                    label: format!("扩展名 {extension}"),
                })
            }
            _ => Err("未知目标范围".to_string()),
        }
    }

    fn is_supported_shell_input_kind(kind: &str) -> bool {
        matches!(
            kind,
            "allFiles"
                | "folderClass"
                | "folder"
                | "folderBackground"
                | "desktopBackground"
                | "drive"
                | "allFilesystemObjects"
                | "computer"
                | "recycleBin"
                | "library"
                | "libraryBackground"
                | "userLibraryFolder"
                | "lnkFile"
                | "uwpShortcut"
                | "exeFile"
                | "unknownType"
                | "extension"
        )
    }

    fn normalize_input(mut input: ContextItemInput) -> Result<ContextItemInput, String> {
        input.label = input.label.trim().to_string();
        input.target_kind = input.target_kind.trim().to_string();
        input.target_value = input.target_value.trim().to_string();
        input.executable_path = input.executable_path.trim().to_string();
        input.arguments = if input.arguments.trim().is_empty() {
            "{target}".to_string()
        } else {
            input.arguments.trim().to_string()
        };
        input.icon = input.icon.trim().to_string();
        input.position = input.position.trim().to_string();

        if input.label.is_empty() {
            return Err("菜单名称不能为空".to_string());
        }
        if input.executable_path.is_empty() {
            return Err("程序或命令不能为空".to_string());
        }
        if !["", "Top", "Bottom"].contains(&input.position.as_str()) {
            return Err("位置只能是默认、Top 或 Bottom".to_string());
        }
        if input.target_kind == "extension" {
            input.target_value = normalize_extension(&input.target_value)?;
        }

        Ok(input)
    }

    fn normalize_extension(value: &str) -> Result<String, String> {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Err("扩展名不能为空".to_string());
        }
        let extension = if trimmed.starts_with('.') {
            trimmed.to_string()
        } else {
            format!(".{trimmed}")
        };
        if extension.len() < 2
            || extension
                .chars()
                .any(|char| matches!(char, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        {
            return Err("扩展名格式无效".to_string());
        }
        Ok(extension)
    }

    fn set_shell_item_enabled(location: &RegistryLocation, enabled: bool) -> Result<(), String> {
        let root = root_for_hive(&location.hive)?;
        let item_key = root
            .open_subkey_with_flags(&location.path, KEY_WRITE)
            .map_err(|error| format!("打开菜单项失败: {error}"))?;
        set_shell_disabled(&item_key, !enabled)
    }

    fn set_shellex_enabled(location: &RegistryLocation, enabled: bool) -> Result<(), String> {
        let root = root_for_hive(&location.hive)?;
        if enabled {
            if let Some(guid) = shellex_guid_from_location(&root, &location.path) {
                let _ = set_guid_blocked(&guid, false);
            }
        }
        let target_path = toggled_segment_path(
            &location.path,
            enabled,
            &[
                (
                    "\\ShellEx\\ContextMenuHandlers\\",
                    "\\ShellEx\\-ContextMenuHandlers\\",
                ),
                (
                    "\\ShellEx\\DragDropHandlers\\",
                    "\\ShellEx\\-DragDropHandlers\\",
                ),
            ],
        )?;
        move_registry_tree(&root, &location.path, &target_path)
    }

    fn set_shellnew_enabled(location: &RegistryLocation, enabled: bool) -> Result<(), String> {
        let root = root_for_hive(&location.hive)?;
        let target_path =
            toggled_segment_path(&location.path, enabled, &[("\\ShellNew", "\\-ShellNew")])?;
        move_registry_tree(&root, &location.path, &target_path)
    }

    fn set_openwith_enabled(location: &RegistryLocation, enabled: bool) -> Result<(), String> {
        let root = root_for_hive(&location.hive)?;
        let app_path = openwith_app_path(&location.path)?;
        let app_key = root
            .open_subkey_with_flags(app_path, KEY_WRITE)
            .map_err(|error| format!("打开 OpenWith 项失败: {error}"))?;
        set_flag(&app_key, "NoOpenWith", !enabled)
    }

    fn set_guid_blocked(guid: &str, blocked: bool) -> Result<(), String> {
        let guid = canonical_guid(guid).unwrap_or_else(|| guid.to_string());
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if blocked {
            let (key, _) = hkcu
                .create_subkey(SHELL_EXTENSIONS_BLOCKED)
                .map_err(|error| format!("打开 GUID 屏蔽列表失败: {error}"))?;
            key.set_value(&guid, &"")
                .map_err(|error| format!("写入 GUID 屏蔽列表失败: {error}"))?;
        } else {
            if let Ok(key) = hkcu.open_subkey_with_flags(SHELL_EXTENSIONS_BLOCKED, KEY_WRITE) {
                let _ = key.delete_value(&guid);
            }
            if let Ok(key) = RegKey::predef(HKEY_LOCAL_MACHINE)
                .open_subkey_with_flags(SHELL_EXTENSIONS_BLOCKED, KEY_WRITE)
            {
                let _ = key.delete_value(&guid);
            }
        }
        Ok(())
    }

    fn toggled_segment_path(
        path: &str,
        enabled: bool,
        pairs: &[(&str, &str)],
    ) -> Result<String, String> {
        let lower = normalize_registry_path(path);
        for (enabled_segment, disabled_segment) in pairs {
            let enabled_lower = enabled_segment.to_ascii_lowercase();
            let disabled_lower = disabled_segment.to_ascii_lowercase();
            if enabled {
                if let Some(index) = lower.find(&disabled_lower) {
                    return Ok(format!(
                        "{}{}{}",
                        &path[..index],
                        enabled_segment,
                        &path[index + disabled_segment.len()..]
                    ));
                }
            } else if let Some(index) = lower.find(&enabled_lower) {
                return Ok(format!(
                    "{}{}{}",
                    &path[..index],
                    disabled_segment,
                    &path[index + enabled_segment.len()..]
                ));
            }
        }
        Ok(path.to_string())
    }

    fn move_registry_tree(
        root: &RegKey,
        source_path: &str,
        target_path: &str,
    ) -> Result<(), String> {
        if normalize_registry_path(source_path) == normalize_registry_path(target_path) {
            return Ok(());
        }
        if root.open_subkey_with_flags(target_path, KEY_READ).is_ok() {
            return Err("目标备份项已经存在，未覆盖现有注册表项".to_string());
        }
        let source = root
            .open_subkey_with_flags(source_path, KEY_READ)
            .map_err(|error| format!("读取注册表项失败: {error}"))?;
        let (target, _) = root
            .create_subkey(target_path)
            .map_err(|error| format!("创建目标注册表项失败: {error}"))?;
        copy_registry_key(&source, &target)?;
        delete_key_if_exists(root, source_path)
    }

    fn copy_registry_key(source: &RegKey, target: &RegKey) -> Result<(), String> {
        for value in source.enum_values() {
            let (name, value) = value.map_err(|error| format!("复制注册表值失败: {error}"))?;
            target
                .set_raw_value(&name, &value)
                .map_err(|error| format!("写入注册表值失败: {error}"))?;
        }
        for child_name in source.enum_keys().filter_map(Result::ok) {
            let source_child = source
                .open_subkey_with_flags(&child_name, KEY_READ)
                .map_err(|error| format!("读取子项失败: {error}"))?;
            let (target_child, _) = target
                .create_subkey(&child_name)
                .map_err(|error| format!("创建子项失败: {error}"))?;
            copy_registry_key(&source_child, &target_child)?;
        }
        Ok(())
    }

    fn blocked_guid_set() -> HashSet<String> {
        let mut guids = HashSet::new();
        for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
            if let Ok(key) =
                RegKey::predef(hive).open_subkey_with_flags(SHELL_EXTENSIONS_BLOCKED, KEY_READ)
            {
                for value in key.enum_values().filter_map(Result::ok) {
                    if let Some(guid) = canonical_guid(&value.0) {
                        guids.insert(normalize_guid(&guid));
                    }
                }
            }
        }
        guids
    }

    fn shellex_guid_from_location(root: &RegKey, path: &str) -> Option<String> {
        let key = root.open_subkey_with_flags(path, KEY_READ).ok()?;
        let key_name = path.rsplit('\\').next().unwrap_or_default();
        get_default_string(&key)
            .and_then(|value| canonical_guid(&value))
            .or_else(|| canonical_guid(key_name))
    }

    fn shell_item_guid(root: &RegistryRoot, item_relative: &str) -> Option<String> {
        let command_path = format!("{item_relative}\\command");
        let drop_target_path = format!("{item_relative}\\DropTarget");
        for (path, value_name) in [
            (command_path.as_str(), "DelegateExecute"),
            (drop_target_path.as_str(), "CLSID"),
            (item_relative, "ExplorerCommandHandler"),
        ] {
            if let Ok(key) = root.key.open_subkey_with_flags(path, KEY_READ) {
                if let Some(value) = read_string(&key, value_name) {
                    if let Some(guid) = canonical_guid(&value) {
                        return Some(guid);
                    }
                }
            }
        }
        None
    }

    fn guid_info(guid: &str) -> (Option<String>, Option<String>) {
        let Some(guid) = canonical_guid(guid) else {
            return (None, None);
        };
        for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
            let root = RegKey::predef(hive);
            let clsid_path = format!("{CLASSES_ROOT}\\CLSID\\{guid}");
            if let Ok(clsid_key) = root.open_subkey_with_flags(&clsid_path, KEY_READ) {
                let label = get_default_string(&clsid_key);
                let file_path = ["InProcServer32", "LocalServer32"]
                    .iter()
                    .find_map(|subkey| {
                        root.open_subkey_with_flags(format!("{clsid_path}\\{subkey}"), KEY_READ)
                            .ok()
                            .and_then(|key| get_default_string(&key))
                    });
                return (label, file_path);
            }
        }
        (None, None)
    }

    fn canonical_guid(value: &str) -> Option<String> {
        let trimmed = value.trim().trim_matches('{').trim_matches('}');
        if trimmed.len() != 36 {
            return None;
        }
        let bytes = trimmed.as_bytes();
        for index in [8, 13, 18, 23] {
            if bytes.get(index).copied() != Some(b'-') {
                return None;
            }
        }
        if !trimmed
            .chars()
            .all(|char| char.is_ascii_hexdigit() || char == '-')
        {
            return None;
        }
        Some(format!("{{{}}}", trimmed.to_ascii_uppercase()))
    }

    fn normalize_guid(guid: &str) -> String {
        guid.trim()
            .trim_matches('{')
            .trim_matches('}')
            .to_ascii_uppercase()
    }

    fn default_shell_label(verb_key: &str) -> String {
        match verb_key.to_ascii_lowercase().as_str() {
            "open" => "打开".to_string(),
            "edit" => "编辑".to_string(),
            "print" => "打印".to_string(),
            "find" => "搜索".to_string(),
            "play" => "播放".to_string(),
            "runas" => "以管理员身份运行".to_string(),
            "explore" => "浏览".to_string(),
            "preview" => "预览".to_string(),
            _ => verb_key.to_string(),
        }
    }

    fn shellnew_label(
        root: &RegistryRoot,
        extension: &str,
        default_open_mode: &str,
        shellnew_key: &RegKey,
    ) -> String {
        if let Some(menu_text) = read_string(shellnew_key, "MenuText") {
            if !menu_text.trim().is_empty() {
                return menu_text;
            }
        }
        if !default_open_mode.trim().is_empty() {
            if let Ok(open_mode_key) = root.key.open_subkey_with_flags(default_open_mode, KEY_READ)
            {
                if let Some(name) = read_string(&open_mode_key, "FriendlyTypeName")
                    .or_else(|| get_default_string(&open_mode_key))
                    .filter(|name| !name.trim().is_empty())
                {
                    return name;
                }
            }
        }
        format!("新建 {extension}")
    }

    fn has_shellnew_payload(key: &RegKey) -> bool {
        ["NullFile", "Data", "FileName", "Directory", "Command"]
            .iter()
            .any(|name| has_value(key, name))
    }

    fn is_shell_disabled(key: &RegKey) -> bool {
        has_value(key, "LegacyDisable")
            || has_value(key, "ProgrammaticAccessOnly")
            || read_dword(key, "HideBasedOnVelocityId") == Some(0x00639bc8)
            || read_dword(key, "CommandFlags").is_some_and(|value| value % 16 >= 8)
    }

    fn set_shell_disabled(key: &RegKey, disabled: bool) -> Result<(), String> {
        if disabled {
            set_flag(key, "LegacyDisable", true)?;
            set_flag(key, "ProgrammaticAccessOnly", true)?;
        } else {
            set_flag(key, "LegacyDisable", false)?;
            set_flag(key, "ProgrammaticAccessOnly", false)?;
            let _ = key.delete_value("HideBasedOnVelocityId");
            let _ = key.delete_value("CommandFlags");
        }
        Ok(())
    }

    fn build_command(input: &ContextItemInput, target_token: &str) -> String {
        let executable = quote_program(&input.executable_path);
        let args = input
            .arguments
            .replace("{target}", &format!("\"{target_token}\""))
            .replace("{targetRaw}", target_token)
            .replace("{all}", "%*")
            .trim()
            .to_string();

        if args.is_empty() {
            executable
        } else {
            format!("{executable} {args}")
        }
    }

    fn parse_command(command: &str) -> (String, String) {
        let trimmed = command.trim();
        if trimmed.is_empty() {
            return (String::new(), String::new());
        }

        if let Some(rest) = trimmed.strip_prefix('"') {
            if let Some(end_quote) = rest.find('"') {
                let executable = rest[..end_quote].to_string();
                let arguments = rest[end_quote + 1..].trim().to_string();
                return (executable, arguments);
            }
        }

        if let Some(split_at) = trimmed.find(char::is_whitespace) {
            let executable = trimmed[..split_at].to_string();
            let arguments = trimmed[split_at..].trim().to_string();
            (executable, arguments)
        } else {
            (trimmed.to_string(), String::new())
        }
    }

    fn token_for_kind(kind: &str) -> &'static str {
        match kind {
            "folderBackground" | "desktopBackground" | "libraryBackground" => "%V",
            _ => "%1",
        }
    }

    fn quote_program(value: &str) -> String {
        let trimmed = value.trim();
        if trimmed.starts_with('"') || trimmed.starts_with('%') && !trimmed.contains(' ') {
            return trimmed.to_string();
        }
        if trimmed.contains(' ') {
            format!("\"{}\"", trimmed.trim_matches('"'))
        } else {
            trimmed.to_string()
        }
    }

    fn build_verb_key(label: &str) -> String {
        let mut slug = String::new();
        for char in label.chars() {
            if char.is_ascii_alphanumeric() {
                slug.push(char.to_ascii_lowercase());
            } else if char.is_whitespace() || matches!(char, '-' | '_') {
                if !slug.ends_with('_') {
                    slug.push('_');
                }
            }
        }
        let slug = slug.trim_matches('_');
        let suffix = stable_id(label);
        if slug.is_empty() {
            format!("cmgr_{suffix}")
        } else {
            format!("cmgr_{slug}_{suffix}")
        }
    }

    fn stable_id(value: &str) -> String {
        let mut hash: u64 = 14_695_981_039_346_656_037;
        for byte in value.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(1_099_511_628_211);
        }
        format!("{hash:016x}")
    }

    fn classes_root_write() -> Result<RegKey, String> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (classes, _) = hkcu
            .create_subkey(CLASSES_ROOT)
            .map_err(|error| format!("打开 HKCU\\{CLASSES_ROOT} 失败: {error}"))?;
        Ok(classes)
    }

    fn root_for_hive(hive: &str) -> Result<RegKey, String> {
        match hive {
            HKCU => Ok(RegKey::predef(HKEY_CURRENT_USER)),
            HKLM => Ok(RegKey::predef(HKEY_LOCAL_MACHINE)),
            _ => Err("不支持的注册表根".to_string()),
        }
    }

    fn get_default_string(key: &RegKey) -> Option<String> {
        read_string(key, "")
    }

    fn read_string(key: &RegKey, name: &str) -> Option<String> {
        key.get_value::<String, _>(name).ok()
    }

    fn read_dword(key: &RegKey, name: &str) -> Option<u32> {
        key.get_value::<u32, _>(name).ok()
    }

    fn has_value(key: &RegKey, name: &str) -> bool {
        key.get_raw_value(name).is_ok()
    }

    fn set_default_string(key: &RegKey, value: &str) -> Result<(), String> {
        key.set_value("", &value)
            .map_err(|error| format!("写入默认值失败: {error}"))
    }

    fn set_or_delete(key: &RegKey, name: &str, value: &str) -> Result<(), String> {
        if value.is_empty() {
            let _ = key.delete_value(name);
            return Ok(());
        }
        key.set_value(name, &value)
            .map_err(|error| format!("写入 {name} 失败: {error}"))
    }

    fn set_flag(key: &RegKey, name: &str, enabled: bool) -> Result<(), String> {
        if enabled {
            key.set_value(name, &"")
                .map_err(|error| format!("写入 {name} 失败: {error}"))
        } else {
            let _ = key.delete_value(name);
            Ok(())
        }
    }

    fn delete_key_if_exists(root: &RegKey, relative_path: &str) -> Result<(), String> {
        match root.delete_subkey_all(relative_path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(format!("删除注册表项失败: {error}")),
        }
    }

    fn strip_classes_prefix(path: &str) -> Result<&str, String> {
        let normalized = path.trim_matches('\\');
        let lower = normalized.to_ascii_lowercase();
        if lower == CLASSES_ROOT.to_ascii_lowercase() {
            return Err("不能操作 Classes 根项".to_string());
        }
        lower
            .strip_prefix(&format!("{}\\", CLASSES_ROOT.to_ascii_lowercase()))
            .map(|_| &normalized[CLASSES_ROOT.len() + 1..])
            .ok_or_else(|| "注册表路径不在 HKCU\\Software\\Classes 下".to_string())
    }

    fn ensure_safe_context_key(location: &RegistryLocation) -> Result<(), String> {
        if !matches!(location.hive.as_str(), HKCU | HKLM) {
            return Err("只能操作注册表菜单项".to_string());
        }
        let lower = normalize_registry_path(&location.path);
        let allowed = lower.contains("\\shell\\")
            || lower.contains("\\shellex\\")
            || lower.ends_with("\\shellnew")
            || lower.ends_with("\\-shellnew")
            || is_openwith_command_path(&lower);
        if !allowed {
            return Err("只允许操作已识别的右键菜单注册表项".to_string());
        }
        if lower.ends_with("\\command") && !is_openwith_command_path(&lower) {
            return Err("不能直接操作 command 子项".to_string());
        }
        Ok(())
    }

    fn verb_key_from_path(path: &str) -> Option<String> {
        let relative = strip_classes_prefix(path).ok()?;
        relative.rsplit('\\').next().map(ToString::to_string)
    }

    fn normalize_registry_path(path: &str) -> String {
        path.trim_matches('\\')
            .replace('/', "\\")
            .to_ascii_lowercase()
    }

    fn item_identity(root: &RegistryRoot, relative_path: &str) -> String {
        format!(
            "{}\\{}",
            root.hive,
            normalize_registry_path(&location_path(root, relative_path))
        )
    }

    fn location_path(root: &RegistryRoot, relative_path: &str) -> String {
        if root.base_path.is_empty() {
            relative_path.to_string()
        } else {
            format!("{}\\{}", root.base_path, relative_path)
        }
    }

    fn scope_base_path(shell_path: &str) -> String {
        let normalized = shell_path.replace('/', "\\");
        let lower = normalized.to_ascii_lowercase();
        if lower.ends_with("\\shell") {
            normalized[..normalized.len() - "\\shell".len()].to_string()
        } else {
            normalized
        }
    }

    fn is_shellex_item_path(lower: &str) -> bool {
        lower.contains("\\shellex\\contextmenuhandlers\\")
            || lower.contains("\\shellex\\-contextmenuhandlers\\")
            || lower.contains("\\shellex\\dragdrophandlers\\")
            || lower.contains("\\shellex\\-dragdrophandlers\\")
    }

    fn is_shellnew_path(lower: &str) -> bool {
        lower.ends_with("\\shellnew") || lower.ends_with("\\-shellnew")
    }

    fn is_openwith_command_path(lower: &str) -> bool {
        lower.contains("\\applications\\")
            && lower.contains("\\shell\\")
            && lower.ends_with("\\command")
    }

    fn openwith_app_path(path: &str) -> Result<&str, String> {
        let lower = normalize_registry_path(path);
        let shell_marker = "\\shell\\";
        let Some(shell_index) = lower.find(shell_marker) else {
            return Err("OpenWith 路径无效".to_string());
        };
        Ok(&path[..shell_index])
    }

    fn file_is_hidden(path: &Path) -> Result<bool, String> {
        Ok(file_attributes(path)? & FILE_ATTRIBUTE_HIDDEN != 0)
    }

    fn set_file_hidden(path: &Path, hidden: bool) -> Result<(), String> {
        let mut attrs = file_attributes(path)?;
        if hidden {
            attrs |= FILE_ATTRIBUTE_HIDDEN;
        } else {
            attrs &= !FILE_ATTRIBUTE_HIDDEN;
        }
        let wide = wide_path(path);
        let result = unsafe { SetFileAttributesW(wide.as_ptr(), attrs) };
        if result == 0 {
            return Err("设置文件隐藏属性失败".to_string());
        }
        Ok(())
    }

    fn file_attributes(path: &Path) -> Result<u32, String> {
        let wide = wide_path(path);
        let attrs = unsafe { GetFileAttributesW(wide.as_ptr()) };
        if attrs == INVALID_FILE_ATTRIBUTES {
            Err("读取文件属性失败".to_string())
        } else {
            Ok(attrs)
        }
    }

    fn read_explorer_context_menu_settings() -> ExplorerContextMenuSettings {
        let classic_enabled = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(CLASSIC_CONTEXT_MENU_INPROC_PATH, KEY_READ)
            .is_ok();

        ExplorerContextMenuSettings {
            classic_enabled,
            registry_path: format!(
                "HKCU\\Software\\Classes\\CLSID\\{CLASSIC_CONTEXT_MENU_CLSID}\\InprocServer32"
            ),
        }
    }

    fn restart_explorer_process() -> Result<(), String> {
        Command::new("taskkill")
            .args(["/F", "/IM", "explorer.exe"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|error| format!("重启 Explorer 失败，无法结束 explorer.exe: {error}"))?;

        thread::sleep(Duration::from_millis(600));

        Command::new("explorer.exe")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("重启 Explorer 失败，无法启动 explorer.exe: {error}"))?;

        Ok(())
    }

    fn wide_path(path: &Path) -> Vec<u16> {
        path.as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    fn notify_shell() {
        unsafe {
            SHChangeNotify(
                SHCNE_ASSOCCHANGED as i32,
                SHCNF_IDLIST,
                ptr::null(),
                ptr::null(),
            );
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod platform {
    use super::{ContextItem, ContextItemInput, ExplorerContextMenuSettings, RegistryLocation};

    pub fn list_context_items() -> Result<Vec<ContextItem>, String> {
        Err("此工具当前只支持 Windows 资源管理器右键菜单".to_string())
    }

    pub fn save_context_item(_input: ContextItemInput) -> Result<ContextItem, String> {
        Err("此工具当前只支持 Windows 资源管理器右键菜单".to_string())
    }

    pub fn delete_context_item(_location: RegistryLocation) -> Result<(), String> {
        Err("此工具当前只支持 Windows 资源管理器右键菜单".to_string())
    }

    pub fn set_context_item_enabled(
        _location: RegistryLocation,
        _enabled: bool,
    ) -> Result<(), String> {
        Err("此工具当前只支持 Windows 资源管理器右键菜单".to_string())
    }

    pub fn get_explorer_context_menu_settings() -> Result<ExplorerContextMenuSettings, String> {
        Err("此工具当前只支持 Windows 资源管理器右键菜单".to_string())
    }

    pub fn set_explorer_context_menu_classic(
        _enabled: bool,
        _restart_explorer: bool,
    ) -> Result<ExplorerContextMenuSettings, String> {
        Err("此工具当前只支持 Windows 资源管理器右键菜单".to_string())
    }
}
