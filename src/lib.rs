//! gpui-theme — GPUI 应用的运行时多主题库（框架无关核心）。
//!
//! 分层设计（谁放哪里）：
//! - **本 crate**：主题数据（[`Theme`] token 集）、主题注册表（内置 7 套 +
//!   运行时注册自定义主题）、当前主题状态、持久化（ui-theme.json）。
//!   **零 gpui 依赖** —— token 函数（[`bg()`] / [`accent()`] / …）返回
//!   `u32` / `f32` 原始值，任何 GPUI 发行版（gpui 0.2 / gpui-kit…）都能
//!   包一层 `rgb()` 使用。
//! - **应用侧**：`rgb(token)` 包装、gpui 耦合的组件层（chip / modal /
//!   组件主题映射 / 内嵌字体注册）留在各自项目里。
//!
//! # 扩展性
//!
//! - **自定义主题**：[`register_theme`]（代码注册）或
//!   [`load_user_themes`]（扫描目录里的 JSON 主题文件）注册后，
//!   [`ThemeId::all`] 自动收录——菜单 / 设置页 / 循环切换无需改动。
//! - **可访问性**：[`contrast_ratio`]（WCAG 相对亮度对比度）供主题作者
//!   与测试校验文字可读性；内置主题的对比度由本 crate 的测试兜底。
//! - **主题文件格式**：`{"id": "...", "label": "...", "theme": {...}}`，
//!   颜色写成 `"0x…"` 十六进制字符串；字段缺失 / 解析失败的文件整体跳过。
//!
//! # 生命周期
//!
//! 启动时 [`set_persist_path`] + [`load`]（恢复持久化选择）；自定义主题
//! 目录在 [`load`] **之前**用 [`load_user_themes`] 扫描，否则持久化的
//! 自定义 id 找不到对应主题。切换 = [`set`] + 触发重渲染
//! （`cx.notify()` / `window.refresh()`）——render 里读 token 函数，
//! 下一帧即换肤。
//!
//! 单色系主题（磷光 / GameBoy）的 ok/warn/danger 没有红黄绿可用，按终端
//! 惯例在主题色系内以色相微差 + 亮度区分（danger 用近白 = 反白报警）。

mod color;
mod registry;
mod state;
mod theme;
mod themes;
mod tokens;

pub use color::{contrast_ratio, relative_luminance, rgb24, with_alpha};
pub use registry::{all, load_user_themes, register_font, register_theme, theme};
pub use state::{
    auto_following, current, disable_auto, id, load, next, set, set_appearance_pair,
    set_appearance_pair_follow_only, set_default, set_persist_path, set_system_dark,
};
pub use theme::{FAMICOM, GAMEBOY, MIDNIGHT, PHOSPHOR, PICO8, PIXEL8, SCIFI, Theme, ThemeId};
pub use tokens::{
    accent, accent_dim, bg, body_font, border, border_bright, ctrl_px, ctrl_py, danger, gap_lg,
    gap_md, gap_sm, hairline, hud_bg, light, mono, mono_symbol, ok, page_pad, panel, r_lg, r_md,
    r_sm, scrim, shadow_on, sunken, surface, surface_hover, surface2, text, text_faint, text_muted,
    toast_bg, warn,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::{ThemeFile, resolve_font};
    use serde::{Deserialize, Serialize};

    /// 这些测试共享进程级 static（注册表 / ACTIVE / STORE），串行执行。
    static TEST_MUTEX: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        TEST_MUTEX.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// 内置主题字段健全 + id 往返 + 浅色主题唯一。
    #[test]
    fn themes_are_well_formed() {
        let _g = lock();
        for &id in &all() {
            let t = theme(id).expect("内置主题必须已注册");
            assert_eq!(t.id, id);
            assert_eq!(ThemeId::from_str(&id.as_str()), Some(id));
            assert!(t.bg != 0 && t.accent != 0 && t.text != 0);
            assert!(t.r_md >= t.r_sm && t.r_lg >= t.r_md);
            assert_eq!(t.light, id == FAMICOM);
        }
    }

    /// 可访问性：正文对 bg ≥ 4.5（WCAG AA），次级文字对 bg / surface ≥ 3.0。
    /// 单色系主题（磷光 / GameBoy）的语义色靠亮度区分，这里一并兜底。
    #[test]
    fn builtin_themes_meet_contrast() {
        let _g = lock();
        for &id in &all() {
            let t = theme(id).unwrap();
            let name = t.id.label();
            assert!(
                contrast_ratio(t.text, t.bg) >= 4.5,
                "{name}: text 对 bg 对比度不足"
            );
            assert!(
                contrast_ratio(t.text_muted, t.bg) >= 3.0,
                "{name}: text_muted 对 bg 对比度不足"
            );
            assert!(
                contrast_ratio(t.text_muted, t.surface) >= 3.0,
                "{name}: text_muted 对 surface 对比度不足"
            );
        }
    }

    /// 自定义主题：注册进 all()、覆盖同 id 时槽位稳定。
    #[test]
    fn register_custom_theme() {
        let _g = lock();
        let mut t = theme(SCIFI).unwrap();
        t.accent = 0xff8800;
        let before = all().len();
        let id = register_theme("sunset", "日落", t.clone());
        assert_eq!(all().len(), before + 1);
        assert_eq!(theme(id).unwrap().accent, 0xff8800);
        // 覆盖：槽位不变
        let id2 = register_theme("sunset", "日落2", t.clone());
        assert_eq!(id, id2);
        assert_eq!(all().len(), before + 1);
        assert_eq!(id2.label(), "日落2");
    }

    /// 主题文件：写一个 JSON 主题文件 → 扫描注册 → 内容正确；坏文件跳过。
    #[test]
    fn load_user_theme_files() {
        let _g = lock();
        let dir = std::env::temp_dir().join("gpui-theme-user-themes-test");
        std::fs::create_dir_all(&dir).unwrap();
        let t = theme(SCIFI).unwrap();
        let accent = t.accent;
        let file = ThemeFile {
            id: "ocean".into(),
            label: "海洋".into(),
            theme: t,
        };
        std::fs::write(
            dir.join("ocean.json"),
            serde_json::to_string_pretty(&file).unwrap(),
        )
        .unwrap();
        std::fs::write(dir.join("broken.json"), "{ not json").unwrap();

        let before = all().len();
        let n = load_user_themes(&dir);
        assert_eq!(n, 1);
        assert_eq!(all().len(), before + 1);
        let id = ThemeId::from_str("ocean").unwrap();
        assert_eq!(id.label(), "海洋");
        // 颜色 hex 字符串能还原（serde 往返）
        let ocean = theme(id).unwrap();
        assert_eq!(ocean.accent, accent);
    }

    /// 持久化往返：注入临时路径后切换主题能落盘并能恢复。
    #[test]
    fn persist_roundtrip() {
        let _g = lock();
        let dir = std::env::temp_dir().join("gpui-theme-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ui-theme.json");
        let _ = std::fs::remove_file(&path);
        set_persist_path(path.clone());

        set(GAMEBOY);
        assert_eq!(id(), GAMEBOY);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("gameboy"));
        assert!(text.contains("schema")); // 版本号写入

        let _ = std::fs::remove_file(&path);
    }

    /// 深浅色联动：配对 + 系统外观切换自动换端；手动 set 退出 auto。
    #[test]
    fn appearance_auto_follow() {
        let _g = lock();
        set_appearance_pair(SCIFI, FAMICOM);
        assert!(auto_following());
        set_system_dark(true);
        assert_eq!(id(), SCIFI);
        set_system_dark(false);
        assert_eq!(id(), FAMICOM);
        set_system_dark(true);
        assert_eq!(id(), SCIFI);
        // 手动选择退出 auto
        set(PIXEL8);
        assert!(!auto_following());
        set_system_dark(false);
        assert_eq!(id(), PIXEL8); // 不再跟随
        // 重新开启（system_dark 缓存此刻是 false → 落到浅色端）
        set_appearance_pair(SCIFI, FAMICOM);
        assert!(auto_following());
        assert_eq!(id(), FAMICOM);
        set_system_dark(true);
        assert_eq!(id(), SCIFI);
    }

    /// token 归一化：24 位原样透传，32 位（自带 alpha，如 panel）剥掉 alpha 取回 RGB。
    #[test]
    fn rgb24_normalization() {
        assert_eq!(rgb24(0x16304c), 0x16304c);
        assert_eq!(rgb24(0x000000), 0x000000);
        assert_eq!(rgb24(0xFFFFFF16), 0xFFFFFF);
        assert_eq!(rgb24(0x0a1220f7), 0x0a1220);
    }

    /// 字体符号解析：注册后返回真实 family，未注册透传符号本身。
    #[test]
    fn font_symbol_resolution() {
        let _g = lock();
        register_font("fusion-pixel-mono", "Fusion Pixel 12px Mono zh-Hans");
        assert_eq!(
            resolve_font("fusion-pixel-mono"),
            "Fusion Pixel 12px Mono zh-Hans"
        );
        // 未注册：原样透传（交给 GPUI 的字体回落）
        assert_eq!(resolve_font("menlo"), "menlo");
    }

    /// hex serde：接受 "0x…" / "#…" / 裸 hex，序列化为 "0x…8 位"。
    #[test]
    fn hex_color_serde() {
        #[derive(Serialize, Deserialize)]
        struct C(#[serde(with = "crate::color::hex_color")] u32);
        let c: C = serde_json::from_str("\"#ff004d\"").unwrap();
        assert_eq!(c.0, 0xff004d);
        let c: C = serde_json::from_str("\"0x00e436\"").unwrap();
        assert_eq!(c.0, 0x00e436);
        assert_eq!(
            serde_json::to_string(&C(with_alpha(0x101018, 0xd6))).unwrap(),
            "\"0x101018d6\""
        );
    }
}
