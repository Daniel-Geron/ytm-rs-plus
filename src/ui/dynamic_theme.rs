//! Dynamic colors, after the ThemeSong extension: the accent can come from the album art
//! whatever the theme, made more or less colorful and brighter or darker, and the pages
//! can take a deep shade of the accent (a pale one on light pages), as the YouTube Music
//! phone app does. With the album art's accent the pages change with each song, easing
//! from one song's colors to the next; with a custom accent they're one color of your own.

use egui::Color32;
use egui::ecolor::HsvaGamma;

use super::{AccentSource, App};
use crate::theme;

/// How long the pages take to ease most of the way to a new song's color (s).
const EASE: f32 = 0.3;

/// The accent with Settings › Appearance's saturation and brightness: 1 leaves it.
pub(super) fn adjust(c: Color32, saturation: f32, brightness: f32) -> Color32 {
    if (saturation - 1.0).abs() < 0.001 && (brightness - 1.0).abs() < 0.001 {
        return c;
    }
    let mut hsv = HsvaGamma::from(c);
    hsv.s = (hsv.s * saturation).clamp(0.0, 1.0);
    hsv.v = (hsv.v * brightness).clamp(0.0, 1.0);
    Color32::from(hsv)
}

/// The pages' color for `accent`: a deep shade of it, or on light pages a pale one. A grey
/// accent (a black-and-white cover) gives grey pages.
pub(super) fn page_color(accent: Color32, light: bool) -> Color32 {
    let hsv = HsvaGamma::from(accent);
    let grey = hsv.s < 0.08;
    let (s, v) = match (light, grey) {
        (false, false) => ((hsv.s * 0.6).min(0.55), 0.16),
        (false, true) => (0.0, 0.11),
        (true, false) => ((hsv.s * 0.2).min(0.16), 0.97),
        (true, true) => (0.0, 0.96),
    };
    Color32::from(HsvaGamma { h: hsv.h, s, v, a: 1.0 })
}

/// `from` a step closer to `to`, `k` of the way; at it once within a level.
fn toward(from: Color32, to: Color32, k: f32) -> Color32 {
    let step = |a: u8, b: u8| {
        let v = a as f32 + (b as f32 - a as f32) * k;
        // Rounded toward `b`, so it always arrives.
        if b > a { v.ceil() as u8 } else { v.floor() as u8 }
    };
    Color32::from_rgb(step(from.r(), to.r()), step(from.g(), to.g()), step(from.b(), to.b()))
}

impl App {
    /// The colors the pages are drawn in this frame: the theme file's, the accent's shade
    /// with Color the pages on, or none (the theme's own).
    pub(super) fn page_theme(&mut self, ctx: &egui::Context) -> theme::FileTheme {
        if self.accent_source == AccentSource::File || !self.dynamic_pages {
            self.dynamic_bg = None;
            return self.file_theme();
        }
        let light = self.appearance.is_light(ctx);
        let target = page_color(self.base_accent(), light);
        let shown = match self.dynamic_bg {
            // Light pages to dark or back: at once, not through a muddy middle.
            Some(c) if (theme::luma(c) > 140.0) == light => {
                let dt = ctx.input(|i| i.stable_dt).clamp(0.0, 0.1);
                let next = if theme::anim_off() { target } else { toward(c, target, 1.0 - (-dt / EASE).exp()) };
                if next != target {
                    ctx.request_repaint();
                }
                next
            }
            _ => target,
        };
        self.dynamic_bg = Some(shown);
        theme::FileTheme { background: Some(shown), ..Default::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_are_a_deep_or_pale_shade_of_the_accent() {
        let red = Color32::from_rgb(230, 40, 50);
        let dark = page_color(red, false);
        assert!(theme::luma(dark) < 50.0, "{dark:?}");
        assert!(dark.r() > dark.g() && dark.r() > dark.b(), "keeps the hue: {dark:?}");
        let light = page_color(red, true);
        assert!(theme::luma(light) > 230.0, "{light:?}");
        assert!(light.r() > light.b(), "keeps a trace of the hue: {light:?}");
    }

    #[test]
    fn a_grey_accent_gives_grey_pages() {
        let c = page_color(Color32::from_rgb(200, 200, 204), false);
        assert_eq!((c.r(), c.g()), (c.g(), c.b()));
    }

    #[test]
    fn saturation_and_brightness_change_the_accent() {
        let c = Color32::from_rgb(200, 100, 60);
        assert_eq!(adjust(c, 1.0, 1.0), c);
        let grey = adjust(c, 0.0, 1.0);
        assert_eq!((grey.r(), grey.g()), (grey.g(), grey.b()));
        assert!(theme::luma(adjust(c, 1.0, 0.5)) < theme::luma(c));
    }

    #[test]
    fn easing_arrives() {
        let (mut c, to) = (Color32::from_rgb(10, 200, 30), Color32::from_rgb(40, 20, 90));
        for _ in 0..200 {
            c = toward(c, to, 0.1);
        }
        assert_eq!(c, to);
    }
}
