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
    position: String,
    extended: bool,
    disabled: bool,
    managed: bool,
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            list_context_items,
            save_context_item,
            delete_context_item,
            set_context_item_enabled
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(target_os = "windows")]
mod platform {
    use super::{ContextItem, ContextItemInput, RegistryLocation};
    use std::collections::HashSet;
    use std::ptr;
    use windows_sys::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
    use winreg::RegKey;

    const APP_MARKER: &str = "ContextMenuManager";
    const CLASSES_ROOT: &str = "Software\\Classes";
    const MANAGED_BY: &str = "ManagedBy";

    struct Scope {
        kind: String,
        value: String,
        shell_path: String,
        label: String,
    }

    pub fn list_context_items() -> Result<Vec<ContextItem>, String> {
        let classes = classes_root_read()?;
        let mut items = Vec::new();
        let mut seen = HashSet::new();

        for scope in fixed_scopes() {
            read_scope(&classes, &scope, &mut items, &mut seen)?;
        }

        for scope in extension_scopes(&classes)? {
            read_scope(&classes, &scope, &mut items, &mut seen)?;
        }

        Ok(items)
    }

    pub fn save_context_item(input: ContextItemInput) -> Result<ContextItem, String> {
        let normalized = normalize_input(input)?;
        let classes = classes_root_write()?;
        let scope = scope_for_input(&normalized)?;
        let old_location = normalized.location.clone();
        let verb_key = old_location
            .as_ref()
            .and_then(|location| verb_key_from_path(&location.path))
            .unwrap_or_else(|| build_verb_key(&normalized.label));

        let target_item_path = format!("{}\\{}", scope.shell_path, verb_key);
        let target_full_path = format!("{}\\{}", CLASSES_ROOT, target_item_path);

        if let Some(location) = old_location {
            ensure_safe_context_key(&location.path)?;
            if normalize_registry_path(&location.path) != normalize_registry_path(&target_full_path) {
                let old_relative = strip_classes_prefix(&location.path)?;
                delete_key_if_exists(&classes, old_relative)?;
            }
        }

        let (item_key, _) = classes
            .create_subkey(&target_item_path)
            .map_err(|error| format!("创建菜单项失败：{error}"))?;

        set_default_string(&item_key, &normalized.label)?;
        set_or_delete(&item_key, "MUIVerb", &normalized.label)?;
        set_or_delete(&item_key, "Icon", &normalized.icon)?;
        set_or_delete(&item_key, "Position", &normalized.position)?;
        set_flag(&item_key, "Extended", normalized.extended)?;
        set_flag(&item_key, "LegacyDisable", normalized.disabled)?;
        set_or_delete(&item_key, MANAGED_BY, APP_MARKER)?;
        set_or_delete(&item_key, "ContextMenuManagerId", &verb_key)?;
        set_or_delete(&item_key, "ContextMenuManagerTargetKind", &normalized.target_kind)?;
        set_or_delete(&item_key, "ContextMenuManagerTargetValue", &normalized.target_value)?;
        set_or_delete(&item_key, "ContextMenuManagerExecutablePath", &normalized.executable_path)?;
        set_or_delete(&item_key, "ContextMenuManagerArguments", &normalized.arguments)?;

        let command = build_command(&normalized, token_for_kind(&normalized.target_kind));
        let (command_key, _) = item_key
            .create_subkey("command")
            .map_err(|error| format!("创建 command 子项失败：{error}"))?;
        set_default_string(&command_key, &command)?;

        notify_shell();
        item_from_key(&classes, &scope, &verb_key)
    }

    pub fn delete_context_item(location: RegistryLocation) -> Result<(), String> {
        if location.hive != "HKCU" {
            return Err("只允许管理 HKCU 当前用户菜单项".to_string());
        }
        ensure_safe_context_key(&location.path)?;
        let relative = strip_classes_prefix(&location.path)?;
        let classes = classes_root_write()?;
        delete_key_if_exists(&classes, relative)?;
        notify_shell();
        Ok(())
    }

    pub fn set_context_item_enabled(location: RegistryLocation, enabled: bool) -> Result<(), String> {
        if location.hive != "HKCU" {
            return Err("只允许管理 HKCU 当前用户菜单项".to_string());
        }
        ensure_safe_context_key(&location.path)?;
        let relative = strip_classes_prefix(&location.path)?;
        let classes = classes_root_write()?;
        let item_key = classes
            .open_subkey_with_flags(relative, KEY_WRITE)
            .map_err(|error| format!("打开菜单项失败：{error}"))?;
        set_flag(&item_key, "LegacyDisable", !enabled)?;
        notify_shell();
        Ok(())
    }

    fn read_scope(
        classes: &RegKey,
        scope: &Scope,
        items: &mut Vec<ContextItem>,
        seen: &mut HashSet<String>,
    ) -> Result<(), String> {
        let Ok(shell_key) = classes.open_subkey_with_flags(&scope.shell_path, KEY_READ) else {
            return Ok(());
        };

        for child in shell_key.enum_keys().filter_map(Result::ok) {
            let item_relative = format!("{}\\{}", scope.shell_path, child);
            let identity = normalize_registry_path(&item_relative);
            if !seen.insert(identity) {
                continue;
            }
            match item_from_key(classes, scope, &child) {
                Ok(item) => items.push(item),
                Err(_) => continue,
            }
        }

        Ok(())
    }

    fn item_from_key(classes: &RegKey, scope: &Scope, verb_key: &str) -> Result<ContextItem, String> {
        let item_relative = format!("{}\\{}", scope.shell_path, verb_key);
        let item_key = classes
            .open_subkey_with_flags(&item_relative, KEY_READ)
            .map_err(|error| format!("读取菜单项失败：{error}"))?;

        let command = classes
            .open_subkey_with_flags(format!("{}\\command", item_relative), KEY_READ)
            .ok()
            .and_then(|key| get_default_string(&key))
            .unwrap_or_default();

        let label = get_default_string(&item_key)
            .or_else(|| read_string(&item_key, "MUIVerb"))
            .unwrap_or_else(|| verb_key.to_string());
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
        let disabled = has_value(&item_key, "LegacyDisable");
        let registry_path = format!("HKCU\\{}\\{}", CLASSES_ROOT, item_relative);

        Ok(ContextItem {
            id: stable_id(&registry_path),
            label,
            target_kind,
            target_value,
            target_label: scope.label.clone(),
            registry_path: registry_path.clone(),
            location: RegistryLocation {
                hive: "HKCU".to_string(),
                path: format!("{}\\{}", CLASSES_ROOT, item_relative),
            },
            verb_key: verb_key.to_string(),
            command,
            executable_path,
            arguments,
            icon,
            position,
            extended,
            disabled,
            managed,
        })
    }

    fn fixed_scopes() -> Vec<Scope> {
        vec![
            Scope {
                kind: "allFiles".to_string(),
                value: String::new(),
                shell_path: "*\\shell".to_string(),
                label: "任意文件".to_string(),
            },
            Scope {
                kind: "allFilesystemObjects".to_string(),
                value: String::new(),
                shell_path: "AllFilesystemObjects\\shell".to_string(),
                label: "文件和文件夹".to_string(),
            },
            Scope {
                kind: "folder".to_string(),
                value: String::new(),
                shell_path: "Directory\\shell".to_string(),
                label: "文件夹".to_string(),
            },
            Scope {
                kind: "folderBackground".to_string(),
                value: String::new(),
                shell_path: "Directory\\Background\\shell".to_string(),
                label: "文件夹空白处".to_string(),
            },
            Scope {
                kind: "desktopBackground".to_string(),
                value: String::new(),
                shell_path: "DesktopBackground\\Shell".to_string(),
                label: "桌面空白处".to_string(),
            },
            Scope {
                kind: "drive".to_string(),
                value: String::new(),
                shell_path: "Drive\\shell".to_string(),
                label: "磁盘".to_string(),
            },
        ]
    }

    fn extension_scopes(classes: &RegKey) -> Result<Vec<Scope>, String> {
        let mut scopes = Vec::new();
        let mut seen = HashSet::new();

        if let Ok(system_file_associations) =
            classes.open_subkey_with_flags("SystemFileAssociations", KEY_READ)
        {
            for extension in system_file_associations.enum_keys().filter_map(Result::ok) {
                if !extension.starts_with('.') {
                    continue;
                }
                let shell_path = format!("SystemFileAssociations\\{}\\shell", extension);
                if classes.open_subkey_with_flags(&shell_path, KEY_READ).is_ok()
                    && seen.insert(normalize_registry_path(&shell_path))
                {
                    scopes.push(extension_scope(&extension, shell_path));
                }
            }
        }

        for extension in classes.enum_keys().filter_map(Result::ok) {
            if !extension.starts_with('.') {
                continue;
            }
            let shell_path = format!("{}\\shell", extension);
            if classes.open_subkey_with_flags(&shell_path, KEY_READ).is_ok()
                && seen.insert(normalize_registry_path(&shell_path))
            {
                scopes.push(extension_scope(&extension, shell_path));
            }
        }

        Ok(scopes)
    }

    fn extension_scope(extension: &str, shell_path: String) -> Scope {
        Scope {
            kind: "extension".to_string(),
            value: extension.to_string(),
            shell_path,
            label: format!("扩展名 {}", extension),
        }
    }

    fn scope_for_input(input: &ContextItemInput) -> Result<Scope, String> {
        match input.target_kind.as_str() {
            "allFiles" => Ok(Scope {
                kind: input.target_kind.clone(),
                value: String::new(),
                shell_path: "*\\shell".to_string(),
                label: "任意文件".to_string(),
            }),
            "allFilesystemObjects" => Ok(Scope {
                kind: input.target_kind.clone(),
                value: String::new(),
                shell_path: "AllFilesystemObjects\\shell".to_string(),
                label: "文件和文件夹".to_string(),
            }),
            "folder" => Ok(Scope {
                kind: input.target_kind.clone(),
                value: String::new(),
                shell_path: "Directory\\shell".to_string(),
                label: "文件夹".to_string(),
            }),
            "folderBackground" => Ok(Scope {
                kind: input.target_kind.clone(),
                value: String::new(),
                shell_path: "Directory\\Background\\shell".to_string(),
                label: "文件夹空白处".to_string(),
            }),
            "desktopBackground" => Ok(Scope {
                kind: input.target_kind.clone(),
                value: String::new(),
                shell_path: "DesktopBackground\\Shell".to_string(),
                label: "桌面空白处".to_string(),
            }),
            "drive" => Ok(Scope {
                kind: input.target_kind.clone(),
                value: String::new(),
                shell_path: "Drive\\shell".to_string(),
                label: "磁盘".to_string(),
            }),
            "extension" => {
                let extension = normalize_extension(&input.target_value)?;
                Ok(Scope {
                    kind: input.target_kind.clone(),
                    value: extension.clone(),
                    shell_path: format!("SystemFileAssociations\\{}\\shell", extension),
                    label: format!("扩展名 {}", extension),
                })
            }
            _ => Err("未知目标范围".to_string()),
        }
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
            "folderBackground" | "desktopBackground" => "%V",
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

    fn classes_root_read() -> Result<RegKey, String> {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(CLASSES_ROOT, KEY_READ)
            .map_err(|error| format!("打开 HKCU\\{CLASSES_ROOT} 失败：{error}"))
    }

    fn classes_root_write() -> Result<RegKey, String> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (classes, _) = hkcu
            .create_subkey(CLASSES_ROOT)
            .map_err(|error| format!("打开 HKCU\\{CLASSES_ROOT} 失败：{error}"))?;
        Ok(classes)
    }

    fn get_default_string(key: &RegKey) -> Option<String> {
        read_string(key, "")
    }

    fn read_string(key: &RegKey, name: &str) -> Option<String> {
        key.get_value::<String, _>(name).ok()
    }

    fn has_value(key: &RegKey, name: &str) -> bool {
        key.get_raw_value(name).is_ok()
    }

    fn set_default_string(key: &RegKey, value: &str) -> Result<(), String> {
        key.set_value("", &value)
            .map_err(|error| format!("写入默认值失败：{error}"))
    }

    fn set_or_delete(key: &RegKey, name: &str, value: &str) -> Result<(), String> {
        if value.is_empty() {
            let _ = key.delete_value(name);
            return Ok(());
        }
        key.set_value(name, &value)
            .map_err(|error| format!("写入 {name} 失败：{error}"))
    }

    fn set_flag(key: &RegKey, name: &str, enabled: bool) -> Result<(), String> {
        if enabled {
            key.set_value(name, &"")
                .map_err(|error| format!("写入 {name} 失败：{error}"))
        } else {
            let _ = key.delete_value(name);
            Ok(())
        }
    }

    fn delete_key_if_exists(classes: &RegKey, relative_path: &str) -> Result<(), String> {
        match classes.delete_subkey_all(relative_path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(format!("删除注册表项失败：{error}")),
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

    fn ensure_safe_context_key(path: &str) -> Result<(), String> {
        let relative = strip_classes_prefix(path)?;
        let lower = normalize_registry_path(relative);
        if !lower.contains("\\shell\\") {
            return Err("只允许操作 shell 菜单项".to_string());
        }
        if lower.ends_with("\\command") {
            return Err("不能直接操作 command 子项".to_string());
        }
        Ok(())
    }

    fn verb_key_from_path(path: &str) -> Option<String> {
        let relative = strip_classes_prefix(path).ok()?;
        relative.rsplit('\\').next().map(ToString::to_string)
    }

    fn normalize_registry_path(path: &str) -> String {
        path.trim_matches('\\').replace('/', "\\").to_ascii_lowercase()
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
    use super::{ContextItem, ContextItemInput, RegistryLocation};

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
}
