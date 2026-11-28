use serde::{Deserialize, Serialize};
use std::sync::{OnceLock, RwLock};

use crate::theme::{Theme, ThemeId};

// ---------------------------------------------------------------------------
// 注册表：内置 7 套 + 运行时注册
// ---------------------------------------------------------------------------

pub(crate) struct Entry {
    pub(crate) id: String,
    pub(crate) label: String,
    pub(crate) theme: Theme,
}

static REGISTRY: RwLock<Vec<Entry>> = RwLock::new(Vec::new());
static INIT: OnceLock<()> = OnceLock::new();

pub(crate) fn with_registry<T>(f: impl FnOnce(&Vec<Entry>) -> T) -> T {
    builtins();
    f(&REGISTRY.read().expect("gpui-theme registry poisoned"))
}

/// 注册内置主题（幂等，首次访问注册表时执行一次）。
pub(crate) fn builtins() {
    INIT.get_or_init(|| {
        let mut r = REGISTRY.write().expect("gpui-theme registry poisoned");
        for (id, label, theme) in [
            ("midnight", "暗夜", crate::themes::MIDNIGHT()),
            ("scifi", "科幻", crate::themes::SCIFI()),
            ("pixel8", "8bit", crate::themes::PIXEL8()),
            ("phosphor", "磷光", crate::themes::PHOSPHOR()),
            ("famicom", "奶白", crate::themes::FAMICOM()),
            ("gameboy", "GameBoy", crate::themes::GAMEBOY()),
            ("pico8", "PICO-8", crate::themes::PICO8()),
        ] {
            let slot = r.len() as u32;
            let mut theme = theme;
            theme.id = ThemeId(slot);
            r.push(Entry {
                id: id.into(),
                label: label.into(),
                theme,
            });
        }
    });
}

/// 注册（或覆盖）一个主题。id 已存在时**原地替换**（槽位与句柄保持稳定，
/// 已打开的 UI 引用不会失效）。`theme.id` 会被填入分配好的句柄。
/// 返回句柄。校验失败（圆角倒挂 / 关键色为 0）时 panic——坏主题数据
/// 应在开发期暴露，而不是运行时渲染出鬼画面。
pub fn register_theme(id: &str, label: &str, mut theme: Theme) -> ThemeId {
    builtins();
    if let Err(e) = theme.validate() {
        panic!("gpui-theme: 注册主题 `{id}` 失败：{e}");
    }
    let mut r = REGISTRY.write().expect("gpui-theme registry poisoned");
    if let Some(i) = r.iter().position(|e| e.id == id) {
        theme.id = ThemeId(i as u32);
        r[i] = Entry {
            id: id.into(),
            label: label.into(),
            theme,
        };
        return ThemeId(i as u32);
    }
    let slot = r.len() as u32;
    theme.id = ThemeId(slot);
    r.push(Entry {
        id: id.into(),
        label: label.into(),
        theme,
    });
    ThemeId(slot)
}

/// 主题文件（用户 / 应用投放的 JSON）。
#[derive(Serialize, Deserialize)]
pub(crate) struct ThemeFile {
    pub(crate) id: String,
    pub(crate) label: String,
    pub(crate) theme: Theme,
}

/// 扫描目录下的 `*.json` 主题文件并注册。返回成功注册的个数；
/// 解析失败 / 字段缺失 / 校验不过的单个文件跳过（不阻塞其余）。
///
/// 应在 [`load`](crate::load) 之前调用——持久化里可能存着自定义主题的 id，
/// 注册晚了会找不到。
pub fn load_user_themes(dir: &std::path::Path) -> usize {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    let mut n = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(file) = serde_json::from_str::<ThemeFile>(&text) else {
            continue;
        };
        register_theme(&file.id, &file.label, file.theme);
        n += 1;
    }
    n
}

/// 全部已注册主题（内置在前，自定义按注册顺序随后）。
pub fn all() -> Vec<ThemeId> {
    with_registry(|r| (0..r.len() as u32).map(ThemeId).collect())
}

/// 查一个主题的 token 集（未注册 → None）。
pub fn theme(id: ThemeId) -> Option<Theme> {
    with_registry(|r| r.get(id.0 as usize).map(|e| e.theme.clone()))
}

// ---------------------------------------------------------------------------
// 字体符号注册表
// ---------------------------------------------------------------------------
// Theme 里的 mono / body_font 存**符号名**（如 "fusion-pixel-mono"）：
// 字体是应用注册的资源（内嵌 TTF / 系统字体），crate 无法保证可用性，
// 因此只记符号，应用用 [`register_font`] 把符号解析到真实 family。
// 未注册的符号原样透传（交给 GPUI 的字体回落机制）。

static FONTS: std::sync::LazyLock<RwLock<std::collections::HashMap<String, String>>> =
    std::sync::LazyLock::new(|| RwLock::new(std::collections::HashMap::new()));

/// 注册字体符号 → 真实 family 名的映射（应用启动时调用；重复注册覆盖）。
pub fn register_font(symbol: &str, family: &str) {
    FONTS
        .write()
        .expect("gpui-theme fonts poisoned")
        .insert(symbol.to_string(), family.to_string());
}

pub(crate) fn resolve_font(symbol: &str) -> String {
    FONTS
        .read()
        .expect("gpui-theme fonts poisoned")
        .get(symbol)
        .cloned()
        .unwrap_or_else(|| symbol.to_string())
}
