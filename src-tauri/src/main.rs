#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod model;
mod storage;
use model::{Config, Data};
use storage::Store;
use serde_json::{Value, json};
use std::{fs, path::PathBuf, sync::Mutex};
use tauri::State;
type AppState = Mutex<Store>;

#[tauri::command]
fn get_state(store: State<AppState>) -> Result<Data, String> { Ok(store.lock().map_err(|e| e.to_string())?.data.clone()) }
#[tauri::command]
fn import_pool(input: Value) -> Result<Config, String> { model::normalize(input) }
#[tauri::command]
fn save_config(store: State<AppState>, config: Value) -> Result<Data, String> {
    let config = model::normalize(config)?;
    let mut store = store.lock().map_err(|e| e.to_string())?;
    let mut next = store.data.clone(); next.config = config;
    store.commit(next)?; Ok(store.data.clone())
}
#[tauri::command]
fn draw_prizes(store: State<AppState>, count: usize) -> Result<Value, String> {
    let mut store = store.lock().map_err(|e| e.to_string())?;
    let (next, results) = model::scheduled_draw(&store.data, count, store.data.session_draws, |max| {
        use rand::Rng;
        rand::rngs::OsRng.gen_range(0..max)
    })?;
    store.commit(next)?; Ok(json!({ "state": store.data, "results": results }))
}
#[tauri::command]
fn reset_lottery(store: State<AppState>) -> Result<Data, String> {
    let mut store = store.lock().map_err(|e| e.to_string())?;
    let next = model::reset_round(&store.data);
    store.commit(next)?;
    Ok(store.data.clone())
}
#[tauri::command]
fn delete_record(store: State<AppState>, record_id: String) -> Result<Data, String> {
    let mut store = store.lock().map_err(|e| e.to_string())?;
    let mut next = store.data.clone();
    if !next.history.iter().any(|r| r["recordId"] == record_id) { return Err("记录不存在，请重新打开记录页面".into()); }
    next.history.retain(|r| r["recordId"] != record_id); store.commit(next)?; Ok(store.data.clone())
}
#[tauri::command]
fn clear_history(store: State<AppState>) -> Result<Data, String> {
    let mut store = store.lock().map_err(|e| e.to_string())?;
    let mut next = store.data.clone(); next.history.clear(); store.commit(next)?; Ok(store.data.clone())
}
#[tauri::command]
async fn export_pool(input: Value) -> Result<bool, String> {
    let config = model::normalize(input)?;
    let Some(file) = rfd::FileDialog::new().set_title("导出奖池").set_file_name("奖池设置.json").add_filter("奖池 JSON", &["json"]).save_file() else { return Ok(false) };
    let mut value = serde_json::to_value(config).map_err(|e| e.to_string())?;
    value["format"] = "lucky-spin-prize-pool".into(); value["version"] = 1.into();
    fs::write(file, serde_json::to_vec_pretty(&value).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    Ok(true)
}
fn csv_cell(value: &str) -> String {
    let safe = if value.starts_with(['=', '+', '-', '@']) { format!("'{value}") } else { value.to_string() };
    format!("\"{}\"", safe.replace('"', "\"\""))
}
#[tauri::command]
async fn export_history(store: State<'_, AppState>) -> Result<bool, String> {
    let history = store.lock().map_err(|e| e.to_string())?.data.history.clone();
    let Some(file) = rfd::FileDialog::new().set_title("导出抽奖记录").set_file_name("抽奖记录.csv").add_filter("CSV", &["csv"]).save_file() else { return Ok(false) };
    let lines: Vec<String> = history.iter().map(|r| ["time", "name", "rarity"].iter().map(|key| csv_cell(r[key].as_str().unwrap_or(""))).collect::<Vec<_>>().join(",")).collect();
    fs::write(file, format!("\u{feff}时间,奖品,品质\r\n{}", lines.join("\r\n"))).map_err(|e| e.to_string())?; Ok(true)
}
fn main() {
    let result = start();
    if let Err(error) = result {
        rfd::MessageDialog::new().set_title("星曜夺宝无法启动").set_description(format!("{error}\n\n请确认程序所在目录可写，并已安装 Microsoft Edge WebView2 运行时。请保留 data 文件夹以便检查。")).set_level(rfd::MessageLevel::Error).show();
    }
}
fn start() -> Result<(), String> {
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let directory = executable.parent().ok_or("无法确定程序目录")?.join("data");
    let legacy = std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("astral-lucky-spin/lottery.json"));
    let (mut store, migrated) = Store::open(directory.clone(), legacy)?;
    for p in &mut store.data.config.prizes { if p.reset_stock.is_none() { p.reset_stock = Some(p.stock); } }
    store.commit(model::reset_round(&store.data))?;
    if migrated {
        rfd::MessageDialog::new().set_title("旧版数据已迁移").set_description("已将旧版奖池和抽奖记录复制到 EXE 旁的 data 文件夹。旧版数据保留。换电脑时请携带 EXE 和整个 data 文件夹。").show();
    }
    tauri::Builder::default()
        .manage(Mutex::new(store))
        .invoke_handler(tauri::generate_handler![get_state, save_config, draw_prizes, reset_lottery, import_pool, export_pool, delete_record, clear_history, export_history])
        .setup(move |app| {
            tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::App("index.html".into()))
                .title("星曜夺宝 · U 盘便携版").inner_size(1440.0, 940.0).min_inner_size(1060.0, 740.0)
                .data_directory(directory.join(".webview")).disable_drag_drop_handler()
                .on_navigation(|url| matches!(url.scheme(), "tauri" | "http" | "https") && matches!(url.host_str(), Some("tauri.localhost") | Some("localhost")))
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!()).map_err(|e| e.to_string())
}
