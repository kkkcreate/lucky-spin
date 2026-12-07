use crate::{
    model::{self, Config, Prize},
    paint,
    storage::Store,
};
use base64::Engine;
use native_windows_gui as nwg;
use serde_json::{json, Value};
use std::{
    cell::{Cell, RefCell},
    fs,
    path::PathBuf,
    rc::Rc,
    time::Instant,
};
use winapi::um::winuser::*;
const TITLES: [&str; 20] = [
    "抽一次",
    "连续抽 5 次",
    "奖品管理",
    "抽奖记录",
    "确定",
    "添加奖品",
    "删除奖品",
    "选择图片",
    "移除图片",
    "导入奖池",
    "导出奖池",
    "保存设置",
    "取消",
    "删除选中记录",
    "清空记录",
    "导出 CSV",
    "关闭",
    "上一页",
    "下一页",
    "重置",
];
struct App {
    main: nwg::Window,
    canvas: nwg::ExternCanvas,
    image_preview: nwg::ExternCanvas,
    admin: nwg::Window,
    history: nwg::Window,
    buttons: Vec<nwg::Button>,
    _labels: Vec<nwg::Label>,
    title: nwg::TextInput,
    fields: Vec<nwg::TextInput>,
    rarity: nwg::ComboBox<String>,
    prizes: nwg::ListBox<String>,
    records: nwg::ListBox<String>,
    sound: nwg::CheckBox,
    store: RefCell<Store>,
    draft: RefCell<Config>,
    selected: Cell<Option<usize>>,
    pictures: RefCell<paint::Pictures>,
    pending: RefCell<Vec<Value>>,
    started: Cell<Option<Instant>>,
    show_result: Cell<bool>,
    rotation: Cell<f64>,
    angular_speed: Cell<f64>,
    last_frame: Cell<Instant>,
    page: Cell<usize>,
    session_draws: Cell<u64>,
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn label(win: &nwg::Window, text: &str, x: i32, y: i32, w: i32) -> Result<nwg::Label, String> {
    let mut c = Default::default();
    nwg::Label::builder()
        .parent(win)
        .text(text)
        .position((x, y))
        .size((w, 26))
        .build(&mut c)
        .map_err(err)?;
    Ok(c)
}
fn input(win: &nwg::Window, x: i32, y: i32, w: i32) -> Result<nwg::TextInput, String> {
    let mut c = Default::default();
    nwg::TextInput::builder()
        .parent(win)
        .position((x, y))
        .size((w, 28))
        .build(&mut c)
        .map_err(err)?;
    Ok(c)
}
impl App {
    fn build(mut store: Store) -> Result<Self, String> {
        for p in &mut store.data.config.prizes {
            if p.reset_stock.is_none() {
                p.reset_stock = Some(p.stock);
            }
        }
        store.commit(model::reset_round(&store.data))?;
        let mut main = nwg::Window::default();
        nwg::Window::builder()
            .title("星曜夺宝 · Win7 原生兼容版")
            .size((1040, 630))
            .position((100, 60))
            .flags(
                nwg::WindowFlags::WINDOW
                    | nwg::WindowFlags::VISIBLE
                    | nwg::WindowFlags::MINIMIZE_BOX,
            )
            .build(&mut main)
            .map_err(err)?;
        let mut canvas = nwg::ExternCanvas::default();
        nwg::ExternCanvas::builder()
            .parent(Some(&main))
            .position((0, 0))
            .size((1040, 630))
            .build(&mut canvas)
            .map_err(err)?;
        let mut admin = nwg::Window::default();
        nwg::Window::builder()
            .title("奖品管理")
            .size((900, 650))
            .position((170, 30))
            .flags(nwg::WindowFlags::WINDOW)
            .build(&mut admin)
            .map_err(err)?;
        let mut history = nwg::Window::default();
        nwg::Window::builder()
            .title("抽奖记录")
            .size((900, 580))
            .position((170, 90))
            .flags(nwg::WindowFlags::WINDOW)
            .build(&mut history)
            .map_err(err)?;
        let mut buttons = vec![];
        for (i, title) in TITLES.iter().enumerate() {
            let (parent, x, y, w, h) = match i {
                0 => (&main, 295, 568, 180, 44),
                1 => (&main, 495, 568, 200, 44),
                2 => (&main, 815, 18, 105, 32),
                3 => (&main, 925, 18, 105, 32),
                4 => (&main, 425, 568, 190, 44),
                5 => (&admin, 20, 480, 120, 32),
                6 => (&admin, 155, 480, 120, 32),
                7 => (&admin, 350, 365, 145, 32),
                8 => (&admin, 510, 365, 145, 32),
                9 => (&admin, 20, 605, 120, 32),
                10 => (&admin, 155, 605, 120, 32),
                11 => (&admin, 620, 605, 125, 32),
                12 => (&admin, 760, 605, 120, 32),
                13 => (&history, 20, 530, 150, 32),
                14 => (&history, 190, 530, 130, 32),
                15 => (&history, 340, 530, 130, 32),
                16 => (&history, 750, 530, 130, 32),
                17 => (&main, 671, 516, 75, 26),
                18 => (&main, 931, 516, 75, 26),
                _ => (&admin, 350, 605, 180, 32),
            };
            let mut b = nwg::Button::default();
            nwg::Button::builder()
                .parent(parent)
                .text(title)
                .position((x, y))
                .size((w, h))
                .build(&mut b)
                .map_err(err)?;
            buttons.push(b);
        }
        buttons[4].set_visible(false);
        // 舞台绘制区域在顶栏按钮之下，按钮保持在最前方。
        unsafe {
            let hwnd = canvas.handle.hwnd().unwrap();
            SetWindowLongW(
                hwnd,
                GWL_STYLE,
                GetWindowLongW(hwnd, GWL_STYLE) | WS_CLIPSIBLINGS as i32,
            );
            SetWindowPos(
                hwnd,
                HWND_BOTTOM,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
            for i in [0, 1, 2, 3, 4, 17, 18] {
                let hwnd = buttons[i].handle.hwnd().unwrap();
                let style = GetWindowLongW(hwnd, GWL_STYLE);
                SetWindowLongW(
                    hwnd,
                    GWL_STYLE,
                    (style & !(BS_TYPEMASK as i32)) | BS_OWNERDRAW as i32,
                );
                SetWindowPos(
                    hwnd,
                    std::ptr::null_mut(),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE,
                );
            }
        }
        let mut sound = nwg::CheckBox::default();
        nwg::CheckBox::builder()
            .parent(&main)
            .text("音效")
            .position((40, 580))
            .size((90, 26))
            .check_state(nwg::CheckBoxState::Checked)
            .build(&mut sound)
            .map_err(err)?;
        unsafe {
            for control in [&sound.handle] {
                SetWindowPos(
                    control.hwnd().unwrap(),
                    HWND_TOP,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
        let mut image_preview = nwg::ExternCanvas::default();
        nwg::ExternCanvas::builder()
            .parent(Some(&admin))
            .position((740, 285))
            .size((130, 128))
            .build(&mut image_preview)
            .map_err(err)?;
        let labels = vec![
            label(
                &admin,
                "指定中奖次数（如 3,10,15；留空为随机）",
                350,
                415,
                530,
            )?,
            label(&admin, "重置库存（-1 不限量）", 350, 480, 400)?,
            label(
                &admin,
                "指定规则优先于权重；每次启动从第 1 抽开始。",
                350,
                545,
                530,
            )?,
            label(&admin, "活动名称", 20, 22, 100)?,
            label(&admin, "奖品列表", 20, 75, 250)?,
            label(&admin, "奖品名称", 350, 90, 140)?,
            label(&admin, "奖品描述", 350, 155, 140)?,
            label(&admin, "随机权重（0 不参与）", 350, 220, 200)?,
            label(&admin, "库存（-1 不限量）", 610, 220, 240)?,
            label(&admin, "奖品品质", 350, 285, 120)?,
            label(&admin, "PNG / JPG / WebP · 最大 2 MB", 350, 324, 380)?,
            label(
                &history,
                "最近 200 条记录；导出包含全部保留记录。删除记录不会返还库存。",
                20,
                20,
                850,
            )?,
        ];
        let title = input(&admin, 130, 18, 740)?;
        let fields = vec![
            input(&admin, 350, 117, 520)?,
            input(&admin, 350, 182, 520)?,
            input(&admin, 350, 247, 230)?,
            input(&admin, 610, 247, 260)?,
            input(&admin, 350, 442, 520)?,
            input(&admin, 350, 507, 520)?,
        ];
        let mut rarity = nwg::ComboBox::default();
        nwg::ComboBox::builder()
            .parent(&admin)
            .position((480, 282))
            .size((250, 150))
            .collection(vec![
                "典藏".into(),
                "史诗".into(),
                "稀有".into(),
                "精选".into(),
            ])
            .build(&mut rarity)
            .map_err(err)?;
        let mut prizes = nwg::ListBox::default();
        nwg::ListBox::builder()
            .parent(&admin)
            .position((20, 105))
            .size((290, 355))
            .build(&mut prizes)
            .map_err(err)?;
        let mut records = nwg::ListBox::default();
        nwg::ListBox::builder()
            .parent(&history)
            .position((20, 60))
            .size((860, 450))
            .build(&mut records)
            .map_err(err)?;
        let draft = store.data.config.clone();
        Ok(Self {
            main,
            canvas,
            image_preview,
            admin,
            history,
            buttons,
            _labels: labels,
            title,
            fields,
            rarity,
            prizes,
            records,
            sound,
            store: RefCell::new(store),
            draft: RefCell::new(draft),
            selected: Cell::new(None),
            pictures: RefCell::new(Default::default()),
            pending: RefCell::new(vec![]),
            started: Cell::new(None),
            show_result: Cell::new(false),
            rotation: Cell::new(0.0),
            angular_speed: Cell::new(0.65),
            last_frame: Cell::new(Instant::now()),
            page: Cell::new(0),
            session_draws: Cell::new(0),
        })
    }
    fn redraw(&self) {
        unsafe {
            InvalidateRect(self.canvas.handle.hwnd().unwrap(), std::ptr::null(), 0);
        }
    }
    fn redraw_preview(&self) {
        unsafe {
            InvalidateRect(
                self.image_preview.handle.hwnd().unwrap(),
                std::ptr::null(),
                0,
            );
        }
    }
    fn update_pages(&self) {
        let pages = (self.store.borrow().data.config.prizes.len() + 5) / 6;
        self.page.set(self.page.get().min(pages.saturating_sub(1)));
        for i in [17, 18] {
            self.buttons[i].set_visible(pages > 1 && !self.show_result.get());
        }
        self.buttons[17].set_enabled(self.page.get() > 0 && self.started.get().is_none());
        self.buttons[18].set_enabled(self.page.get() + 1 < pages && self.started.get().is_none());
    }
    fn error(&self, s: &str) {
        let parent = if self.admin.visible() {
            &self.admin
        } else if self.history.visible() {
            &self.history
        } else {
            &self.main
        };
        nwg::modal_error_message(parent, "提示", s);
    }
    fn confirm(&self, s: &str) -> bool {
        nwg::modal_message(
            &self.history,
            &nwg::MessageParams {
                title: "确认操作",
                content: s,
                buttons: nwg::MessageButtons::YesNo,
                icons: nwg::MessageIcons::Warning,
            },
        ) == nwg::MessageChoice::Yes
    }
    fn open_admin(&self) {
        *self.draft.borrow_mut() = self.store.borrow().data.config.clone();
        self.title.set_text(&self.draft.borrow().title);
        self.selected.set(None);
        self.refresh_prizes(Some(0));
        self.main.set_enabled(false);
        self.admin.set_visible(true);
        self.admin.set_focus();
    }
    fn close_admin(&self) {
        self.admin.set_visible(false);
        self.main.set_enabled(true);
        self.main.set_focus();
    }
    fn refresh_prizes(&self, selection: Option<usize>) {
        self.prizes.set_collection(
            self.draft
                .borrow()
                .prizes
                .iter()
                .map(|p| format!("{}  | 权重 {}  | 库存 {}", p.name, p.weight, p.stock))
                .collect(),
        );
        let selection = selection.filter(|&i| i < self.draft.borrow().prizes.len());
        self.prizes.set_selection(selection);
        self.load_entry(selection);
    }
    fn load_entry(&self, index: Option<usize>) {
        self.selected.set(index);
        if let Some(i) = index {
            let draft = self.draft.borrow();
            let p = &draft.prizes[i];
            for (f, s) in self.fields.iter().zip([
                p.name.clone(),
                p.detail.clone(),
                p.weight.to_string(),
                p.stock.to_string(),
                p.scheduled_draws
                    .iter()
                    .map(u64::to_string)
                    .collect::<Vec<_>>()
                    .join(","),
                p.reset_stock.unwrap_or(p.stock).to_string(),
            ]) {
                f.set_text(&s);
            }
            let n = ["legendary", "epic", "rare", "normal"]
                .iter()
                .position(|&r| r == p.rarity)
                .unwrap_or(2);
            self.rarity.set_selection(Some(n));
        } else {
            for f in &self.fields {
                f.set_text("");
            }
        }
        for f in &self.fields {
            f.set_enabled(index.is_some());
        }
        self.rarity.set_enabled(index.is_some());
        for i in [6, 7, 8] {
            self.buttons[i].set_enabled(index.is_some());
        }
        self.redraw_preview();
    }
    fn apply_entry(&self) -> Result<(), String> {
        let mut cfg = self.draft.borrow().clone();
        cfg.title = self.title.text();
        if let Some(i) = self.selected.get() {
            let p = &mut cfg.prizes[i];
            p.name = self.fields[0].text();
            p.detail = self.fields[1].text();
            p.weight = self.fields[2]
                .text()
                .parse()
                .map_err(|_| "权重必须为非负整数")?;
            p.stock = self.fields[3]
                .text()
                .parse()
                .map_err(|_| "库存必须为整数")?;
            p.reset_stock = Some(
                self.fields[5]
                    .text()
                    .parse()
                    .map_err(|_| "重置库存必须为整数")?,
            );
            p.scheduled_draws = self.fields[4]
                .text()
                .split(|c: char| {
                    c == ',' || c == '，' || c == ';' || c == '；' || c.is_whitespace()
                })
                .filter(|s| !s.is_empty())
                .map(|s| {
                    s.parse::<u64>()
                        .map_err(|_| "指定次数必须为正整数，以逗号分隔")
                })
                .collect::<Result<Vec<_>, _>>()?;
            p.rarity = ["legendary", "epic", "rare", "normal"]
                [self.rarity.selection().unwrap_or(2)]
            .into();
        }
        model::validate(&cfg)?;
        *self.draft.borrow_mut() = cfg;
        Ok(())
    }
    fn file(&self, save: bool, kind: &str) -> Result<Option<PathBuf>, String> {
        let mut dialog = nwg::FileDialog::default();
        nwg::FileDialog::builder()
            .title(if save { "保存文件" } else { "选择文件" })
            .action(if save {
                nwg::FileDialogAction::Save
            } else {
                nwg::FileDialogAction::Open
            })
            .filters(if kind == "image" {
                "图片(*.png;*.jpg;*.jpeg;*.webp)"
            } else {
                if kind == "csv" {
                    "CSV(*.csv)"
                } else {
                    "奖池(*.json)"
                }
            })
            .build(&mut dialog)
            .map_err(err)?;
        let parent = if self.admin.visible() {
            &self.admin
        } else {
            &self.history
        };
        if dialog.run(Some(parent)) {
            Ok(Some(dialog.get_selected_item().map_err(err)?.into()))
        } else {
            Ok(None)
        }
    }
    fn refresh_history(&self) {
        let s = self.store.borrow();
        self.records.set_collection(
            s.data
                .history
                .iter()
                .take(200)
                .map(|r| {
                    format!(
                        "{}    {}",
                        r["time"].as_str().unwrap_or(""),
                        r["name"].as_str().unwrap_or("")
                    )
                })
                .collect(),
        );
        self.buttons[14].set_enabled(!s.data.history.is_empty());
    }
    fn action(&self, id: usize) -> Result<(), String> {
        match id {
            0 | 1 => {
                if self.started.get().is_some() || self.show_result.get() {
                    return Ok(());
                }
                let (next, result) =
                    model::scheduled_draw(&self.store.borrow().data, if id == 0 { 1 } else { 5 }, self.session_draws.get(), |max| {
                        use rand::Rng;
                        rand::rngs::OsRng.gen_range(0..max)
                    })?;
                self.store.borrow_mut().commit(next)?;
                self.session_draws.set(self.session_draws.get() + result.len() as u64);
                *self.pending.borrow_mut() = result;
                self.started.set(Some(Instant::now()));
                for i in [0, 1, 2, 3] {
                    self.buttons[i].set_enabled(false);
                }
                self.update_pages();
            }
            2 => self.open_admin(),
            3 => {
                self.refresh_history();
                self.main.set_enabled(false);
                self.history.set_visible(true);
                self.history.set_focus();
            }
            4 => {
                self.show_result.set(false);
                self.started.set(None);
                self.pending.borrow_mut().clear();
                self.buttons[4].set_visible(false);
                for i in [0, 1, 2, 3] {
                    self.buttons[i].set_enabled(true);
                    self.buttons[i].set_visible(true);
                }
                self.sound.set_visible(true);
                self.update_pages();
                self.redraw();
            }
            5 => {
                self.apply_entry()?;
                if self.draft.borrow().prizes.len() >= 30 {
                    return Err("最多设置 30 个奖品".into());
                }
                self.draft.borrow_mut().prizes.push(Prize {
                    id: uuid::Uuid::new_v4().to_string(),
                    name: "新奖品".into(),
                    detail: String::new(),
                    rarity: "rare".into(),
                    weight: 10,
                    stock: -1,
                    reset_stock: Some(-1),
                    scheduled_draws: vec![],
                    image: String::new(),
                    icon: "gift".into(),
                });
                self.refresh_prizes(Some(self.draft.borrow().prizes.len() - 1));
            }
            6 => {
                if let Some(i) = self.selected.get() {
                    self.draft.borrow_mut().prizes.remove(i);
                    self.selected.set(None);
                    self.refresh_prizes(Some(i.saturating_sub(1)));
                }
            }
            7 => {
                if let Some(i) = self.selected.get() {
                    if let Some(file) = self.file(false, "image")? {
                        let bytes = fs::read(&file).map_err(err)?;
                        if bytes.len() > 2 * 1024 * 1024 {
                            return Err("图片不能超过 2 MB".into());
                        }
                        let format = image::guess_format(&bytes).map_err(err)?;
                        match format {
                            image::ImageFormat::Png
                            | image::ImageFormat::Jpeg
                            | image::ImageFormat::WebP => {}
                            _ => return Err("仅支持 PNG、JPG、WebP".into()),
                        };
                        // 缩小照片后嵌入数据，保留透明通道，避免便携数据随大图快速膨胀。
                        let decoded = image::load_from_memory(&bytes)
                            .map_err(err)?
                            .thumbnail(512, 512);
                        let mut encoded = std::io::Cursor::new(Vec::new());
                        decoded
                            .write_to(&mut encoded, image::ImageOutputFormat::Png)
                            .map_err(err)?;
                        self.draft.borrow_mut().prizes[i].image = format!(
                            "data:image/png;base64,{}",
                            base64::engine::general_purpose::STANDARD.encode(encoded.into_inner())
                        );
                        self.pictures.borrow_mut().clear();
                        self.redraw_preview();
                    }
                }
            }
            8 => {
                if let Some(i) = self.selected.get() {
                    self.draft.borrow_mut().prizes[i].image.clear();
                    self.redraw_preview();
                }
            }
            9 => {
                if let Some(file) = self.file(false, "json")? {
                    if fs::metadata(&file).map_err(err)?.len() > 100 * 1024 * 1024 {
                        return Err("奖池文件不能超过 100 MB".into());
                    }
                    let text = fs::read_to_string(file).map_err(err)?;
                    let data =
                        serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(err)?;
                    let mut cfg = model::normalize(data)?;
                    for p in &mut cfg.prizes { if p.reset_stock.is_none() { p.reset_stock = Some(p.stock); } }
                    self.title.set_text(&cfg.title);
                    *self.draft.borrow_mut() = cfg;
                    self.selected.set(None);
                    self.refresh_prizes(Some(0));
                    nwg::modal_info_message(
                        &self.admin,
                        "奖池已导入",
                        "请检查后点击“保存设置”。抽奖记录不受影响。",
                    );
                }
            }
            10 => {
                self.apply_entry()?;
                if let Some(mut file) = self.file(true, "json")? {
                    if file.extension().is_none() {
                        file.set_extension("json");
                    }
                    let cfg = self.draft.borrow();
                    let value = json!({"format":"lucky-spin-prize-pool","version":1,"title":cfg.title,"prizes":cfg.prizes});
                    fs::write(file, serde_json::to_vec_pretty(&value).map_err(err)?)
                        .map_err(err)?;
                }
            }
            11 => {
                self.apply_entry()?;
                let mut next = self.store.borrow().data.clone();
                next.config = self.draft.borrow().clone();
                self.store.borrow_mut().commit(next)?;
                self.pictures.borrow_mut().clear();
                self.update_pages();
                self.close_admin();
                self.redraw();
            }
            12 => self.close_admin(),
            13 => {
                if let Some(i) = self.records.selection() {
                    if self.confirm("确定删除选中的抽奖记录？库存和累计次数不会改变。")
                    {
                        let mut next = self.store.borrow().data.clone();
                        next.history.remove(i);
                        self.store.borrow_mut().commit(next)?;
                        self.refresh_history();
                    }
                }
            }
            14 => {
                if self.confirm("确定清空全部抽奖记录？此操作无法撤销，库存和累计次数不会改变。")
                {
                    let mut next = self.store.borrow().data.clone();
                    next.history.clear();
                    self.store.borrow_mut().commit(next)?;
                    self.refresh_history();
                }
            }
            15 => {
                if let Some(mut file) = self.file(true, "csv")? {
                    if file.extension().is_none() {
                        file.set_extension("csv");
                    }
                    let cell = |s: &str| {
                        format!(
                            "\"{}\"",
                            if s.starts_with(['=', '+', '-', '@']) {
                                format!("'{s}")
                            } else {
                                s.into()
                            }
                            .replace('"', "\"\"")
                        )
                    };
                    let lines: Vec<String> = self
                        .store
                        .borrow()
                        .data
                        .history
                        .iter()
                        .map(|r| {
                            ["time", "name", "rarity"]
                                .iter()
                                .map(|k| cell(r[k].as_str().unwrap_or("")))
                                .collect::<Vec<_>>()
                                .join(",")
                        })
                        .collect();
                    fs::write(
                        file,
                        format!("\u{feff}时间,奖品,品质\r\n{}", lines.join("\r\n")),
                    )
                    .map_err(err)?;
                }
            }
            16 => {
                self.history.set_visible(false);
                self.main.set_enabled(true);
                self.main.set_focus();
            }
            17 => {
                self.page.set(self.page.get().saturating_sub(1));
                self.update_pages();
                self.redraw();
            }
            18 => {
                self.page.set(self.page.get() + 1);
                self.update_pages();
                self.redraw();
            }
            19 => {
                if nwg::modal_message(&self.admin, &nwg::MessageParams {
                    title: "重置本轮抽奖",
                    content: "恢复已保存设置中的重置库存，并将本次抽奖次数归零。记录保留，未保存的编辑会丢弃。确定继续？",
                    buttons: nwg::MessageButtons::YesNo,
                    icons: nwg::MessageIcons::Warning,
                }) == nwg::MessageChoice::Yes {
                    let next = model::reset_round(&self.store.borrow().data);
                    self.store.borrow_mut().commit(next)?;
                    self.session_draws.set(0);
                    self.open_admin();
                    self.redraw();
                }
            }
            _ => {}
        }
        Ok(())
    }
    fn finish_draw(&self) {
        self.show_result.set(true);
        self.buttons[0].set_visible(false);
        self.buttons[1].set_visible(false);
        self.buttons[4].set_visible(true);
        self.buttons[4].set_focus();
        self.sound.set_visible(false);
        self.update_pages();
        if self.sound.check_state() == nwg::CheckBoxState::Checked {
            unsafe {
                MessageBeep(MB_OK);
            }
        }
        self.redraw();
    }
    fn tick(&self) {
        let now = Instant::now();
        let dt = now
            .duration_since(self.last_frame.replace(now))
            .as_secs_f64()
            .min(0.25);
        let target_speed = if self.started.get().is_some() && !self.show_result.get() {
            4.2
        } else {
            0.65
        };
        // 累加角度并平滑切换转速，避免开始抽奖时水晶突然跳到另一个角度。
        let speed = self.angular_speed.get()
            + (target_speed - self.angular_speed.get()) * (dt * 4.0).min(1.0);
        self.angular_speed.set(speed);
        self.rotation.set(self.rotation.get() + speed * dt);
        if let Some(start) = self.started.get() {
            if start.elapsed().as_millis() > 3000 && !self.show_result.get() {
                self.finish_draw();
            }
        }
        self.redraw();
    }
    fn paint(&self) {
        let elapsed = self
            .started
            .get()
            .map(|s| s.elapsed().as_secs_f64())
            .unwrap_or(0.0);
        let result = self.show_result.get() || elapsed > 1.8;
        let reveal = if self.show_result.get() {
            5
        } else {
            ((elapsed - 1.8) / 0.24) as usize + 1
        };
        let phase = self.rotation.get();
        let pending = self.pending.borrow();
        unsafe {
            paint::draw(
                self.canvas.handle.hwnd().unwrap(),
                &self.store.borrow().data,
                self.session_draws.get(),
                if result { Some(&pending) } else { None },
                phase,
                reveal,
                self.page.get(),
                &mut self.pictures.borrow_mut(),
            );
        }
    }
}
pub fn run() -> Result<(), String> {
    nwg::init().map_err(err)?;
    nwg::Font::set_global_family("Microsoft YaHei").map_err(err)?;
    let exe = std::env::current_exe().map_err(err)?;
    let directory = exe.parent().ok_or("无法确定程序目录")?.join("data");
    let legacy = std::env::var_os("APPDATA")
        .map(|p| PathBuf::from(p).join("astral-lucky-spin/lottery.json"));
    let (store, migrated) = Store::open(directory, legacy)?;
    if migrated {
        nwg::simple_message(
            "数据已迁移",
            "已复制旧版完整数据到程序旁的 data 文件夹，旧文件保留。",
        );
    }
    let app = Rc::new(App::build(store)?);
    app.update_pages();
    let mut handlers = vec![];
    for window in [&app.main, &app.admin, &app.history] {
        let weak = Rc::downgrade(&app);
        handlers.push(nwg::full_bind_event_handler(
            &window.handle,
            move |event, data, handle| {
                if let Some(a) = weak.upgrade() {
                    match event {
                        nwg::Event::OnButtonClick => {
                            if let Some(id) = a.buttons.iter().position(|b| b.handle == handle) {
                                if let Err(e) = a.action(id) {
                                    a.error(&e);
                                    if (id == 0 || id == 1)
                                        && !a
                                            .store
                                            .borrow()
                                            .data
                                            .config
                                            .prizes
                                            .iter()
                                            .any(|p| p.stock != 0 && p.weight > 0)
                                    {
                                        a.open_admin();
                                    }
                                }
                            }
                        }
                        nwg::Event::OnListBoxSelect if handle == a.prizes.handle => {
                            let selection = a.prizes.selection();
                            if let Err(e) = a.apply_entry() {
                                a.prizes.set_selection(a.selected.get());
                                a.error(&e);
                            } else {
                                a.load_entry(selection);
                            }
                        }
                        nwg::Event::OnWindowClose => {
                            if handle == a.main.handle {
                                nwg::stop_thread_dispatch();
                            } else {
                                if let nwg::EventData::OnWindowClose(close) = data {
                                    close.close(false);
                                }
                                if handle == a.admin.handle {
                                    a.close_admin();
                                } else {
                                    let _ = a.action(16);
                                }
                            }
                        }
                        _ => {}
                    }
                }
            },
        ));
    }
    let weak = Rc::downgrade(&app);
    let raw = nwg::bind_raw_event_handler(&app.canvas.handle, 0x10001, move |_, msg, _, _| {
        if let Some(a) = weak.upgrade() {
            match msg {
                WM_PAINT => {
                    a.paint();
                    return Some(0);
                }
                WM_ERASEBKGND => return Some(1),
                WM_TIMER => {
                    a.tick();
                    return Some(0);
                }
                _ => {}
            }
        }
        None
    })
    .map_err(err)?;
    let weak = Rc::downgrade(&app);
    let preview_handler = nwg::bind_raw_event_handler(
        &app.image_preview.handle,
        0x10002,
        move |hwnd, msg, _, _| {
            if let Some(a) = weak.upgrade() {
                match msg {
                    WM_PAINT => {
                        let draft = a.draft.borrow();
                        let prize = a.selected.get().and_then(|i| draft.prizes.get(i));
                        unsafe {
                            paint::preview(hwnd, prize, &mut a.pictures.borrow_mut());
                        }
                        return Some(0);
                    }
                    WM_ERASEBKGND => return Some(1),
                    _ => {}
                }
            }
            None
        },
    )
    .map_err(err)?;
    let weak = Rc::downgrade(&app);
    let button_handler =
        nwg::bind_raw_event_handler(&app.main.handle, 0x10003, move |_, msg, wparam, lparam| {
            if let Some(a) = weak.upgrade() {
                unsafe {
                    if msg == WM_DRAWITEM {
                        let item = &*(lparam as *const winapi::um::winuser::DRAWITEMSTRUCT);
                        if let Some(i) = a
                            .buttons
                            .iter()
                            .position(|b| b.handle.hwnd() == Some(item.hwndItem))
                        {
                            paint::button(item, TITLES[i], i == 0 || i == 1 || i == 4);
                            return Some(1);
                        }
                    }
                    if msg == WM_CTLCOLORSTATIC {
                        let dc = wparam as winapi::shared::windef::HDC;
                        winapi::um::wingdi::SetTextColor(dc, 0xbba58c);
                        winapi::um::wingdi::SetBkColor(dc, paint::BACKGROUND);
                        winapi::um::wingdi::SetDCBrushColor(dc, paint::BACKGROUND);
                        return Some(winapi::um::wingdi::GetStockObject(
                            winapi::um::wingdi::DC_BRUSH as i32,
                        ) as isize);
                    }
                }
            }
            None
        })
        .map_err(err)?;
    let mut toggle_handlers = Vec::new();
    for (handle, label) in [(&app.sound.handle, "音效")] {
        toggle_handlers.push(
            nwg::bind_raw_event_handler(handle, 0x10004, move |hwnd, msg, _, _| match msg {
                WM_PAINT => {
                    unsafe {
                        paint::toggle(hwnd, label);
                    }
                    Some(0)
                }
                WM_ERASEBKGND => Some(1),
                _ => None,
            })
            .map_err(err)?,
        );
    }
    unsafe {
        for i in [0, 1, 2, 3, 4, 17, 18] {
            SendMessageW(
                app.buttons[i].handle.hwnd().unwrap(),
                BM_SETSTYLE,
                BS_OWNERDRAW as usize,
                1,
            );
        }
        app.buttons[4].set_visible(false);
        for control in [&app.sound.handle] {
            InvalidateRect(control.hwnd().unwrap(), std::ptr::null(), 0);
        }
        SetTimer(app.canvas.handle.hwnd().unwrap(), 1, 40, None);
    }
    nwg::dispatch_thread_events();
    unsafe {
        KillTimer(app.canvas.handle.hwnd().unwrap(), 1);
    }
    nwg::unbind_raw_event_handler(&raw).map_err(err)?;
    nwg::unbind_raw_event_handler(&preview_handler).map_err(err)?;
    nwg::unbind_raw_event_handler(&button_handler).map_err(err)?;
    for handler in toggle_handlers {
        nwg::unbind_raw_event_handler(&handler).map_err(err)?;
    }
    for handler in handlers {
        nwg::unbind_event_handler(&handler);
    }
    Ok(())
}
