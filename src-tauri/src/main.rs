#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

use tauri::Manager;

// Widget oynasi ramkasiz/taskbarsiz bo'lgani uchun uni yopib ilovadan
// chiqishning boshqa yo'li yo'q — shu komanda uning "×" tugmasiga ulanadi.
#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![quit_app])
        .setup(|app| {
            // Widget konfiguratsiyada "visible": false holda yaratiladi — monitor
            // o'lchami oldindan noma'lum bo'lgani uchun joyini shu yerda hisoblab,
            // keyin ko'rsatamiz (aks holda bir lahza noto'g'ri joyda miltillardi).
            if let Some(widget) = app.get_webview_window("widget") {
                if let Ok(Some(monitor)) = widget.primary_monitor() {
                    let screen = monitor.size();
                    let scale = monitor.scale_factor();
                    let margin = (24.0 * scale) as i32;
                    let outer = widget
                        .outer_size()
                        .unwrap_or(tauri::PhysicalSize::new(170, 48));
                    let x = screen.width as i32 - outer.width as i32 - margin;
                    let y = margin;
                    let _ = widget.set_position(tauri::PhysicalPosition::new(x, y));
                }
                let _ = widget.show();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Cyber Clock");
}
