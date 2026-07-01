# Architecture

Context Menu Manager has a React frontend and a Rust backend connected through
Tauri commands.

```text
React UI
  |
  | invoke(...)
  v
Tauri command handlers
  |
  v
Windows platform layer
  |
  v
Registry, Shell files, COM metadata, icon extraction
```

## Frontend

The frontend lives in `src/main.tsx`.

Main responsibilities:

- Render filters, search, item list, details, and editor views.
- Keep local form state for Shell command entries.
- Call Tauri commands with `invoke`.
- Show runtime messages when the app is opened in a normal browser.
- Convert form values into a local command preview.

The frontend models these core shapes:

- `ContextItem`: one discovered menu entry or related menu source.
- `ContextItemInput`: editable form data for a Shell command entry.
- `RegistryLocation`: hive and path used by backend operations.

## Tauri Commands

The Rust backend exposes these commands:

| Command | Purpose |
| --- | --- |
| `list_context_items` | Discover supported menu entries and return normalized items |
| `save_context_item` | Create or update an editable per-user Shell command entry |
| `delete_context_item` | Delete or remove a supported entry |
| `set_context_item_enabled` | Enable or disable a supported entry |

## Windows Platform Layer

The Windows implementation lives in `src-tauri/src/lib.rs` under the
`target_os = "windows"` module.

Discovery is intentionally broad. The backend reads:

- Fixed Shell scopes such as files, folders, folder background, desktop
  background, drives, libraries, shortcuts, executables, and unknown types.
- Extension-driven scopes from file associations.
- ShellEx handler collections.
- ShellNew entries.
- OpenWith command entries.
- Explorer CommandStore entries.
- SendTo folder entries.
- Win+X shortcuts.
- Blocked Shell extension GUIDs.

Each source is converted into a normalized `ContextItem` so the frontend can
render one list.

## Save Flow

Saving is conservative:

1. Normalize the form input.
2. Resolve the target Shell scope.
3. Build or reuse a stable verb key.
4. Write under `HKCU\Software\Classes`.
5. Store both standard Shell values and app metadata.
6. Write the `command` subkey.
7. Notify Explorer of association changes.
8. Return the saved item.

App metadata values make later edits safer because the app can reconstruct the
original form fields instead of relying only on command parsing.

## Enable and Disable Flow

Different sources use different mechanisms:

- Shell command entries use Shell-recognized disable values.
- ShellEx handlers can be toggled by enabled or disabled registry path names.
- Blocked COM handlers use the Shell Extensions blocked list.
- File-backed menu entries can be toggled with hidden file attributes.

The app then calls the Shell notification API so Explorer can refresh
association data.

## Icons

The backend attempts to attach icon data URLs for discovered items. Icon sources
can include explicit `Icon` values, executable files, DLLs, ICO files, and Shell
file association metadata.

If no icon can be extracted, the frontend renders a source-appropriate fallback
icon.

## Non-Windows Behavior

The non-Windows platform module returns clear unsupported-platform errors. The
project is currently designed for Windows Explorer only.
