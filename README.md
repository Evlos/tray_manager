<div align="center">

# Tray Manager

**Windows 11 系统托盘图标管理器**

让每一个托盘图标，都恰如其位。

[![CI](https://github.com/Evlos/tray_manager/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Evlos/tray_manager/actions/workflows/ci.yml)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%7C%2011-0078D4?logo=windows&logoColor=white)](#)
[![Rust](https://img.shields.io/badge/Rust-2024%20Edition-000000?logo=rust&logoColor=white)](#)
[![GPUI](https://img.shields.io/badge/UI-GPUI%200.3-0067C0)](#)

`Rust` · `GPUI` · `Direct3D 11` · `Fluent Design` · `单文件 · 免安装`

</div>

![Tray Manager 界面预览](docs/screenshot.png)

## 概览

Windows 的通知区域承载着后台应用的运行状态：通信、下载、同步、输入法、安全防护……当图标越积越多，真正重要的信息反而被折叠进隐藏面板之中。

**Tray Manager** 为此而生。它以 Rust 与 GPUI 原生构建，用 Windows 11 的 Fluent 视觉语言重新整理了托盘图标的可见性管理：所有图标一目了然，显示与隐藏一键掌控，批量操作行云流水。没有 Electron，没有 WebView，没有后台常驻服务——只有一枚轻量、迅捷、纯粹的原生桌面应用。

## 核心特性

| 特性 | 说明 |
| --- | --- |
| **全量视图** | 图标、程序名、路径与当前状态一览无余，告别盲盒式的隐藏面板。 |
| **单行开关** | 每行独立开关，精确控制任意一个托盘图标。 |
| **一键全局** | 「全部打开」「全部关闭」瞬间完成全局切换。 |
| **批量管理** | 行内勾选 + 打开选中 / 关闭选中，支持全选、取消全选与反选。 |
| **即时筛选** | 全部 / 已显示 / 已隐藏 三种视图，实时计数，定位毫不费力。 |
| **原生质感** | GPUI + Direct3D 11 硬件加速渲染，自动跟随系统浅色 / 深色主题。 |
| **一键生效** | 内置「重启资源管理器」，修改即刻呈现在任务栏，无需注销或重启系统。 |
| **轻量纯粹** | 单一可执行文件，免安装、无服务、无驱动、无需管理员权限。 |

## 操作指南

| 操作 | 效果 |
| --- | --- |
| 点击行内开关 | 显示 / 隐藏该托盘图标 |
| 全部打开 / 全部关闭 | 批量显示或隐藏全部图标 |
| 勾选行首复选框 | 选中需要批量处理的图标 |
| 打开选中 / 关闭选中 | 对已勾选的图标执行批量操作 |
| 全选 / 取消全选 / 反选 | 快速调整选择范围 |
| 全部 / 已显示 / 已隐藏 | 按状态筛选列表 |
| 刷新 | 重新读取当前图标列表 |
| 重启资源管理器 | 应用更改，立即刷新任务栏托盘区域 |

> 提示：修改会在点击「重启资源管理器」后于任务栏生效；之后也可通过系统自身的操作刷新托盘。

## 快速开始

### 直接运行

1. 打开 [Actions](https://github.com/Evlos/tray_manager/actions) 下载最新构建产物（`tray_manager-windows-x64` 或 `tray_manager-windows-arm64` 压缩包）
2. 解压得到 `tray_manager.exe`，双击运行

无需安装、无需管理员权限；关闭窗口即完全退出。

### 从源码构建

环境要求：

- Windows 10 / 11
- Rust（stable，支持 2024 edition）
- MSVC Build Tools（Visual Studio 2022 或 Build Tools）

```powershell
git clone https://github.com/Evlos/tray_manager.git
cd tray_manager
cargo build --release --locked
.\target\release\tray_manager.exe
```

## 技术栈

| 层 | 选型 |
| --- | --- |
| 语言 | Rust 2024 Edition |
| 界面框架 | GPUI 0.3（Zed 出品的 GPU 加速 UI 框架） |
| 渲染后端 | Direct3D 11 |
| 平台集成 | Win32 原生 API，Per-Monitor V2 DPI 感知 |
| 分发形态 | 单文件可执行程序，静态 CRT，无外部运行时依赖 |

## 持续集成

每次推送与拉取请求都会触发 GitHub Actions 构建：

- `Windows x64` → `tray_manager-windows-x64`
- `Windows ARM64` → `tray_manager-windows-arm64`

构建产物以 Artifact 形式上传，可在 Actions 页面直接下载。项目仅面向 Windows，未提供 Linux / macOS 构建。

## 设计边界

- 仅作用于当前用户，无需管理员权限
- 不安装任何后台服务、驱动或计划任务
- 不修改系统文件，不收集、不上传任何数据
- 关闭窗口即退出，不驻留后台

---

<div align="center">

**Tray Manager** — 把任务栏的秩序，交还给你。

</div>
