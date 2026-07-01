# Troubleshooting

## The App Opens but Cannot Read Menu Items

If you opened the Vite browser preview, the UI can render but registry commands
will not run. Start the Tauri desktop app instead:

```powershell
npm run tauri:dev
```

## The List Is Empty

Check these items:

- Run on Windows. The backend only supports Windows Explorer context menus.
- Start the app through Tauri, not a normal browser tab.
- Confirm the current user profile has Explorer menu entries.
- Try running as Administrator if you need to inspect system-wide `HKLM` data.

## Save Fails with Access Denied

Prefer creating per-user entries under `HKCU`. If you are toggling or inspecting
system-wide `HKLM` entries, launch the app as Administrator.

## A Disabled Item Still Appears in Explorer

Explorer may cache context menu data. Try these in order:

1. Refresh the Explorer window.
2. Close and reopen Explorer windows.
3. Restart `explorer.exe`.
4. Sign out and back in.

Some third-party ShellEx handlers also cache their own state.

## Icons Are Missing

Icon extraction can fail when:

- The file path no longer exists.
- The icon source requires elevated access.
- The source is a COM handler without a simple icon path.
- The icon index or resource format is unsupported.

The frontend will show a fallback icon when extraction fails.

## Build Fails

Check the required toolchain:

- Node.js and npm are installed.
- Rust is installed and available in `PATH`.
- Microsoft C++ Build Tools are installed.
- Microsoft Edge WebView2 Runtime is installed.

Then reinstall dependencies and build again:

```powershell
npm install
npm run build
```

## Tauri Dev Server Port Is Busy

The Vite dev server uses `127.0.0.1:1420`. Stop the process using that port or
change the port in both `package.json` and `src-tauri/tauri.conf.json`.

## Backup and Restore

Before large changes, export relevant registry branches:

```powershell
reg export HKCU\Software\Classes hkcu-classes.reg
```

For system-wide classes, run an elevated terminal:

```powershell
reg export HKLM\Software\Classes hklm-classes.reg
```

Review exported files before restoring them. Importing old registry state can
overwrite newer application registrations.

## Recovering from a Bad Command

If a custom menu command is wrong:

1. Open the app.
2. Search for the menu label or executable path.
3. Disable the entry first.
4. Edit the executable path or arguments.
5. Save and test again.

If the app cannot open, use Registry Editor and inspect the relevant key under
`HKCU\Software\Classes\...\shell`.
