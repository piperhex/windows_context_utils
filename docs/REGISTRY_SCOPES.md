# Registry Scopes

This document summarizes the menu sources and target scopes handled by Context
Menu Manager.

## Source Types

| Source | Typical location | Discover | Edit | Toggle | Delete | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| Shell commands | `HKCU/HKLM\Software\Classes\...\shell` | Yes | HKCU only | Yes | HKCU only | Main editable source |
| ShellEx handlers | `...\ShellEx\ContextMenuHandlers` | Yes | No | Yes | Limited | COM-backed handlers |
| Drag/drop handlers | `...\ShellEx\DragDropHandlers` | Yes | No | Yes | Limited | COM-backed handlers |
| Blocked ShellEx GUIDs | `...\Shell Extensions\Blocked` | Yes | No | Yes | Yes | GUID-based blocking |
| CommandStore | `...\Explorer\CommandStore\shell` | Yes | No | No | No | Often used by submenus |
| ShellNew | `...\ShellNew` | Yes | No | Yes | Limited | New menu entries |
| SendTo | User SendTo folder | Yes | No | Yes | Limited | File-backed shortcuts |
| OpenWith | `...\Applications\...\shell\...\command` | Yes | No | Yes | Limited | Open With commands |
| Win+X | User Win+X folders | Yes | No | Yes | Limited | File-backed shortcuts |

Actual write support depends on permissions. `HKLM` operations commonly require
Administrator privileges.

## Editable Target Scopes

The app can create ordinary Shell command entries for these target kinds:

| Target kind | Registry class | Target token | Use case |
| --- | --- | --- | --- |
| `allFiles` | `*` | `%1` | Any file |
| `extension` | Direct extension key such as `.txt` | `%1` | One file extension |
| `folderClass` | `Folder` | `%1` | File system folders and shell folders |
| `folder` | `Directory` | `%1` | File system directories |
| `folderBackground` | `Directory\Background` | `%V` | Empty space inside a folder |
| `desktopBackground` | `DesktopBackground` | `%V` | Empty desktop area |
| `drive` | `Drive` | `%1` | Drives |
| `allFilesystemObjects` | `AllFilesystemObjects` | `%1` | Files and folders |
| `computer` | `Computer` | `%1` | This PC |
| `recycleBin` | Recycle Bin CLSID | `%1` | Recycle Bin |
| `library` | `LibraryFolder` | `%1` | Libraries |
| `libraryBackground` | `LibraryFolder\Background` | `%V` | Empty space inside a library |
| `userLibraryFolder` | `UserLibraryFolder` | `%1` | User libraries |
| `lnkFile` | `lnkfile` | `%1` | Shortcuts |
| `uwpShortcut` | `AppX*` shortcut class | `%1` | UWP shortcuts |
| `exeFile` | `exefile` | `%1` | Executables |
| `unknownType` | `Unknown` | `%1` | Unknown file types |

## Stored Values for Managed Shell Entries

For entries created or edited by the app, the backend writes standard Shell
values plus app metadata.

Common Shell values:

| Value | Purpose |
| --- | --- |
| Default value | Menu label |
| `MUIVerb` | Display label |
| `Icon` | Icon source |
| `Position` | Optional `Top` or `Bottom` placement |
| `Extended` | Show only when Shift is held |
| `LegacyDisable` | Disable menu item |
| `ProgrammaticAccessOnly` | Hide from normal context menu use |

App metadata values:

| Value | Purpose |
| --- | --- |
| `ManagedBy` | Marks entries managed by this app |
| `ContextMenuManagerId` | Stable app-generated verb identifier |
| `ContextMenuManagerTargetKind` | Original target kind |
| `ContextMenuManagerTargetValue` | Original extension or target value |
| `ContextMenuManagerExecutablePath` | Original executable path |
| `ContextMenuManagerArguments` | Original argument template |

The command itself is stored under the `command` subkey default value.

## Example Managed Entry

```text
HKCU\Software\Classes\*\shell\cmgr_open_with_tool_0123456789abcdef
  (Default) = Open with Tool
  MUIVerb = Open with Tool
  Icon = C:\Tools\tool.exe
  ManagedBy = ContextMenuManager
  ContextMenuManagerTargetKind = allFiles
  ContextMenuManagerExecutablePath = C:\Tools\tool.exe
  ContextMenuManagerArguments = {target}

HKCU\Software\Classes\*\shell\cmgr_open_with_tool_0123456789abcdef\command
  (Default) = "C:\Tools\tool.exe" "%1"
```
