//! Now playing's visualizers, after the set ThemeSong for YouTube Music offers: the same
//! looks (Wavy, Bars, Circles, Experimental, Spider-Verse, Disco Ball, Snowfall, Retro
//! bars), each drawn here from scratch with egui shapes. Picked from the player bar's
//! visualizer button (in full screen, the header's), with V and Shift+V, or in Settings ›
//! Appearance › Visualizer, behind everything or on the cover, and on a music video or
//! behind it.

use std::f32::consts::TAU;

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Ui, Vec2, pos2, vec2};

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
}

impl Style {
    pub const ALL: [Self; 10] = [Self::Off, Self::Classic, Self::Wavy, Self::Bars, Self::Circles, Self::Experimental, Self::SpiderVerse, Self::DiscoBall, Self::Snowfall, Self::RetroBars];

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
        }
    }

    /// The style's own variants, by name; empty for one look only.
    fn variants(self) -> Vec<&'static str> {
        match self {
            Self::Bars => vec![crate::tr!("visualizer-rainbow"), crate::tr!("visualizer-accent"), crate::tr!("visualizer-palette"), crate::tr!("visualizer-dancing-palette")],
            Self::Circles => vec![crate::tr!("visualizer-rainbow"), crate::tr!("visualizer-accent"), crate::tr!("visualizer-palette"), crate::tr!("visualizer-party"), crate::tr!("visualizer-bubbles")],
            Self::Experimental => vec![crate::tr!("visualizer-dot-ring"), crate::tr!("visualizer-lines"), crate::tr!("visualizer-ring"), crate::tr!("visualizer-particles")],
            _ => Vec::new(),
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

pub struct Vis {
    pub style: Style,
    /// Each style's chosen variant, by `Style::ALL` index.
    variant: [u8; Style::ALL.len()],
    /// Drawn over the cover rather than behind everything.
    pub on_cover: bool,
    /// Drawn over a music video rather than behind it, where little of it would show.
    pub on_video: bool,
    last: f64,
    rng: u64,
    balls: Vec<Ball>,
    motes: Vec<Mote>,
    peaks: Vec<f32>,
    spin: f32,
    zoom: f32,
    /// Wavy's line as shown, and the peak its gain follows.
    wave_shown: Vec<f32>,
    wave_peak: f32,
    palette: Option<(Color32, [Color32; 6])>,
}

impl Vis {
    pub(super) fn load(get: &dyn Fn(&str) -> Option<String>) -> Self {
        let mut variant = [0; Style::ALL.len()];
        for (v, c) in variant.iter_mut().zip(get("visualizer_variants").unwrap_or_default().split(',')) {
            *v = c.parse().unwrap_or(0);
        }
        Self {
            style: get("visualizer").and_then(|v| Style::from_key(&v)).unwrap_or(Style::Off),
            variant,
            // Over the cover, as the extension draws over the player, unless moved behind.
            on_cover: get("visualizer_on_cover").is_none_or(|v| v == "1"),
            // A video fills the middle, so behind it there's only its edges.
            on_video: get("visualizer_on_video").is_none_or(|v| v == "1"),
            last: 0.0,
            rng: 0x9e37_79b9_7f4a_7c15,
            balls: Vec::new(),
            motes: Vec::new(),
            peaks: Vec::new(),
            spin: 0.0,
            zoom: 1.0,
            wave_shown: Vec::new(),
            wave_peak: 0.0,
            palette: None,
        }
    }

    pub(super) fn save(&self, set: &mut dyn FnMut(&str, String)) {
        set("visualizer", self.style.key().to_owned());
        set("visualizer_variants", self.variant.iter().map(u8::to_string).collect::<Vec<_>>().join(","));
        set("visualizer_on_cover", if self.on_cover { "1" } else { "0" }.to_owned());
        set("visualizer_on_video", if self.on_video { "1" } else { "0" }.to_owned());
    }

    pub fn on(&self) -> bool {
        self.style != Style::Off
    }

    fn index(style: Style) -> usize {
        Style::ALL.iter().position(|&s| s == style).unwrap_or(0)
    }

    fn variant(&self) -> usize {
        let n = self.style.variants().len().max(1);
        self.variant[Self::index(self.style)] as usize % n
    }

    fn set_style(&mut self, style: Style) {
        if style != self.style {
            self.style = style;
            // Each starts afresh: circles, snow and particles make their own.
            (self.balls, self.motes, self.peaks) = (Vec::new(), Vec::new(), Vec::new());
        }
    }

    /// The next style along (or the one before), round to Off and on: V, Shift+V and the
    /// wheel over the visualizer button.
    pub(super) fn step_style(&mut self, forward: bool) {
        let n = Style::ALL.len();
        let i = Self::index(self.style);
        self.set_style(Style::ALL[if forward { (i + 1) % n } else { (i + n - 1) % n }]);
    }

    /// The style's name, with its variant's when it has them: "Bars · Rainbow".
    pub(super) fn name(&self) -> String {
        match self.style.variants().get(self.variant()) {
            Some(v) => format!("{} · {v}", self.style.label()),
            None => self.style.label().to_owned(),
        }
    }

    fn set_variant(&mut self, v: usize) {
        self.variant[Self::index(self.style)] = v as u8;
        (self.balls, self.motes) = (Vec::new(), Vec::new());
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

/// Draws the chosen visualizer in `rect`; `k` how much of it shows.
pub(super) fn paint(app: &mut App, painter: &Painter, rect: Rect, k: f32) {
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
    let f = Frame {
        p: &painter.with_clip_rect(rect.intersect(painter.clip_rect())),
        r: rect,
        bars: status.spectrum(),
        wave: if vis.style == Style::Wavy { status.wave() } else { [0.0; WAVE] },
        dt,
        t: now as f32,
        accent,
        pal: vis.palette.map_or([accent; 6], |(_, p)| p),
        k,
        variant: vis.variant(),
    };
    match vis.style {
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
            vis.spin += f.dt * 0.6;
            let bass = band(&f.bars, 0.05);
            vis.zoom += (1.0 + bass * 0.6 - vis.zoom) * (f.dt * 8.0).min(1.0);
            const N: usize = 180;
            let level = f.level();
            for (scale, w, a) in [(1.0, 4.0, 1.0), (0.7, 2.0, 0.45)] {
                let pts: Vec<Pos2> = (0..N)
                    .map(|j| {
                        let a = j as f32 / N as f32 * TAU + vis.spin * scale;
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
    vis.spin += f.dt * 0.5;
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
            let (lo0, lo1) = (j as f32 / lon_n as f32 * TAU + vis.spin, (j + 1) as f32 / lon_n as f32 * TAU + vis.spin);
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
    if vis.motes.is_empty() {
        vis.motes = (0..700).map(|_| Mote { pos: vec2(vis.rand(), vis.rand()), vel: vec2(0.0, 0.02 + vis.rand() * 0.1), size: 1.5 + vis.rand() * 1.5, hue: vis.rand() * TAU }).collect();
    }
    for m in &mut vis.motes {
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

/// The picker from the player bar's button (or, in full screen, the header's): the styles, the chosen one's variants, and where it draws.
/// `above`: from the player bar, opening upward.
pub(super) fn menu(app: &mut App, resp: &egui::Response, above: bool) {
    let popup = widgets::menu_popup(resp);
    let popup = if above { popup.align(egui::RectAlign::TOP_END).align_alternatives(&[egui::RectAlign::BOTTOM_END]) } else { popup };
    popup.close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        widgets::menu_body(ui, 260.0);
        picker(app, ui);
    });
}

fn heading(ui: &mut Ui, text: &str) {
    ui.add_space(4.0);
    ui.label(egui::RichText::new(text).font(theme::semibold(12.0)).color(theme::text_dim()));
    ui.add_space(2.0);
}

fn picker(app: &mut App, ui: &mut Ui) {
    heading(ui, crate::tr!("settings-visualizer"));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        for s in Style::ALL {
            if widgets::default_chip(ui, s.label(), app.vis.style == s).clicked() {
                // The audio thread follows on the next frame (`sync_spectrum`).
                app.vis.set_style(s);
            }
        }
    });
    let variants = app.vis.style.variants();
    if !variants.is_empty() {
        heading(ui, crate::tr!("visualizer-variant"));
        let chosen = app.vis.variant();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for (i, v) in variants.into_iter().enumerate() {
                if widgets::default_chip(ui, v, i == chosen).clicked() {
                    app.vis.set_variant(i);
                }
            }
        });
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
    }

    #[test]
    fn settings_survive_a_save() {
        let mut saved = std::collections::HashMap::new();
        let mut v = Vis::load(&|_| None);
        v.set_style(Style::Circles);
        v.set_variant(3);
        v.on_cover = true;
        v.on_video = false;
        v.save(&mut |k, val| {
            saved.insert(k.to_owned(), val);
        });
        let back = Vis::load(&|k| saved.get(k).cloned());
        assert_eq!((back.style, back.variant(), back.on_cover, back.on_video), (Style::Circles, 3, true, false));
        saved.insert("visualizer_on_cover".into(), "0".into());
        saved.insert("visualizer_on_video".into(), "1".into());
        let back = Vis::load(&|k| saved.get(k).cloned());
        assert!(!back.on_cover && back.on_video);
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
        assert_eq!(v.style, Style::Off);
        v.step_style(true);
        assert_eq!(v.style, Style::Classic);
        v.step_style(false);
        v.step_style(false);
        assert_eq!(v.style, Style::RetroBars);
        for _ in 0..Style::ALL.len() {
            v.step_style(true);
        }
        assert_eq!(v.style, Style::RetroBars);
    }

    #[test]
    fn a_style_with_variants_is_named_with_its_variant() {
        let mut v = Vis::load(&|_| None);
        v.set_style(Style::Wavy);
        assert_eq!(v.name(), Style::Wavy.label());
        v.set_style(Style::Bars);
        v.set_variant(1);
        assert_eq!(v.name(), format!("{} · {}", Style::Bars.label(), Style::Bars.variants()[1]));
    }

    #[test]
    fn bands_between_bars_blend() {
        let mut bars = [0.0; BARS];
        bars[1] = 1.0;
        assert!((band(&bars, 1.0 / (BARS - 1) as f32) - 1.0).abs() < 1e-4);
        assert!((band(&bars, 0.5 / (BARS - 1) as f32) - 0.5).abs() < 1e-4);
    }
}
