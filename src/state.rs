use std::sync::{OnceLock, RwLock};

use crate::registry::{all, theme};
use crate::theme::ThemeId;
use crate::themes;

// ---------------------------------------------------------------------------
// 当前主题状态 + 持久化
// ---------------------------------------------------------------------------

static ACTIVE: std::sync::LazyLock<RwLock<crate::theme::Theme>> =
    std::sync::LazyLock::new(|| RwLock::new(themes::SCIFI()));
/// 持久化文件路径（应用启动时注入；未注入 = 不持久化）。
static STORE: OnceLock<std::path::PathBuf> = OnceLock::new();

/// 注入持久化文件路径（应用数据目录下的 ui-theme.json）。启动时调用一次，
/// 之后 [`set`] 写 / [`load`] 读这个文件。
pub fn set_persist_path(path: std::path::PathBuf) {
    let _ = STORE.set(path);
}

/// 当前激活的主题（快照，克隆一份；读取建议走 token 函数，零分配）。
pub fn current() -> crate::theme::Theme {
    ACTIVE.read().expect("gpui-theme lock poisoned").clone()
}

pub fn id() -> ThemeId {
    current().id
}

/// 循环切换目标：all() 里的下一个主题（标题栏循环切换 chip 用）。
pub fn next() -> ThemeId {
    let all = all();
    let idx = all.iter().position(|&t| t == id()).unwrap_or(0);
    all[(idx + 1) % all.len()]
}

/// 切换主题并持久化（未注入持久化路径则只改内存）。调用方随后要触发
/// 重渲染（`cx.notify()` / `window.refresh()`）。
pub fn set(id: ThemeId) {
    let Some(t) = theme(id) else {
        return; // 未注册的句柄：忽略，保持当前主题
    };
    // 手动选择退出自动跟随（用户意图优先；重新 set_appearance_pair 再开）。
    *AUTO_FOLLOW.write().expect("gpui-theme auto poisoned") = false;
    *ACTIVE.write().expect("gpui-theme lock poisoned") = t;
    persist_active(id);
}

/// 应用一个主题但不持久化（应用自己的默认主题用；用户显式选择才落盘）。
pub fn set_default(id: ThemeId) {
    if let Some(t) = theme(id) {
        *ACTIVE.write().expect("gpui-theme lock poisoned") = t;
    }
}

/// 落盘当前主题（自动跟随切换时同步 ui-theme.json，重启后恢复一致）。
fn persist_active(id: ThemeId) {
    if let Some(path) = STORE.get() {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let json = serde_json::json!({ "schema": 1, "ui_theme": id.as_str() });
        let _ = std::fs::write(path, json.to_string());
    }
}

// ---- 系统深浅色联动（auto 模式）----
// 主题声明一对 深色端/浅色端（dark_theme, light_theme）后跟随 macOS
// 外观自动切换；用户在 UI 里手动选主题即退出 auto（重新调用
// set_appearance_pair 再次开启）。system_dark 的默认值是 true（深色），
// 应用在外观回调 / 轮询里调 set_system_dark 纠正。

static APPEARANCE_PAIR: RwLock<Option<(ThemeId, ThemeId)>> = RwLock::new(None);
static AUTO_FOLLOW: RwLock<bool> = RwLock::new(false);
static SYSTEM_DARK: RwLock<bool> = RwLock::new(true);

/// 声明 (深色端, 浅色端) 配对并**开启**自动跟随；立即按当前系统外观
/// 应用对应端（并落盘）。用户随后手动选主题会退出 auto。
pub fn set_appearance_pair(dark: ThemeId, light: ThemeId) {
    *APPEARANCE_PAIR.write().expect("gpui-theme pair poisoned") = Some((dark, light));
    *AUTO_FOLLOW.write().expect("gpui-theme auto poisoned") = true;
    let target = if *SYSTEM_DARK.read().expect("poisoned") {
        dark
    } else {
        light
    };
    if let Some(t) = theme(target) {
        *ACTIVE.write().expect("gpui-theme lock poisoned") = t;
        persist_active(target);
    }
}

/// 注册外观配对并开启自动跟随，但**不立即切换**——启动恢复持久化主题时用：
/// 尊重用户上次的选择，只绑定之后的系统外观变化。
pub fn set_appearance_pair_follow_only(dark: ThemeId, light: ThemeId) {
    *APPEARANCE_PAIR.write().expect("gpui-theme pair poisoned") = Some((dark, light));
    *AUTO_FOLLOW.write().expect("gpui-theme auto poisoned") = true;
}

/// 关闭自动跟随（set 手动选主题时内部调用）。
pub fn disable_auto() {
    *AUTO_FOLLOW.write().expect("gpui-theme auto poisoned") = false;
}

/// 是否正在自动跟随系统外观。
pub fn auto_following() -> bool {
    *AUTO_FOLLOW.read().expect("gpui-theme auto poisoned")
}

/// 系统外观回调（应用在外观变化通知 / 轮询里调用）。auto 开启时切到
/// 配对的对应端；同时更新缓存供下次 set_appearance_pair 使用。
pub fn set_system_dark(dark: bool) {
    let changed = {
        let mut flag = SYSTEM_DARK.write().expect("poisoned");
        let changed = *flag != dark;
        *flag = dark;
        changed
    };
    if !changed {
        return;
    }
    if auto_following()
        && let Some((dark_id, light_id)) = *APPEARANCE_PAIR.read().expect("poisoned")
    {
        let target = if dark { dark_id } else { light_id };
        if let Some(t) = theme(target) {
            *ACTIVE.write().expect("gpui-theme lock poisoned") = t;
            persist_active(target);
        }
    }
}

/// 启动时恢复持久化的主题选择（缺失 / 损坏 / 未注入路径 / id 未注册时
/// 返回 None，应用可据此落回自己的默认主题或迁移旧配置）。
pub fn load() -> Option<ThemeId> {
    let path = STORE.get()?;
    let text = std::fs::read_to_string(path).ok()?;
    let v = serde_json::from_str::<serde_json::Value>(&text).ok()?;
    let s = v.get("ui_theme")?.as_str()?;
    let id = ThemeId::from_str(s)?;
    set(id);
    Some(id)
}
