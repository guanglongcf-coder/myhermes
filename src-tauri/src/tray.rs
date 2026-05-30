use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Manager, Emitter,
};

pub fn setup_tray(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let show = MenuItem::with_id(app, "show", "显示窗口", true, None::<&str>)?;
    let start = MenuItem::with_id(app, "start_gateway", "启动 Gateway", true, None::<&str>)?;
    let stop = MenuItem::with_id(app, "stop_gateway", "停止 Gateway", true, None::<&str>)?;
    let separator = tauri::menu::PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "退出 MyHermes", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&show, &start, &stop, &separator, &quit])?;

    let app_handle = app.clone();
    let _tray = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("MyHermes")
        .on_menu_event(move |app, event| {
            match event.id().as_ref() {
                "show" => {
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
                "start_gateway" => {
                    let _ = app_handle.emit("menu-start-gateway", true);
                }
                "stop_gateway" => {
                    let _ = app_handle.emit("menu-stop-gateway", true);
                }
                "quit" => {
                    app.exit(0);
                }
                _ => {}
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let tauri::tray::TrayIconEvent::Click { .. } = event {
                if let Some(window) = tray.app_handle().get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        })
        .build(app)?;

    Ok(())
}
