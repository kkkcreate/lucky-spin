use serde::{Deserialize, Serialize};
use serde_json::Value;
use rand::Rng;
use std::collections::HashSet;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Prize {
    #[serde(default = "new_id")]
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub detail: String,
    #[serde(default = "rare")]
    pub rarity: String,
    pub weight: u32,
    pub stock: i64,
    #[serde(default)]
    pub image: String,
    #[serde(default = "gift")]
    pub icon: String,
}
fn new_id() -> String { uuid::Uuid::new_v4().to_string() }
fn rare() -> String { "rare".into() }
fn gift() -> String { "gift".into() }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Config { pub title: String, pub prizes: Vec<Prize> }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Data {
    pub version: u32,
    #[serde(flatten)]
    pub config: Config,
    pub history: Vec<Value>,
    #[serde(default)]
    pub total_draws: u64,
}
pub fn defaults() -> Data { serde_json::from_str(include_str!("../defaults.json")).expect("内置奖池格式错误") }
pub fn validate(config: &Config) -> Result<(), String> {
    if config.title.trim().is_empty() || config.title.chars().count() > 20 { return Err("活动名称须为 1–20 个字符".into()); }
    if config.prizes.len() > 30 { return Err("最多设置 30 个奖品".into()); }
    let mut ids = HashSet::new();
    for p in &config.prizes {
        if p.id.is_empty() || !ids.insert(&p.id) { return Err("奖品编号重复或无效".into()); }
        if p.name.trim().is_empty() || p.name.chars().count() > 30 { return Err("奖品名称须为 1–30 个字符".into()); }
        if p.weight > 100000 || p.stock < -1 || p.stock > 1000000 { return Err("权重或库存超出范围".into()); }
        if p.detail.chars().count() > 80 { return Err("描述不能超过 80 字".into()); }
        if !["legendary", "epic", "rare", "normal"].contains(&p.rarity.as_str()) { return Err("奖品品质无效".into()); }
        if !p.image.is_empty() {
            let valid = ["data:image/png;base64,", "data:image/jpeg;base64,", "data:image/webp;base64,"].iter().any(|prefix| p.image.strip_prefix(prefix).is_some_and(|body| !body.is_empty() && body.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b))));
            if !valid || p.image.len() > 2800000 { return Err("图片格式或大小无效".into()); }
        }
    }
    Ok(())
}
pub fn normalize(input: Value) -> Result<Config, String> {
    if input.get("format").is_some_and(|v| v != "lucky-spin-prize-pool") { return Err("不支持此奖池格式".into()); }
    if input.get("version").is_some_and(|v| v != 1) { return Err("不支持此奖池版本".into()); }
    let mut config: Config = serde_json::from_value(input).map_err(|e| format!("奖池格式错误：{e}"))?;
    validate(&config)?;
    config.title = config.title.trim().into();
    for p in &mut config.prizes { if !["crown", "crystal", "gift", "coin", "star", "feather"].contains(&p.icon.as_str()) { p.icon = gift(); } }
    Ok(config)
}
pub fn draw(data: &Data, count: usize, mut random: impl FnMut(u32) -> u32) -> Result<(Data, Vec<Value>), String> {
    if count != 1 && count != 5 { return Err("仅支持单抽或五连抽".into()); }
    if data.config.prizes.is_empty() { return Err("奖池为空，请先添加奖品".into()); }
    let mut next = data.clone(); let mut results = Vec::new();
    for _ in 0..count {
        let total: u32 = next.config.prizes.iter().filter(|p| p.stock != 0).map(|p| p.weight).sum();
        if total == 0 { return Err("可抽奖品库存不足，请添加奖品或补充库存".into()); }
        let mut ticket = random(total);
        for p in &mut next.config.prizes {
            if p.stock == 0 || p.weight == 0 { continue; }
            if ticket < p.weight {
                if p.stock > 0 { p.stock -= 1; }
                let mut record = serde_json::to_value(p).map_err(|e| e.to_string())?;
                record["recordId"] = new_id().into();
                record["time"] = chrono::Utc::now().to_rfc3339().into();
                results.push(record); break;
            }
            ticket -= p.weight;
        }
    }
    next.history.splice(0..0, results.clone()); next.history.truncate(10000);
    next.total_draws += count as u64;
    Ok((next, results))
}
pub fn random_draw(data: &Data, count: usize) -> Result<(Data, Vec<Value>), String> {
    let mut rng = rand::rngs::OsRng;
    draw(data, count, |max| rng.gen_range(0..max))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn draw_and_stock() {
        let data = defaults(); let (next, results) = draw(&data, 5, |_| 0).unwrap();
        assert_eq!(results.len(), 5); assert_eq!(next.config.prizes[0].stock, 5);
        assert_eq!(data.config.prizes[0].stock, 10); assert_eq!(next.total_draws, 5);
    }
    #[test] fn insufficient_stock_is_atomic() {
        let mut data = defaults(); data.config.prizes.truncate(1); data.config.prizes[0].stock = 4;
        assert!(draw(&data, 5, |_| 0).is_err()); assert_eq!(data.config.prizes[0].stock, 4);
    }
    #[test] fn disabled_and_empty() {
        let mut data = defaults(); data.config.prizes[0].weight = 0;
        assert_eq!(draw(&data, 1, |_| 0).unwrap().1[0]["id"], "p2");
        data.config.prizes.clear(); assert!(validate(&data.config).is_ok()); assert!(draw(&data, 1, |_| 0).is_err());
    }
    #[test] fn importing_old_data_keeps_only_pool() {
        let data = defaults(); let config = normalize(serde_json::to_value(&data).unwrap()).unwrap();
        assert_eq!(config, data.config);
    }
    #[test] fn reject_invalid_input() {
        let mut data = defaults(); data.config.prizes[0].stock = -2; assert!(validate(&data.config).is_err());
        data = defaults(); data.config.prizes[1].id = data.config.prizes[0].id.clone(); assert!(validate(&data.config).is_err());
    }
}
