use serde::{Deserialize, Serialize};

use crate::color::hex_color;
use crate::registry::{builtins, with_registry};

// ---------------------------------------------------------------------------
// ThemeId：注册表槽位句柄（Copy，应用侧可放心放进参数/结构体）
// ---------------------------------------------------------------------------

/// 主题 id —— 注册表的**槽位句柄**（内部是 u32 下标），不是枚举：
/// 内置主题以关联常量提供（[`ThemeId::MIDNIGHT`] … [`ThemeId::PICO8`]），
/// 自定义主题经 [`register_theme`](crate::register_theme) /
/// [`load_user_themes`](crate::load_user_themes) 注册后获得新句柄。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ThemeId(pub(crate) u32);

pub const MIDNIGHT: ThemeId = ThemeId(0);
pub const SCIFI: ThemeId = ThemeId(1);
pub const PIXEL8: ThemeId = ThemeId(2);
pub const PHOSPHOR: ThemeId = ThemeId(3);
pub const FAMICOM: ThemeId = ThemeId(4);
pub const GAMEBOY: ThemeId = ThemeId(5);
pub const PICO8: ThemeId = ThemeId(6);

impl ThemeId {
    /// 内置主题的关联常量别名（与根级 `MIDNIGHT` 等同值）。
    pub const MIDNIGHT: ThemeId = MIDNIGHT;
    pub const SCIFI: ThemeId = SCIFI;
    pub const PIXEL8: ThemeId = PIXEL8;
    pub const PHOSPHOR: ThemeId = PHOSPHOR;
    pub const FAMICOM: ThemeId = FAMICOM;
    pub const GAMEBOY: ThemeId = GAMEBOY;
    pub const PICO8: ThemeId = PICO8;

    /// 主题 id 字符串（持久化文件里存的就是它）。返回 `String`
    /// （自定义主题的 id 不是 'static）。
    pub fn as_str(self) -> String {
        with_registry(|r| {
            r.get(self.0 as usize)
                .map(|e| e.id.clone())
                .unwrap_or_default()
        })
    }

    /// 由 id 字符串找回句柄（未知 id → None）。自定义主题需已注册。
    // 与 [`std::str::FromStr`] 同名是刻意为之（调用点写法自然）；返回
    // Option 而非 Result，且 anyemu 等外部调用方直接 `ThemeId::from_str`，
    // 改成 trait impl 会破坏调用点。
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Option<Self> {
        builtins();
        with_registry(|r| r.iter().position(|e| e.id == s).map(|i| ThemeId(i as u32)))
    }

    /// 全部已注册主题（根级 [`all`](crate::all) 的关联别名，调用点写法自然）。
    pub fn all() -> Vec<ThemeId> {
        crate::registry::all()
    }

    /// 展示名。
    pub fn label(self) -> String {
        with_registry(|r| {
            r.get(self.0 as usize)
                .map(|e| e.label.clone())
                .unwrap_or_default()
        })
    }
}

// ---------------------------------------------------------------------------
// Theme：一整套设计 token
// ---------------------------------------------------------------------------

/// 一整套设计 token（所有主题的字段并集，`Clone`，读取靠 token 函数）。
///
/// 四段取色层次：`bg`（全局）→ `surface`（卡片/面板）→ `surface2`
/// （次级面板：按钮、徽章底）→ `surface_hover`（悬停）；`sunken` 比
/// `bg` 更深（列表井、日志井）。带 alpha 的派生色用 [`with_alpha`](crate::with_alpha)
/// 表达。颜色在 serde 里是 `"0x…"` 字符串（手写主题文件友好）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    #[serde(skip, default = "ThemeId::default")]
    pub id: ThemeId,
    // ---- 配色 ----
    /// 全局背景。
    #[serde(with = "hex_color")]
    pub bg: u32,
    /// 卡片 / 弹层面板底色。
    #[serde(with = "hex_color")]
    pub surface: u32,
    /// 次级面板（按钮、徽章底，介于 surface 与 surface_hover 之间）。
    #[serde(with = "hex_color")]
    pub surface2: u32,
    /// 悬停时的面板底色。
    #[serde(with = "hex_color")]
    pub surface_hover: u32,
    /// 更深一层（列表井、日志井、状态栏）。
    #[serde(with = "hex_color")]
    pub sunken: u32,
    /// 常规细描边。必须是不透明的 `0xRRGGBB`：应用一律按 `rgb(border())` 取色。
    #[serde(with = "hex_color")]
    pub border: u32,
    /// 悬停 / 聚焦时的描边（同样不透明）。
    #[serde(with = "hex_color")]
    pub border_bright: u32,
    /// 主强调色。
    #[serde(with = "hex_color")]
    pub accent: u32,
    /// 激活态填充（暗强调）。
    #[serde(with = "hex_color")]
    pub accent_dim: u32,
    /// 主文字。
    #[serde(with = "hex_color")]
    pub text: u32,
    /// 次级文字。
    #[serde(with = "hex_color")]
    pub text_muted: u32,
    /// 最弱文字（占位、极次要信息）。
    #[serde(with = "hex_color")]
    pub text_faint: u32,
    pub ok: u32,
    pub warn: u32,
    pub danger: u32,
    // ---- 带透明度的派生色 ----
    /// 弹层背景（压暗全屏）。
    #[serde(with = "hex_color")]
    pub scrim: u32,
    /// 强调发丝线（面板顶部 / 分隔处）。
    #[serde(with = "hex_color")]
    pub hairline: u32,
    /// 弹层面板底色（略透明）。
    #[serde(with = "hex_color")]
    pub panel: u32,
    /// 提示 toast 底色。
    #[serde(with = "hex_color")]
    pub toast_bg: u32,
    /// 调试 HUD 底色。
    #[serde(with = "hex_color")]
    pub hud_bg: u32,
    // ---- 组件样式 token（第 2 层：形状 / 密度）----
    /// 小控件圆角（复选框、迷你按钮）。
    pub r_sm: f32,
    /// 按钮 / chip / 中号面板圆角。
    pub r_md: f32,
    /// 卡片 / 区块 / 弹层圆角。
    pub r_lg: f32,
    /// 控件水平内边距（紧凑主题更小）。
    pub ctrl_px: f32,
    /// 控件垂直内边距。
    pub ctrl_py: f32,
    /// 小间距（行内元素、图标与文字）。
    pub gap_sm: f32,
    /// 中间距（区块内元素、卡片间距）。
    pub gap_md: f32,
    /// 大间距（分组之间）。
    pub gap_lg: f32,
    /// 页面留白（主容器 padding）。
    pub page_pad: f32,
    // ---- 布尔与字体 ----
    /// 弹层是否带投影。8bit / 终端 / 掌机主题关闭（硬边美学）。
    pub shadow: bool,
    /// 浅色主题（唯一：奶白）。组件主题映射按此选 Light/Dark 模式。
    pub light: bool,
    /// 等宽字体**符号名**（经 [`register_font`](crate::register_font) 解析为真实 family；
    /// 未注册的符号原样透传）。内置："Menlo" / "fusion-pixel-mono"。
    pub mono: String,
    /// 正文 / 界面字体**符号名**。`None` = 跟随系统默认。
    pub body_font: Option<String>,
}

impl Theme {
    /// 校验token在合理域内（注册时调用，坏数据早失败）。
    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.r_md < self.r_sm || self.r_lg < self.r_md {
            return Err("圆角应满足 r_sm ≤ r_md ≤ r_lg".into());
        }
        if self.bg == 0 || self.text == 0 || self.accent == 0 {
            return Err("bg / text / accent 不能为 0".into());
        }
        if self.mono.is_empty() {
            return Err("mono 字体符号不能为空".into());
        }
        if !(self.gap_sm <= self.gap_md && self.gap_md <= self.gap_lg) {
            return Err("间距应满足 gap_sm ≤ gap_md ≤ gap_lg".into());
        }
        Ok(())
    }
}
