# gpui-theme

GPUI 应用的运行时多主题库（框架无关核心）。**零 gpui 依赖**——token 函数
返回 `u32` / `f32` 原始值，任何 GPUI 发行版（gpui 0.2 / gpui-kit…）都能包
一层 `rgb()` 使用。目前被 anyemu、autokey 与 padnav（padnav-gpui）三个项目共享。
最低 Rust 版本 1.98（`rust-version`，与 padnav 系列统一）。

内置 7 套主题：**暗夜 / 科幻 / 8bit / 磷光 / 奶白（浅色）/ GameBoy / PICO-8**。

## 应用接入（三步）

```rust
// 1. 启动时：注入持久化路径 + 恢复选择 + 落回自己的默认主题
gpui_theme::set_persist_path(data_dir.join("ui-theme.json"));
if gpui_theme::load().is_none() {
    gpui_theme::set_default(gpui_theme::ThemeId::MIDNIGHT);
}
// （可选）注册字体符号 → 真实 family；未注册的符号原样透传给 GPUI 回落
gpui_theme::register_font("fusion-pixel-mono", "Fusion Pixel 12px Mono zh-Hans");
// （可选）扫描用户自定义主题目录
gpui_theme::load_user_themes(&data_dir.join("themes"));

// 2. 切换主题（UI 事件里）
gpui_theme::set(theme_id);
cx.notify(); // 下一帧 render 读 token 函数即换肤

// 3. 渲染里取色（token 函数返回原始值，自行 rgb()）
div().bg(rgb(gpui_theme::bg())).text_color(rgb(gpui_theme::text()))
```

**系统深浅色联动**（可选）：声明配对后跟随系统外观自动换端；用户手动
`set()` 即退出 auto，重新 `set_appearance_pair` 再开。

```rust
gpui_theme::set_appearance_pair(gpui_theme::SCIFI, gpui_theme::FAMICOM);
// 在外观回调 / 轮询里：
gpui_theme::set_system_dark(window.appearance() == WindowAppearance::Dark);
```

## 自定义主题文件

目录下的每个 `*.json` 一个主题（`load_user_themes` 扫描注册，菜单 / 设置页
**自动收录**，无需改代码）：

```json
{
  "id": "sunset",
  "label": "日落",
  "theme": {
    "bg": "0x16141f",        "surface": "0x201d30",     "surface2": "0x242038",
    "surface_hover": "0x2a2640", "sunken": "0x100e19",
    "border": "0x4a4270",    "border_bright": "0x8a7cb8",
    "accent": "0xffcd75",    "accent_dim": "0x4f3f1d",
    "text": "0xeee6d5",      "text_muted": "0x918aa8",  "text_faint": "0x655d80",
    "ok": "0x7cc74f",        "warn": "0xff9e4a",        "danger": "0xe05d5d",
    "scrim": "0x0a0812cc",   "hairline": "0xffcd75b8",  "panel": "0x201d30f7",
    "toast_bg": "0x201d30e8","hud_bg": "0x16141fd6",
    "r_sm": 0.0, "r_md": 0.0, "r_lg": 0.0,
    "ctrl_px": 8.0, "ctrl_py": 3.0,
    "shadow": false, "light": false,
    "mono": "fusion-pixel-mono", "body_font": null
  }
}
```

- 颜色接受 `"0x…"` / `"#…"` / 裸 hex；8 位含 alpha
- `mono` / `body_font` 是字体**符号名**（应用 `register_font` 解析到真实
  family；未注册的符号原样透传，由 GPUI 回落到默认字体）
- 解析失败 / 字段缺失 / 校验不过的单个文件整体跳过，不影响其余

## 设计边界

| 层 | 内容 | 位置 |
|---|---|---|
| 数据 + 状态 + 持久化 | `Theme` token 集、注册表、ACTIVE、ui-theme.json | **本 crate** |
| 字体注册 | 内嵌 TTF 注册进文本系统、符号 → family | 应用侧 |
| 组件层 | chip / modal / tooltip / 组件主题映射 | 应用侧 |

**token 层次**：色彩（bg→surface→surface2→surface_hover / sunken）→ 形状
与密度（r_sm/r_md/r_lg、ctrl_px/ctrl_py、shadow）→ **间距系统**
（gap_sm/gap_md/gap_lg、page_pad——紧凑主题整页收紧）→ 字体（符号）。
结构重排（左右/上下信息架构）不建议进主题——那是用户设置的领域。
`light` 标记浅色主题（组件主题映射按此选 Light/Dark 模式）。

**可访问性**：`contrast_ratio()`（WCAG）公开工具；内置主题的对比度由
测试兜底（正文 ≥ 4.5、次级 ≥ 3.0）——新主题写出来对比度不够会测试失败。
