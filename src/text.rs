//! Bilingual interface strings and rayui text in the gallery's 640×480 canvas.

use raylib_sys::Color;
pub use rayui::platform::fonts::Weight;
use rayui::{paint::Painter, platform::fonts, theme::Theme};

pub const BODY: Weight = Weight::Bold;
pub const TITLE_SIZE: f32 = 28.0;
pub const INFO_TITLE_SIZE: f32 = 22.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Zh,
    En,
}

impl Lang {
    pub fn from_env() -> Lang {
        match std::env::var("GIZLET_LANG") {
            Ok(v) if v.starts_with("en") => Lang::En,
            _ => Lang::Zh,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum T {
    AppName,
    All,
    View,
    Category,
    Quit,
    Back,
    About,
    Rotate,
    Zoom,
    Switch,
    AutoRotate,
    AutoOn,
    AutoOff,
    Info,
    Style,
    Animation,
    Reset,
    Studio,
    Clay,
    Wireframe,
    Normals,
    Authors,
    License,
    Source,
    Collection,
    Triangles,
    Vertices,
    Materials,
    Textures,
    Joints,
    Animations,
    Size,
    File,
    Changes,
    Loading,
    LoadFailed,
    NoAnimation,
    RestPose,
    AboutTitle,
    AboutBody,
    AboutCredits,
    AboutCode,
    OpenLicenses,
    Scroll,
    Sources,
    Choose,
}

pub const ALL: [T; 46] = [
    T::AppName,
    T::All,
    T::View,
    T::Category,
    T::Quit,
    T::Back,
    T::About,
    T::Rotate,
    T::Zoom,
    T::Switch,
    T::AutoRotate,
    T::AutoOn,
    T::AutoOff,
    T::Info,
    T::Style,
    T::Animation,
    T::Reset,
    T::Studio,
    T::Clay,
    T::Wireframe,
    T::Normals,
    T::Authors,
    T::License,
    T::Source,
    T::Collection,
    T::Triangles,
    T::Vertices,
    T::Materials,
    T::Textures,
    T::Joints,
    T::Animations,
    T::Size,
    T::File,
    T::Changes,
    T::Loading,
    T::LoadFailed,
    T::NoAnimation,
    T::RestPose,
    T::AboutTitle,
    T::AboutBody,
    T::AboutCredits,
    T::AboutCode,
    T::OpenLicenses,
    T::Scroll,
    T::Sources,
    T::Choose,
];

pub fn s(t: T, l: Lang) -> &'static str {
    let (zh, en) = match t {
        T::AppName => ("模型展馆", "Models Viewer"),
        T::All => ("全部", "All"),
        T::View => ("查看", "View"),
        T::Category => ("分类", "Category"),
        T::Quit => ("退出", "Quit"),
        T::Back => ("返回", "Back"),
        T::About => ("关于", "About"),
        T::Rotate => ("旋转", "Turn"),
        T::Zoom => ("缩放", "Zoom"),
        T::Switch => ("切换", "Next"),
        T::AutoRotate => ("自转", "Spin"),
        T::AutoOn => ("自动旋转：开", "Auto-rotate on"),
        T::AutoOff => ("自动旋转：关", "Auto-rotate off"),
        T::Info => ("信息", "Info"),
        T::Style => ("风格", "Style"),
        T::Animation => ("动画", "Animation"),
        T::Reset => ("复位", "Reset"),
        T::Studio => ("摄影棚", "Studio"),
        T::Clay => ("白模", "Clay"),
        T::Wireframe => ("线框", "Wireframe"),
        T::Normals => ("法线", "Normals"),
        T::Authors => ("作者", "Authors"),
        T::License => ("授权", "License"),
        T::Source => ("来源", "Source"),
        T::Collection => ("合集", "Collection"),
        T::Triangles => ("三角面", "Triangles"),
        T::Vertices => ("顶点", "Vertices"),
        T::Materials => ("材质", "Materials"),
        T::Textures => ("贴图", "Textures"),
        T::Joints => ("骨骼", "Joints"),
        T::Animations => ("动画", "Animations"),
        T::Size => ("尺寸", "Size"),
        T::File => ("文件", "File"),
        T::Changes => ("改动", "Changes"),
        T::Loading => ("加载中…", "Loading…"),
        T::LoadFailed => ("这个模型无法加载", "This model could not be loaded"),
        T::NoAnimation => ("这个模型没有动画", "This model has no animations"),
        T::RestPose => ("静止姿态", "Rest pose"),
        T::AboutTitle => ("关于模型展馆", "About Models Viewer"),
        T::AboutBody => (
            "在掌机上把玩开源社区的 3D 模型。每个模型都可以免费使用、修改和再分发。",
            "Turn over 3D models from the open community on your handheld. Every one is free to use, change and share.",
        ),
        T::AboutCredits => (
            "按 X 查看每个模型的作者、来源、授权和我们做过的改动。",
            "Press X on any model for its authors, source, license and what was changed for the handheld.",
        ),
        T::AboutCode => ("代码以 MIT 许可开源", "The code is open source under the MIT license"),
        T::OpenLicenses => ("全部采用 CC0 或 CC BY 4.0 授权", "All CC0 or CC BY 4.0"),
        T::Scroll => ("滚动", "Scroll"),
        T::Sources => ("模型来源", "Where the models come from"),
        T::Choose => ("选择", "Choose"),
    };
    match l {
        Lang::Zh => zh,
        Lang::En => en,
    }
}

pub fn count(n: usize, l: Lang) -> String {
    match l {
        Lang::Zh => format!("{n} 个模型"),
        Lang::En if n == 1 => "1 model".to_string(),
        Lang::En => format!("{n} models"),
    }
}

/// Thousands separated with commas, in both languages.
pub fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub fn bytes(n: u64) -> String {
    if n >= 1024 * 1024 {
        format!("{:.1} MB", n as f64 / 1048576.0)
    } else {
        format!("{} KB", n.div_ceil(1024))
    }
}

/// Metres as centimetres, or metres from two metres up.
pub fn dimensions(size: [f32; 3]) -> String {
    let largest = size.iter().copied().fold(0.0, f32::max);
    if largest >= 2.0 {
        format!("{:.1} × {:.1} × {:.1} m", size[0], size[1], size[2])
    } else {
        let cm = size.map(|v| v * 100.0);
        let fmt = |v: f32| if v < 10.0 { format!("{v:.1}") } else { format!("{v:.0}") };
        format!("{} × {} × {} cm", fmt(cm[0]), fmt(cm[1]), fmt(cm[2]))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// rayui text atop the app's existing Camera2D canvas transform.
pub struct Fonts(Painter);

impl Fonts {
    pub fn new(zoom: f32, catalog: &crate::catalog::Catalog) -> Fonts {
        let labels = ALL.into_iter().flat_map(|label| [s(label, Lang::Zh), s(label, Lang::En)]);
        let categories =
            catalog.categories.iter().flat_map(|category| [category.title.en.as_str(), &category.title.zh]);
        let entries = catalog.models.iter().flat_map(|model| {
            [&model.title.en, &model.title.zh, &model.changes.en, &model.changes.zh, &model.collection, &model.source]
                .into_iter()
                .chain(&model.authors)
                .chain(&model.licenses)
                .chain(&model.stats.animations)
                .map(String::as_str)
        });
        let seed = labels.chain(categories).chain(entries).chain(["个模型▶"]);
        let mut painter = Painter::new(fonts::Fonts::new(seed), Theme::default());
        painter.dpi *= zoom;
        painter.scale = 1.0;
        for size in [TITLE_SIZE, INFO_TITLE_SIZE] {
            for label in [T::AppName, T::AboutTitle] {
                painter.prewarm_text(s(label, Lang::Zh), size, Weight::Display);
                painter.prewarm_text(s(label, Lang::En), size, Weight::Display);
            }
            for model in &catalog.models {
                painter.prewarm_text(&model.title.zh, size, Weight::Display);
                painter.prewarm_text(&model.title.en, size, Weight::Display);
            }
            painter.prewarm_text("…", size, Weight::Display);
        }
        Fonts(painter)
    }

    pub fn begin_frame(&mut self) {
        self.0.begin_frame();
    }

    pub fn measure(&mut self, text: &str, size: f32, weight: Weight) -> f32 {
        self.0.measure(text, size, weight)
    }

    pub fn draw(&mut self, text: &str, x: f32, y: f32, size: f32, color: Color, align: Align, weight: Weight) -> f32 {
        let x = match align {
            Align::Left => x,
            Align::Center => x - self.measure(text, size, weight) / 2.0,
            Align::Right => x - self.measure(text, size, weight),
        };
        self.0.text(text, x, y, size, weight, color)
    }

    pub fn text(&mut self, text: &str, x: f32, y: f32, size: f32, color: Color, align: Align) -> f32 {
        self.draw(text, x, y, size, color, align, BODY)
    }

    pub fn text_center(&mut self, text: &str, cx: f32, cy: f32, size: f32, color: Color) {
        self.0.text_center(text, cx, cy, size, BODY, color);
    }

    pub fn fit(&mut self, text: &str, size: f32, width: f32, weight: Weight) -> String {
        self.0.fit(text, width, size, weight)
    }

    pub fn wrap(&mut self, text: &str, size: f32, width: f32, weight: Weight) -> Vec<String> {
        self.0.wrap(text, width, size, weight)
    }
}

#[cfg(debug_assertions)]
pub fn check_catalog_font_layout() {
    use raylib_sys as ffi;

    let catalog = crate::catalog::Catalog::load(&crate::catalog::assets_dir()).unwrap();
    for zoom in [1.0, 1.5, 2.0] {
        let mut titles = Fonts::new(zoom, &catalog);
        titles.begin_frame();
        for size in [TITLE_SIZE, INFO_TITLE_SIZE] {
            let pixels = (size * titles.0.dpi).round() as u32;
            let font = titles.0.fonts.face(Weight::Display, pixels);
            let rendered = catalog.models.iter().flat_map(|model| [model.title.zh.as_str(), model.title.en.as_str()]);
            for title in rendered.chain([s(T::AppName, Lang::Zh), s(T::AboutTitle, Lang::Zh), "…"]) {
                for character in title.chars() {
                    let codepoint = character as i32;
                    assert_eq!(
                        unsafe { ffi::GetGlyphInfo(font, codepoint) }.value,
                        codepoint,
                        "missing {character:?} at {pixels}px on the first frame"
                    );
                }
            }
        }
    }
    let mut fonts = Fonts::new(1.0, &catalog);
    let mut inputs = vec![(BODY, "▶ …"), (BODY, "作者 Gabriel Radić (© 2020 Google LLC)")];
    for label in ALL {
        inputs.extend([(BODY, s(label, Lang::Zh)), (BODY, s(label, Lang::En))]);
    }
    for category in &catalog.categories {
        inputs.extend([(BODY, category.title.en.as_str()), (BODY, category.title.zh.as_str())]);
    }
    for model in &catalog.models {
        inputs.extend([
            (Weight::Display, model.title.en.as_str()),
            (Weight::Display, model.title.zh.as_str()),
            (BODY, model.title.en.as_str()),
            (BODY, model.title.zh.as_str()),
            (BODY, model.changes.en.as_str()),
            (BODY, model.changes.zh.as_str()),
            (BODY, model.source.as_str()),
        ]);
        inputs.extend(model.authors.iter().map(|author| (BODY, author.as_str())));
        inputs.extend(model.stats.animations.iter().map(|animation| (BODY, animation.as_str())));
    }
    for (weight, text) in inputs {
        let font = fonts.0.fonts.face(weight, 13);
        assert_ne!(font.texture.id, 0);
        for character in text.chars().filter(|character| !character.is_control()) {
            let codepoint = character as i32;
            assert_eq!(unsafe { ffi::GetGlyphInfo(font, codepoint) }.value, codepoint, "missing {character:?}");
        }
        assert_wrapped(&mut fonts, text, weight);
    }
    assert_wrapped(&mut fonts, "CC0 1.0 + CC BY 4.0", BODY);
    let title = "复古电视 Retro Television";
    let fitted = fonts.fit(title, 13.0, 56.0, BODY);
    assert!(fitted.ends_with('…') && title.starts_with(fitted.trim_end_matches('…')));
    assert!(fonts.measure(&fitted, 13.0, BODY) <= 56.0);
    println!("Catalog font layout passed for {} models", catalog.models.len());
}

#[cfg(debug_assertions)]
fn assert_wrapped(fonts: &mut Fonts, text: &str, weight: Weight) {
    let lines = fonts.wrap(text, 13.0, 80.0, weight);
    assert!(lines.len() > 1 || fonts.measure(text, 13.0, weight) <= 80.0);
    assert!(lines.iter().all(|line| fonts.measure(line, 13.0, weight) <= 80.0), "{lines:?}");
    let without_spaces = |text: &str| text.chars().filter(|character| !character.is_whitespace()).collect::<String>();
    assert_eq!(without_spaces(&lines.concat()), without_spaces(text));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_string_has_both_languages() {
        for label in ALL {
            assert!(!s(label, Lang::Zh).is_empty() && !s(label, Lang::En).is_empty(), "{label:?}");
        }
    }

    #[test]
    fn numbers_read_well() {
        assert_eq!(grouped(1234567), "1,234,567");
        assert_eq!(grouped(999), "999");
        assert_eq!(bytes(2048), "2 KB");
        assert_eq!(bytes(3 * 1048576 / 2), "1.5 MB");
        assert_eq!(dimensions([0.081, 0.3, 1.2]), "8.1 × 30 × 120 cm");
        assert_eq!(dimensions([4.0, 2.0, 1.0]), "4.0 × 2.0 × 1.0 m");
        assert_eq!(count(1, Lang::En), "1 model");
        assert_eq!(count(61, Lang::Zh), "61 个模型");
    }
}
