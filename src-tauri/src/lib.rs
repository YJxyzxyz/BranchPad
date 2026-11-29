use branchpad_core::DataStore;
use serde::Serialize;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager};

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Capability {
    available: bool,
    detail: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopCapabilities {
    tray: Capability,
    app_data_dir: String,
    fallback: String,
}

#[tauri::command]
fn desktop_capabilities(state: tauri::State<'_, DesktopCapabilities>) -> DesktopCapabilities {
    state.inner().clone()
}

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn setup_tray(app: &AppHandle) -> Capability {
    let result = (|| -> tauri::Result<()> {
        let show = MenuItem::with_id(app, "show", "打开 BranchPad", true, None::<&str>)?;
        let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
        let menu = Menu::with_items(app, &[&show, &quit])?;
        let mut builder = TrayIconBuilder::with_id("main")
            .menu(&menu)
            .tooltip("BranchPad")
            .show_menu_on_left_click(false)
            .on_menu_event(|app, event| match event.id.as_ref() {
                "show" => show_main_window(app),
                "quit" => app.exit(0),
                _ => {}
            });
        if let Some(icon) = app.default_window_icon() {
            builder = builder.icon(icon.clone());
        }
        let _tray = builder.build(app)?;
        Ok(())
    })();

    match result {
        Ok(()) => Capability {
            available: true,
            detail: "托盘菜单提供“打开 BranchPad”和“退出”".to_owned(),
        },
        Err(error) => Capability {
            available: false,
            detail: format!("创建失败：{error}"),
        },
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            let capabilities = DesktopCapabilities {
                tray: setup_tray(app.handle()),
                app_data_dir: app_data_dir.display().to_string(),
                fallback: "使用应用启动器或再次启动 BranchPad 打开主窗口；窗口不强制最小化到托盘"
                    .to_owned(),
            };
            app.manage(capabilities);
            app.manage(DataStore::new(app_data_dir));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![desktop_capabilities])
        .run(tauri::generate_context!())
        .expect("error while running BranchPad");
}
