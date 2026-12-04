#![windows_subsystem = "windows"]
#[path = "../../src-tauri/src/model.rs"]
mod model;
mod paint;
#[path = "../../src-tauri/src/storage.rs"]
mod storage;
mod ui;
fn main() {
    if let Err(error) = ui::run() {
        native_windows_gui::simple_message("启动失败", &error);
    }
}
