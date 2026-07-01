# User Guide

Context Menu Manager helps you inspect, disable, create, edit, and delete
supported Windows Explorer context menu entries.

## Launching the App

Run the full desktop application:

```powershell
npm run tauri:dev
```

The Vite browser preview can show the interface, but registry operations only
work inside the Tauri desktop runtime.

## Main Areas

- The left sidebar filters entries by source type, managed state, and disabled
  state.
- The top toolbar searches entries and filters by target scope.
- The center list shows matching context menu items.
- The right editor shows either an editable Shell command form or a read-only
  details view for system and extension items.

## Finding Entries

Use search to match against labels, menu types, target scopes, commands,
registry paths, executable paths, files, GUIDs, and notes.

Use the target-scope filter to narrow results to areas such as files, folders,
folder background, desktop background, drives, file extensions, libraries, or
special shell objects.

## Creating a Menu Item

1. Click New.
2. Enter the menu label.
3. Choose the target scope.
4. For extension-specific entries, enter the extension such as `.txt`.
5. Choose a program or enter a command path.
6. Set arguments.
7. Optionally set an icon, menu position, Shift-only behavior, or disabled
   state.
8. Review the command preview.
9. Save.

New entries are written under the current user hive:

```text
HKCU\Software\Classes
```

## Argument Tokens

The app accepts these argument placeholders:

| Token | Meaning |
| --- | --- |
| `{target}` | Selected file, folder, or shell target, quoted for command use |
| `{targetRaw}` | Raw target token without extra quotes |
| `{all}` | Windows `%*` token for all selected items |

Most file, folder, and drive scopes use `%1`. Background scopes use `%V`.

Example:

```text
{target}
```

Example for an app that supports all selected paths:

```text
{all}
```

## Editing Entries

Only ordinary per-user Shell command entries are editable in the form. These are
entries under `HKCU\Software\Classes\...\shell` that map to a command.

System-level entries, COM ShellEx handlers, `ShellNew`, `SendTo`, `OpenWith`,
and Win+X entries are usually shown in a details view. Depending on the source
and permissions, some can still be enabled or disabled.

## Enabling and Disabling

The app uses the source-appropriate mechanism when possible:

- Shell entries may use values such as `LegacyDisable` or
  `ProgrammaticAccessOnly`.
- ShellEx handlers may be moved between enabled and disabled handler paths or
  blocked by GUID.
- `ShellNew` and `OpenWith` entries may be moved to disabled registry names.
- Send To and Win+X entries may use file visibility where applicable.

If Explorer does not update immediately, refresh Explorer, sign out and back in,
or restart `explorer.exe`.

## Deleting Entries

Delete is intended for supported removable items, especially per-user managed
Shell entries created by this app. The app avoids deleting arbitrary system menu
state.

Before deleting registry entries, export the relevant branch if you may need to
restore it later.

## Limitations

- The app targets Windows Explorer context menus only.
- Full editing is limited to ordinary per-user Shell command entries.
- Some system-wide changes require Administrator permissions.
- Third-party ShellEx handlers may use custom behavior that cannot be fully
  represented as a simple command.
