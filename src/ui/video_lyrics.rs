//! ytm-rs-plus: the lyrics on a music video, as karaoke captions. A video takes the lyrics'
//! place in Now playing (only some themes put them beside it); with the Lyrics tab on they
//! show on the video instead: the line being sung and the next one, low on the picture and
//! centered over a soft dark band, in the lyrics' own look. The video's full screen shows
//! them too, and has a button for them. A visualizer on the video stays under them, and a
//! click on them is the video's (play or pause).
//!
//! They're timed to the song, as everywhere: a video with an intro of its own runs ahead of
//! them until the lyrics' offset is set for it (it's kept per video).

use egui::layers::ShapeIdx;
use egui::{Color32, Rect, Ui, pos2, vec2};

use super::edge_fade::EdgeFade;
use super::{App, NpTab, karaoke};
use crate::lyrics::{Lyrics, LyricsSet, Sync};
use crate::theme;

/// The renderer's state, apart from Now playing's lyrics view and the mini player's.
#[derive(Default)]
pub(super) struct State {
    view: karaoke::View,
    /// What the view was laid out for: a new song, source, look or size starts it afresh.
    key: u64,
    /// How tall the line being sung and the next one were last frame.
    lines_h: f32,
}

impl State {
    /// Every frame: once the captions aren't drawn, their glows and blurred lines go.
    pub(super) fn release_hidden(&mut self, pass: u64) {
        self.view.release_hidden(pass);
    }
}

/// The lyrics a video shows: the source picked for the song, if it's timed.
fn timed<'a>(app: &App, id: &str, set: &'a LyricsSet) -> Option<&'a Lyrics> {
    let hide_break_only = app.lyric_prefs.style(app.look()).hide_instrumental_only;
    let lyrics = app
        .lyric_prefs
        .choose(id, set)
        .and_then(|p| set.get(p))
        .or_else(|| app.lyrics_custom.then(|| set.sources.first()).flatten())
        .filter(|l| !hide_break_only || !l.lines.iter().all(|x| x.instrumental))?;
    (lyrics.sync != Sync::None).then_some(lyrics)
}

/// Whether the song's lyrics can go on a video: timed ones, or still loading (they may be).
/// Untimed lyrics wait for Song, as all lyrics did before.
pub(super) fn can_show(app: &App) -> bool {
    app.lyrics.as_ref().is_none_or(|(id, set)| timed(app, id, set).is_some())
}

/// Whether a video shows the lyrics now: the Lyrics tab is on and they're timed.
pub(super) fn wanted(app: &App) -> bool {
    app.np_tab == NpTab::Lyrics && app.lyrics.as_ref().is_some_and(|(id, set)| timed(app, id, set).is_some())
}

/// The captions' size for a picture this tall, before Settings › Lyrics' text size. A few
/// steps rather than one per pixel: every new size fills the font atlas again.
fn caption_size(picture_h: f32) -> f32 {
    match picture_h {
        h if h < 360.0 => 20.0,
        h if h < 560.0 => 26.0,
        h if h < 820.0 => 32.0,
        _ => 40.0,
    }
}

/// The band's room above and below the lines it shows, in points.
const MARGIN: f32 = 6.0;

/// How far past the band's top and bottom a line going or coming still shows, fading.
fn reach(size: f32) -> f32 {
    size * 0.75
}

/// How far in from each edge of what's shown (the band, `reach` taller each way) the lines
/// fade: over that reach, the band's margin and the lines' own `padding`, to where the text
/// of the lines it shows begins, so these never fade.
fn edge_zone(reach: f32, padding: f32, shown_h: f32) -> f32 {
    (reach + MARGIN + padding).min(shown_h * 0.5)
}

/// Where the captions go on `picture`: the band the lines show in, its bottom `lift` above
/// the picture's (clear of full screen's controls), kept off the corners' buttons; and the
/// taller area they're laid out in, centred on it, so the next line has room to come in.
fn places(picture: Rect, lift: f32, band_h: f32, size: f32) -> (Rect, Rect) {
    let inset = (picture.width() * 0.08).max(60.0).min(picture.width() * 0.3);
    let bottom = picture.bottom() - lift - (picture.height() * 0.05).clamp(12.0, 48.0);
    let band = Rect::from_min_max(pos2(picture.left() + inset, bottom - band_h), pos2(picture.right() - inset, bottom));
    let area = Rect::from_center_size(band.center(), vec2(band.width(), (size * 8.0).max(band_h + 24.0)));
    (band, area)
}

/// The captions over `picture` (the video, or the screen in its full screen), `lift` above
/// its bottom. Nothing for untimed lyrics, or before they've loaded.
pub(super) fn paint(app: &mut App, ui: &mut Ui, picture: Rect, lift: f32, now: f64) {
    // Lent out for the frame, as Now playing's lyrics are: the drawing needs `app` mutably.
    let Some((id, set)) = app.lyrics.take() else { return };
    if let Some(lyrics) = timed(app, &id, &set) {
        captions(app, ui, picture, lift, &id, lyrics, now);
    }
    app.lyrics = Some((id, set));
}

fn captions(app: &mut App, ui: &mut Ui, picture: Rect, lift: f32, id: &str, lyrics: &Lyrics, now: f64) {
    let playing = app.playing();
    // Audible position, as Now playing's lyrics take it.
    let pos = app.audio.status.position_smooth().as_secs_f64() - app.audio.status.lyric_latency().as_secs_f64();
    let pos = app.lyric_clock.tick(pos, playing, now, app.audio.status.speed() as f64);
    let t = pos - app.lyric_prefs.offset(id, lyrics.provider, lyrics.sync == Sync::Word);
    let size = caption_size(picture.height());
    let translate = app.show_trans && !app.lyric_prefs.skips_translation(lyrics.language.as_deref());
    let (roman, trans) = super::nowplaying::decorations(app.romanize_lyrics(lyrics), translate, app.lyric_prefs.target_for(lyrics.language.as_deref()), app.lyrics_extras.as_ref(), id, lyrics);
    let style = app.lyric_prefs.style(app.look());
    let key = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        id.hash(&mut h);
        lyrics.provider.key().hash(&mut h);
        lyrics.unison.hash(&mut h);
        app.theme_id.hash(&mut h);
        app.lyric_prefs.look.hash(&mut h);
        // An installed theme replaced by a newer version keeps its id, not its place.
        std::ptr::from_ref(style).hash(&mut h);
        app.roman_only.hash(&mut h);
        size.to_bits().hash(&mut h);
        super::nowplaying::hash_roman(&roman, &mut h);
        trans.hash(&mut h);
        h.finish()
    };
    if app.video_lyrics.key != key {
        app.video_lyrics.key = key;
        app.video_lyrics.view.reset();
        app.video_lyrics.lines_h = 0.0;
    }
    let target_h = if app.video_lyrics.lines_h > 0.0 { app.video_lyrics.lines_h + 2.0 * MARGIN } else { size * 1.6 };
    let band_h = ui.ctx().animate_value_with_time(egui::Id::unique(("video-lyric-band", key)), target_h, 0.2);
    let (band, area) = places(picture, lift, band_h, size);
    // A soft dark band behind them, darkest at the lines, gone above and below: readable on
    // any picture, with no edge, and clear of a rounded video's corners.
    let shade_r = band.expand2(vec2(0.0, band_h * 0.5 + 16.0));
    let shade = |a: f32| theme::with_alpha(Color32::BLACK, a);
    let painter = ui.painter_at(picture.intersect(ui.clip_rect()));
    let (top, bottom) = (Rect::from_min_max(pos2(picture.left(), shade_r.top()), pos2(picture.right(), band.center().y)), Rect::from_min_max(pos2(picture.left(), band.center().y), pos2(picture.right(), shade_r.bottom())));
    super::shell::smooth_vgradient(&painter, top, shade(0.0), shade(0.5));
    super::shell::smooth_vgradient(&painter, bottom, shade(0.5), shade(0.0));
    let mut line_ui = ui.new_child(egui::UiBuilder::new().max_rect(area));
    // A glow or a wide letter may reach a little past the band's sides, and a line going or
    // coming, fading, a little past its top and bottom (the others aren't drawn: `only_shown`).
    let reach = reach(size);
    let shown = band.expand2(vec2(24.0, reach));
    line_ui.set_clip_rect(shown.intersect(picture).intersect(ui.clip_rect()));
    let frame = karaoke::Frame {
        lyrics,
        key,
        roman,
        trans,
        roman_only: app.roman_only,
        t,
        playing,
        now,
        rect: area,
        style,
        accent: app.accent_color(),
        centered: true,
        own: karaoke::Own {
            scale: app.lyric_prefs.text_scale,
            weight: app.lyric_prefs.weight,
            deco_scale: app.lyric_prefs.deco_scale,
            size: Some(size),
            // Light mode's lyrics are dark: on the dark band they go white.
            ink: theme::light().then_some(Color32::WHITE),
            next_line: true,
            passive: true,
            // Centered as subtitles are, also in a theme that puts the lyrics on the left.
            same_side: true,
            only_shown: true,
            ..Default::default()
        },
        fullscreen: app.fullscreen,
        glass_chip: app.look().app.glass.instrumental,
        quick_scroll: app.quick_lyric_scroll,
        soft: true,
        copy_menu: false,
    };
    let layer = line_ui.layer_id();
    let from = ui.ctx().graphics(|g| g.get(layer).map_or(ShapeIdx(0), |l| l.next_idx()));
    let mut view = std::mem::take(&mut app.video_lyrics.view);
    let out = view.show(&mut line_ui, frame);
    app.video_lyrics.view = view;
    // A line scrolling out or in fades over the band's edge instead of being cut there.
    EdgeFade { axis: 1, range: [shown.top(), shown.bottom()], zones: [edge_zone(reach, out.padding, shown.height()); 2], band: 2.0 }.apply(ui.ctx(), layer, from);
    if out.active_h > 0.0 {
        app.video_lyrics.lines_h = out.active_h;
    }
    if out.animating {
        super::pace::repaint_after(ui.ctx(), std::time::Duration::from_millis(16));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_captions_sit_low_on_the_picture_clear_of_its_corners() {
        let picture = Rect::from_min_size(pos2(100.0, 50.0), vec2(960.0, 540.0));
        let (band, area) = places(picture, 0.0, 80.0, 26.0);
        assert!(picture.contains_rect(band), "{band:?}");
        // In the bottom part, under the middle where the play button comes up.
        assert!(band.top() > picture.center().y + 38.0, "{band:?}");
        assert!(picture.bottom() - band.bottom() >= 12.0);
        // The corner buttons (full screen, bottom right) are 50 px in from the sides.
        assert!(band.left() - picture.left() >= 60.0 && picture.right() - band.right() >= 60.0);
        // Laid out in a taller area centred on the band, room for the next line.
        assert_eq!(area.center(), band.center());
        assert!(area.height() >= band.height() + 24.0);
    }

    #[test]
    fn full_screen_keeps_them_above_its_controls() {
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(2560.0, 1440.0));
        let (band, _) = places(screen, 120.0, 110.0, 40.0);
        assert!(band.bottom() <= screen.bottom() - 120.0);
        assert!(band.top() > screen.center().y);
    }

    #[test]
    fn lines_fade_at_the_band_edges_short_of_the_ones_shown() {
        // From past the band to where the text of the lines it shows starts.
        assert_eq!(edge_zone(30.0, 10.0, 210.0), 30.0 + MARGIN + 10.0);
        // Something too short for that fades over half of it at most, from each edge.
        assert_eq!(edge_zone(30.0, 40.0, 120.0), 60.0);
        // A few lines' worth of size, no more: the video stays the main thing.
        assert!(reach(40.0) < 40.0 && reach(20.0) > 10.0);
    }

    #[test]
    fn a_few_sizes_only() {
        let sizes: std::collections::BTreeSet<u32> = (100..2200).map(|h| caption_size(h as f32) as u32).collect();
        assert_eq!(sizes.len(), 4);
        assert!(caption_size(300.0) < caption_size(1400.0));
    }
}
