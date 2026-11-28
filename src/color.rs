// ---------------------------------------------------------------------------
// 颜色工具
// ---------------------------------------------------------------------------

/// 给 RGB 颜色（`0xRRGGBB`）bake 一个 alpha，得到 `0xRRGGBBAA`。
/// 派生透明色（scrim / toast 底等）统一用它表达，替代散落的魔法数。
pub const fn with_alpha(rgb: u32, alpha: u32) -> u32 {
    (rgb << 8) | (alpha & 0xff)
}

/// 把 token 归一化成 24 位 RGB。多数 token 是 `0xRRGGBB`；带 alpha 的派生色
/// （panel / scrim / toast_bg 等）是 `0xRRGGBBAA`。在 `<< 8` 派生透明度、或喂给
/// `rgb()`（只取低 24 位，会把颜色字节错位）之前，一律先过这里——喂 `rgba()`
/// 的整色场景不要用它。
pub const fn rgb24(token: u32) -> u32 {
    if token > 0xFFFFFF { token >> 8 } else { token }
}

/// WCAG 相对亮度（sRGB 线性化），0.0（黑）- 1.0（白）。颜色可带
/// `0xRRGGBB` 或 `0xRRGGBBAA`（alpha 被忽略，做不透明对比度假设）。
pub fn relative_luminance(color: u32) -> f64 {
    fn channel(v: u32) -> f64 {
        let c = (v as f64) / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }
    let (r, g, b) = (
        channel((color >> 16) & 0xff),
        channel((color >> 8) & 0xff),
        channel(color & 0xff),
    );
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// WCAG 对比度（1.0 - 21.0）。正文文字建议 ≥ 4.5，次级文字 ≥ 3.0。
pub fn contrast_ratio(a: u32, b: u32) -> f64 {
    let (la, lb) = (relative_luminance(a), relative_luminance(b));
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

// ---------------------------------------------------------------------------
// 颜色的 serde：写成 "0x…" 十六进制字符串（人类可读、可手写主题文件）
// ---------------------------------------------------------------------------

pub(crate) mod hex_color {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(v: &u32, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&format!("0x{v:08x}"))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
        let s = String::deserialize(d)?;
        let hex = s
            .trim()
            .trim_start_matches("0x")
            .trim_start_matches("0X")
            .trim_start_matches('#');
        u32::from_str_radix(hex, 16).map_err(serde::de::Error::custom)
    }
}
