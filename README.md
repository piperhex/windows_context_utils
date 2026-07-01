# Context Menu Manager

Context Menu Manager is a Windows desktop utility for inspecting and managing
Windows Explorer right-click menu entries. It is built with Tauri v2, React,
TypeScript, Ant Design, and Rust.

The app focuses on practical Explorer menu maintenance: finding where entries
come from, disabling noisy items, and creating or editing ordinary per-user
Shell commands without manually editing the registry.

## Features

- Discover Explorer context menu entries from common registry and file-backed
  sources.
- Filter entries by source type, target scope, disabled state, and search text.
- Inspect labels, commands, registry paths, COM GUIDs, backing files, and notes.
- Create and edit ordinary `HKCU\Software\Classes\...\shell` command entries.
- Enable, disable, or delete supported items from the app.
- Preview generated command strings before saving.
- Extract icons from programs, DLLs, ICO files, and file associations when
  possible.

## Supported Sources

- Ordinary Shell menu entries under `HKCU` and `HKLM`
  `Software\Classes\...\shell`
- File extension and file type associations, including
  `SystemFileAssociations`, direct extension keys, `PerceivedType`, and
  `Directory.*` classes
- Shell extension COM handlers, including `ContextMenuHandlers`,
  `DragDropHandlers`, and `Shell Extensions\Blocked`
- `Explorer\CommandStore\shell` submenu commands
- New menu (`ShellNew`)
- Send To menu (`SendTo`)
- Open With menu (`OpenWith`)
- Win+X menu groups and shortcuts

Only ordinary per-user `HKCU` Shell command entries are fully editable in the
form today. System-level, COM, `ShellNew`, `SendTo`, `OpenWith`, and Win+X
entries are primarily discovery and enable/disable targets.

## Requirements

- Windows 10 or Windows 11
- Node.js and npm
- Rust toolchain
- Microsoft C++ Build Tools
- Microsoft Edge WebView2 Runtime

Some system-wide registry changes may require launching the app as
Administrator. Prefer per-user `HKCU` entries when possible.

## Quick Start

```powershell
npm install
npm run tauri:dev
```

For a production bundle:

```powershell
npm run tauri:build
```

Useful scripts:

- `npm run dev` starts the Vite frontend preview.
- `npm run build` type-checks and builds the frontend.
- `npm run tauri:dev` starts the full desktop app.
- `npm run tauri:build` builds the desktop package.

The browser-only Vite preview can render the UI, but it cannot read or write
Explorer context menu data. Use `npm run tauri:dev` for real functionality.

## Project Layout

```text
.
|-- src/                    React frontend
|-- src-tauri/              Tauri and Rust backend
|   |-- src/lib.rs          Tauri commands and Windows registry integration
|   |-- tauri.conf.json     Desktop app configuration
|   `-- capabilities/       Tauri capability configuration
|-- docs/                   Project documentation
|-- package.json            Frontend dependencies and npm scripts
`-- vite.config.ts          Vite configuration
```

## Documentation

- [Documentation Index](docs/README.md)
- [User Guide](docs/USER_GUIDE.md)
- [Development Guide](docs/DEVELOPMENT.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Registry Scopes](docs/REGISTRY_SCOPES.md)
- [Troubleshooting](docs/TROUBLESHOOTING.md)

## Safety Notes

This app can modify Windows registry keys and menu-related files. Before making
large changes, export the relevant registry branches or create a restore point.
Review every command before saving it, especially commands that run scripts or
programs with arguments.

## Status

This project is an early local utility. The current editing path is intentionally
conservative: it writes managed per-user Shell command entries and treats most
system-provided menu items as inspectable or toggleable data.
