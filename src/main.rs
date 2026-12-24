#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod registry;
mod ui;

use std::rc::Rc;

use gpui::{
    App, AppContext as _, Application, Bounds, QuitMode, SharedString, TitlebarOptions,
    WindowBounds, WindowOptions, px, size,
};
use gpui_platform_windows::WindowsPlatform;

use ui::TrayManagerView;

fn main() {
    let platform = match WindowsPlatform::new(false) {
        Ok(platform) => Rc::new(platform),
        Err(error) => {
            eprintln!("tray_manager: 无法初始化窗口平台: {error}");
            return;
        }
    };

    let app = Application::with_platform(platform).with_quit_mode(QuitMode::LastWindowClosed);
    app.run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(960.), px(700.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(SharedString::from("系统托盘图标管理")),
                appears_transparent: false,
                ..Default::default()
            }),
            focus: true,
            show: true,
            is_resizable: true,
            is_minimizable: true,
            window_min_size: Some(size(px(820.), px(560.))),
            app_id: Some("TrayManager".to_string()),
            ..Default::default()
        };

        let opening = cx.open_window(options, |_window, cx| {
            cx.new(|cx| TrayManagerView::new(cx))
        });
        cx.spawn(async move |cx| {
            if let Err(error) = opening.await {
                eprintln!("tray_manager: 无法打开主窗口: {error:#}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();

        cx.activate(true);
    });
}
