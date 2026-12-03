use crate::model::{self, Data};
use fs2::FileExt;
use std::{fs::{self, File, OpenOptions}, io::Write, path::{Path, PathBuf}};

pub struct Store { pub data: Data, pub directory: PathBuf, _lock: File }
fn read(path: &Path) -> Result<Data, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("读取 {} 失败：{e}", path.display()))?;
    let value: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| format!("数据文件格式错误：{e}"))?;
    let mut data: Data = serde_json::from_value(value.clone()).map_err(|e| format!("数据内容无效：{e}"))?;
    model::validate(&data.config)?;
    if value.get("totalDraws").is_none() { data.total_draws = data.history.len() as u64; }
    Ok(data)
}
impl Store {
    pub fn open(directory: PathBuf, legacy: Option<PathBuf>) -> Result<(Self, bool), String> {
        fs::create_dir_all(&directory).map_err(|e| format!("无法创建 {}，请检查 U 盘是否可写：{e}", directory.display()))?;
        let lock = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(directory.join(".lock")).map_err(|e| format!("无法写入数据目录：{e}"))?;
        lock.try_lock_exclusive().map_err(|_| "这份奖池已在另一个程序窗口中打开，请先关闭该窗口。".to_string())?;
        let file = directory.join("lottery.json");
        let legacy = legacy.filter(|p| p.is_file());
        let migrated = !file.exists() && legacy.is_some();
        let data = if file.exists() { read(&file)? } else if let Some(old) = legacy { read(&old)? } else { model::defaults() };
        let mut store = Self { data, directory, _lock: lock };
        // 通过临时文件提交，保存失败时保留上一次有效状态。
        store.commit(store.data.clone())?;
        Ok((store, migrated))
    }
    pub fn commit(&mut self, next: Data) -> Result<(), String> {
        let mut temporary = tempfile::NamedTempFile::new_in(&self.directory).map_err(|e| format!("无法保存，请检查 U 盘连接、空间和写入权限：{e}"))?;
        serde_json::to_writer_pretty(&mut temporary, &next).map_err(|e| e.to_string())?;
        temporary.flush().map_err(|e| e.to_string())?;
        temporary.as_file().sync_all().map_err(|e| e.to_string())?;
        temporary.persist(self.directory.join("lottery.json")).map_err(|e| format!("保存失败，原数据未修改：{e}"))?;
        self.data = next; Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn migration_lock_and_move() {
        let temp = tempfile::tempdir().unwrap();
        let old = temp.path().join("old.json");
        let mut initial = model::defaults(); initial.config.title = "旧版活动".into();
        fs::write(&old, serde_json::to_vec(&initial).unwrap()).unwrap();
        let first = temp.path().join("A");
        let (mut store, migrated) = Store::open(first.clone(), Some(old.clone())).unwrap();
        assert!(migrated); assert_eq!(store.data, initial);
        assert!(Store::open(first.clone(), None).is_err());
        let (next, _) = model::draw(&store.data, 5, |_| 0).unwrap(); store.commit(next.clone()).unwrap(); drop(store);
        let second = temp.path().join("B"); fs::create_dir(&second).unwrap();
        fs::copy(first.join("lottery.json"), second.join("lottery.json")).unwrap();
        let (store, migrated) = Store::open(second, Some(old.clone())).unwrap();
        assert!(!migrated); assert_eq!(store.data, next); assert_eq!(read(&old).unwrap(), initial);
    }
    #[test] fn invalid_data_is_not_overwritten() {
        let temp = tempfile::tempdir().unwrap(); let file = temp.path().join("lottery.json");
        fs::write(&file, "invalid").unwrap();
        assert!(Store::open(temp.path().into(), None).is_err());
        assert_eq!(fs::read_to_string(file).unwrap(), "invalid");
    }
}
