//! Windows 11 设置风格的系统托盘图标管理界面（GPUI）。

use std::collections::HashSet;
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

use gpui::{
    AnyElement, ClickEvent, Context, Div, ElementId, FontWeight, Image, ImageFormat, Render,
    SharedString, Stateful, UniformListScrollHandle, Window, WindowAppearance, div, img,
    prelude::*, px, rgb, rgba, uniform_list,
};

use crate::registry;

const FONT_FAMILY: &str = "Microsoft YaHei UI";
const ROW_HEIGHT: f32 = 62.0;

#[derive(Clone, Copy)]
struct Palette {
    bg: u32,
    card: u32,
    border: u32,
    divider: u32,
    text: u32,
    muted: u32,
    accent: u32,
    accent_hover: u32,
    accent_text: u32,
    accent_soft: u32,
    button_bg: u32,
    button_border: u32,
    button_hover: u32,
    subtle: u32,
    hover: u32,
    toggle_off: u32,
    danger: u32,
    success: u32,
}

const LIGHT: Palette = Palette {
    bg: 0xF3F3F3,
    card: 0xFFFFFF,
    border: 0xE5E5E5,
    divider: 0xEDEDED,
    text: 0x1B1B1B,
    muted: 0x5F5F5F,
    accent: 0x0067C0,
    accent_hover: 0x005A9E,
    accent_text: 0xFFFFFF,
    accent_soft: 0xE5F1FB,
    button_bg: 0xFDFDFD,
    button_border: 0xD6D6D6,
    button_hover: 0xF0F0F0,
    subtle: 0xF0F0F0,
    hover: 0xF7F7F7,
    toggle_off: 0x9E9E9E,
    danger: 0xC42B1C,
    success: 0x0F7B0F,
};

const DARK: Palette = Palette {
    bg: 0x202020,
    card: 0x2B2B2B,
    border: 0x3A3A3A,
    divider: 0x333333,
    text: 0xFFFFFF,
    muted: 0xB3B3B3,
    accent: 0x60CDFF,
    accent_hover: 0x4CC2F1,
    accent_text: 0x000000,
    accent_soft: 0x1F3A4D,
    button_bg: 0x2D2D2D,
    button_border: 0x3F3F3F,
    button_hover: 0x3A3A3A,
    subtle: 0x323232,
    hover: 0x323232,
    toggle_off: 0x9E9E9E,
    danger: 0xFF99A4,
    success: 0x6CCB5F,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Filter {
    All,
    Shown,
    Hidden,
}

#[derive(Clone, Copy)]
enum ButtonKind {
    Primary,
    Secondary,
}

#[derive(Clone, Copy)]
enum NoticeKind {
    Success,
    Error,
}

struct Notice {
    text: String,
    kind: NoticeKind,
}

impl Notice {
    fn success(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            kind: NoticeKind::Success,
        }
    }

    fn error(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            kind: NoticeKind::Error,
        }
    }
}

struct Entry {
    id: String,
    name: String,
    exe_path: String,
    promoted: bool,
    icon: Option<Arc<Image>>,
}

pub struct TrayManagerView {
    entries: Vec<Entry>,
    filter: Filter,
    selected: HashSet<String>,
    enable_auto_tray: Option<u32>,
    scroll: UniformListScrollHandle,
    notice: Option<Notice>,
    load_error: Option<String>,
    dirty: bool,
}

impl TrayManagerView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut view = Self {
            entries: Vec::new(),
            filter: Filter::All,
            selected: HashSet::new(),
            enable_auto_tray: None,
            scroll: UniformListScrollHandle::new(),
            notice: None,
            load_error: None,
            dirty: false,
        };
        view.reload(cx);
        view
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        match registry::read_entries() {
            Ok(raw) => {
                let mut entries: Vec<Entry> = raw
                    .into_iter()
                    .map(|entry| {
                        let name = display_name(&entry.exe_path, &entry.id);
                        let icon = entry
                            .icon_png
                            .map(|bytes| Arc::new(Image::from_bytes(ImageFormat::Png, bytes)));
                        Entry {
                            id: entry.id,
                            name,
                            exe_path: entry.exe_path,
                            promoted: entry.promoted,
                            icon,
                        }
                    })
                    .collect();
                entries.sort_by(|a, b| {
                    a.name
                        .to_lowercase()
                        .cmp(&b.name.to_lowercase())
                        .then_with(|| a.exe_path.to_lowercase().cmp(&b.exe_path.to_lowercase()))
                        .then_with(|| a.id.cmp(&b.id))
                });
                let valid: HashSet<String> = entries.iter().map(|e| e.id.clone()).collect();
                self.selected.retain(|id| valid.contains(id));
                self.entries = entries;
                self.enable_auto_tray = registry::read_enable_auto_tray();
                self.load_error = None;
            }
            Err(error) => {
                self.load_error = Some(error);
                self.entries.clear();
                self.selected.clear();
            }
        }
        cx.notify();
    }

    fn visible_indices(&self) -> Vec<usize> {
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| match self.filter {
                Filter::All => true,
                Filter::Shown => entry.promoted,
                Filter::Hidden => !entry.promoted,
            })
            .map(|(index, _)| index)
            .collect()
    }

    fn refresh(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.reload(cx);
        match self.load_error.clone() {
            Some(error) => self.notice = Some(Notice::error(format!("读取注册表失败：{error}"))),
            None => {
                self.notice = Some(Notice::success(format!(
                    "已重新读取注册表，共 {} 项",
                    self.entries.len()
                )))
            }
        }
        cx.notify();
    }

    fn toggle_selected(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.selected.contains(id) {
            self.selected.remove(id);
        } else {
            self.selected.insert(id.to_string());
        }
        cx.notify();
    }

    fn select_all_visible(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<String> = self
            .visible_indices()
            .into_iter()
            .map(|index| self.entries[index].id.clone())
            .collect();
        if ids.is_empty() {
            return;
        }
        let all_selected = ids.iter().all(|id| self.selected.contains(id));
        if all_selected {
            for id in &ids {
                self.selected.remove(id);
            }
        } else {
            for id in ids {
                self.selected.insert(id);
            }
        }
        cx.notify();
    }

    fn invert_visible(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<String> = self
            .visible_indices()
            .into_iter()
            .map(|index| self.entries[index].id.clone())
            .collect();
        for id in ids {
            if self.selected.contains(&id) {
                self.selected.remove(&id);
            } else {
                self.selected.insert(id);
            }
        }
        cx.notify();
    }

    fn toggle_entry(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(index) = self.entries.iter().position(|entry| entry.id == id) else {
            return;
        };
        let promoted = !self.entries[index].promoted;
        let name = self.entries[index].name.clone();
        match registry::set_promoted(id, promoted) {
            Ok(()) => {
                self.entries[index].promoted = promoted;
                self.dirty = true;
                let state = if promoted { "已显示" } else { "已隐藏" };
                self.notice = Some(Notice::success(format!(
                    "{name}：{state}（重启资源管理器后生效）"
                )));
            }
            Err(error) => {
                self.notice = Some(Notice::error(format!("写入失败：{error}")));
            }
        }
        cx.notify();
    }

    fn set_all(&mut self, show: bool, cx: &mut Context<Self>) {
        let auto_tray = if show { 0 } else { 1 };
        let result = registry::set_enable_auto_tray(auto_tray)
            .and_then(|_| registry::set_all_promoted(show));
        match result {
            Ok(count) => {
                for entry in &mut self.entries {
                    entry.promoted = show;
                }
                self.enable_auto_tray = Some(auto_tray);
                self.dirty = true;
                let action = if show { "打开" } else { "关闭" };
                self.notice = Some(Notice::success(format!(
                    "已全部{action} {count} 项（重启资源管理器后生效）"
                )));
            }
            Err(error) => {
                self.notice = Some(Notice::error(format!("批量写入失败：{error}")));
                self.reload(cx);
            }
        }
        cx.notify();
    }

    fn apply_selected(&mut self, show: bool, cx: &mut Context<Self>) {
        let ids: Vec<String> = self
            .entries
            .iter()
            .filter(|entry| self.selected.contains(&entry.id))
            .map(|entry| entry.id.clone())
            .collect();
        if ids.is_empty() {
            self.notice = Some(Notice::error("请先勾选要操作的图标"));
            cx.notify();
            return;
        }

        let mut ok = 0usize;
        let mut failed: Option<String> = None;
        for id in &ids {
            match registry::set_promoted(id, show) {
                Ok(()) => {
                    ok += 1;
                    if let Some(entry) = self.entries.iter_mut().find(|entry| &entry.id == id) {
                        entry.promoted = show;
                    }
                }
                Err(error) => failed = Some(error),
            }
        }
        if ok > 0 {
            self.dirty = true;
        }
        let action = if show { "打开" } else { "关闭" };
        self.notice = Some(match failed {
            Some(error) => Notice::error(format!("已{action} {ok} 项，部分失败：{error}")),
            None => Notice::success(format!(
                "已{action}选中 {ok} 项（重启资源管理器后生效）"
            )),
        });
        self.selected.clear();
        cx.notify();
    }

    fn restart_explorer(&mut self, cx: &mut Context<Self>) {
        match registry::restart_explorer() {
            Ok(()) => {
                self.dirty = false;
                self.notice = Some(Notice::success("已请求重启资源管理器，更改已生效"));
            }
            Err(error) => {
                self.notice = Some(Notice::error(error));
            }
        }
        cx.notify();
    }

    fn render_row(&mut self, index: usize, cx: &mut Context<Self>, c: Palette) -> AnyElement {
        let Some(entry) = self.entries.get(index) else {
            return div().into_any_element();
        };
        let id = entry.id.clone();
        let name = entry.name.clone();
        let exe_path = entry.exe_path.clone();
        let promoted = entry.promoted;
        let selected = self.selected.contains(&id);
        let icon = entry.icon.clone();

        let checkbox_el = checkbox(format!("check-{id}"), selected, c).on_click(cx.listener({
            let id = id.clone();
            move |this: &mut Self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>| {
                this.toggle_selected(&id, cx);
            }
        }));

        let icon_el: AnyElement = match icon {
            Some(image) => img(image).size(px(28.)).rounded(px(4.)).into_any_element(),
            None => div()
                .size(px(28.))
                .rounded(px(4.))
                .bg(rgb(c.subtle))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(c.muted))
                .child(
                    name.chars()
                        .next()
                        .map(|ch| ch.to_uppercase().to_string())
                        .unwrap_or_default(),
                )
                .into_any_element(),
        };

        let status = div()
            .px(px(8.))
            .py(px(3.))
            .rounded(px(10.))
            .bg(rgb(if promoted { c.accent_soft } else { c.subtle }))
            .text_size(px(11.5))
            .text_color(rgb(if promoted { c.accent } else { c.muted }))
            .child(if promoted { "已显示" } else { "已隐藏" });

        let toggle = div()
            .id(format!("toggle-{id}"))
            .w(px(40.))
            .h(px(20.))
            .px(px(3.))
            .rounded(px(10.))
            .flex()
            .flex_none()
            .items_center()
            .bg(rgb(if promoted { c.accent } else { c.toggle_off }))
            .when(promoted, |el| el.justify_end())
            .when(!promoted, |el| el.justify_start())
            .cursor_pointer()
            .child(div().size(px(14.)).rounded(px(7.)).bg(rgb(0xFFFFFF)))
            .on_click(cx.listener({
                let id = id.clone();
                move |this: &mut Self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>| {
                    this.toggle_entry(&id, cx);
                }
            }));

        let path_text = if exe_path.is_empty() {
            format!("注册表项 {id}")
        } else {
            exe_path
        };

        div()
            .id(format!("row-{id}"))
            .w_full()
            .h(px(ROW_HEIGHT))
            .px(px(16.))
            .flex()
            .items_center()
            .gap(px(12.))
            .border_b_1()
            .border_color(rgb(c.divider))
            .hover(|style| style.bg(rgb(c.hover)))
            .child(checkbox_el)
            .child(div().size(px(28.)).flex_none().flex().items_center().justify_center().child(icon_el))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(
                        div()
                            .text_size(px(13.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(c.text))
                            .truncate()
                            .child(name),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(rgb(c.muted))
                            .truncate()
                            .child(path_text),
                    ),
            )
            .child(
                div()
                    .w(px(64.))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .child(status),
            )
            .child(
                div()
                    .w(px(40.))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .child(toggle),
            )
            .into_any_element()
    }
}

impl Render for TrayManagerView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        let c = if dark { DARK } else { LIGHT };

        let total = self.entries.len();
        let shown = self.entries.iter().filter(|entry| entry.promoted).count();
        let hidden = total - shown;
        let visible_indices = self.visible_indices();
        let visible_len = visible_indices.len();
        let selected_count = self.selected.len();
        let all_visible_selected = visible_len > 0
            && visible_indices
                .iter()
                .all(|&index| self.selected.contains(&self.entries[index].id));

        // ----- Header -----
        let header = div()
            .flex_none()
            .px(px(24.))
            .pt(px(18.))
            .pb(px(12.))
            .flex()
            .items_start()
            .justify_between()
            .gap(px(16.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .min_w(px(0.))
                    .child(
                        div()
                            .text_size(px(26.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("系统托盘图标"),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(rgb(c.muted))
                            .child("管理 Windows 通知区域图标（NotifyIconSettings）。更改实时写入注册表，重启资源管理器后生效。"),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .h(px(28.))
                    .px(px(12.))
                    .rounded(px(14.))
                    .bg(rgb(c.card))
                    .border_1()
                    .border_color(rgb(c.border))
                    .text_size(px(12.))
                    .text_color(rgb(c.muted))
                    .whitespace_nowrap()
                    .child(format!("共 {total} 项 · 显示 {shown} · 隐藏 {hidden}")),
            );

        // ----- Toolbar: batch actions -----
        let mut actions: Vec<AnyElement> = Vec::new();
        actions.push(
            button("btn-show-all", "全部打开", ButtonKind::Primary, c)
                .on_click(cx.listener(
                    |this: &mut Self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>| {
                        this.set_all(true, cx);
                    },
                ))
                .into_any_element(),
        );
        actions.push(
            button("btn-hide-all", "全部关闭", ButtonKind::Secondary, c)
                .on_click(cx.listener(
                    |this: &mut Self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>| {
                        this.set_all(false, cx);
                    },
                ))
                .into_any_element(),
        );
        actions.push(
            div()
                .w(px(1.))
                .h(px(20.))
                .flex_none()
                .bg(rgb(c.border))
                .into_any_element(),
        );

        let batch_show = button(
            "btn-show-selected",
            format!("打开选中 {selected_count}"),
            ButtonKind::Secondary,
            c,
        );
        if selected_count > 0 {
            actions.push(
                batch_show
                    .on_click(cx.listener(
                        |this: &mut Self,
                         _: &ClickEvent,
                         _: &mut Window,
                         cx: &mut Context<Self>| {
                            this.apply_selected(true, cx);
                        },
                    ))
                    .into_any_element(),
            );
        } else {
            actions.push(batch_show.opacity(0.42).into_any_element());
        }

        let batch_hide = button(
            "btn-hide-selected",
            format!("关闭选中 {selected_count}"),
            ButtonKind::Secondary,
            c,
        );
        if selected_count > 0 {
            actions.push(
                batch_hide
                    .on_click(cx.listener(
                        |this: &mut Self,
                         _: &ClickEvent,
                         _: &mut Window,
                         cx: &mut Context<Self>| {
                            this.apply_selected(false, cx);
                        },
                    ))
                    .into_any_element(),
            );
        } else {
            actions.push(batch_hide.opacity(0.42).into_any_element());
        }

        let select_all_label = if all_visible_selected {
            "取消全选"
        } else {
            "全选"
        };
        let select_all_btn = button("btn-select-all", select_all_label, ButtonKind::Secondary, c);
        if visible_len > 0 {
            actions.push(
                select_all_btn
                    .on_click(cx.listener(
                        |this: &mut Self,
                         _: &ClickEvent,
                         _: &mut Window,
                         cx: &mut Context<Self>| {
                            this.select_all_visible(cx);
                        },
                    ))
                    .into_any_element(),
            );
        } else {
            actions.push(select_all_btn.opacity(0.42).into_any_element());
        }

        let invert_btn = button("btn-invert", "反选", ButtonKind::Secondary, c);
        if visible_len > 0 {
            actions.push(
                invert_btn
                    .on_click(cx.listener(
                        |this: &mut Self,
                         _: &ClickEvent,
                         _: &mut Window,
                         cx: &mut Context<Self>| {
                            this.invert_visible(cx);
                        },
                    ))
                    .into_any_element(),
            );
        } else {
            actions.push(invert_btn.opacity(0.42).into_any_element());
        }

        actions.push(div().flex_1().into_any_element());
        actions.push(
            button("btn-refresh", "刷新", ButtonKind::Secondary, c)
                .on_click(cx.listener(Self::refresh))
                .into_any_element(),
        );
        actions.push(
            button(
                "btn-restart-explorer",
                "重启资源管理器",
                ButtonKind::Secondary,
                c,
            )
            .when(self.dirty, |el| {
                el.border_color(rgb(c.accent)).text_color(rgb(c.accent))
            })
            .on_click(cx.listener(
                |this: &mut Self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>| {
                    this.restart_explorer(cx);
                },
            ))
            .into_any_element(),
        );

        // ----- Toolbar: filter chips + status -----
        let mut chips: Vec<AnyElement> = Vec::new();
        for (filter, id, label) in [
            (Filter::All, "filter-all", format!("全部 {total}")),
            (Filter::Shown, "filter-shown", format!("已显示 {shown}")),
            (Filter::Hidden, "filter-hidden", format!("已隐藏 {hidden}")),
        ] {
            let active = self.filter == filter;
            chips.push(
                filter_chip(id, label, active, c)
                    .on_click(cx.listener(
                        move |this: &mut Self,
                              _: &ClickEvent,
                              _: &mut Window,
                              cx: &mut Context<Self>| {
                            this.filter = filter;
                            cx.notify();
                        },
                    ))
                    .into_any_element(),
            );
        }

        let master_text = match self.enable_auto_tray {
            Some(0) => "总开关：全部显示（EnableAutoTray=0）".to_string(),
            Some(1) => "总开关：自动隐藏（EnableAutoTray=1）".to_string(),
            Some(other) => format!("总开关：EnableAutoTray={other}"),
            None => "总开关：未设置".to_string(),
        };

        let status: AnyElement = if let Some(notice) = self.notice.as_ref() {
            let color = match notice.kind {
                NoticeKind::Success => c.success,
                NoticeKind::Error => c.danger,
            };
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap(px(6.))
                .max_w(px(480.))
                .child(div().size(px(6.)).rounded(px(3.)).bg(rgb(color)).flex_none())
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(color))
                        .truncate()
                        .child(notice.text.clone()),
                )
                .into_any_element()
        } else if self.dirty {
            div()
                .flex_none()
                .text_size(px(12.))
                .text_color(rgb(c.accent))
                .child("更改已写入注册表，重启资源管理器后生效")
                .into_any_element()
        } else {
            div()
                .flex_none()
                .text_size(px(12.))
                .text_color(rgb(c.muted))
                .child(master_text)
                .into_any_element()
        };

        let toolbar = div()
            .flex_none()
            .mx(px(24.))
            .mb(px(12.))
            .px(px(14.))
            .py(px(12.))
            .rounded(px(8.))
            .bg(rgb(c.card))
            .border_1()
            .border_color(rgb(c.border))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(div().flex().items_center().gap(px(8.)).children(actions))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(div().flex().items_center().gap(px(4.)).children(chips))
                    .child(div().flex_1())
                    .child(status),
            );

        // ----- List card -----
        let select_all = checkbox("select-all-visible", all_visible_selected, c).on_click(
            cx.listener(
                |this: &mut Self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>| {
                    this.select_all_visible(cx);
                },
            ),
        );

        let list_header = div()
            .flex_none()
            .h(px(40.))
            .px(px(16.))
            .flex()
            .items_center()
            .gap(px(12.))
            .border_b_1()
            .border_color(rgb(c.divider))
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(c.muted))
            .child(select_all)
            .child(div().size(px(28.)).flex_none())
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child("程序 / 注册表路径"),
            )
            .child(
                div()
                    .w(px(64.))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .child("状态"),
            )
            .child(
                div()
                    .w(px(40.))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .child("显示"),
            );

        let body: AnyElement = if let Some(error) = self.load_error.clone() {
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(6.))
                .px(px(24.))
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(c.danger))
                        .child("读取注册表失败"),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(c.muted))
                        .child(error),
                )
                .into_any_element()
        } else if visible_len == 0 {
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(6.))
                .px(px(24.))
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(c.text))
                        .child("没有符合条件的图标"),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(c.muted))
                        .child("切换筛选条件，或点击“刷新”重新读取注册表。"),
                )
                .into_any_element()
        } else {
            let indices = visible_indices;
            let processor = cx.processor(
                move |this: &mut Self,
                      range: Range<usize>,
                      _window: &mut Window,
                      cx: &mut Context<Self>| {
                    range
                        .map(|row| this.render_row(indices[row], cx, c))
                        .collect::<Vec<AnyElement>>()
                },
            );
            div()
                .flex_1()
                .min_h(px(0.))
                .child(
                    uniform_list("tray-rows", visible_len, processor)
                        .track_scroll(&self.scroll)
                        .size_full(),
                )
                .into_any_element()
        };

        let list_card = div()
            .flex_1()
            .min_h(px(0.))
            .mx(px(24.))
            .mb(px(20.))
            .flex()
            .flex_col()
            .rounded(px(8.))
            .bg(rgb(c.card))
            .border_1()
            .border_color(rgb(c.border))
            .overflow_hidden()
            .child(list_header)
            .child(body);

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(c.bg))
            .font_family(FONT_FAMILY)
            .text_color(rgb(c.text))
            .child(header)
            .child(toolbar)
            .child(list_card)
    }
}

fn display_name(exe_path: &str, id: &str) -> String {
    let trimmed = exe_path.trim();
    if trimmed.is_empty() {
        return format!("注册表项 {id}");
    }
    let path = Path::new(trimmed);
    path.file_stem()
        .or_else(|| path.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| trimmed.to_string())
}

fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    kind: ButtonKind,
    c: Palette,
) -> Stateful<Div> {
    let base = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(34.))
        .px(px(12.))
        .rounded(px(6.))
        .border_1()
        .cursor_pointer()
        .text_size(px(12.5))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .child(label.into());

    match kind {
        ButtonKind::Primary => base
            .bg(rgb(c.accent))
            .border_color(rgb(c.accent))
            .text_color(rgb(c.accent_text))
            .hover(|style| {
                style
                    .bg(rgb(c.accent_hover))
                    .border_color(rgb(c.accent_hover))
            }),
        ButtonKind::Secondary => base
            .bg(rgb(c.button_bg))
            .border_color(rgb(c.button_border))
            .text_color(rgb(c.text))
            .hover(|style| style.bg(rgb(c.button_hover))),
    }
}

fn checkbox(id: impl Into<ElementId>, checked: bool, c: Palette) -> Stateful<Div> {
    div()
        .id(id)
        .size(px(18.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .border_1()
        .border_color(rgb(if checked { c.accent } else { c.button_border }))
        .bg(rgb(if checked { c.accent } else { c.card }))
        .cursor_pointer()
        .hover(|style| style.border_color(rgb(c.accent)))
        .when(checked, |el| {
            el.child(
                div()
                    .text_size(px(11.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(c.accent_text))
                    .child("✓"),
            )
        })
}

fn filter_chip(id: &'static str, label: String, active: bool, c: Palette) -> Stateful<Div> {
    let base = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(28.))
        .px(px(12.))
        .rounded(px(14.))
        .border_1()
        .cursor_pointer()
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(label);

    if active {
        base.bg(rgb(c.accent))
            .border_color(rgb(c.accent))
            .text_color(rgb(c.accent_text))
    } else {
        base.bg(rgba(0x00000000))
            .border_color(rgba(0x00000000))
            .text_color(rgb(c.muted))
            .hover(|style| style.bg(rgb(c.button_hover)).text_color(rgb(c.text)))
    }
}
