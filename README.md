# 右键菜单管理器

一个 Tauri v2 桌面工具，用来管理 Windows 资源管理器右键菜单项。

支持范围：

- 任意文件：`HKCU\Software\Classes\*\shell`
- 所有文件系统对象：`HKCU\Software\Classes\AllFilesystemObjects\shell`
- 文件夹：`HKCU\Software\Classes\Directory\shell`
- 文件夹空白处：`HKCU\Software\Classes\Directory\Background\shell`
- 桌面空白处：`HKCU\Software\Classes\DesktopBackground\Shell`
- 磁盘：`HKCU\Software\Classes\Drive\shell`
- 指定扩展名：`HKCU\Software\Classes\SystemFileAssociations\.ext\shell`

开发运行：

```powershell
npm install
npm run tauri:dev
```

本机需要先安装 Rust、Microsoft C++ Build Tools 和 WebView2 运行时。
