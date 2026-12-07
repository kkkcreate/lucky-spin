use crate::model::{Data, Prize};
use base64::Engine;
use serde_json::Value;
use std::{collections::HashMap, mem::zeroed, ptr::null_mut};
use winapi::{
    shared::{
        minwindef::DWORD,
        windef::{HBITMAP, HDC, HWND, POINT, RECT},
    },
    um::{wingdi::*, winuser::*},
};

const GOLD: DWORD = 0x98c9ed;
const WHITE: DWORD = 0xf5eee4;
const MUTED: DWORD = 0xb59a80;
pub const BACKGROUND: DWORD = 0x211409;

struct CachedImage {
    dc: HDC,
    bitmap: HBITMAP,
    old: winapi::shared::windef::HGDIOBJ,
    width: i32,
    height: i32,
}
impl Drop for CachedImage {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap as _);
            DeleteDC(self.dc);
        }
    }
}
#[derive(Default)]
pub struct Pictures {
    images: HashMap<String, Option<CachedImage>>,
    background: Vec<u8>,
}
impl Pictures {
    pub fn clear(&mut self) {
        self.images.clear();
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn rgb(r: u8, g: u8, b: u8) -> DWORD {
    r as u32 | (g as u32) << 8 | (b as u32) << 16
}
unsafe fn text(dc: HDC, s: &str, x: i32, y: i32, w: i32, size: i32, color: DWORD, center: bool) {
    let font = CreateFontW(
        -size,
        0,
        0,
        0,
        400,
        0,
        0,
        0,
        1,
        0,
        0,
        4,
        0,
        wide("Microsoft YaHei").as_ptr(),
    );
    let old = SelectObject(dc, font as _);
    SetTextColor(dc, color);
    SetBkMode(dc, TRANSPARENT as i32);
    let mut bounds = RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + size + 12,
    };
    DrawTextW(
        dc,
        wide(s).as_ptr(),
        -1,
        &mut bounds,
        DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX | if center { DT_CENTER } else { 0 },
    );
    SelectObject(dc, old);
    DeleteObject(font as _);
}
unsafe fn fill(dc: HDC, x: i32, y: i32, w: i32, h: i32, color: DWORD) {
    let brush = CreateSolidBrush(color);
    FillRect(
        dc,
        &RECT {
            left: x,
            top: y,
            right: x + w,
            bottom: y + h,
        },
        brush,
    );
    DeleteObject(brush as _);
}
unsafe fn line(dc: HDC, x: i32, y: i32, x2: i32, y2: i32, color: DWORD, width: i32) {
    let pen = CreatePen(PS_SOLID as i32, width, color);
    let old = SelectObject(dc, pen as _);
    MoveToEx(dc, x, y, null_mut());
    LineTo(dc, x2, y2);
    SelectObject(dc, old);
    DeleteObject(pen as _);
}
unsafe fn frame(dc: HDC, x: i32, y: i32, w: i32, h: i32, color: DWORD) {
    line(dc, x, y, x + w, y, color, 1);
    line(dc, x, y + h, x + w, y + h, color, 1);
    line(dc, x, y, x, y + h, color, 1);
    line(dc, x + w, y, x + w, y + h, color, 1);
}
unsafe fn ellipse(dc: HDC, x: i32, y: i32, w: i32, h: i32, color: DWORD, width: i32) {
    let pen = CreatePen(PS_SOLID as i32, width, color);
    let old = SelectObject(dc, pen as _);
    let brush = SelectObject(dc, GetStockObject(NULL_BRUSH as i32));
    Ellipse(dc, x, y, x + w, y + h);
    SelectObject(dc, brush);
    SelectObject(dc, old);
    DeleteObject(pen as _);
}
unsafe fn polygon(dc: HDC, points: &[(i32, i32)], color: DWORD) {
    let brush = CreateSolidBrush(color);
    let old = SelectObject(dc, brush as _);
    let pen = SelectObject(dc, GetStockObject(NULL_PEN as i32));
    let p: Vec<POINT> = points.iter().map(|&(x, y)| POINT { x, y }).collect();
    Polygon(dc, p.as_ptr(), p.len() as i32);
    SelectObject(dc, pen);
    SelectObject(dc, old);
    DeleteObject(brush as _);
}
unsafe fn gradient(dc: HDC, x: i32, y: i32, w: i32, h: i32, a: (u8, u8, u8), b: (u8, u8, u8)) {
    for row in 0..h {
        let t = row as f32 / h as f32;
        let c = |u: u8, v: u8| (u as f32 + (v as f32 - u as f32) * t) as u8;
        fill(
            dc,
            x,
            y + row,
            w,
            1,
            rgb(c(a.0, b.0), c(a.1, b.1), c(a.2, b.2)),
        );
    }
}
fn rarity(value: &str) -> (DWORD, &'static str) {
    match value {
        "legendary" => (GOLD, "典藏"),
        "epic" => (rgb(190, 151, 238), "史诗"),
        "normal" => (rgb(119, 192, 176), "精选"),
        _ => (rgb(116, 183, 237), "稀有"),
    }
}
unsafe fn sparkle(dc: HDC, x: i32, y: i32, r: i32, color: DWORD) {
    polygon(
        dc,
        &[
            (x, y - r),
            (x + 1, y - 1),
            (x + r, y),
            (x + 1, y + 1),
            (x, y + r),
            (x - 1, y + 1),
            (x - r, y),
            (x - 1, y - 1),
        ],
        color,
    );
}
unsafe fn gem(dc: HDC, x: i32, y: i32, size: i32, color: DWORD) {
    let a = size / 2;
    polygon(dc, &[(x, y - a), (x + a, y), (x, y + a), (x - a, y)], color);
    polygon(dc, &[(x, y - a), (x, y + a), (x - a, y)], rgb(114, 90, 177));
    line(dc, x, y - a, x + a, y, rgb(231, 217, 255), 1);
    sparkle(dc, x + a - 2, y - 2, 5, WHITE);
}
unsafe fn gift(dc: HDC, x: i32, y: i32, size: i32, icon: &str, color: DWORD) {
    let a = size / 2;
    match icon {
        "crystal" => gem(dc, x, y, size, color),
        "coin" => {
            ellipse(dc, x - a, y - a, size, size, color, 3);
            ellipse(dc, x - a + 6, y - a + 6, size - 12, size - 12, color, 1);
            text(dc, "★", x - a, y - a + 3, size, size - 6, color, true);
        }
        "crown" => {
            polygon(
                dc,
                &[
                    (x - a, y - a / 2),
                    (x - a / 2, y),
                    (x, y - a),
                    (x + a / 2, y),
                    (x + a, y - a / 2),
                    (x + a - 5, y + a / 2),
                    (x - a + 5, y + a / 2),
                ],
                color,
            );
            line(
                dc,
                x - a + 5,
                y + a / 2 + 5,
                x + a - 5,
                y + a / 2 + 5,
                color,
                3,
            );
        }
        "star" => {
            let pts: Vec<(i32, i32)> = (0..10)
                .map(|i| {
                    let angle = i as f64 * std::f64::consts::PI / 5.0 - std::f64::consts::PI / 2.0;
                    let r = if i % 2 == 0 {
                        a as f64
                    } else {
                        a as f64 * 0.43
                    };
                    (x + (angle.cos() * r) as i32, y + (angle.sin() * r) as i32)
                })
                .collect();
            polygon(dc, &pts, color);
        }
        "feather" => {
            polygon(
                dc,
                &[
                    (x + a, y - a),
                    (x + a - 4, y + 7),
                    (x - a, y + a),
                    (x - 10, y - 5),
                ],
                color,
            );
            line(dc, x - a - 3, y + a + 4, x + a - 5, y - a + 7, WHITE, 1);
        }
        _ => {
            fill(dc, x - a, y - 5, size, a + 10, color);
            fill(dc, x - a - 3, y - 12, size + 6, 10, color);
            fill(dc, x - 3, y - 12, 6, a + 17, rgb(60, 64, 105));
            ellipse(dc, x - 15, y - 24, 16, 14, color, 2);
            ellipse(dc, x, y - 24, 16, 14, color, 2);
        }
    }
}
unsafe fn image(
    dc: HDC,
    source: &str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    cache: &mut Pictures,
) -> bool {
    if source.is_empty() {
        return false;
    }
    if !cache.images.contains_key(source) {
        let decoded = source
            .split_once(',')
            .and_then(|(_, s)| base64::engine::general_purpose::STANDARD.decode(s).ok())
            .and_then(|b| image::load_from_memory(&b).ok());
        let cached = decoded.and_then(|img| {
            let img = img.thumbnail(384, 384).to_rgba8();
            let (iw, ih) = img.dimensions();
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader.biSize = 40;
            info.bmiHeader.biWidth = iw as i32;
            info.bmiHeader.biHeight = -(ih as i32);
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            let mut bits = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bitmap.is_null() {
                return None;
            }
            let pixels = std::slice::from_raw_parts_mut(bits as *mut u8, (iw * ih * 4) as usize);
            for (out, p) in pixels.chunks_exact_mut(4).zip(img.pixels()) {
                let a = p[3] as u32;
                out.copy_from_slice(&[
                    ((p[2] as u32 * a) / 255) as u8,
                    ((p[1] as u32 * a) / 255) as u8,
                    ((p[0] as u32 * a) / 255) as u8,
                    p[3],
                ]);
            }
            let memory = CreateCompatibleDC(dc);
            let old = SelectObject(memory, bitmap as _);
            Some(CachedImage {
                dc: memory,
                bitmap,
                old,
                width: iw as i32,
                height: ih as i32,
            })
        });
        cache.images.insert(source.into(), cached);
    }
    if let Some(img) = cache.images[source].as_ref() {
        let scale = (w as f64 / img.width as f64).min(h as f64 / img.height as f64);
        let dw = (img.width as f64 * scale) as i32;
        let dh = (img.height as f64 * scale) as i32;
        GdiAlphaBlend(
            dc,
            x + (w - dw) / 2,
            y + (h - dh) / 2,
            dw,
            dh,
            img.dc,
            0,
            0,
            img.width,
            img.height,
            BLENDFUNCTION {
                BlendOp: 0,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: 1,
            },
        );
        true
    } else {
        false
    }
}

// 背景只计算一次，缩略图缓存 GDI 位图，避免动画期间重复解码图片。
unsafe fn background(dc: HDC, cache: &mut Pictures) {
    if cache.background.is_empty() {
        cache.background.reserve(1040 * 630 * 4);
        for y in 0..630 {
            for x in 0..1040 {
                let dx = (x as f64 - 410.0) / 430.0;
                let dy = (y as f64 - 280.0) / 280.0;
                let light = (-(dx * dx + dy * dy) * 2.0).exp();
                let purple = (-(((x as f64 - 440.0) / 180.0).powi(2)
                    + ((y as f64 - 250.0) / 170.0).powi(2))
                    * 2.0)
                    .exp();
                cache.background.extend_from_slice(&[
                    (33.0 + light * 43.0 + purple * 32.0) as u8,
                    (20.0 + light * 22.0) as u8,
                    (9.0 + light * 8.0 + purple * 14.0) as u8,
                    255,
                ]);
            }
        }
    }
    let mut info: BITMAPINFO = zeroed();
    info.bmiHeader.biSize = 40;
    info.bmiHeader.biWidth = 1040;
    info.bmiHeader.biHeight = -630;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    StretchDIBits(
        dc,
        0,
        0,
        1040,
        630,
        0,
        0,
        1040,
        630,
        cache.background.as_ptr() as _,
        &info,
        DIB_RGB_COLORS,
        SRCCOPY,
    );
}
unsafe fn tile(dc: HDC, p: &Prize, x: i32, y: i32, cache: &mut Pictures) {
    let (color, label) = rarity(&p.rarity);
    gradient(dc, x, y, 161, 119, (25, 42, 64), (14, 26, 43));
    frame(dc, x, y, 161, 119, rgb(53, 72, 91));
    line(dc, x + 18, y, x + 143, y, color, 2);
    text(dc, label, x + 9, y + 7, 70, 10, color, false);
    if !image(dc, &p.image, x + 50, y + 14, 64, 61, cache) {
        gift(dc, x + 80, y + 45, 42, &p.icon, color);
    }
    text(dc, &p.name, x + 8, y + 77, 145, 14, WHITE, true);
    let stock = if p.stock == 0 {
        "已抽完".into()
    } else if p.weight == 0 && p.scheduled_draws.is_empty() {
        "暂停发放".into()
    } else if p.stock < 0 {
        "不限量".into()
    } else {
        format!("剩余 {} 份", p.stock)
    };
    text(dc, &stock, x + 8, y + 98, 145, 10, MUTED, true);
}

unsafe fn crystal(dc: HDC, angle: f64) {
    type Vertex = (f64, f64, f64);
    // 世界坐标的 Z 轴竖直向上，绕它旋转后再透视投影，顶点保持直立。
    let rotate = |p: Vertex| -> Vertex {
        (
            p.0 * angle.cos() - p.1 * angle.sin(),
            p.0 * angle.sin() + p.1 * angle.cos(),
            p.2,
        )
    };
    let project = |p: Vertex| -> (i32, i32) {
        let tilt = 0.13_f64;
        let depth = p.1 * tilt.cos() - p.2 * tilt.sin();
        let scale = 720.0 / (720.0 + depth);
        (
            (440.0 + p.0 * scale).round() as i32,
            (253.0 + (-p.2 * tilt.cos() - p.1 * tilt.sin()) * scale).round() as i32,
        )
    };
    let ring = |i: usize, radius: f64, height: f64| -> Vertex {
        let theta = i as f64 * std::f64::consts::TAU / 6.0;
        rotate((radius * theta.cos(), radius * theta.sin(), height))
    };
    let top = (0.0, 0.0, 108.0);
    let bottom = (0.0, 0.0, -108.0);
    let mut faces: Vec<(f64, Vec<Vertex>, DWORD)> = Vec::new();
    let mut add_face = |vertices: Vec<Vertex>, cap: bool| {
        let a = vertices[0];
        let b = vertices[1];
        let c = vertices[2];
        let u = (b.0 - a.0, b.1 - a.1, b.2 - a.2);
        let v = (c.0 - a.0, c.1 - a.1, c.2 - a.2);
        let n = (
            u.1 * v.2 - u.2 * v.1,
            u.2 * v.0 - u.0 * v.2,
            u.0 * v.1 - u.1 * v.0,
        );
        let length = (n.0 * n.0 + n.1 * n.1 + n.2 * n.2).sqrt();
        let diffuse = ((-n.0 * 0.4 - n.1 * 0.65 + n.2 * 0.64) / length).max(0.0);
        let specular = ((-n.0 * 0.22 - n.1 * 0.91 + n.2 * 0.35) / length)
            .max(0.0)
            .powf(18.0);
        let tone =
            |base: f64, range: f64| (base + range * diffuse + specular * 62.0).min(255.0) as u8;
        let color = if cap {
            rgb(tone(127.0, 101.0), tone(77.0, 104.0), tone(189.0, 66.0))
        } else {
            rgb(tone(89.0, 103.0), tone(49.0, 91.0), tone(155.0, 89.0))
        };
        let depth = vertices
            .iter()
            .map(|p| p.1 * 0.13_f64.cos() - p.2 * 0.13_f64.sin())
            .sum::<f64>()
            / vertices.len() as f64;
        faces.push((depth, vertices, color));
    };
    for i in 0..6 {
        let next = (i + 1) % 6;
        let upper = ring(i, 64.0, 39.0);
        let upper_next = ring(next, 64.0, 39.0);
        let lower = ring(i, 47.0, -63.0);
        let lower_next = ring(next, 47.0, -63.0);
        add_face(vec![top, upper, upper_next], true);
        add_face(vec![upper, lower, lower_next, upper_next], false);
        add_face(vec![bottom, lower_next, lower], false);
    }
    // 从远处向近处绘制切面，让背面的轮廓自然被前面的切面遮挡。
    faces.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    for (_, vertices, color) in faces {
        let points: Vec<(i32, i32)> = vertices.into_iter().map(&project).collect();
        polygon(dc, &points, color);
        let edge = rgb(
            (((color & 255) + 72).min(255)) as u8,
            ((((color >> 8) & 255) + 64).min(255)) as u8,
            ((((color >> 16) & 255) + 38).min(255)) as u8,
        );
        for i in 0..points.len() {
            let a = points[i];
            let b = points[(i + 1) % points.len()];
            line(dc, a.0, a.1, b.0, b.1, edge, 1);
        }
    }
    let front = (0..6)
        .map(|i| ring(i, 64.0, 39.0))
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
        .unwrap();
    let p = project(front);
    sparkle(dc, p.0, p.1, 6, WHITE);
}
pub unsafe fn draw(
    hwnd: HWND,
    data: &Data,
    session_draws: u64,
    results: Option<&[Value]>,
    phase: f64,
    reveal: usize,
    page: usize,
    cache: &mut Pictures,
) {
    let mut ps = zeroed();
    let screen = BeginPaint(hwnd, &mut ps);
    let mut bounds = zeroed();
    GetClientRect(hwnd, &mut bounds);
    let width = bounds.right;
    let height = bounds.bottom;
    if width <= 0 || height <= 0 {
        EndPaint(hwnd, &ps);
        return;
    }
    // 以双倍分辨率绘制后缩小，改善老系统 GDI 曲线与水晶边缘的锯齿。
    let dc = CreateCompatibleDC(screen);
    let bitmap = CreateCompatibleBitmap(screen, width * 2, height * 2);
    let old = SelectObject(dc, bitmap as _);
    SetMapMode(dc, MM_ANISOTROPIC as i32);
    SetWindowExtEx(dc, 1040, 630, null_mut());
    SetViewportExtEx(dc, width * 2, height * 2, null_mut());
    background(dc, cache);
    for i in 0..70 {
        let x = (i * 167 + 53) % 1020 + 10;
        let y = (i * 73 + 27) % 510 + 15;
        let c = (85.0 + 40.0 * (phase + i as f64).sin()) as u8;
        sparkle(
            dc,
            x,
            y,
            if i % 11 == 0 { 4 } else { 1 },
            rgb(c, c, c.saturating_add(35)),
        );
    }
    line(dc, 32, 100, 1008, 100, rgb(43, 59, 79), 1);
    fill(dc, 0, 550, 1040, 80, BACKGROUND);
    line(dc, 32, 550, 1008, 550, rgb(59, 67, 77), 1);
    if let Some(results) = results {
        text(dc, "获得奖励", 320, 38, 400, 32, GOLD, true);
        text(dc, "此刻的幸运，属于你", 320, 82, 400, 13, MUTED, true);
        let n = results.len() as i32;
        let width = 166;
        let gap = 22;
        let start = (1040 - n * width - (n - 1) * gap) / 2;
        for (i, r) in results.iter().take(reveal).enumerate() {
            let x = start + i as i32 * (width + gap);
            let (color, label) = rarity(r["rarity"].as_str().unwrap_or("rare"));
            gradient(dc, x, 160, width, 294, (36, 57, 88), (13, 30, 52));
            frame(dc, x, 160, width, 294, color);
            frame(dc, x + 5, 165, width - 10, 284, rgb(51, 71, 99));
            line(dc, x + 25, 160, x + width - 25, 160, color, 3);
            sparkle(dc, x + width / 2, 160, 8, color);
            text(dc, label, x + 15, 182, width - 30, 12, color, true);
            if !image(
                dc,
                r["image"].as_str().unwrap_or(""),
                x + 19,
                220,
                width - 38,
                130,
                cache,
            ) {
                gift(
                    dc,
                    x + width / 2,
                    278,
                    70,
                    r["icon"].as_str().unwrap_or("gift"),
                    color,
                );
            }
            text(
                dc,
                r["name"].as_str().unwrap_or("奖品"),
                x + 12,
                365,
                width - 24,
                17,
                WHITE,
                true,
            );
            text(
                dc,
                r["detail"].as_str().unwrap_or(""),
                x + 12,
                393,
                width - 24,
                11,
                MUTED,
                true,
            );
            text(dc, "× 1", x + 12, 423, width - 24, 16, color, true);
        }
        text(dc, "奖励已保存至抽奖记录", 320, 498, 400, 13, MUTED, true);
    } else {
        text(dc, &data.config.title, 34, 27, 610, 29, WHITE, false);
        text(
            dc,
            "让每一份期待，都有闪耀的瞬间",
            36,
            70,
            600,
            12,
            MUTED,
            false,
        );
        text(dc, "星 光 汇 聚", 36, 179, 230, 17, GOLD, false);
        text(dc, "幸运降临", 34, 210, 240, 35, WHITE, false);
        text(dc, "开启属于你的高光时刻", 36, 264, 240, 12, MUTED, false);
        line(dc, 36, 306, 190, 306, rgb(82, 79, 74), 1);
        sparkle(dc, 196, 306, 4, GOLD);
        text(dc, "本次抽奖", 36, 346, 180, 12, MUTED, false);
        text(
            dc,
            &format!("{:03}", session_draws),
            34,
            367,
            190,
            32,
            GOLD,
            false,
        );
        let cx = 440;
        let cy = 390;
        for (w, h, c) in [
            (430, 164, rgb(83, 73, 71)),
            (412, 150, GOLD),
            (386, 133, rgb(139, 116, 78)),
            (330, 105, rgb(65, 82, 106)),
            (310, 95, rgb(105, 144, 179)),
        ] {
            ellipse(dc, cx - w / 2, cy - h / 2, w, h, c, 1);
        }
        for i in 0..48 {
            let a = phase * 0.45 + i as f64 * std::f64::consts::PI / 24.0;
            let big = i % 4 == 0;
            let r = if big { 207.0 } else { 201.0 };
            line(
                dc,
                cx + (a.cos() * 192.0) as i32,
                cy + (a.sin() * 65.0) as i32,
                cx + (a.cos() * r) as i32,
                cy + (a.sin() * 73.0) as i32,
                if big { GOLD } else { rgb(112, 101, 85) },
                1,
            );
        }
        ellipse(dc, 306, 186, 268, 268, rgb(48, 55, 91), 1);
        ellipse(dc, 298, 178, 284, 284, rgb(38, 48, 76), 1);
        crystal(dc, phase);
        for i in 0..10 {
            let a = phase + i as f64 * 0.628;
            let x = cx + (a.cos() * 120.0) as i32;
            let y = 265 + (a.sin() * 145.0) as i32;
            sparkle(dc, x, y, if i % 3 == 0 { 4 } else { 2 }, rgb(153, 149, 209));
        }
        text(dc, "心之所向 · 皆有回响", 280, 490, 320, 14, GOLD, true);
        text(dc, "本期奖池", 670, 116, 210, 18, WHITE, false);
        text(
            dc,
            &format!("共 {} 款奖品", data.config.prizes.len()),
            887,
            122,
            121,
            11,
            MUTED,
            true,
        );
        if data.config.prizes.is_empty() {
            frame(dc, 671, 155, 335, 338, rgb(52, 70, 91));
            gift(dc, 838, 265, 62, "gift", GOLD);
            text(dc, "还没有奖品", 695, 329, 287, 19, WHITE, true);
            text(
                dc,
                "点击“奖品管理”添加图片和奖品",
                682,
                366,
                312,
                12,
                MUTED,
                true,
            );
        }
        for (i, p) in data.config.prizes.iter().skip(page * 6).take(6).enumerate() {
            tile(
                dc,
                p,
                671 + (i as i32 % 2) * 174,
                155 + (i as i32 / 2) * 127,
                cache,
            );
        }
        if data.config.prizes.len() > 6 {
            text(
                dc,
                &format!("{}/{}", page + 1, (data.config.prizes.len() + 5) / 6),
                810,
                518,
                60,
                12,
                MUTED,
                true,
            );
        }
    }
    SetMapMode(dc, MM_TEXT as i32);
    SetStretchBltMode(screen, HALFTONE);
    SetBrushOrgEx(screen, 0, 0, null_mut());
    StretchBlt(
        screen,
        0,
        0,
        width,
        height,
        dc,
        0,
        0,
        width * 2,
        height * 2,
        SRCCOPY,
    );
    SelectObject(dc, old);
    DeleteObject(bitmap as _);
    DeleteDC(dc);
    EndPaint(hwnd, &ps);
}

pub unsafe fn preview(hwnd: HWND, prize: Option<&Prize>, cache: &mut Pictures) {
    let mut ps = zeroed();
    let dc = BeginPaint(hwnd, &mut ps);
    let mut r = zeroed();
    GetClientRect(hwnd, &mut r);
    fill(dc, 0, 0, r.right, r.bottom, rgb(20, 33, 51));
    frame(dc, 0, 0, r.right - 1, r.bottom - 1, rgb(101, 117, 140));
    if let Some(p) = prize {
        let (color, _) = rarity(&p.rarity);
        if !image(dc, &p.image, 8, 7, r.right - 16, r.bottom - 34, cache) {
            gift(dc, r.right / 2, (r.bottom - 25) / 2, 38, &p.icon, color);
        }
        text(
            dc,
            if p.image.is_empty() {
                "未上传图片"
            } else {
                "图片预览"
            },
            0,
            r.bottom - 24,
            r.right,
            11,
            color,
            true,
        );
    }
    EndPaint(hwnd, &ps);
}

pub unsafe fn button(item: &DRAWITEMSTRUCT, title: &str, primary: bool) {
    let dc = item.hDC;
    let r = item.rcItem;
    let w = r.right - r.left;
    let h = r.bottom - r.top;
    let disabled = item.itemState & ODS_DISABLED != 0;
    let pressed = item.itemState & ODS_SELECTED != 0;
    let (a, b, border, color) = if disabled {
        (
            (25, 35, 49),
            (17, 27, 39),
            rgb(47, 61, 78),
            rgb(96, 109, 123),
        )
    } else if primary {
        if pressed {
            ((107, 78, 35), (155, 116, 54), GOLD, WHITE)
        } else {
            ((195, 159, 91), (128, 93, 40), GOLD, rgb(255, 246, 220))
        }
    } else {
        (
            (32, 51, 75),
            (17, 32, 53),
            rgb(80, 107, 139),
            rgb(204, 220, 235),
        )
    };
    gradient(dc, 0, 0, w, h, a, b);
    frame(dc, 0, 0, w - 1, h - 1, border);
    if primary {
        frame(dc, 3, 3, w - 7, h - 7, rgb(178, 145, 83));
    }
    let size = if h >= 40 { 18 } else { 12 };
    text(dc, title, 4, (h - size - 4) / 2, w - 8, size, color, true);
    if item.itemState & ODS_FOCUS != 0 {
        let mut f = r;
        f.left += 6;
        f.top += 6;
        f.right -= 6;
        f.bottom -= 6;
        DrawFocusRect(dc, &f);
    }
}

pub unsafe fn toggle(hwnd: HWND, label: &str) {
    let mut ps = zeroed();
    let dc = BeginPaint(hwnd, &mut ps);
    let mut r = zeroed();
    GetClientRect(hwnd, &mut r);
    fill(dc, 0, 0, r.right, r.bottom, BACKGROUND);
    let top = (r.bottom - 13) / 2;
    frame(dc, 1, top, 13, 13, MUTED);
    if SendMessageW(hwnd, BM_GETCHECK, 0, 0) == BST_CHECKED as isize {
        fill(dc, 3, top + 2, 10, 10, GOLD);
        line(dc, 5, top + 6, 7, top + 9, BACKGROUND, 1);
        line(dc, 7, top + 9, 12, top + 4, BACKGROUND, 1);
    }
    text(
        dc,
        label,
        21,
        (r.bottom - 16) / 2,
        r.right - 23,
        13,
        WHITE,
        false,
    );
    if GetFocus() == hwnd {
        DrawFocusRect(dc, &r);
    }
    EndPaint(hwnd, &ps);
}
