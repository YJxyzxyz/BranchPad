use branchpad_core::DataStore;
use serde::Serialize;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Capability {
    available: bool,
    detail: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DesktopCapabilities {
    global_shortcut: Capability,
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

fn setup_global_shortcut(app: &AppHandle) -> Capability {
    let shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyB);
    match app.global_shortcut().register(shortcut) {
        Ok(()) => Capability {
            available: true,
            detail: "Ctrl+Alt+B；按住 Ctrl+Alt 再按 B 可呼出或隐藏主窗口".to_owned(),
        },
        Err(error) => Capability {
            available: false,
            detail: format!("注册失败：{error}"),
        },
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
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    let expected =
                        Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyB);
                    if shortcut == &expected && event.state() == ShortcutState::Pressed {
                        if let Some(window) = app.get_webview_window("main") {
                            if window.is_visible().unwrap_or(false) {
                                let _ = window.hide();
                            } else {
                                show_main_window(app);
                            }
                        }
                    }
                })
                .build(),
        )
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            let capabilities = DesktopCapabilities {
                global_shortcut: setup_global_shortcut(app.handle()),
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
