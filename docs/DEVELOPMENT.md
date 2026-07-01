# Development Guide

## Tech Stack

- Tauri v2 for the desktop runtime
- Rust for Windows registry and Shell integration
- React and TypeScript for the frontend
- Ant Design for UI components
- Vite for frontend development and bundling

## Requirements

- Windows 10 or Windows 11
- Node.js and npm
- Rust toolchain
- Microsoft C++ Build Tools
- Microsoft Edge WebView2 Runtime

## Setup

Install dependencies:

```powershell
npm install
```

Start the full desktop app:

```powershell
npm run tauri:dev
```

Build the frontend:

```powershell
npm run build
```

Build the desktop package:

```powershell
npm run tauri:build
```

## Scripts

| Script | Purpose |
| --- | --- |
| `npm run dev` | Start Vite at `127.0.0.1:1420` |
| `npm run build` | Run TypeScript checks and build the frontend |
| `npm run tauri` | Run the Tauri CLI |
| `npm run tauri:dev` | Start the full Tauri desktop app |
| `npm run tauri:build` | Build the desktop bundle |

## Project Structure

```text
src/
  main.tsx              React app, UI state, Tauri command calls
  styles.css            Application styling

src-tauri/
  src/lib.rs            Tauri commands and platform implementation
  src/main.rs           Tauri binary entry point
  tauri.conf.json       Desktop app configuration
  capabilities/         Tauri capability files
  icons/                App icons
```

## Verification Checklist

For documentation-only changes:

- Check links in `README.md` and `docs/README.md`.
- Confirm command examples match `package.json`.
- Keep docs in English.

For frontend changes:

- Run `npm run build`.
- Verify the UI in `npm run tauri:dev`.
- Check narrow and default window sizes.
- Confirm the browser preview still shows a friendly desktop-runtime message.

For registry/backend changes:

- Test on a non-critical Windows profile or virtual machine.
- Export relevant registry branches before testing destructive operations.
- Verify `HKCU` and `HKLM` behavior separately.
- Test create, edit, disable, re-enable, and delete flows.
- Confirm Explorer picks up changes after refresh or restart.

## Registry Safety Practices

- Prefer `HKCU` writes over `HKLM` writes.
- Keep deletion limited to recognized context-menu keys.
- Never remove a registry tree unless the path has been validated.
- Preserve user-created values that are unrelated to the operation.
- Return clear error messages when permissions are insufficient.

## Dependency Updates

When updating dependencies:

1. Review Tauri, Vite, React, and Ant Design release notes.
2. Run `npm install`.
3. Run `npm run build`.
4. Run `npm run tauri:dev` and verify a basic registry read.
5. Commit `package.json`, `package-lock.json`, and any Rust lockfile changes
   together when applicable.
