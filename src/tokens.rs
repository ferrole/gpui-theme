use crate::registry::resolve_font;
use crate::state::current;

// ---- token 函数：调用点零样板（`rgb(bg())`），不需要 cx ----

pub fn bg() -> u32 {
    current().bg
}
pub fn surface() -> u32 {
    current().surface
}
pub fn surface2() -> u32 {
    current().surface2
}
pub fn surface_hover() -> u32 {
    current().surface_hover
}
pub fn sunken() -> u32 {
    current().sunken
}
pub fn border() -> u32 {
    current().border
}
pub fn border_bright() -> u32 {
    current().border_bright
}
pub fn accent() -> u32 {
    current().accent
}
pub fn accent_dim() -> u32 {
    current().accent_dim
}
pub fn text() -> u32 {
    current().text
}
pub fn text_muted() -> u32 {
    current().text_muted
}
pub fn text_faint() -> u32 {
    current().text_faint
}
pub fn ok() -> u32 {
    current().ok
}
pub fn warn() -> u32 {
    current().warn
}
pub fn danger() -> u32 {
    current().danger
}
pub fn scrim() -> u32 {
    current().scrim
}
pub fn hairline() -> u32 {
    current().hairline
}
pub fn panel() -> u32 {
    current().panel
}
pub fn toast_bg() -> u32 {
    current().toast_bg
}
pub fn hud_bg() -> u32 {
    current().hud_bg
}
/// 等宽字体 family（符号经注册表解析后的真实名字，可直接喂 font_family）。
pub fn mono() -> String {
    resolve_font(&current().mono)
}
/// 正文 / 界面字体 family（None = 跟随系统默认）。
pub fn body_font() -> Option<String> {
    current().body_font.as_deref().map(resolve_font)
}
/// 等宽字体符号名（未经解析；判断主题用了哪套字体时用）。
pub fn mono_symbol() -> String {
    current().mono
}
pub fn r_sm() -> f32 {
    current().r_sm
}
pub fn r_md() -> f32 {
    current().r_md
}
pub fn r_lg() -> f32 {
    current().r_lg
}
pub fn ctrl_px() -> f32 {
    current().ctrl_px
}
pub fn ctrl_py() -> f32 {
    current().ctrl_py
}
pub fn gap_sm() -> f32 {
    current().gap_sm
}
pub fn gap_md() -> f32 {
    current().gap_md
}
pub fn gap_lg() -> f32 {
    current().gap_lg
}
pub fn page_pad() -> f32 {
    current().page_pad
}
pub fn shadow_on() -> bool {
    current().shadow
}
pub fn light() -> bool {
    current().light
}
