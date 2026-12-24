//! Windows 托盘图标显示状态（HKCU\Control Panel\NotifyIconSettings）读写。

use std::os::windows::process::CommandExt;
use std::process::Command;

use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::{ERROR_MORE_DATA, ERROR_NO_MORE_ITEMS, ERROR_SUCCESS};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_BINARY, REG_DWORD, REG_SAM_FLAGS,
    REG_VALUE_TYPE, RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};

const NOTIFY_ICON_SETTINGS: &str = r"Control Panel\NotifyIconSettings";
const EXPLORER_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer";

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct RawEntry {
    pub id: String,
    pub exe_path: String,
    pub promoted: bool,
    pub icon_png: Option<Vec<u8>>,
}

struct Key(HKEY);

impl Drop for Key {
    fn drop(&mut self) {
        // SAFETY: `self.0` was opened successfully by this module and is closed once.
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn open_key(parent: HKEY, subkey: &str, access: REG_SAM_FLAGS) -> Result<Key, String> {
    let subkey_w = wide(subkey);
    let mut key = HKEY::default();
    // SAFETY: pointers are valid for the duration of the call; `key` is a valid out-parameter.
    let status = unsafe {
        RegOpenKeyExW(
            parent,
            PCWSTR(subkey_w.as_ptr()),
            None,
            access,
            &mut key,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(format!(
            "无法打开注册表项 HKCU\\{subkey}（错误码 {}）",
            status.0
        ));
    }
    Ok(Key(key))
}

/// Reads a registry value's type and raw bytes with the two-call size pattern.
fn query_raw(key: HKEY, name: &str) -> Option<(REG_VALUE_TYPE, Vec<u8>)> {
    let name_w = wide(name);
    let mut kind = REG_VALUE_TYPE::default();
    let mut size = 0u32;
    // SAFETY: the value name is NUL-terminated; all out-parameters are valid.
    let status = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(name_w.as_ptr()),
            None,
            Some(&mut kind),
            None,
            Some(&mut size),
        )
    };
    if status != ERROR_SUCCESS || size == 0 {
        return None;
    }

    let mut buffer = vec![0u8; size as usize];
    let mut actual = size;
    // SAFETY: `buffer` has `size` writable bytes and lives through the call.
    let status = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(name_w.as_ptr()),
            None,
            Some(&mut kind),
            Some(buffer.as_mut_ptr()),
            Some(&mut actual),
        )
    };
    if status != ERROR_SUCCESS {
        return None;
    }
    buffer.truncate(actual as usize);
    Some((kind, buffer))
}

fn query_string(key: HKEY, name: &str) -> Option<String> {
    let (_, bytes) = query_raw(key, name)?;
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .take_while(|&unit| unit != 0)
        .collect();
    if units.is_empty() {
        return None;
    }
    Some(String::from_utf16_lossy(&units))
}

fn query_dword(key: HKEY, name: &str) -> Option<u32> {
    let (kind, bytes) = query_raw(key, name)?;
    if kind != REG_DWORD || bytes.len() < 4 {
        return None;
    }
    Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn query_binary(key: HKEY, name: &str) -> Option<Vec<u8>> {
    let (kind, bytes) = query_raw(key, name)?;
    (kind == REG_BINARY && bytes.len() >= 8).then_some(bytes)
}

fn write_dword(key: HKEY, name: &str, value: u32) -> Result<(), String> {
    let name_w = wide(name);
    let bytes = value.to_le_bytes();
    // SAFETY: `key` is open for writing; `name_w` and `bytes` outlive the call.
    let status = unsafe {
        RegSetValueExW(
            key,
            PCWSTR(name_w.as_ptr()),
            None,
            REG_DWORD,
            Some(bytes.as_slice()),
        )
    };
    if status != ERROR_SUCCESS {
        return Err(format!("写入注册表值 {name} 失败（错误码 {}）", status.0));
    }
    Ok(())
}

fn enum_subkeys(root: HKEY) -> Result<Vec<String>, String> {
    let mut ids = Vec::new();
    let mut index = 0u32;
    loop {
        let mut name = [0u16; 512];
        let mut length = name.len() as u32;
        // SAFETY: `name` is a writable buffer; `length` is its length in UTF-16 units.
        let status = unsafe {
            RegEnumKeyExW(
                root,
                index,
                Some(PWSTR(name.as_mut_ptr())),
                &mut length,
                None,
                None,
                None,
                None,
            )
        };
        if status == ERROR_NO_MORE_ITEMS {
            break;
        }
        if status == ERROR_MORE_DATA {
            return Err("注册表子键名称过长，无法枚举".to_string());
        }
        if status != ERROR_SUCCESS {
            return Err(format!("枚举 NotifyIconSettings 子键失败（错误码 {}）", status.0));
        }
        ids.push(String::from_utf16_lossy(&name[..length as usize]));
        index += 1;
    }
    Ok(ids)
}

/// 读取全部 NotifyIconSettings 记录。
pub fn read_entries() -> Result<Vec<RawEntry>, String> {
    let root = open_key(HKEY_CURRENT_USER, NOTIFY_ICON_SETTINGS, KEY_READ)?;
    let ids = enum_subkeys(root.0)?;
    let mut entries = Vec::with_capacity(ids.len());

    for id in ids {
        let Ok(key) = open_key(root.0, &id, KEY_READ) else {
            continue;
        };
        let exe_path = query_string(key.0, "ExecutablePath").unwrap_or_default();
        let promoted = query_dword(key.0, "IsPromoted").is_some_and(|value| value != 0);
        let icon_png = query_binary(key.0, "IconSnapshot")
            .filter(|bytes| bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
        entries.push(RawEntry {
            id,
            exe_path,
            promoted,
            icon_png,
        });
    }
    Ok(entries)
}

/// 读取总开关 EnableAutoTray：0 = 显示所有图标，1 = 自动隐藏未固定图标。
pub fn read_enable_auto_tray() -> Option<u32> {
    let key = open_key(HKEY_CURRENT_USER, EXPLORER_KEY, KEY_READ).ok()?;
    query_dword(key.0, "EnableAutoTray")
}

pub fn set_enable_auto_tray(value: u32) -> Result<(), String> {
    let key = open_key(HKEY_CURRENT_USER, EXPLORER_KEY, KEY_SET_VALUE)?;
    write_dword(key.0, "EnableAutoTray", value)
}

/// 设置单个图标的 IsPromoted 值。
pub fn set_promoted(id: &str, promoted: bool) -> Result<(), String> {
    let root = open_key(HKEY_CURRENT_USER, NOTIFY_ICON_SETTINGS, KEY_READ)?;
    let key = open_key(root.0, id, KEY_SET_VALUE)?;
    write_dword(key.0, "IsPromoted", u32::from(promoted))
}

/// 批量设置所有记录的 IsPromoted 值，返回修改的记录数。
pub fn set_all_promoted(promoted: bool) -> Result<usize, String> {
    let root = open_key(HKEY_CURRENT_USER, NOTIFY_ICON_SETTINGS, KEY_READ)?;
    let ids = enum_subkeys(root.0)?;
    let mut count = 0usize;
    for id in ids {
        let key = open_key(root.0, &id, KEY_SET_VALUE)?;
        write_dword(key.0, "IsPromoted", u32::from(promoted))?;
        count += 1;
    }
    Ok(count)
}

/// 以隐藏窗口的方式异步重启 explorer.exe（先结束，等 Winlogon/脚本拉起）。
pub fn restart_explorer() -> Result<(), String> {
    let script = concat!(
        "Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue; ",
        "Start-Sleep -Milliseconds 1200; ",
        "if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process explorer.exe }"
    );
    Command::new("powershell.exe")
        .args(["-NoProfile", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("无法启动资源管理器重启：{error}"))
}
