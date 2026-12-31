//! Now playing's visualizers, after the set ThemeSong for YouTube Music offers: the same
//! looks (Wavy, Bars, Circles, Experimental, Spider-Verse, Disco Ball, Snowfall, Retro
//! bars), each drawn here from scratch with egui shapes; a few of this fork's own (Starfield,
//! Sunburst, Ridges, Fireworks, Aurora); and MilkDrop's presets, through projectM
//! (milkdrop.rs). Several can show at once, each at its own depth. Picked from the player
//! bar's visualizer button (in full screen, the header's), with V and Shift+V, or in
//! Settings › Appearance › Visualizer, behind everything or on the cover, and on a music
//! video or behind it.

use std::collections::VecDeque;
use std::f32::consts::TAU;

use egui::{Color32, Painter, Pos2, Rect, RichText, Shape, Stroke, Ui, Vec2, pos2, vec2};

use super::milkdrop::{self, Place};
use super::{App, widgets};
use crate::audio::spectrum::{BARS, WAVE};
use crate::theme;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Off,
    /// ytm-rs's own: faint accent bars along the bottom.
    Classic,
    Wavy,
    Bars,
    Circles,
    Experimental,
    SpiderVerse,
    DiscoBall,
    Snowfall,
    RetroBars,
    Starfield,
    Sunburst,
    Ridges,
    Fireworks,
    Aurora,
    Milkdrop,
}

impl Style {
    pub const ALL: [Self; 16] = [
        Self::Off,
        Self::Classic,
        Self::Wavy,
        Self::Bars,
        Self::Circles,
        Self::Experimental,
        Self::SpiderVerse,
        Self::DiscoBall,
        Self::Snowfall,
        Self::RetroBars,
        Self::Starfield,
        Self::Sunburst,
        Self::Ridges,
        Self::Fireworks,
        Self::Aurora,
        Self::Milkdrop,
    ];

    fn key(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Classic => "classic",
            Self::Wavy => "wavy",
            Self::Bars => "bars",
            Self::Circles => "circles",
            Self::Experimental => "experimental",
            Self::SpiderVerse => "spider-verse",
            Self::DiscoBall => "disco-ball",
            Self::Snowfall => "snowfall",
            Self::RetroBars => "retro-bars",
            Self::Starfield => "starfield",
            Self::Sunburst => "sunburst",
            Self::Ridges => "ridges",
            Self::Fireworks => "fireworks",
            Self::Aurora => "aurora",
            Self::Milkdrop => "milkdrop",
        }
    }

    fn from_key(k: &str) -> Option<Self> {
        match k {
            // Before there were styles, the one visualizer was on or off.
            "1" => Some(Self::Classic),
            "0" => Some(Self::Off),
            k => Self::ALL.into_iter().find(|s| s.key() == k),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => crate::tr!("visualizer-off"),
            Self::Classic => crate::tr!("visualizer-classic"),
            Self::Wavy => crate::tr!("visualizer-wavy"),
            Self::Bars => crate::tr!("visualizer-bars"),
            Self::Circles => crate::tr!("visualizer-circles"),
            Self::Experimental => crate::tr!("visualizer-experimental"),
            Self::SpiderVerse => crate::tr!("visualizer-spider-verse"),
            Self::DiscoBall => crate::tr!("visualizer-disco-ball"),
            Self::Snowfall => crate::tr!("visualizer-snowfall"),
            Self::RetroBars => crate::tr!("visualizer-retro-bars"),
            Self::Starfield => crate::tr!("visualizer-starfield"),
            Self::Sunburst => crate::tr!("visualizer-sunburst"),
            Self::Ridges => crate::tr!("visualizer-ridges"),
            Self::Fireworks => crate::tr!("visualizer-fireworks"),
            Self::Aurora => crate::tr!("visualizer-aurora"),
            Self::Milkdrop => crate::tr!("visualizer-milkdrop"),
        }
    }

    /// The style's own variants, by name; empty for one look only.
    fn variants(self) -> Vec<&'static str> {
        match self {
            Self::Bars => vec![crate::tr!("visualizer-rainbow"), crate::tr!("visualizer-accent"), crate::tr!("visualizer-palette"), crate::tr!("visualizer-dancing-palette")],
            Self::Circles => vec![crate::tr!("visualizer-rainbow"), crate::tr!("visualizer-accent"), crate::tr!("visualizer-palette"), crate::tr!("visualizer-party"), crate::tr!("visualizer-bubbles")],
            Self::Experimental => vec![crate::tr!("visualizer-dot-ring"), crate::tr!("visualizer-lines"), crate::tr!("visualizer-ring"), crate::tr!("visualizer-particles")],
            Self::Starfield | Self::Ridges => vec![crate::tr!("visualizer-white"), crate::tr!("visualizer-accent"), crate::tr!("visualizer-rainbow")],
            Self::Sunburst => vec![crate::tr!("visualizer-rainbow"), crate::tr!("visualizer-accent"), crate::tr!("visualizer-palette")],
            Self::Fireworks => vec![crate::tr!("visualizer-rainbow"), crate::tr!("visualizer-palette")],
            Self::Aurora => vec![crate::tr!("visualizer-northern"), crate::tr!("visualizer-accent"), crate::tr!("visualizer-palette")],
            _ => Vec::new(),
        }
    }

    /// Where it draws among the others on, lowest first: what fills the area goes under
    /// what floats over it, and the waveform over all.
    fn depth(self) -> u8 {
        match self {
            Self::Milkdrop => 0,
            Self::Aurora => 1,
            Self::SpiderVerse => 2,
            Self::DiscoBall => 3,
            Self::Starfield => 4,
            Self::Snowfall => 5,
            Self::Ridges => 6,
            Self::Classic | Self::Bars | Self::RetroBars => 7,
            Self::Sunburst => 8,
            Self::Circles | Self::Experimental => 9,
            Self::Fireworks => 10,
            Self::Wavy => 11,
            Self::Off => 12,
        }
    }
}

#[derive(Clone, Copy)]
struct Ball {
    pos: Vec2,
    vel: Vec2,
}

#[derive(Clone, Copy)]
struct Mote {
    pos: Vec2,
    vel: Vec2,
    size: f32,
    hue: f32,
}

/// A star of Starfield's: where it is across (-1..1) and how far off (1 far, 0 here).
#[derive(Clone, Copy)]
struct Star {
    x: f32,
    y: f32,
    z: f32,
    hue: f32,
}

/// A spark of a firework, in sizes of the area's shorter side from its middle.
#[derive(Clone, Copy)]
struct Spark {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    max: f32,
    color: Color32,
}

/// Tells a kick of the bass from the music around it.
#[derive(Default)]
struct Beat {
    /// The bass of the last second or so.
    avg: f32,
    /// Time until the next can count, and since the last.
    wait: f32,
    since: f32,
}

impl Beat {
    /// Whether the bass just kicked well over its own recent level.
    fn hit(&mut self, bass: f32, dt: f32) -> bool {
        self.avg += (bass - self.avg) * (1.0 - (-dt * 1.5).exp());
        self.wait -= dt;
        self.since += dt;
        // The bars are in decibels: a kick is a step up from the level around it (about
        // 5 dB), not a multiple of it, which a loud song's bass could never reach.
        let hit = self.wait <= 0.0 && bass > self.avg + 0.08;
        if hit {
            (self.wait, self.since) = (0.3, 0.0);
        }
        hit
    }
}

/// Points along each of Ridges' lines, and how many lines.
const RIDGE_POINTS: usize = 72;
const RIDGES: usize = 26;
/// A new line this often (s).
const RIDGE_EVERY: f32 = 1.0 / 14.0;

pub struct Vis {
    /// The styles showing, in the order they were turned on; none is Off. They draw
    /// together, each at its own depth (`Style::depth`).
    pub layers: Vec<Style>,
    /// Each style's chosen variant, by `Style::ALL` index.
    variant: [u8; Style::ALL.len()],
    /// Drawn over the cover rather than behind everything.
    pub on_cover: bool,
    /// Drawn over a music video rather than behind it, where little of it would show.
    pub on_video: bool,
    last: f64,
    rng: u64,
    /// Each style's own state, so that any can show with any other.
    balls: Vec<Ball>,
    /// Experimental · Particles' motes, and Snowfall's flakes.
    motes: Vec<Mote>,
    flakes: Vec<Mote>,
    peaks: Vec<f32>,
    /// Experimental · Ring's turn and swell, and the disco ball's turn.
    ring_spin: f32,
    zoom: f32,
    ball_spin: f32,
    /// Wavy's line as shown, and the peak its gain follows.
    wave_shown: Vec<f32>,
    wave_peak: f32,
    /// Starfield's stars, and how fast they come.
    stars: Vec<Star>,
    warp: f32,
    sparks: Vec<Spark>,
    beat: Beat,
    /// Ridges' lines, newest last, and the time to the next.
    ridges: VecDeque<[f32; RIDGE_POINTS]>,
    ridge_clock: f32,
    palette: Option<(Color32, [Color32; 6])>,
    pub milk: milkdrop::Milk,
}

impl Vis {
    pub(super) fn load(get: &dyn Fn(&str) -> Option<String>) -> Self {
        let mut variant = [0; Style::ALL.len()];
        for (v, c) in variant.iter_mut().zip(get("visualizer_variants").unwrap_or_default().split(',')) {
            *v = c.parse().unwrap_or(0);
        }
        // A list ("wavy,milkdrop"), or from before there were layers, one style.
        let mut layers = Vec::new();
        for k in get("visualizer").unwrap_or_default().split(',') {
            if let Some(s) = Style::from_key(k.trim())
                && s != Style::Off
                && !layers.contains(&s)
            {
                layers.push(s);
            }
        }
        Self {
            layers,
            variant,
            // Over the cover, as the extension draws over the player, unless moved behind.
            on_cover: get("visualizer_on_cover").is_none_or(|v| v == "1"),
            // A video fills the middle, so behind it there's only its edges.
            on_video: get("visualizer_on_video").is_none_or(|v| v == "1"),
            last: 0.0,
            rng: 0x9e37_79b9_7f4a_7c15,
            balls: Vec::new(),
            motes: Vec::new(),
            flakes: Vec::new(),
            peaks: Vec::new(),
            ring_spin: 0.0,
            zoom: 1.0,
            ball_spin: 0.0,
            wave_shown: Vec::new(),
            wave_peak: 0.0,
            stars: Vec::new(),
            warp: 0.0,
            sparks: Vec::new(),
            beat: Beat::default(),
            ridges: VecDeque::new(),
            ridge_clock: 0.0,
            palette: None,
            milk: milkdrop::Milk::new(milkdrop::Settings::load(get)),
        }
    }

    pub(super) fn save(&self, set: &mut dyn FnMut(&str, String)) {
        let layers = if self.layers.is_empty() { Style::Off.key().to_owned() } else { self.layers.iter().map(|s| s.key()).collect::<Vec<_>>().join(",") };
        set("visualizer", layers);
        set("visualizer_variants", self.variant.iter().map(u8::to_string).collect::<Vec<_>>().join(","));
        set("visualizer_on_cover", if self.on_cover { "1" } else { "0" }.to_owned());
        set("visualizer_on_video", if self.on_video { "1" } else { "0" }.to_owned());
        self.milk.settings.save(set);
    }

    /// Whether `style` can show here: MilkDrop only where projectM runs.
    fn can_show(&self, style: Style) -> bool {
        style != Style::Milkdrop || self.milk.available()
    }

    /// Whether any visualizer shows.
    pub fn on(&self) -> bool {
        self.layers.iter().any(|&s| self.can_show(s))
    }

    /// Whether MilkDrop is one of those showing.
    pub(super) fn milk_on(&self) -> bool {
        self.layers.contains(&Style::Milkdrop) && self.milk.available()
    }

    fn index(style: Style) -> usize {
        Style::ALL.iter().position(|&s| s == style).unwrap_or(0)
    }

    fn variant_of(&self, style: Style) -> usize {
        let n = style.variants().len().max(1);
        self.variant[Self::index(style)] as usize % n
    }

    /// `style` alone (or nothing, for Off).
    fn set_style(&mut self, style: Style) {
        if self.layers != [style] {
            self.layers.clear();
            if style != Style::Off {
                self.turn_on(style);
            }
        }
    }

    fn turn_on(&mut self, style: Style) {
        self.reset(style);
        self.layers.push(style);
    }

    /// A style chip: on, or off again; Off turns them all off.
    fn toggle(&mut self, style: Style) {
        if style == Style::Off {
            self.layers.clear();
        } else if let Some(i) = self.layers.iter().position(|&s| s == style) {
            self.layers.remove(i);
        } else {
            self.turn_on(style);
        }
    }

    /// Each starts afresh: circles, snow, stars and sparks make their own.
    fn reset(&mut self, style: Style) {
        match style {
            Style::Circles => self.balls.clear(),
            Style::Experimental => self.motes.clear(),
            Style::Snowfall => self.flakes.clear(),
            Style::RetroBars => self.peaks.clear(),
            Style::Starfield => self.stars.clear(),
            Style::Fireworks => self.sparks.clear(),
            Style::Ridges => self.ridges.clear(),
            _ => {}
        }
    }

    /// The styles V goes round, in order: Off, and each that can show here.
    fn cycle(&self) -> Vec<Style> {
        Style::ALL.into_iter().filter(|&s| self.can_show(s)).collect()
    }

    /// The next style along (or the one before), round to Off and on: V, Shift+V and the
    /// wheel over the visualizer button. With several on, the newest goes round the styles
    /// not already on, and the rest stay.
    pub(super) fn step_style(&mut self, forward: bool) {
        let mut cycle = self.cycle();
        let newest = self.layers.last().copied().unwrap_or(Style::Off);
        if self.layers.len() > 1 {
            let others = &self.layers[..self.layers.len() - 1];
            cycle.retain(|s| *s != Style::Off && !others.contains(s));
        }
        let n = cycle.len();
        let i = cycle.iter().position(|&s| s == newest).unwrap_or(0);
        let next = cycle[if forward { (i + 1) % n } else { (i + n - 1) % n }];
        if self.layers.len() > 1 {
            self.layers.pop();
            self.turn_on(next);
        } else {
            self.set_style(next);
        }
    }

    fn style_name(&self, style: Style) -> String {
        match style.variants().get(self.variant_of(style)) {
            Some(v) => format!("{} · {v}", style.label()),
            None => style.label().to_owned(),
        }
    }

    /// The styles' names, with their variants' when they have them: "Bars · Rainbow + Wavy".
    pub(super) fn name(&self) -> String {
        let names: Vec<String> = self.layers.iter().filter(|&&s| self.can_show(s)).map(|&s| self.style_name(s)).collect();
        if names.is_empty() { Style::Off.label().to_owned() } else { names.join(" + ") }
    }

    fn set_variant(&mut self, style: Style, v: usize) {
        self.variant[Self::index(style)] = v as u8;
        self.reset(style);
    }

    /// 0..1, xorshift: the motes' starts needn't be any better.
    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// HSL (degrees, 0..1, 0..1) in sRGB, as CSS has it.
fn hsl(h: f32, s: f32, l: f32) -> Color32 {
    let h = h.rem_euclid(360.0) / 60.0;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s.clamp(0.0, 1.0);
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l.clamp(0.0, 1.0) - c / 2.0;
    let u = |v: f32| ((v + m).clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgb(u(r), u(g), u(b))
}

/// A colour's hue (degrees), saturation and lightness.
fn to_hsl(c: Color32) -> (f32, f32, f32) {
    let [r, g, b] = [c.r(), c.g(), c.b()].map(|v| v as f32 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let l = (max + min) / 2.0;
    let d = max - min;
    if d < 1e-4 {
        return (0.0, 0.0, l);
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs()).max(1e-4);
    let h = if max == r {
        60.0 * ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    (h, s.min(1.0), l)
}

/// `c` as light added onto what's under it rather than paint over it, at `strength` (0..1):
/// premultiplied, with little alpha.
fn light(c: Color32, strength: f32) -> Color32 {
    let s = strength.clamp(0.0, 1.0);
    let u = |v: u8| (v as f32 * s).round() as u8;
    Color32::from_rgba_premultiplied(u(c.r()), u(c.g()), u(c.b()), (s * 60.0) as u8)
}

/// Six swatches from the cover, the way ThemeSong's palette lists them: light vibrant,
/// light muted, vibrant, muted, dark vibrant, dark muted. The accent is the cover's most
/// vivid colour; the next hues come from the cover's own pixels.
fn swatches(accent: Color32, art: Option<&crate::art::Art>) -> [Color32; 6] {
    let (h1, s1, _) = to_hsl(accent);
    let mut bins = [0.0f32; 12];
    if let Some(art) = art {
        for p in art.rgba.as_chunks::<4>().0.iter().step_by(3) {
            let (h, s, l) = to_hsl(Color32::from_rgb(p[0], p[1], p[2]));
            bins[(h / 30.0) as usize % 12] += s * (1.0 - (2.0 * l - 1.0).abs());
        }
    }
    // The strongest hues away from the accent's own.
    let near = |h: f32, other: f32| ((h - other + 540.0) % 360.0 - 180.0).abs() < 40.0;
    let mut order: Vec<usize> = (0..12).collect();
    order.sort_by(|a, b| bins[*b].total_cmp(&bins[*a]));
    let mut hues = order.into_iter().filter(|&i| bins[i] > 0.0).map(|i| i as f32 * 30.0 + 15.0).filter(|h| !near(*h, h1));
    let h2 = hues.next().unwrap_or(h1 + 35.0);
    let h3 = hues.find(|h| !near(*h, h2)).unwrap_or(h1 - 35.0);
    let vivid = s1.max(0.55);
    [hsl(h1, vivid, 0.74), hsl(h2, 0.4, 0.7), hsl(h1, vivid, 0.52), hsl(h2, 0.38, 0.47), hsl(h3, vivid * 0.9, 0.3), hsl(h3, 0.32, 0.24)]
}

/// The bands at `f` (0 lowest .. 1 highest), between bands linearly.
fn band(bars: &[f32; BARS], f: f32) -> f32 {
    let x = f.clamp(0.0, 1.0) * (BARS - 1) as f32;
    let i = x as usize;
    let j = (i + 1).min(BARS - 1);
    bars[i] + (bars[j] - bars[i]) * (x - i as f32)
}

/// A vertical gradient through `stops` (fraction down, colour).
fn vgrad(p: &Painter, r: Rect, stops: &[(f32, Color32)]) {
    let mut mesh = egui::Mesh::default();
    for (i, (f, c)) in stops.iter().enumerate() {
        let y = r.top() + r.height() * f;
        mesh.colored_vertex(pos2(r.left(), y), *c);
        mesh.colored_vertex(pos2(r.right(), y), *c);
        if i > 0 {
            let k = i as u32 * 2;
            mesh.add_triangle(k - 2, k - 1, k);
            mesh.add_triangle(k - 1, k + 1, k);
        }
    }
    p.add(mesh);
}

/// A band between two lines of points, `top` and `bottom` (as many of each), coloured at each
/// point of either: a curtain, a ridge's shadow.
fn ribbon(p: &Painter, top: &[(Pos2, Color32)], bottom: &[(Pos2, Color32)]) {
    let mut mesh = egui::Mesh::default();
    for (i, (t, b)) in top.iter().zip(bottom).enumerate() {
        mesh.colored_vertex(t.0, t.1);
        mesh.colored_vertex(b.0, b.1);
        if i > 0 {
            let k = i as u32 * 2;
            mesh.add_triangle(k - 2, k - 1, k);
            mesh.add_triangle(k - 1, k + 1, k);
        }
    }
    p.add(mesh);
}

/// What one frame draws from.
struct Frame<'a> {
    p: &'a Painter,
    r: Rect,
    bars: [f32; BARS],
    wave: [f32; WAVE],
    dt: f32,
    t: f32,
    accent: Color32,
    pal: [Color32; 6],
    /// How much shows: less behind lyrics or the queue.
    k: f32,
    /// On the cover or a video; else behind everything, where the cover or the video hides
    /// the middle.
    over: bool,
    /// The variant of the style drawing.
    variant: usize,
}

impl Frame<'_> {
    fn c(&self, c: Color32) -> Color32 {
        c.gamma_multiply(self.k)
    }

    fn outline(&self, w: f32) -> Stroke {
        Stroke::new(w, self.c(Color32::from_black_alpha(230)))
    }

    fn level(&self) -> f32 {
        self.bars.iter().sum::<f32>() / BARS as f32
    }
}

/// Draws the visualizers on in `rect`: `k` how much of them shows; `over`, on the cover or
/// a video rather than behind everything, with corners of `radius` (points) there.
pub(super) fn paint(app: &mut App, painter: &Painter, rect: Rect, k: f32, over: bool, radius: f32) {
    let ctx = painter.ctx().clone();
    let now = ctx.input(|i| i.time);
    let accent = app.accent_color();
    if app.vis.palette.is_none_or(|(a, _)| a != accent) {
        let pal = swatches(accent, app.cover_colours());
        app.vis.palette = Some((accent, pal));
    }
    let status = app.audio.status.clone();
    let vis = &mut app.vis;
    let dt = ((now - vis.last) as f32).clamp(0.0, 0.1);
    vis.last = now;
    let p = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    let mut f = Frame {
        p: &p,
        r: rect,
        bars: status.spectrum(),
        wave: if vis.layers.contains(&Style::Wavy) { status.wave() } else { [0.0; WAVE] },
        dt,
        t: now as f32,
        accent,
        pal: vis.palette.map_or([accent; 6], |(_, p)| p),
        k,
        over,
        variant: 0,
    };
    let mut order: Vec<Style> = vis.layers.iter().copied().filter(|&s| vis.can_show(s)).collect();
    order.sort_by_key(|s| s.depth());
    for style in order {
        f.variant = vis.variant_of(style);
        match style {
            Style::Off => {}
            Style::Classic => classic(&f),
            Style::Wavy => wavy(vis, &f),
            Style::Bars => bars(&f),
            Style::Circles => circles(vis, &f),
            Style::Experimental => experimental(vis, &f),
            Style::SpiderVerse => spider_verse(&f),
            Style::DiscoBall => disco_ball(vis, &f),
            Style::Snowfall => snowfall(vis, &f),
            Style::RetroBars => retro_bars(vis, &f),
            Style::Starfield => starfield(vis, &f),
            Style::Sunburst => sunburst(&f),
            Style::Ridges => ridges(vis, &f),
            Style::Fireworks => fireworks(vis, &f),
            Style::Aurora => aurora(&f),
            Style::Milkdrop => vis.milk.paint(&p, rect, Place { k, over, radius }, &status),
        }
    }
    // New audio every ~3 ms: a frame at every refresh of the screen (vsync and `pace` hold
    // it there), past the 60 fps that frames otherwise wait for (`frame_pace`).
    app.full_rate_frame = true;
    ctx.request_repaint();
}

/// A bar per band along the bottom, in the accent, faint enough for what's over it.
fn classic(f: &Frame) {
    const N: usize = 24;
    let (gap, max_h) = (4.0, f.r.height() * 0.22);
    let w = (f.r.width() - gap * (N + 1) as f32) / N as f32;
    let color = f.c(theme::with_alpha(f.accent, 0.35));
    for i in 0..N {
        let h = (band(&f.bars, i as f32 / (N - 1) as f32) * max_h).max(2.0);
        let x = f.r.left() + gap + i as f32 * (w + gap);
        f.p.rect_filled(Rect::from_min_max(pos2(x, f.r.bottom() - h), pos2(x + w, f.r.bottom())), w.min(6.0) / 2.0, color);
    }
}

/// The waveform as a glowing white line across the middle, over a dark band.
fn wavy(vis: &mut Vis, f: &Frame) {
    let r = f.r;
    let band_r = Rect::from_center_size(r.center(), vec2(r.width(), r.height() * 0.6));
    vgrad(f.p, band_r, &[(0.0, Color32::TRANSPARENT), (0.5, f.c(Color32::from_black_alpha(150))), (1.0, Color32::TRANSPARENT)]);
    // Like an oscilloscope, each frame starts at a rising zero crossing near the start of
    // the waveform, so a steady note stands still instead of shimmering sideways from
    // one frame to the next.
    const N: usize = 192;
    const SHOWN: usize = WAVE * 3 / 4;
    let chunk = SHOWN / N;
    let smooth = |i: usize| (f.wave[i] + f.wave[i + 1]) / 2.0;
    let start = (1..WAVE - SHOWN).find(|&i| smooth(i - 1) < 0.0 && smooth(i) >= 0.0).unwrap_or(0);
    let wave = &f.wave[start..start + SHOWN];
    if vis.wave_shown.len() != N {
        vis.wave_shown = vec![0.0; N];
    }
    for (i, shown) in vis.wave_shown.iter_mut().enumerate() {
        // A few samples averaged: one alone at this width is a scribble.
        *shown = wave[i * chunk..(i + 1) * chunk].iter().sum::<f32>() / chunk as f32;
    }
    // Scaled to the song's own peak, so a quiet one still waves (music sits far under full
    // scale): up at once, down slowly, so the gain doesn't pump.
    let peak = f.wave.iter().fold(0.0f32, |m, v| m.max(v.abs())).max(0.08);
    vis.wave_peak = if peak > vis.wave_peak { peak } else { vis.wave_peak + (peak - vis.wave_peak) * (1.0 - (-f.dt * 4.0).exp()) };
    let amp = r.height() * 0.35 * 0.9 / vis.wave_peak.max(0.08);
    let pts: Vec<Pos2> = vis.wave_shown.iter().enumerate().map(|(i, v)| pos2(r.left() + r.width() * i as f32 / (N - 1) as f32, r.center().y + (v * amp).clamp(-r.height() / 2.0, r.height() / 2.0))).collect();
    for (w, a) in [(28.0, 0.06), (18.0, 0.12), (12.0, 0.22)] {
        f.p.add(Shape::line(pts.clone(), Stroke::new(w, f.c(theme::with_alpha(Color32::WHITE, a)))));
    }
    f.p.add(Shape::line(pts, Stroke::new(6.0, f.c(Color32::WHITE))));
}

/// The bands as outlined bars along the bottom 40%.
fn bars(f: &Frame) {
    let r = f.r;
    let n = ((r.width() + 8.0) / 38.0).floor().max(8.0) as usize;
    let pitch = r.width() / n as f32;
    let w = pitch * 30.0 / 38.0;
    let max_h = r.height() * 0.4;
    let (ah, asat, _) = to_hsl(f.accent);
    for i in 0..n {
        let v = band(&f.bars, i as f32 / (n - 1) as f32);
        let color = match f.variant {
            0 => hsl(v * 510.0, 1.0, 0.5),
            1 => hsl(ah, asat.max(0.4), 0.3 + v * 0.4),
            2 => f.pal[i % 6],
            // Loud enough for the lightest swatch, down to the darkest.
            _ => f.pal[((1.0 - v) * 6.0).clamp(0.0, 5.0) as usize],
        };
        let x = r.left() + i as f32 * pitch + (pitch - w) / 2.0;
        let bar = Rect::from_min_max(pos2(x, r.bottom() - (v * max_h).max(3.0)), pos2(x + w, r.bottom()));
        f.p.rect_filled(bar, 0.0, f.c(color));
        f.p.rect_stroke(bar, 0.0, f.outline(2.0), egui::StrokeKind::Inside);
    }
}

/// Big circles bouncing about like an old screensaver, each swelling with its own band.
fn circles(vis: &mut Vis, f: &Frame) {
    let bubbles = f.variant == 4;
    let n = if bubbles { 12 } else { 3 };
    if vis.balls.len() != n {
        vis.balls = (0..n)
            .map(|_| {
                let a = vis.rand() * TAU;
                let speed = 0.08 + vis.rand() * 0.08;
                Ball { pos: vec2(0.2 + vis.rand() * 0.6, 0.2 + vis.rand() * 0.6), vel: vec2(a.cos(), a.sin()) * speed }
            })
            .collect();
    }
    let r = f.r;
    let base = r.width().min(r.height()) / if bubbles { 9.0 } else { 5.0 };
    let (ah, asat, _) = to_hsl(f.accent);
    for (i, b) in vis.balls.iter_mut().enumerate() {
        // Bass, mids and highs for three; spread over the bands for more.
        let at = if bubbles { i as f32 / (n - 1) as f32 * 0.85 } else { [0.04, 0.42, 0.82][i] };
        let v = band(&f.bars, at);
        let rad = base * (0.55 + 0.85 * v);
        b.pos += b.vel * f.dt;
        let (fx, fy) = (rad / r.width(), rad / r.height());
        if b.pos.x < fx || b.pos.x > 1.0 - fx {
            b.vel.x = if b.pos.x < fx { b.vel.x.abs() } else { -b.vel.x.abs() };
        }
        if b.pos.y < fy || b.pos.y > 1.0 - fy {
            b.vel.y = if b.pos.y < fy { b.vel.y.abs() } else { -b.vel.y.abs() };
        }
        b.pos = vec2(b.pos.x.clamp(0.0, 1.0), b.pos.y.clamp(0.0, 1.0));
        let c = pos2(r.left() + b.pos.x * r.width(), r.top() + b.pos.y * r.height());
        let color = match f.variant {
            0 => hsl(i as f32 * 120.0 + v * 200.0, 0.9, 0.55),
            1 => hsl(ah, asat.max(0.4), 0.3 + v * 0.4),
            2 => f.pal[i % 6],
            3 => hsl(f.t * 140.0 + i as f32 * 120.0, 1.0, 0.45 + v * 0.2),
            _ => f.pal[i % 6],
        };
        f.p.circle_filled(c, rad, f.c(theme::with_alpha(color, if bubbles { 0.75 } else { 0.9 })));
        f.p.circle_stroke(c, rad, f.outline(2.0));
        if bubbles {
            f.p.add(Shape::ellipse_filled(c + vec2(-0.35, -0.4) * rad, vec2(0.3, 0.17) * rad, f.c(theme::with_alpha(Color32::WHITE, 0.7))));
        }
    }
}

fn experimental(vis: &mut Vis, f: &Frame) {
    let r = f.r;
    let c = r.center();
    let base = r.width().min(r.height()) / 4.0;
    // Low bands at the top, mirrored down both sides.
    let mirrored = |j: usize, n: usize| 1.0 - (2.0 * j as f32 / n as f32 - 1.0).abs();
    match f.variant {
        0 => {
            const N: usize = 128;
            for j in 0..N {
                let a = j as f32 / N as f32 * TAU - TAU / 4.0;
                let v = band(&f.bars, 1.0 - mirrored(j, N));
                let at = c + vec2(a.cos(), a.sin()) * base * (1.0 + 0.9 * v);
                f.p.circle_filled(at, 2.5 + v * 2.5, f.c(hsl(j as f32 / N as f32 * 360.0 + f.t * 30.0, 1.0, 0.6)));
            }
        }
        1 => {
            let n = (r.width() / 6.0) as usize;
            for j in 0..n {
                let x = r.left() + (j as f32 + 0.5) * 6.0;
                let v = band(&f.bars, ((x - c.x).abs() / (r.width() / 2.0)) * 0.9);
                let h = (v * r.height() * 0.4).max(1.0);
                f.p.line_segment([pos2(x, c.y - h), pos2(x, c.y + h)], Stroke::new(2.5, f.c(hsl((x - r.left()) / r.width() * 360.0, 1.0, 0.55))));
            }
        }
        2 => {
            vis.ring_spin += f.dt * 0.6;
            let bass = band(&f.bars, 0.05);
            vis.zoom += (1.0 + bass * 0.6 - vis.zoom) * (f.dt * 8.0).min(1.0);
            const N: usize = 180;
            let level = f.level();
            for (scale, w, a) in [(1.0, 4.0, 1.0), (0.7, 2.0, 0.45)] {
                let pts: Vec<Pos2> = (0..N)
                    .map(|j| {
                        let a = j as f32 / N as f32 * TAU + vis.ring_spin * scale;
                        let v = band(&f.bars, 1.0 - mirrored(j, N));
                        c + vec2(a.cos(), a.sin()) * base * scale * vis.zoom * (1.0 + 0.35 * v)
                    })
                    .collect();
                f.p.add(Shape::closed_line(pts, Stroke::new(w, f.c(theme::with_alpha(hsl(200.0 + level * 220.0, 1.0, 0.6), a)))));
            }
        }
        _ => {
            if vis.motes.is_empty() {
                vis.motes = (0..1500)
                    .map(|_| {
                        let a = vis.rand() * TAU;
                        Mote { pos: vec2(vis.rand(), vis.rand()), vel: vec2(a.cos(), a.sin()) * (0.01 + vis.rand() * 0.03), size: 1.0 + vis.rand() * 1.5, hue: vis.rand() * 360.0 }
                    })
                    .collect();
            }
            let level = f.level();
            let push = 0.3 + level * 4.0;
            for m in &mut vis.motes {
                m.pos += m.vel * f.dt * push;
                m.pos = vec2(m.pos.x.rem_euclid(1.0), m.pos.y.rem_euclid(1.0));
                let at = pos2(r.left() + m.pos.x * r.width(), r.top() + m.pos.y * r.height());
                f.p.circle_filled(at, m.size * (1.0 + level), f.c(hsl(m.hue + f.t * 20.0, 1.0, 0.6)));
            }
        }
    }
}

/// Comic-book stacked blocks over a navy halftone.
fn spider_verse(f: &Frame) {
    const BLOCKS: [Color32; 6] = [
        Color32::from_rgb(0, 128, 0),
        Color32::from_rgb(0x44, 0xd5, 0xfc),
        Color32::from_rgb(0xe2, 0x8c, 0xff),
        Color32::from_rgb(0x40, 0xe0, 0xd0),
        Color32::from_rgb(0x6c, 0x25, 0x9c),
        Color32::from_rgb(0xff, 0xff, 0x78),
    ];
    const TOP: Color32 = Color32::from_rgb(0xff, 0x68, 0x3b);
    let r = f.r;
    let navy = Color32::from_rgb(0, 0, 60);
    vgrad(f.p, r, &[(0.0, f.c(theme::with_alpha(navy, 0.1))), (1.0, f.c(theme::with_alpha(navy, 0.95)))]);
    // Halftone dots, growing toward the bottom.
    let step = 12.0;
    let mut y = r.top() + step / 2.0;
    while y < r.bottom() {
        let down = (y - r.top()) / r.height();
        if down > 0.35 {
            let rad = 2.4 * (down - 0.35) / 0.65;
            let mut x = r.left() + step / 2.0 + if ((y - r.top()) / step) as i32 % 2 == 0 { 0.0 } else { step / 2.0 };
            while x < r.right() {
                f.p.circle_filled(pos2(x, y), rad, f.c(theme::with_alpha(Color32::WHITE, 0.09)));
                x += step;
            }
        }
        y += step;
    }
    vgrad(f.p, r.with_min_y(r.bottom() - r.height() * 0.3), &[(0.0, Color32::TRANSPARENT), (1.0, f.c(Color32::from_rgba_unmultiplied(255, 0, 140, 60)))]);
    // A light from the top-left corner, fading both ways.
    let mut glow = egui::Mesh::default();
    let corner = Rect::from_min_size(r.min, vec2(r.width() * 0.5, r.height() * 0.4));
    glow.colored_vertex(corner.left_top(), f.c(Color32::from_rgba_unmultiplied(0, 200, 255, 50)));
    glow.colored_vertex(corner.right_top(), Color32::TRANSPARENT);
    glow.colored_vertex(corner.left_bottom(), Color32::TRANSPARENT);
    glow.colored_vertex(corner.right_bottom(), Color32::TRANSPARENT);
    glow.add_triangle(0, 1, 2);
    glow.add_triangle(1, 3, 2);
    f.p.add(glow);
    let n = (r.width() / 18.0) as usize;
    let left = r.left() + (r.width() - n as f32 * 18.0) / 2.0;
    let most = ((r.height() * 0.6) / 15.0).max(2.0) as usize;
    for i in 0..n {
        let v = band(&f.bars, i as f32 / n.saturating_sub(1).max(1) as f32);
        let count = ((v * most as f32).round() as usize).max(1);
        for b in 0..count {
            let y = r.bottom() - 4.0 - b as f32 * 15.0 - 12.0;
            let block = Rect::from_min_size(pos2(left + i as f32 * 18.0 + 1.0, y), vec2(16.0, 12.0));
            let color = if count > 1 && b == count - 1 { TOP } else { BLOCKS[(b * 6 / most).min(5)] };
            f.p.rect_filled(block.translate(vec2(3.0, 3.0)), 0.0, f.c(Color32::from_black_alpha(120)));
            f.p.rect_filled(block, 0.0, f.c(color));
            f.p.rect_stroke(block, 0.0, f.outline(2.0), egui::StrokeKind::Inside);
        }
    }
}

/// A faceted mirror ball turning under coloured lights, swelling with the bass.
fn disco_ball(vis: &mut Vis, f: &Frame) {
    let r = f.r;
    f.p.rect_filled(r, 0.0, f.c(Color32::from_black_alpha(102)));
    vis.ball_spin += f.dt * 0.5;
    let bass = band(&f.bars, 0.05);
    let rad = r.width().min(r.height()) * 0.3 * (1.0 + 0.15 * bass);
    let c = r.center();
    let lights: [([f32; 3], [f32; 3]); 7] = [
        ([-0.6, 0.6, 0.5], [1.0, 0.55, 0.0]),
        ([0.6, 0.5, 0.6], [0.0, 1.0, 0.3]),
        ([0.0, -0.7, 0.7], [0.1, 0.3, 1.0]),
        ([0.8, -0.3, 0.5], [1.0, 0.1, 0.1]),
        ([-0.8, -0.2, 0.5], [1.0, 1.0, 0.2]),
        ([0.2, 0.9, 0.4], [0.6, 0.2, 1.0]),
        ([-0.3, 0.1, 0.95], [0.12, 0.56, 1.0]),
    ];
    let norm = |v: [f32; 3]| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        [v[0] / l, v[1] / l, v[2] / l]
    };
    let lights = lights.map(|(d, col)| (norm(d), col));
    let (lat_n, lon_n) = (14, 28);
    let point = |lat: f32, lon: f32| [lat.cos() * lon.sin(), lat.sin(), lat.cos() * lon.cos()];
    let flash = 0.6 + 1.4 * f.level();
    f.p.circle_filled(c, rad, f.c(Color32::from_gray(40)));
    for i in 0..lat_n {
        let (la0, la1) = (-TAU / 4.0 + i as f32 / lat_n as f32 * TAU / 2.0, -TAU / 4.0 + (i + 1) as f32 / lat_n as f32 * TAU / 2.0);
        for j in 0..lon_n {
            let (lo0, lo1) = (j as f32 / lon_n as f32 * TAU + vis.ball_spin, (j + 1) as f32 / lon_n as f32 * TAU + vis.ball_spin);
            let n = point((la0 + la1) / 2.0, (lo0 + lo1) / 2.0);
            // Facets near the edge are slivers: the dark ball under them stands in.
            if n[2] <= 0.12 {
                continue;
            }
            let mut corners = [point(la0, lo0), point(la0, lo1), point(la1, lo1), point(la1, lo0)].map(|p| pos2(c.x + rad * p[0], c.y - rad * p[1])).to_vec();
            // At the poles two corners are one point.
            corners.dedup_by(|a, b| a.distance(*b) < 0.5);
            // Edge-on, a facet is a sliver: its outline's mitres would spike far past the ball.
            let area = corners.iter().zip(corners.iter().cycle().skip(1)).map(|(a, b)| a.x * b.y - b.x * a.y).sum::<f32>().abs() / 2.0;
            if corners.len() < 3 || area < 6.0 {
                continue;
            }
            // Mirrors: a little grey of their own, a lot of whichever light they face.
            let grain = ((i * 31 + j * 17) % 7) as f32 / 7.0;
            let g = 0.18 + 0.22 * n[2] + 0.08 * grain;
            let mut rgb = [g; 3];
            for (d, col) in &lights {
                let hit = (n[0] * d[0] + n[1] * d[1] + n[2] * d[2]).max(0.0).powi(10) * flash;
                for k in 0..3 {
                    rgb[k] += col[k] * hit;
                }
            }
            let u = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
            let fill = f.c(Color32::from_rgb(u(rgb[0]), u(rgb[1]), u(rgb[2])));
            // Unstroked, and the seams drawn as plain lines: a thin facet's outline mitres spike.
            let seam = Stroke::new(1.0, f.c(Color32::from_black_alpha(150)));
            f.p.add(Shape::convex_polygon(corners.clone(), fill, Stroke::NONE));
            f.p.line_segment([corners[0], corners[1]], seam);
            f.p.line_segment([corners[0], corners[corners.len() - 1]], seam);
        }
    }
}

/// Snow falling over a navy tint; not tied to the music.
fn snowfall(vis: &mut Vis, f: &Frame) {
    let r = f.r;
    f.p.rect_filled(r, 0.0, f.c(Color32::from_rgba_unmultiplied(0, 0, 40, 90)));
    if vis.flakes.is_empty() {
        vis.flakes = (0..700).map(|_| Mote { pos: vec2(vis.rand(), vis.rand()), vel: vec2(0.0, 0.02 + vis.rand() * 0.1), size: 1.5 + vis.rand() * 1.5, hue: vis.rand() * TAU }).collect();
    }
    for m in &mut vis.flakes {
        m.pos.y += m.vel.y * f.dt;
        if m.pos.y > 1.0 {
            m.pos.y -= 1.0;
        }
        let sway = (f.t * 0.8 + m.hue).sin() * 0.006;
        let at = pos2(r.left() + (m.pos.x + sway).rem_euclid(1.0) * r.width(), r.top() + m.pos.y * r.height());
        f.p.circle_filled(at, m.size, f.c(theme::with_alpha(Color32::WHITE, 0.85)));
    }
}

/// LED meter columns, red at the bottom, over the dim unlit segments, with peaks that fall.
fn retro_bars(vis: &mut Vis, f: &Frame) {
    let r = f.r;
    let n = (r.width() / 38.0) as usize;
    if n == 0 {
        return;
    }
    let left = r.left() + (r.width() - n as f32 * 38.0) / 2.0;
    let rows = ((r.height() * 0.85).min(500.0) / 20.0) as usize;
    if vis.peaks.len() != n {
        vis.peaks = vec![0.0; n];
    }
    let hue = |k: usize| k as f32 / rows.max(1) as f32 * 160.0;
    for (i, peak) in vis.peaks.iter_mut().enumerate() {
        let v = band(&f.bars, i as f32 / (n - 1).max(1) as f32);
        let lit = v * rows as f32;
        *peak = (*peak - f.dt * 10.0).max(lit);
        for k in 0..rows {
            let seg = Rect::from_min_size(pos2(left + i as f32 * 38.0 + 2.0, r.bottom() - 4.0 - (k + 1) as f32 * 20.0 + 3.0), vec2(34.0, 14.0));
            let on = (k as f32) < lit.round();
            let top = k == (*peak as usize).min(rows - 1) && *peak >= 1.0;
            let color = if on || top { hsl(hue(k), 1.0, if top && !on { 0.7 } else { 0.5 }) } else { hsl(hue(k), 1.0, 0.15) };
            f.p.rect_filled(seg, 4.0, f.c(color));
        }
    }
}

/// Stars streaking out of the middle, faster with every kick of the bass: a jump to light
/// speed through the song.
fn starfield(vis: &mut Vis, f: &Frame) {
    const N: usize = 450;
    let new_star = |vis: &mut Vis, z: f32| Star { x: vis.rand() * 2.0 - 1.0, y: vis.rand() * 2.0 - 1.0, z, hue: vis.rand() * 360.0 };
    if vis.stars.len() != N {
        vis.stars = (0..N)
            .map(|_| {
                let z = 0.05 + vis.rand() * 0.95;
                new_star(vis, z)
            })
            .collect();
    }
    let bass = band(&f.bars, 0.03).max(band(&f.bars, 0.1));
    let want = 0.12 + bass * 1.1 + f.level() * 0.6;
    // Up at once with a kick, and slowly back.
    let rate = if want > vis.warp { 12.0 } else { 2.0 };
    vis.warp += (want - vis.warp) * (1.0 - (-f.dt * rate).exp());
    let r = f.r;
    let c = r.center();
    let reach = r.width().max(r.height()) * 0.25;
    let (ah, asat, _) = to_hsl(f.accent);
    let at = |s: &Star, z: f32| pos2(c.x + s.x / z * reach, c.y + s.y / z * reach);
    let mut stars = std::mem::take(&mut vis.stars);
    for s in &mut stars {
        s.z -= f.dt * vis.warp;
        // Gone past, or off the side: another far off.
        if s.z <= 0.02 || !r.expand(8.0).contains(at(s, s.z)) {
            *s = new_star(vis, 1.0);
        }
        let near = 1.0 - s.z;
        let color = match f.variant {
            0 => Color32::from_rgb(222, 232, 255),
            1 => hsl(ah, asat.max(0.5), 0.55 + near * 0.3),
            _ => hsl(s.hue, 0.9, 0.62),
        };
        // The faster, the longer its streak.
        let tail = at(s, (s.z + vis.warp * 0.05).min(1.0));
        f.p.line_segment([tail, at(s, s.z)], Stroke::new(0.6 + near * near * 3.0, f.c(theme::with_alpha(color, (near * 1.6).min(1.0)))));
    }
    vis.stars = stars;
}

/// Bars round a glowing ring, the bass at the top and the highs at the bottom on both sides,
/// turning slowly.
fn sunburst(f: &Frame) {
    const N: usize = 90;
    let r = f.r;
    let c = r.center();
    let side = r.width().min(r.height());
    let bass = band(&f.bars, 0.05);
    // On the cover, all of it there; behind everything, the ring round the cover in the
    // middle (it hid a smaller one) and the bars out past it toward the edges.
    let (r0, reach) = if f.over { (side * 0.13 * (1.0 + bass * 0.25), side * 0.34) } else { (side * 0.36 * (1.0 + bass * 0.06), r.width().max(r.height()) * 0.3) };
    let turn = f.t * 0.12;
    let (ah, asat, _) = to_hsl(f.accent);
    let w = (TAU * r0 / N as f32 * 0.62).clamp(1.5, 9.0);
    for j in 0..N {
        let a = j as f32 / N as f32 * TAU - TAU / 4.0 + turn;
        let along = 1.0 - (1.0 - 2.0 * j as f32 / N as f32).abs();
        let v = band(&f.bars, along * 0.9);
        let dir = vec2(a.cos(), a.sin());
        let (from, to) = (c + dir * (r0 + 4.0), c + dir * (r0 + 6.0 + v * reach));
        let color = match f.variant {
            0 => hsl(j as f32 / N as f32 * 360.0 + f.t * 25.0, 1.0, 0.58),
            1 => hsl(ah, asat.max(0.5), 0.42 + v * 0.35),
            _ => f.pal[((1.0 - v) * 4.0).clamp(0.0, 3.0) as usize],
        };
        f.p.line_segment([from, to], Stroke::new(w * 2.6, f.c(theme::with_alpha(color, 0.16))));
        f.p.line_segment([from, to], Stroke::new(w, f.c(color)));
    }
    // The ring, glowing with the bass, dark inside where that isn't the cover.
    let glow = hsl(ah, asat.max(0.5), 0.62);
    if f.over {
        f.p.circle_filled(c, r0, f.c(Color32::from_black_alpha(150)));
    }
    for (width, a) in [(14.0, 0.06), (8.0, 0.14)] {
        f.p.circle_stroke(c, r0, Stroke::new(width, f.c(theme::with_alpha(glow, a * (1.0 + bass * 2.5)))));
    }
    f.p.circle_stroke(c, r0, Stroke::new(2.5, f.c(theme::with_alpha(Color32::WHITE, 0.55 + bass * 0.45))));
}

/// The last two seconds of the spectrum as ridges going back, each hiding what's behind it:
/// the cover of Joy Division's Unknown Pleasures, moving.
fn ridges(vis: &mut Vis, f: &Frame) {
    vis.ridge_clock -= f.dt;
    if vis.ridge_clock <= 0.0 || vis.ridges.is_empty() {
        vis.ridge_clock = RIDGE_EVERY;
        let mut line = [0.0; RIDGE_POINTS];
        for (j, v) in line.iter_mut().enumerate() {
            let u = j as f32 / (RIDGE_POINTS - 1) as f32;
            let music = if f.over {
                // Still at the edges, the music in the middle.
                band(&f.bars, 0.05 + u * 0.7) * (-((u - 0.5) / 0.2).powi(2)).exp()
            } else {
                // Behind everything the cover hides the middle: a peak on either side of it
                // instead, the bass at their tops.
                let d = ((u - 0.5).abs() * 2.0 - 0.68).abs();
                band(&f.bars, 0.05 + d * 1.4) * (-(d / 0.2).powi(2)).exp()
            };
            // A little rough.
            *v = music * (0.75 + 0.5 * vis.rand());
        }
        vis.ridges.push_back(line);
        while vis.ridges.len() > RIDGES {
            vis.ridges.pop_front();
        }
    }
    let r = f.r;
    let (top, bottom) = (r.top() + r.height() * 0.2, r.bottom() - r.height() * 0.08);
    let gap = (bottom - top) / RIDGES as f32;
    let amp = gap * 7.0;
    let margin = if f.over { 0.14 } else { 0.03 };
    let (left, width) = (r.left() + r.width() * margin, r.width() * (1.0 - 2.0 * margin));
    let (ah, asat, _) = to_hsl(f.accent);
    // Each line climbs a step back between new ones, so they glide rather than jump.
    let phase = 1.0 - (vis.ridge_clock / RIDGE_EVERY).clamp(0.0, 1.0);
    let n = vis.ridges.len();
    // The farthest first: each nearer one hides what's behind it.
    for (row, line) in vis.ridges.iter().enumerate() {
        let back = (n - 1 - row) as f32 + phase;
        let base = bottom - back * gap;
        let near = 1.0 - back / RIDGES as f32;
        // In at the front, out at the back.
        let fade = near.min(1.0).min((back * 2.0).min(1.0)).max(0.0);
        let shadow = f.c(Color32::from_black_alpha((235.0 * fade) as u8));
        let pts: Vec<Pos2> = line.iter().enumerate().map(|(j, v)| pos2(left + width * j as f32 / (RIDGE_POINTS - 1) as f32, base - v * amp)).collect();
        let under: Vec<(Pos2, Color32)> = pts.iter().map(|p| (pos2(p.x, base + 1.0), shadow)).collect();
        ribbon(f.p, &pts.iter().map(|p| (*p, shadow)).collect::<Vec<_>>(), &under);
        let color = match f.variant {
            0 => Color32::WHITE,
            1 => hsl(ah, asat.max(0.5), 0.62),
            _ => hsl(back / RIDGES as f32 * 300.0 + f.t * 20.0, 0.9, 0.6),
        };
        f.p.add(Shape::line(pts, Stroke::new(1.0 + near, f.c(theme::with_alpha(color, (0.35 + 0.65 * near) * fade)))));
    }
}

/// Bursts of sparks on the beat (and now and then in a quiet stretch), falling and fading,
/// white hot at first.
fn fireworks(vis: &mut Vis, f: &Frame) {
    let r = f.r;
    let side = r.width().min(r.height()).max(1.0);
    let bass = band(&f.bars, 0.03).max(band(&f.bars, 0.08));
    let hit = vis.beat.hit(bass, f.dt);
    let quiet = vis.beat.since > 1.0 && f.level() > 0.02;
    if (hit || quiet) && vis.sparks.len() < 1800 {
        vis.beat.since = 0.0;
        let (w, h) = (r.width() / side, r.height() / side);
        // Behind everything, off to either side of the cover in the middle, which hid them.
        let x = if f.over {
            (vis.rand() - 0.5) * 0.75 * w
        } else {
            let away = (0.2 + vis.rand() * 0.24) * w;
            if vis.rand() < 0.5 { -away } else { away }
        };
        let at = vec2(x, (vis.rand() * 0.45 - 0.35) * h);
        let color = match f.variant {
            0 => hsl(vis.rand() * 360.0, 1.0, 0.62),
            _ => f.pal[(vis.rand() * 4.0) as usize % 4],
        };
        let power = 0.4 + bass * 0.35 + vis.rand() * 0.15;
        for _ in 0..80 + (bass * 70.0) as usize {
            let a = vis.rand() * TAU;
            let speed = power * (0.35 + 0.65 * vis.rand().sqrt());
            let life = 1.1 + vis.rand() * 0.9;
            vis.sparks.push(Spark { pos: at, vel: vec2(a.cos(), a.sin()) * speed, life, max: life, color });
        }
    }
    let drag = (-f.dt * 1.6).exp();
    let fall = 0.32 * f.dt;
    vis.sparks.retain_mut(|s| {
        s.vel = s.vel * drag + vec2(0.0, fall);
        s.pos += s.vel * f.dt;
        s.life -= f.dt;
        s.life > 0.0
    });
    let c = r.center();
    for s in &vis.sparks {
        let left = s.life / s.max;
        let head = c + s.pos * side;
        let color = theme::lerp_color(s.color, Color32::WHITE, ((left - 0.8) * 4.0).max(0.0));
        let (tail, a) = (head - s.vel * side * 0.05, left.powf(1.4));
        // A glow round each, then the spark.
        f.p.line_segment([tail, head], Stroke::new(6.0, f.c(theme::with_alpha(color, a * 0.16))));
        f.p.line_segment([tail, head], Stroke::new(2.2, f.c(theme::with_alpha(color, a))));
    }
}

/// Curtains of light rippling across the sky, each lifted by its own part of the music: the
/// bass, the middle and the highs.
fn aurora(f: &Frame) {
    const COLS: usize = 120;
    let r = f.r;
    let colors = match f.variant {
        0 => [hsl(140.0, 0.95, 0.55), hsl(172.0, 0.9, 0.5), hsl(285.0, 0.75, 0.62)],
        1 => {
            let (h, s, _) = to_hsl(f.accent);
            [hsl(h, s.max(0.6), 0.55), hsl(h + 25.0, s.max(0.6), 0.5), hsl(h - 30.0, s.max(0.6), 0.6)]
        }
        _ => [f.pal[2], f.pal[0], f.pal[1]],
    };
    for (n, color) in colors.into_iter().enumerate() {
        let v = band(&f.bars, [0.05, 0.3, 0.6][n]);
        let phase = n as f32 * 1.7;
        let (mut hem, mut top, mut bottom) = (Vec::with_capacity(COLS + 1), Vec::with_capacity(COLS + 1), Vec::with_capacity(COLS + 1));
        for i in 0..=COLS {
            let u = i as f32 / COLS as f32;
            let x = r.left() + u * r.width();
            let base = r.top() + r.height() * (0.42 + n as f32 * 0.07 + 0.07 * (u * 5.0 + f.t * 0.35 + phase).sin() + 0.04 * (u * 11.0 - f.t * 0.6 + phase * 2.0).sin());
            let tall = r.height() * (0.16 + 0.32 * v) * (0.7 + 0.3 * (u * 3.0 + f.t * 0.5 + phase).sin());
            // Folds: brighter and dimmer rays along the curtain.
            let rays = 0.55 + 0.45 * (u * 37.0 + f.t * (0.8 + n as f32 * 0.3) + phase * 3.0).sin().powi(2);
            let glow = (0.35 + 0.65 * v) * rays;
            top.push((pos2(x, base - tall), Color32::TRANSPARENT));
            bottom.push((pos2(x, base), f.c(light(color, glow * 0.9))));
            hem.push(pos2(x, base));
        }
        ribbon(f.p, &top, &bottom);
        f.p.add(Shape::line(hem, Stroke::new(1.5, f.c(light(color, 0.5 + 0.5 * v)))));
    }
}

/// The header's visualizer button: a little meter, lit while one is on.
pub(super) fn button(ui: &mut Ui, compact: bool, on: bool) -> egui::Response {
    let name = crate::tr!("settings-visualizer");
    let resp = if compact { super::titlebar::notch_button(ui, ' ', 15.0, name, on) } else { widgets::icon_button(ui, ' ', 18.0, name, on) };
    glyph(ui, &resp, if compact { 15.0 } else { 18.0 }, on);
    resp
}

/// The visualizer's icon, a little meter, `size` like a font icon's, over a button
/// drawn without one (Lucide's subset here has none to fit).
pub(super) fn glyph(ui: &Ui, resp: &egui::Response, size: f32, on: bool) {
    let h = theme::anim_bool(ui.ctx(), resp.id.with("vis-h"), resp.hovered() || on, 0.15);
    let color = theme::lerp_color(theme::text_dim(), theme::text(), h);
    let s = size / 18.0;
    for (i, frac) in [0.45, 1.0, 0.7, 0.3].into_iter().enumerate() {
        let x = resp.rect.center().x + (i as f32 - 1.5) * 4.4 * s;
        let half = 8.0 * s * frac;
        ui.painter().line_segment([pos2(x, resp.rect.center().y - half), pos2(x, resp.rect.center().y + half)], Stroke::new(2.0 * s, color));
    }
}

/// The picker from the player bar's button (or, in full screen, the header's): the styles,
/// the variants of those on, MilkDrop's presets, and where they draw. `above`: from the
/// player bar, opening upward.
pub(super) fn menu(app: &mut App, resp: &egui::Response, above: bool) {
    let popup = widgets::menu_popup(resp);
    let popup = if above { popup.align(egui::RectAlign::TOP_END).align_alternatives(&[egui::RectAlign::BOTTOM_END]) } else { popup };
    popup.close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        widgets::menu_body(ui, 300.0);
        // With several styles on and MilkDrop's choices, taller than a small window.
        let most = (ui.ctx().content_rect().height() - 140.0).max(240.0);
        egui::ScrollArea::vertical().max_height(most).show(ui, |ui| picker(app, ui));
    });
}

pub(super) fn heading(ui: &mut Ui, text: &str) {
    ui.add_space(4.0);
    ui.label(RichText::new(text).font(theme::semibold(12.0)).color(theme::text_dim()));
    ui.add_space(2.0);
}

/// A chip for each style, lit for those `layers` has; one that can't show here (MilkDrop
/// without OpenGL) greyed out with `why_not` over it. The style clicked, if any.
fn style_chips(ui: &mut Ui, layers: &[Style], can_show: impl Fn(Style) -> bool, why_not: &str) -> Option<Style> {
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        for s in Style::ALL {
            if s == Style::Milkdrop && !milkdrop::BUILT_IN {
                continue;
            }
            let on = if s == Style::Off { layers.is_empty() } else { layers.contains(&s) };
            let shows = can_show(s);
            // One on that can't show here stays to be turned off. `add_enabled`, not
            // `add_enabled_ui`: a row can't wrap a Ui of its own, so every chip after it ran
            // on in one line, past the window's edge.
            let chip = ui.add_enabled(shows || on, |ui: &mut Ui| widgets::default_chip(ui, s.label(), on));
            let chip = if shows { chip } else { chip.on_disabled_hover_text(why_not) };
            if chip.clicked() {
                clicked = Some(s);
            }
        }
    });
    clicked
}

fn picker(app: &mut App, ui: &mut Ui) {
    heading(ui, crate::tr!("settings-visualizer"));
    if let Some(s) = style_chips(ui, &app.vis.layers, |s| app.vis.can_show(s), app.vis.milk.why_not()) {
        // The audio thread follows on the next frame (`sync_spectrum`).
        app.vis.toggle(s);
    }
    ui.add_space(2.0);
    ui.label(RichText::new(crate::tr!("visualizer-layers-hint")).font(theme::regular(11.5)).color(theme::text_dim()));
    for s in app.vis.layers.clone() {
        let variants = s.variants();
        if variants.is_empty() {
            continue;
        }
        heading(ui, s.label());
        let chosen = app.vis.variant_of(s);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for (i, v) in variants.into_iter().enumerate() {
                if widgets::default_chip(ui, v, i == chosen).clicked() {
                    app.vis.set_variant(s, i);
                }
            }
        });
    }
    if app.vis.layers.contains(&Style::Milkdrop) {
        app.vis.milk.picker(ui);
    }
    if app.vis.on() {
        heading(ui, crate::tr!("visualizer-where"));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            if widgets::default_chip(ui, crate::tr!("visualizer-behind"), !app.vis.on_cover).clicked() {
                app.vis.on_cover = false;
            }
            if widgets::default_chip(ui, crate::tr!("visualizer-on-cover"), app.vis.on_cover).clicked() {
                app.vis.on_cover = true;
            }
        });
        heading(ui, crate::tr!("visualizer-with-video"));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            if widgets::default_chip(ui, crate::tr!("visualizer-behind-video"), !app.vis.on_video).clicked() {
                app.vis.on_video = false;
            }
            if widgets::default_chip(ui, crate::tr!("visualizer-on-video"), app.vis.on_video).clicked() {
                app.vis.on_video = true;
            }
        });
    }
    ui.add_space(4.0);
}

/// Settings › Appearance › Visualizer's control: the same picker, in a dropdown.
pub(super) fn settings_control(app: &mut App, ui: &mut Ui) {
    let btn = super::pages::dropdown_button(ui, &app.vis.name(), 210.0, crate::tr!("settings-visualizer"));
    menu(app, &btn, false);
}

/// Whether Now playing shows it now, and how strongly: less while lyrics, Up next, Related or
/// Comments share the view (`panel`). `over`: asked for the cover or video it draws on, not
/// for the background behind them; Where (or With a video, while one shows) picks which.
pub(super) fn strength(app: &App, over: bool, panel: bool) -> Option<f32> {
    let on_top = if app.shown_video().is_some() { app.vis.on_video } else { app.vis.on_cover };
    // A phone's music isn't heard here: there'd be nothing to show but flat lines.
    (app.vis.on() && app.playing() && on_top == over && !super::shell::on_phone(app)).then_some(if panel { 0.4 } else { 1.0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsl_round_trips() {
        for c in [Color32::from_rgb(200, 30, 90), Color32::from_rgb(20, 180, 60), Color32::from_rgb(40, 60, 230)] {
            let (h, s, l) = to_hsl(c);
            let back = hsl(h, s, l);
            for (a, b) in [(c.r(), back.r()), (c.g(), back.g()), (c.b(), back.b())] {
                assert!(a.abs_diff(b) <= 1, "{c:?} came back {back:?}");
            }
        }
    }

    #[test]
    fn the_old_on_off_setting_still_reads() {
        assert_eq!(Style::from_key("1"), Some(Style::Classic));
        assert_eq!(Style::from_key("0"), Some(Style::Off));
        for s in Style::ALL {
            assert_eq!(Style::from_key(s.key()), Some(s));
        }
        let load = |v: &str| Vis::load(&|k| (k == "visualizer").then(|| v.to_owned())).layers;
        assert_eq!(load("1"), [Style::Classic]);
        assert!(load("0").is_empty() && load("off").is_empty());
        assert_eq!(load("wavy"), [Style::Wavy]);
    }

    #[test]
    fn settings_survive_a_save() {
        let mut saved = std::collections::HashMap::new();
        let mut v = Vis::load(&|_| None);
        v.set_style(Style::Circles);
        v.set_variant(Style::Circles, 3);
        v.on_cover = true;
        v.on_video = false;
        v.save(&mut |k, val| {
            saved.insert(k.to_owned(), val);
        });
        let back = Vis::load(&|k| saved.get(k).cloned());
        assert_eq!((back.layers.as_slice(), back.variant_of(Style::Circles), back.on_cover, back.on_video), ([Style::Circles].as_slice(), 3, true, false));
        saved.insert("visualizer_on_cover".into(), "0".into());
        saved.insert("visualizer_on_video".into(), "1".into());
        let back = Vis::load(&|k| saved.get(k).cloned());
        assert!(!back.on_cover && back.on_video);
    }

    #[test]
    fn layers_survive_a_save_in_the_order_turned_on() {
        let mut saved = std::collections::HashMap::new();
        let mut v = Vis::load(&|_| None);
        for s in [Style::Wavy, Style::Aurora, Style::Fireworks] {
            v.toggle(s);
        }
        v.save(&mut |k, val| {
            saved.insert(k.to_owned(), val);
        });
        assert_eq!(saved["visualizer"], "wavy,aurora,fireworks");
        assert_eq!(Vis::load(&|k| saved.get(k).cloned()).layers, [Style::Wavy, Style::Aurora, Style::Fireworks]);
        // Off, and a list with nonsense and repeats in it.
        v.toggle(Style::Off);
        v.save(&mut |k, val| {
            saved.insert(k.to_owned(), val);
        });
        assert_eq!(saved["visualizer"], "off");
        saved.insert("visualizer".into(), "bars, lasers,bars,off,ridges".into());
        assert_eq!(Vis::load(&|k| saved.get(k).cloned()).layers, [Style::Bars, Style::Ridges]);
    }

    #[test]
    fn a_video_gets_it_on_top_unless_moved_behind() {
        // Settings from before the choice: on the video, whatever Where says for the cover.
        let mut saved = std::collections::HashMap::from([("visualizer".to_owned(), "wavy".to_owned()), ("visualizer_on_cover".to_owned(), "0".to_owned())]);
        let v = Vis::load(&|k| saved.get(k).cloned());
        assert!(!v.on_cover && v.on_video);
        saved.insert("visualizer_on_video".into(), "0".into());
        assert!(!Vis::load(&|k| saved.get(k).cloned()).on_video);
    }

    #[test]
    fn v_goes_round_every_style_and_back() {
        let mut v = Vis::load(&|_| None);
        assert!(v.layers.is_empty());
        let cycle = v.cycle();
        // MilkDrop where projectM is built in and draws, and every other style anywhere.
        assert_eq!(cycle.len(), Style::ALL.len() - usize::from(!v.milk.available()));
        v.step_style(true);
        assert_eq!(v.layers, [Style::Classic]);
        v.step_style(false);
        assert!(v.layers.is_empty());
        v.step_style(false);
        assert_eq!(v.layers, [*cycle.last().unwrap()]);
        for _ in 0..cycle.len() {
            v.step_style(true);
        }
        assert_eq!(v.layers, [*cycle.last().unwrap()]);
    }

    #[test]
    fn with_several_on_v_changes_only_the_newest() {
        let mut v = Vis::load(&|_| None);
        v.toggle(Style::Wavy);
        v.toggle(Style::Bars);
        v.step_style(true);
        assert_eq!(v.layers, [Style::Wavy, Style::Circles]);
        // Never to Off, nor to a style already on.
        for _ in 0..40 {
            v.step_style(false);
            assert_eq!(v.layers.len(), 2);
            assert_eq!(v.layers[0], Style::Wavy);
            assert!(!matches!(v.layers[1], Style::Wavy | Style::Off));
        }
    }

    #[test]
    fn chips_turn_styles_on_and_off_and_off_turns_all_off() {
        let mut v = Vis::load(&|_| None);
        v.toggle(Style::Snowfall);
        v.toggle(Style::Starfield);
        assert!(v.on());
        v.toggle(Style::Snowfall);
        assert_eq!(v.layers, [Style::Starfield]);
        v.toggle(Style::Ridges);
        v.toggle(Style::Off);
        assert!(v.layers.is_empty() && !v.on());
    }

    #[test]
    fn what_fills_the_area_draws_under_what_floats_on_it() {
        let mut all: Vec<Style> = Style::ALL.into_iter().filter(|&s| s != Style::Off).collect();
        all.sort_by_key(|s| s.depth());
        assert_eq!(all.first(), Some(&Style::Milkdrop));
        assert_eq!(all.last(), Some(&Style::Wavy));
        assert!(Style::Aurora.depth() < Style::Starfield.depth() && Style::Ridges.depth() < Style::Fireworks.depth());
    }

    #[test]
    fn a_style_with_variants_is_named_with_its_variant() {
        let mut v = Vis::load(&|_| None);
        v.set_style(Style::Wavy);
        assert_eq!(v.name(), Style::Wavy.label());
        v.set_style(Style::Bars);
        v.set_variant(Style::Bars, 1);
        assert_eq!(v.name(), format!("{} · {}", Style::Bars.label(), Style::Bars.variants()[1]));
        v.toggle(Style::Wavy);
        assert_eq!(v.name(), format!("{} · {} + {}", Style::Bars.label(), Style::Bars.variants()[1], Style::Wavy.label()));
        v.toggle(Style::Off);
        assert_eq!(v.name(), Style::Off.label());
    }

    #[test]
    fn bands_between_bars_blend() {
        let mut bars = [0.0; BARS];
        bars[1] = 1.0;
        assert!((band(&bars, 1.0 / (BARS - 1) as f32) - 1.0).abs() < 1e-4);
        assert!((band(&bars, 0.5 / (BARS - 1) as f32) - 0.5).abs() < 1e-4);
    }

    #[test]
    fn a_kick_of_the_bass_is_a_beat_and_a_steady_bass_is_not() {
        let mut b = Beat::default();
        let dt = 1.0 / 60.0;
        // A steady level, once settled, never counts.
        for _ in 0..300 {
            b.hit(0.4, dt);
        }
        assert_eq!((0..600).filter(|_| b.hit(0.4, dt)).count(), 0);
        // Kicks twice a second do, each once.
        let mut hits = 0;
        for i in 0..600 {
            let kick = if i % 30 < 3 { 0.9 } else { 0.2 };
            hits += usize::from(b.hit(kick, dt));
        }
        assert!((18..=21).contains(&hits), "{hits} beats in 20 kicks");
    }

    #[test]
    fn the_style_chips_wrap_inside_the_menu_even_with_one_greyed_out() {
        // As the player bar's button opens it: the menu's width, its scroll area, and
        // MilkDrop greyed out (no OpenGL), which once ran every chip on in one line.
        let ctx = egui::Context::default();
        for frame in 0..3 {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200.0, 780.0))), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| {
                let resp = ui.button("open");
                if frame == 0 {
                    egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&resp));
                }
                let shown = widgets::menu_popup(&resp).close_behavior(egui::PopupCloseBehavior::IgnoreClicks).show(|ui| {
                    widgets::menu_body(ui, 300.0);
                    egui::ScrollArea::vertical().max_height(600.0).show(ui, |ui| style_chips(ui, &[Style::Wavy], |s| s != Style::Milkdrop, "no OpenGL"));
                });
                let size = shown.expect("the menu shows").response.rect.size();
                assert!(size.x < 340.0, "frame {frame}: the menu grew {} wide", size.x);
                assert!(size.y > 100.0, "frame {frame}: the chips should take several rows, not {} high", size.y);
            });
            out.textures_delta.clear();
        }
    }
}

