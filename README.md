# Tray Manager

用 Rust + GPUI 编写的 Windows 11 系统托盘图标管理工具，界面仿照 Windows 11 设置（Fluent 风格，跟随系统浅色/深色主题）。

## 功能

- 列出 `HKCU\Control Panel\NotifyIconSettings` 下的全部记录：程序图标、名称、可执行文件路径、当前状态（已显示 / 已隐藏）
- 单行开关：单独显示或隐藏任意托盘图标
- 一键「全部打开」/「全部关闭」
- 批量管理：勾选多行后「打开选中」/「关闭选中」，支持「全选 / 取消全选」与「反选」
- 筛选：全部 / 已显示 / 已隐藏，实时计数
- 「刷新」重新读取注册表
- 「重启资源管理器」：把注册表修改应用到当前桌面（不阻塞界面）

## 原理

Windows 11 24H2 实际按每个图标自身的 `IsPromoted` 决定是否显示：

- `HKCU\Control Panel\NotifyIconSettings\<id>\IsPromoted`：`1` 显示，`0` 隐藏（缺失按隐藏处理）
- `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\EnableAutoTray`：`0` 全部显示，`1` 自动隐藏未固定图标

「全部打开」会写入 `EnableAutoTray=0` 并把所有记录的 `IsPromoted` 设为 `1`；「全部关闭」写入 `EnableAutoTray=1` 并把所有 `IsPromoted` 设为 `0`。修改写入后需要重启资源管理器才会在任务栏托盘生效。

## 构建与运行

要求：Rust（edition 2024，MSVC 工具链），Windows 10/11。

```powershell
cargo build --release
.\target\release\tray_manager.exe
```

`app.manifest` 声明了 Common Controls v6 与 Per-Monitor V2 DPI 感知，`build.rs` 通过链接器直接嵌入清单（无需 `rc.exe`）。程序以当前用户权限运行即可，无需管理员。
