# Documentation

This directory contains the project documentation for Context Menu Manager.

## Start Here

- [User Guide](USER_GUIDE.md): how to run the app and manage menu entries.
- [Development Guide](DEVELOPMENT.md): local setup, scripts, and verification.
- [Architecture](ARCHITECTURE.md): how the frontend, Tauri commands, and
  Windows registry layer fit together.
- [Registry Scopes](REGISTRY_SCOPES.md): supported menu sources and target
  scopes.
- [Troubleshooting](TROUBLESHOOTING.md): common setup, runtime, and registry
  issues.

## Documentation Goals

- Keep the root README short and useful.
- Put operational details in topic-specific files.
- Document safety boundaries clearly because this app touches Explorer registry
  state.
- Prefer examples that match Windows Explorer context menu workflows.
