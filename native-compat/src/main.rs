#![windows_subsystem = "windows"]
mod model;
mod paint;
mod storage;
mod ui;
fn main() {
    if let Err(error) = ui::run() {
        native_windows_gui::simple_message("启动失败", &error);
    }
}
