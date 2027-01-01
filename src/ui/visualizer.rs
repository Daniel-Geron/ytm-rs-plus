//! Now playing's visualizers, after the set ThemeSong for YouTube Music offers: the same
//! looks (Wavy, Bars, Circles, Experimental, Spider-Verse, Disco Ball, Snowfall, Retro
//! bars), each drawn here from scratch with egui shapes; this fork's own (Starfield,
//! Sunburst, Ridges, Fireworks, Aurora, Tunnel, Lasers, Synthwave, Lava lamp, Ripples,
//! Oscilloscope, Helix, Fire); and MilkDrop's presets through projectM (milkdrop.rs), a slot
//! for each kind of them. Several can show at once, each at its own depth. Picked from the
//! player bar's visualizer button (in full screen, the header's), with V and Shift+V, or in
//! Settings › Appearance › Visualizer, behind everything or on the cover, and on a music
//! video or behind it. The first one ever turned on waits for a photosensitivity warning.

use std::collections::VecDeque;
use std::f32::consts::TAU;

use egui::{Color32, Painter, Pos2, Rect, RichText, Shape, Stroke, Ui, Vec2, pos2, vec2};

use super::milkdrop::{self, Kind, Place};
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
    Tunnel,
    Lasers,
    Synthwave,
    LavaLamp,
    Ripples,
    Oscilloscope,
    Helix,
    Fire,
    /// MilkDrop's presets of one kind, or all of them mixed, through projectM.
    Milk(Kind),
}

impl Style {
    /// In the picker's and V's order. A style's variant is saved by its place here, so new
    /// ones go after the others, before MilkDrop's.
    pub const ALL: [Self; 34] = [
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
        Self::Tunnel,
        Self::Lasers,
        Self::Synthwave,
        Self::LavaLamp,
        Self::Ripples,
        Self::Oscilloscope,
        Self::Helix,
        Self::Fire,
        Self::Milk(Kind::Mix),
        Self::Milk(Kind::Dancer),
        Self::Milk(Kind::Drawing),
        Self::Milk(Kind::Fractal),
        Self::Milk(Kind::Geometric),
        Self::Milk(Kind::Hypnotic),
        Self::Milk(Kind::Particles),
        Self::Milk(Kind::Reaction),
        Self::Milk(Kind::Sparkle),
        Self::Milk(Kind::Supernova),
        Self::Milk(Kind::Waveform),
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
            Self::Tunnel => "tunnel",
            Self::Lasers => "lasers",
            Self::Synthwave => "synthwave",
            Self::LavaLamp => "lava-lamp",
            Self::Ripples => "ripples",
            Self::Oscilloscope => "oscilloscope",
            Self::Helix => "helix",
            Self::Fire => "fire",
            Self::Milk(kind) => kind.key(),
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
            Self::Tunnel => crate::tr!("visualizer-tunnel"),
            Self::Lasers => crate::tr!("visualizer-lasers"),
            Self::Synthwave => crate::tr!("visualizer-synthwave"),
            Self::LavaLamp => crate::tr!("visualizer-lava-lamp"),
            Self::Ripples => crate::tr!("visualizer-ripples"),
            Self::Oscilloscope => crate::tr!("visualizer-oscilloscope"),
            Self::Helix => crate::tr!("visualizer-helix"),
            Self::Fire => crate::tr!("visualizer-fire"),
            // Its chip, under the MilkDrop heading.
            Self::Milk(kind) => kind.label(),
        }
    }

    /// The style's own variants, by name; empty for one look only.
    fn variants(self) -> Vec<&'static str> {
        let (white, accent, rainbow, palette) = (crate::tr!("visualizer-white"), crate::tr!("visualizer-accent"), crate::tr!("visualizer-rainbow"), crate::tr!("visualizer-palette"));
        match self {
            Self::Bars => vec![rainbow, accent, palette, crate::tr!("visualizer-dancing-palette")],
            Self::Circles => vec![rainbow, accent, palette, crate::tr!("visualizer-party"), crate::tr!("visualizer-bubbles")],
            Self::Experimental => vec![crate::tr!("visualizer-dot-ring"), crate::tr!("visualizer-lines"), crate::tr!("visualizer-ring"), crate::tr!("visualizer-particles")],
            Self::Starfield | Self::Ridges => vec![white, accent, rainbow],
            Self::Sunburst | Self::Helix => vec![rainbow, accent, palette],
            Self::Fireworks => vec![rainbow, palette],
            Self::Aurora => vec![crate::tr!("visualizer-northern"), accent, palette],
            Self::Tunnel => vec![rainbow, accent, white],
            Self::Lasers => vec![rainbow, crate::tr!("visualizer-green"), accent],
            Self::Synthwave => vec![crate::tr!("visualizer-sunset"), accent],
            Self::LavaLamp => vec![crate::tr!("visualizer-orange"), palette, rainbow],
            Self::Ripples => vec![crate::tr!("visualizer-water"), accent, rainbow],
            Self::Oscilloscope => vec![crate::tr!("visualizer-green"), white, rainbow],
            Self::Fire => vec![crate::tr!("visualizer-orange"), crate::tr!("visualizer-blue"), accent],
            _ => Vec::new(),
        }
    }

    /// Where it draws among the others on, lowest first: what fills the area goes under
    /// what floats over it, and the waveform over all.
    fn depth(self) -> u8 {
        match self {
            Self::Milk(_) => 0,
            Self::Synthwave => 1,
            Self::Aurora => 2,
            Self::LavaLamp => 3,
            Self::SpiderVerse => 4,
            Self::DiscoBall => 5,
            Self::Tunnel => 6,
            Self::Starfield => 7,
            Self::Snowfall => 8,
            Self::Ridges => 9,
            Self::Fire => 10,
            Self::Classic | Self::Bars | Self::RetroBars => 11,
            Self::Sunburst => 12,
            Self::Circles | Self::Experimental => 13,
            Self::Ripples => 14,
            Self::Helix => 15,
            Self::Lasers => 16,
            Self::Fireworks => 17,
            Self::Oscilloscope => 18,
            Self::Wavy => 19,
            Self::Off => 20,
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

/// One of Tunnel's rings: how far off (`TUNNEL_FAR` .. 0), its turn, and the spectrum as it
/// was when it set off.
struct Ring {
    z: f32,
    turn: f32,
    bands: [f32; TUNNEL_BANDS],
    hue: f32,
}

/// A blob of Lava lamp's, bobbing on its own slow curve: across (`x` ± `ax`, in heights) and
/// up and down (0.5 ± `ay`), each at its own pace; swelling with its band (`at`).
struct Blob {
    x: f32,
    ax: f32,
    fx: f32,
    px: f32,
    ay: f32,
    fy: f32,
    py: f32,
    size: f32,
    hue: f32,
    at: f32,
}

/// A ring spreading on water: where (0..1 across and down), how old, how long it lasts, how
/// strong, how fast it spreads (shorter sides a second) and how wide its waves.
struct Ripple {
    at: Vec2,
    age: f32,
    life: f32,
    power: f32,
    speed: f32,
    size: f32,
    hue: f32,
}

/// A puff of Fire's flame (0..1 across and down), or an ember flying up off it.
struct Flame {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    max: f32,
    size: f32,
    ember: bool,
}

/// What waits for the photosensitivity warning's answer: a style's chip, or V's step.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pending {
    Toggle(Style),
    Step(bool),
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
/// Corners of each of Tunnel's rings, and the bands each keeps of the spectrum.
const TUNNEL_SIDES: usize = 72;
const TUNNEL_BANDS: usize = 24;
/// How far off a ring sets out, how far behind the one before, and how much further round
/// the rainbow (degrees).
const TUNNEL_FAR: f32 = 6.5;
const TUNNEL_GAP: f32 = 0.42;
const TUNNEL_HUE_STEP: f32 = 13.0;
/// Lasers' emitters along the bottom, and the beams each fans out.
const EMITTERS: usize = 5;
const BEAMS: usize = 7;
/// Oscilloscope's trace plots the waveform against itself this many samples on and twice
/// that, and keeps this many frames of it glowing as it fades.
const SCOPE_LAG: usize = 14;
const SCOPE_TRAILS: usize = 6;

pub struct Vis {
    /// The styles showing, in the order they were turned on; none is Off. They draw
    /// together, each at its own depth (`Style::depth`).
    pub layers: Vec<Style>,
    /// The photosensitivity warning was agreed to (or visualizers were on from before it):
    /// turning one on no longer waits for it.
    pub warned: bool,
    /// What waits for that warning (`warning`).
    pending: Option<Pending>,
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
    /// A kick of the bass, for every style that answers one but Fireworks (`Frame::hit`).
    pulse: Beat,
    /// Ridges' lines, newest last, and the time to the next.
    ridges: VecDeque<[f32; RIDGE_POINTS]>,
    ridge_clock: f32,
    /// Tunnel's rings, the nearest first, how fast they come and how far it has turned.
    rings: VecDeque<Ring>,
    tunnel_speed: f32,
    tunnel_turn: f32,
    /// Lasers' sweep, the pattern their fans make (a new one every fourth beat), and where
    /// each emitter aims, easing toward it.
    laser_phase: f32,
    laser_beats: u32,
    laser_pattern: u8,
    laser_aim: [f32; EMITTERS],
    /// Synthwave's floor, scrolled a fraction of a square, and its mountains as shown.
    grid_scroll: f32,
    mountains: Vec<f32>,
    blobs: Vec<Blob>,
    lava_clock: f32,
    ripples: Vec<Ripple>,
    /// Oscilloscope's turn, the peak its size follows, and its last frames, newest last.
    scope_turn: f32,
    scope_peak: f32,
    scope_clock: f32,
    traces: VecDeque<Vec<Vec2>>,
    helix_turn: f32,
    /// Fire's flames and embers, and the part of one due that the last frame didn't start.
    flames: Vec<Flame>,
    flame_due: f32,
    palette: Option<(Color32, [Color32; 6])>,
    pub milk: milkdrop::Milk,
}

impl Vis {
    pub(super) fn load(get: &dyn Fn(&str) -> Option<String>) -> Self {
        let mut variant = [0; Style::ALL.len()];
        for (v, c) in variant.iter_mut().zip(get("visualizer_variants").unwrap_or_default().split(',')) {
            *v = c.parse().unwrap_or(0);
        }
        // A list ("wavy,milkdrop"), or from before there were layers, one style; MilkDrop's
        // first slot only, since it shows one at a time.
        let mut layers: Vec<Style> = Vec::new();
        for k in get("visualizer").unwrap_or_default().split(',') {
            if let Some(s) = Style::from_key(k.trim())
                && s != Style::Off
                && !layers.contains(&s)
                && !(matches!(s, Style::Milk(_)) && layers.iter().any(|l| matches!(l, Style::Milk(_))))
            {
                layers.push(s);
            }
        }
        let mut milk = milkdrop::Milk::new(milkdrop::Settings::load(get));
        if let Some(&Style::Milk(kind)) = layers.iter().find(|l| matches!(l, Style::Milk(_))) {
            milk.kind = kind;
        }
        Self {
            // Someone with visualizers on from before the warning has seen them already.
            warned: get("visualizer_warned").is_some_and(|v| v == "1") || !layers.is_empty(),
            pending: None,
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
            pulse: Beat::default(),
            ridges: VecDeque::new(),
            ridge_clock: 0.0,
            rings: VecDeque::new(),
            tunnel_speed: 1.0,
            tunnel_turn: 0.0,
            laser_phase: 0.0,
            laser_beats: 0,
            laser_pattern: 0,
            laser_aim: [0.0; EMITTERS],
            grid_scroll: 0.0,
            mountains: Vec::new(),
            blobs: Vec::new(),
            lava_clock: 0.0,
            ripples: Vec::new(),
            scope_turn: 0.0,
            scope_peak: 0.0,
            scope_clock: 0.0,
            traces: VecDeque::new(),
            helix_turn: 0.0,
            flames: Vec::new(),
            flame_due: 0.0,
            palette: None,
            milk,
        }
    }

    pub(super) fn save(&self, set: &mut dyn FnMut(&str, String)) {
        let layers = if self.layers.is_empty() { Style::Off.key().to_owned() } else { self.layers.iter().map(|s| s.key()).collect::<Vec<_>>().join(",") };
        set("visualizer", layers);
        set("visualizer_variants", self.variant.iter().map(u8::to_string).collect::<Vec<_>>().join(","));
        set("visualizer_on_cover", if self.on_cover { "1" } else { "0" }.to_owned());
        set("visualizer_on_video", if self.on_video { "1" } else { "0" }.to_owned());
        set("visualizer_warned", if self.warned { "1" } else { "0" }.to_owned());
        self.milk.settings.save(set);
    }

    /// Whether `style` can show here: MilkDrop only where projectM runs.
    fn can_show(&self, style: Style) -> bool {
        !matches!(style, Style::Milk(_)) || self.milk.available()
    }

    /// Whether any visualizer shows.
    pub fn on(&self) -> bool {
        self.layers.iter().any(|&s| self.can_show(s))
    }

    /// Whether one of MilkDrop's slots is among those showing.
    pub(super) fn milk_on(&self) -> bool {
        self.layers.iter().any(|s| matches!(s, Style::Milk(_))) && self.milk.available()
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

    /// `style` on, over the others; one of MilkDrop's slots in place of any other on.
    fn turn_on(&mut self, style: Style) {
        if let Style::Milk(kind) = style {
            self.layers.retain(|s| !matches!(s, Style::Milk(_)));
            self.milk.kind = kind;
        }
        self.reset(style);
        self.layers.push(style);
    }

    /// A style chip: on, or off again; Off turns them all off. The first ever turned on
    /// waits for the photosensitivity warning.
    fn toggle(&mut self, style: Style) {
        if style == Style::Off {
            self.layers.clear();
        } else if let Some(i) = self.layers.iter().position(|&s| s == style) {
            self.layers.remove(i);
        } else if !self.warned {
            self.pending = Some(Pending::Toggle(style));
        } else {
            self.turn_on(style);
        }
    }

    /// The warning answered: Turn on does what waited for it, and it never asks again.
    fn answer_warning(&mut self, agreed: bool) {
        let Some(pending) = self.pending.take() else { return };
        if !agreed {
            return;
        }
        self.warned = true;
        match pending {
            Pending::Toggle(style) => self.toggle(style),
            Pending::Step(forward) => {
                self.step_style(forward);
            }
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
            Style::Tunnel => self.rings.clear(),
            Style::Synthwave => self.mountains.clear(),
            Style::LavaLamp => self.blobs.clear(),
            Style::Ripples => self.ripples.clear(),
            Style::Oscilloscope => self.traces.clear(),
            Style::Fire => self.flames.clear(),
            _ => {}
        }
    }

    /// The styles V goes round, in order: Off, and each that can show here.
    fn cycle(&self) -> Vec<Style> {
        Style::ALL.into_iter().filter(|&s| self.can_show(s)).collect()
    }

    /// The next style along (or the one before), round to Off and on: V, Shift+V and the
    /// wheel over the visualizer button. With several on, the newest goes round the styles
    /// not already on (nor MilkDrop's slots, while another of them is), and the rest stay.
    /// Whether it changed: the first time ever, it waits for the warning instead.
    pub(super) fn step_style(&mut self, forward: bool) -> bool {
        if !self.warned {
            self.pending = Some(Pending::Step(forward));
            return false;
        }
        let mut cycle = self.cycle();
        let newest = self.layers.last().copied().unwrap_or(Style::Off);
        if self.layers.len() > 1 {
            let others = &self.layers[..self.layers.len() - 1];
            let milk_under = others.iter().any(|s| matches!(s, Style::Milk(_)));
            cycle.retain(|s| *s != Style::Off && !others.contains(s) && !(milk_under && matches!(s, Style::Milk(_))));
        }
        // Every style on under one that can't show here (MilkDrop without OpenGL): nowhere to go.
        if cycle.is_empty() {
            return false;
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
        true
    }

    fn style_name(&self, style: Style) -> String {
        if let Style::Milk(kind) = style {
            return format!("{} · {}", crate::tr!("visualizer-milkdrop"), kind.label());
        }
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

/// A soft round glow into `mesh`: `color` in the middle, fading to nothing at `rad`.
fn glow(mesh: &mut egui::Mesh, at: Pos2, rad: f32, color: Color32) {
    const SIDES: u32 = 12;
    let k = mesh.vertices.len() as u32;
    mesh.colored_vertex(at, color);
    for i in 0..SIDES {
        let a = i as f32 / SIDES as f32 * TAU;
        mesh.colored_vertex(at + vec2(a.cos(), a.sin()) * rad, Color32::TRANSPARENT);
    }
    for i in 0..SIDES {
        mesh.add_triangle(k, k + 1 + i, k + 1 + (i + 1) % SIDES);
    }
}

/// A soft beam into `mesh` from `from` to `to`, `w0` and `w1` wide at its ends, `c0` along
/// its middle fading to `c1`, and nothing at its edges.
fn beam(mesh: &mut egui::Mesh, from: Pos2, to: Pos2, (w0, w1): (f32, f32), (c0, c1): (Color32, Color32)) {
    let d = to - from;
    let len = d.length();
    if len < 0.5 {
        return;
    }
    let n = vec2(-d.y, d.x) / len;
    let k = mesh.vertices.len() as u32;
    for (at, w, c) in [(from, w0, c0), (to, w1, c1)] {
        mesh.colored_vertex(at + n * w / 2.0, Color32::TRANSPARENT);
        mesh.colored_vertex(at, c);
        mesh.colored_vertex(at - n * w / 2.0, Color32::TRANSPARENT);
    }
    for (a, b) in [(0, 1), (1, 2)] {
        mesh.add_triangle(k + a, k + b, k + 3 + a);
        mesh.add_triangle(k + b, k + 3 + b, k + 3 + a);
    }
}

/// The colour at `x` along `stops` (place, colour), in order of place.
fn ramp(stops: &[(f32, Color32)], x: f32) -> Color32 {
    let i = stops.iter().position(|(at, _)| *at >= x).unwrap_or(stops.len() - 1);
    if i == 0 {
        return stops[0].1;
    }
    let ((a, ca), (b, cb)) = (stops[i - 1], stops[i]);
    theme::lerp_color(ca, cb, (x - a) / (b - a).max(1e-4))
}

/// `c` darker by `k` (0..1), as opaque as it was.
fn dim(c: Color32, k: f32) -> Color32 {
    let u = |v: u8| (v as f32 * k.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_premultiplied(u(c.r()), u(c.g()), u(c.b()), c.a())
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
    /// The bass kicked this frame.
    hit: bool,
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
    let bars = status.spectrum();
    let hit = vis.pulse.hit(band(&bars, 0.03).max(band(&bars, 0.08)), dt);
    let mut f = Frame {
        p: &p,
        r: rect,
        bars,
        wave: if vis.layers.iter().any(|s| matches!(s, Style::Wavy | Style::Oscilloscope)) { status.wave() } else { [0.0; WAVE] },
        dt,
        t: now as f32,
        accent,
        pal: vis.palette.map_or([accent; 6], |(_, p)| p),
        k,
        over,
        variant: 0,
        hit,
    };
    let mut order: Vec<Style> = vis.layers.iter().copied().filter(|&s| vis.can_show(s)).collect();
    order.sort_by_key(|s| s.depth());
    for style in order {
        f.variant = vis.variant_of(style);
        if let Style::Milk(kind) = style {
            vis.milk.kind = kind;
            vis.milk.paint(&p, rect, Place { k, over, radius }, &status);
        } else {
            draw(vis, style, &f);
        }
    }
    // New audio every ~3 ms: a frame at every refresh of the screen (vsync and `pace` hold
    // it there), past the 60 fps that frames otherwise wait for (`frame_pace`).
    app.full_rate_frame = true;
    ctx.request_repaint();
}

/// One of this file's own styles, drawn into `f`.
fn draw(vis: &mut Vis, style: Style, f: &Frame) {
    // Too small to show anything, and a size of nothing would divide by it.
    if f.r.width() < 4.0 || f.r.height() < 4.0 {
        return;
    }
    match style {
        Style::Off | Style::Milk(_) => {}
        Style::Classic => classic(f),
        Style::Wavy => wavy(vis, f),
        Style::Bars => bars(f),
        Style::Circles => circles(vis, f),
        Style::Experimental => experimental(vis, f),
        Style::SpiderVerse => spider_verse(f),
        Style::DiscoBall => disco_ball(vis, f),
        Style::Snowfall => snowfall(vis, f),
        Style::RetroBars => retro_bars(vis, f),
        Style::Starfield => starfield(vis, f),
        Style::Sunburst => sunburst(f),
        Style::Ridges => ridges(vis, f),
        Style::Fireworks => fireworks(vis, f),
        Style::Aurora => aurora(f),
        Style::Tunnel => tunnel(vis, f),
        Style::Lasers => lasers(vis, f),
        Style::Synthwave => synthwave(vis, f),
        Style::LavaLamp => lava_lamp(vis, f),
        Style::Ripples => ripples(vis, f),
        Style::Oscilloscope => oscilloscope(vis, f),
        Style::Helix => helix(vis, f),
        Style::Fire => fire(vis, f),
    }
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

/// Rings of the spectrum flying out of the middle at you, the tunnel bending away into the
/// distance and twisting, faster with the bass.
fn tunnel(vis: &mut Vis, f: &Frame) {
    let r = f.r;
    let bass = band(&f.bars, 0.03).max(band(&f.bars, 0.1));
    let want = 1.2 + bass * 3.0 + f.level() * 2.0;
    let rate = if want > vis.tunnel_speed { 10.0 } else { 1.5 };
    vis.tunnel_speed += (want - vis.tunnel_speed) * (1.0 - (-f.dt * rate).exp());
    vis.tunnel_turn += f.dt * (0.25 + f.level() * 0.6);
    let snapshot = |bars: &[f32; BARS]| -> [f32; TUNNEL_BANDS] { std::array::from_fn(|i| band(bars, i as f32 / (TUNNEL_BANDS - 1) as f32 * 0.85)) };
    if vis.rings.is_empty() {
        // A whole tunnel to start with, of the music as it is now.
        let (mut z, mut hue) = (0.3, (f.t * 40.0).rem_euclid(360.0));
        while z < TUNNEL_FAR {
            vis.rings.push_back(Ring { z, turn: vis.tunnel_turn + z * 0.15, bands: snapshot(&f.bars), hue });
            z += TUNNEL_GAP;
            hue = (hue + TUNNEL_HUE_STEP) % 360.0;
        }
    }
    let step = f.dt * vis.tunnel_speed;
    for ring in &mut vis.rings {
        ring.z -= step;
    }
    while vis.rings.front().is_some_and(|ring| ring.z < 0.2) {
        vis.rings.pop_front();
    }
    // A new one far off each time the last has come a gap nearer, a step further round the
    // rainbow.
    while let Some((z, hue)) = vis.rings.back().map(|ring| (ring.z + TUNNEL_GAP, (ring.hue + TUNNEL_HUE_STEP) % 360.0)).filter(|&(z, _)| z <= TUNNEL_FAR) {
        vis.rings.push_back(Ring { z, turn: vis.tunnel_turn, bands: snapshot(&f.bars), hue });
    }
    let c = r.center();
    let reach = r.width().min(r.height()) * if f.over { 0.16 } else { 0.24 };
    // Far off, its middle drifts: the tunnel bends.
    let drift = vec2((f.t * 0.31).sin() * r.width() * 0.12, (f.t * 0.23).cos() * r.height() * 0.1);
    let (ah, asat, _) = to_hsl(f.accent);
    let at = |bands: &[f32; TUNNEL_BANDS], u: f32| {
        let x = u.clamp(0.0, 1.0) * (TUNNEL_BANDS - 1) as f32;
        let i = (x as usize).min(TUNNEL_BANDS - 2);
        bands[i] + (bands[i + 1] - bands[i]) * (x - i as f32)
    };
    let color_of = |ring: &Ring| match f.variant {
        0 => hsl(ring.hue, 0.95, 0.6),
        1 => hsl(ah, asat.max(0.5), 0.45 + ring.bands.iter().sum::<f32>() / TUNNEL_BANDS as f32 * 0.35),
        _ => Color32::from_rgb(235, 240, 255),
    };
    // Each ring's corners, the farthest first: the bass at the top, the highs at the bottom,
    // down both sides.
    let rings: Vec<(&Ring, Vec<Pos2>)> = vis
        .rings
        .iter()
        .rev()
        .map(|ring| {
            let mid = c + drift * (ring.z / TUNNEL_FAR);
            let pts = (0..TUNNEL_SIDES)
                .map(|j| {
                    let u = j as f32 / TUNNEL_SIDES as f32;
                    let a = u * TAU - TAU / 4.0 + ring.turn;
                    mid + vec2(a.cos(), a.sin()) * reach / ring.z * (1.0 + 0.45 * at(&ring.bands, 1.0 - (1.0 - 2.0 * u).abs()))
                })
                .collect();
            (ring, pts)
        })
        .collect();
    // Rails along it, under the rings.
    if let Some((nearest, _)) = rings.last() {
        let rail = f.c(theme::with_alpha(color_of(nearest), 0.16));
        for k in (0..TUNNEL_SIDES).step_by(TUNNEL_SIDES / 8) {
            f.p.add(Shape::line(rings.iter().map(|(_, pts)| pts[k]).collect(), Stroke::new(1.0, rail)));
        }
    }
    for (ring, pts) in rings {
        // In from the dark far off, and gone just before it would pass you; the far ones
        // dim, so the end of the tunnel doesn't knot into a bright blot.
        let fade = ((TUNNEL_FAR - ring.z) / 2.0).min((ring.z - 0.2) / 0.4).clamp(0.0, 1.0);
        let near = (1.0 - ring.z / TUNNEL_FAR).clamp(0.0, 1.0);
        let strength = (0.15 + 0.85 * near.powf(1.5)) * fade;
        let (color, w) = (color_of(ring), (3.2 / ring.z).clamp(0.7, 7.0));
        f.p.add(Shape::closed_line(pts.clone(), Stroke::new(w * 3.0, f.c(theme::with_alpha(color, 0.14 * strength)))));
        f.p.add(Shape::closed_line(pts, Stroke::new(w, f.c(theme::with_alpha(color, strength)))));
    }
}

/// Fans of laser beams from along the bottom sweeping through haze, each emitter lit by its
/// own part of the music; every fourth beat they swing into another pattern. Only the beams
/// light up, never the whole view.
fn lasers(vis: &mut Vis, f: &Frame) {
    let r = f.r;
    if f.hit {
        vis.laser_beats += 1;
        if vis.laser_beats.is_multiple_of(4) {
            vis.laser_pattern = (vis.laser_pattern + 1) % 4;
        }
    }
    vis.laser_phase += f.dt * (0.6 + f.level() * 1.6);
    let (phase, pattern) = (vis.laser_phase, vis.laser_pattern);
    let (ah, asat, _) = to_hsl(f.accent);
    let len = r.width().max(r.height()) * 1.25;
    let ease = 1.0 - (-f.dt * 3.0).exp();
    let mut mesh = egui::Mesh::default();
    for (e, aim_now) in vis.laser_aim.iter_mut().enumerate() {
        let v = band(&f.bars, [0.03, 0.18, 0.36, 0.58, 0.8][e]);
        let from = pos2(r.left() + r.width() * (e + 1) as f32 / (EMITTERS + 1) as f32, r.bottom() + 2.0);
        let side = e as f32 - (EMITTERS - 1) as f32 / 2.0;
        let sweep = (phase + e as f32 * 1.1).sin();
        // Side to side together, then in turns, crossed over the middle, and opened out.
        let aim = match pattern {
            0 => sweep * 0.5,
            1 => sweep * if e % 2 == 0 { 0.5 } else { -0.5 },
            2 => -side * 0.28 + sweep * 0.15,
            _ => side * 0.3 + sweep * 0.2,
        };
        *aim_now += (aim - *aim_now) * ease;
        let spread = 0.18 + 0.5 * v;
        let color = match f.variant {
            0 => hsl(e as f32 * 72.0 + f.t * 20.0, 1.0, 0.6),
            1 => hsl(115.0 + e as f32 * 8.0, 1.0, 0.55),
            _ => hsl(ah + side * 12.0, asat.max(0.6), 0.6),
        };
        let strength = 0.25 + 0.75 * v;
        let ends: Vec<Pos2> = (0..BEAMS)
            .map(|b| {
                let a = -TAU / 4.0 + *aim_now + (b as f32 / (BEAMS - 1) as f32 - 0.5) * spread;
                from + vec2(a.cos(), a.sin()) * len
            })
            .collect();
        // The haze between neighbouring beams, lit a little.
        for pair in ends.windows(2) {
            let k = mesh.vertices.len() as u32;
            mesh.colored_vertex(from, f.c(light(color, 0.1 * strength)));
            mesh.colored_vertex(pair[0], Color32::TRANSPARENT);
            mesh.colored_vertex(pair[1], Color32::TRANSPARENT);
            mesh.add_triangle(k, k + 1, k + 2);
        }
        let hot = theme::lerp_color(color, Color32::WHITE, 0.35);
        for &end in &ends {
            beam(&mut mesh, from, end, (10.0, 34.0), (f.c(light(color, 0.35 * strength)), Color32::TRANSPARENT));
            beam(&mut mesh, from, end, (2.5, 5.0), (f.c(light(hot, 0.95 * strength)), f.c(light(color, 0.1 * strength))));
        }
        glow(&mut mesh, from, 18.0 + 22.0 * v, f.c(light(theme::lerp_color(color, Color32::WHITE, 0.5), 0.8 * strength)));
    }
    f.p.add(mesh);
}

/// A neon sun setting behind mountains the spectrum raises, over a grid floor that scrolls
/// toward you with the music.
fn synthwave(vis: &mut Vis, f: &Frame) {
    const MOUNT: usize = 64;
    const FAR: f32 = 24.0;
    let r = f.r;
    let horizon = r.top() + r.height() * 0.6;
    let bass = band(&f.bars, 0.03).max(band(&f.bars, 0.1));
    // The sky high and low, the sun's top and bottom, the grid, the ridges' edge, and night.
    let [sky_high, sky_low, sun_top, sun_low, grid, edge, night] = match f.variant {
        0 => [
            Color32::from_rgb(14, 4, 40),
            Color32::from_rgb(120, 26, 112),
            Color32::from_rgb(255, 226, 92),
            Color32::from_rgb(255, 50, 150),
            Color32::from_rgb(255, 60, 214),
            Color32::from_rgb(70, 224, 255),
            Color32::from_rgb(16, 4, 34),
        ],
        _ => {
            let (h, s, _) = to_hsl(f.accent);
            let s = s.max(0.6);
            [hsl(h, s * 0.6, 0.07), hsl(h, s, 0.3), hsl(h + 50.0, s, 0.72), hsl(h - 20.0, s, 0.52), hsl(h, s, 0.6), hsl(h + 180.0, s, 0.66), hsl(h, s * 0.5, 0.07)]
        }
    };
    vgrad(f.p, Rect::from_min_max(r.min, pos2(r.right(), horizon)), &[(0.0, f.c(theme::with_alpha(sky_high, 0.55))), (1.0, f.c(theme::with_alpha(sky_low, 0.75)))]);
    // The sun and its glow, its lower half cut by stripes drifting down.
    let rad = r.width().min(r.height()) * 0.24 * (1.0 + 0.06 * bass);
    let sc = pos2(r.center().x, horizon - rad * 0.38);
    let mut mesh = egui::Mesh::default();
    glow(&mut mesh, sc, rad * 1.9, f.c(light(sun_low, 0.35 + 0.25 * bass)));
    let (top, bottom) = (sc.y - rad, (sc.y + rad).min(horizon));
    let phase = (f.t * 0.2).fract();
    let (mut spans, mut y) = (Vec::new(), top);
    for k in 0..7 {
        let g = (k as f32 + phase) / 7.0;
        let (mid, th) = (sc.y + g * rad, rad * (0.015 + 0.11 * g));
        if mid - th / 2.0 >= bottom {
            break;
        }
        if mid - th / 2.0 > y {
            spans.push((y, mid - th / 2.0));
        }
        y = y.max(mid + th / 2.0);
    }
    if y < bottom {
        spans.push((y, bottom));
    }
    let shade = |y: f32| f.c(theme::lerp_color(sun_top, sun_low, (y - top) / (2.0 * rad)));
    let half = |y: f32| (rad * rad - (y - sc.y).powi(2)).max(0.0).sqrt();
    for (a, b) in spans {
        let n = ((b - a) / 3.0).ceil().max(1.0) as usize;
        let k0 = mesh.vertices.len() as u32;
        for i in 0..=n {
            let y = a + (b - a) * i as f32 / n as f32;
            mesh.colored_vertex(pos2(sc.x - half(y), y), shade(y));
            mesh.colored_vertex(pos2(sc.x + half(y), y), shade(y));
            if i > 0 {
                let k = k0 + i as u32 * 2;
                mesh.add_triangle(k - 2, k - 1, k);
                mesh.add_triangle(k - 1, k + 1, k);
            }
        }
    }
    f.p.add(mesh);
    // The mountains: low in the middle, where the sun sets, and higher out to the sides, the
    // bass at the edges; a little rough.
    if vis.mountains.len() != MOUNT {
        vis.mountains = vec![0.0; MOUNT];
    }
    let ease = 1.0 - (-f.dt * 6.0).exp();
    for (j, m) in vis.mountains.iter_mut().enumerate() {
        let d = (j as f32 / (MOUNT - 1) as f32 - 0.5).abs() * 2.0;
        let rough = 0.65 + 0.35 * ((j * 7919) % 13) as f32 / 13.0;
        let want = d.powf(1.3) * (0.25 + 0.75 * band(&f.bars, 0.05 + (1.0 - d) * 0.7)) * rough;
        *m += (want - *m) * ease;
    }
    let max_h = r.height() * 0.22;
    let ridge: Vec<Pos2> = vis.mountains.iter().enumerate().map(|(j, m)| pos2(r.left() + r.width() * j as f32 / (MOUNT - 1) as f32, horizon - m * max_h)).collect();
    let body = f.c(theme::with_alpha(night, 0.92));
    ribbon(f.p, &ridge.iter().map(|p| (*p, body)).collect::<Vec<_>>(), &ridge.iter().map(|p| (pos2(p.x, horizon + 1.0), body)).collect::<Vec<_>>());
    f.p.add(Shape::line(ridge.clone(), Stroke::new(6.0, f.c(theme::with_alpha(edge, 0.22)))));
    f.p.add(Shape::line(ridge, Stroke::new(1.8, f.c(edge))));
    // The floor, and its grid: lines across coming nearer, each square as deep as it's wide,
    // and lines along into the distance.
    vgrad(f.p, Rect::from_min_max(pos2(r.left(), horizon), r.max), &[(0.0, f.c(theme::with_alpha(night, 0.9))), (1.0, f.c(theme::with_alpha(night, 0.75)))]);
    vis.grid_scroll = (vis.grid_scroll + f.dt * (0.6 + f.level() * 2.5 + bass)).fract();
    let (depth, cell, cx) = (r.bottom() - horizon, r.width() * 0.11, r.center().x);
    let lit = |a: f32| f.c(light(grid, a));
    let mut mesh = egui::Mesh::default();
    for k in 1..FAR as usize {
        let z = k as f32 - vis.grid_scroll;
        if z < 0.9 {
            continue;
        }
        let (y, a, w) = (horizon + depth / z, (0.6 + 0.3 * bass) / z.powf(0.6), 1.0 + 5.0 / z);
        beam(&mut mesh, pos2(r.left(), y), pos2(r.right(), y), (w * 3.0, w * 3.0), (lit(a * 0.35), lit(a * 0.35)));
        beam(&mut mesh, pos2(r.left(), y), pos2(r.right(), y), (w, w), (lit(a), lit(a)));
    }
    for i in -16..=16 {
        let x = i as f32 * cell;
        let (far, near) = (pos2(cx + x / FAR, horizon + depth / FAR), pos2(cx + x, r.bottom()));
        beam(&mut mesh, far, near, (0.8, 9.0), (lit(0.03), lit(0.3)));
        beam(&mut mesh, far, near, (0.6, 2.6), (lit(0.08), lit(0.85)));
    }
    let haze = f.c(light(sun_low, 0.55));
    beam(&mut mesh, pos2(r.left(), horizon), pos2(r.right(), horizon), (14.0, 14.0), (haze, haze));
    f.p.add(mesh);
}

/// Blobs of wax rising and sinking, melting into one another where they meet, each swelling
/// with its own part of the music.
fn lava_lamp(vis: &mut Vis, f: &Frame) {
    let r = f.r;
    if vis.blobs.is_empty() {
        vis.blobs = (0..8)
            .map(|i| Blob {
                x: 0.12 + 0.76 * vis.rand(),
                ax: 0.04 + 0.1 * vis.rand(),
                fx: 0.5 + vis.rand(),
                px: vis.rand() * TAU,
                ay: 0.25 + 0.2 * vis.rand(),
                fy: 0.35 + 0.5 * vis.rand(),
                py: vis.rand() * TAU,
                size: 0.09 + 0.07 * vis.rand(),
                hue: vis.rand(),
                at: i as f32 / 7.0 * 0.8,
            })
            .collect();
    }
    vis.lava_clock += f.dt * (0.25 + f.level() * 0.9);
    let t = vis.lava_clock;
    let aspect = r.width() / r.height();
    // Each blob where it is now (across and down, in heights), its size squared, its colour.
    let blobs: Vec<(f32, f32, f32, [f32; 3])> = vis
        .blobs
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let v = band(&f.bars, b.at);
            let rad = b.size * (0.8 + 0.5 * v);
            let color = match f.variant {
                0 => hsl(6.0 + b.hue * 36.0, 1.0, 0.5 + 0.08 * v),
                1 => f.pal[i % 4],
                _ => hsl(b.hue * 360.0 + f.t * 15.0, 0.95, 0.58),
            };
            ((b.x + b.ax * (t * b.fx + b.px).sin()) * aspect, 0.5 + b.ay * (t * b.fy + b.py).sin(), rad * rad, [color.r(), color.g(), color.b()].map(f32::from))
        })
        .collect();
    // A grid over the area, a corner every 12 points or so, each as much inside the wax as
    // the blobs near it make it. Coarser, the rims show the squares.
    let (gx, gy) = (((r.width() / 12.0) as usize).clamp(16, 160), ((r.height() / 12.0) as usize).clamp(8, 160));
    let mut mesh = egui::Mesh::default();
    for j in 0..=gy {
        let y = j as f32 / gy as f32;
        for i in 0..=gx {
            let u = i as f32 / gx as f32;
            let (mut field, mut rgb) = (0.0f32, [0.0f32; 3]);
            for (bx, by, r2, c) in &blobs {
                let near = r2 / ((u * aspect - bx).powi(2) + (y - by).powi(2) + 1e-4);
                field += near;
                for (sum, c) in rgb.iter_mut().zip(c) {
                    *sum += c * near;
                }
            }
            // Inside where the field passes 1, softly, the rim a little lighter.
            let inside = ((field - 0.75) / 0.5).clamp(0.0, 1.0);
            let inside = inside * inside * (3.0 - 2.0 * inside);
            let rim = (-((field - 1.0) / 0.35).powi(2)).exp() * 0.35;
            let [cr, cg, cb] = rgb.map(|c| {
                let c = c / field.max(1e-4);
                (c + (255.0 - c) * rim).clamp(0.0, 255.0) as u8
            });
            mesh.colored_vertex(pos2(r.left() + u * r.width(), r.top() + y * r.height()), f.c(Color32::from_rgba_unmultiplied(cr, cg, cb, (inside * 225.0) as u8)));
        }
    }
    let row = gx as u32 + 1;
    for j in 0..gy as u32 {
        for i in 0..gx as u32 {
            let k = j * row + i;
            mesh.add_triangle(k, k + 1, k + row);
            mesh.add_triangle(k + 1, k + row + 1, k + row);
        }
    }
    f.p.add(mesh);
}

/// Rings spreading on water: a wide one at every kick of the bass (and a gentler one in a
/// long gap between the kicks it hears), and drops falling with the highs. Each wave a light
/// crest with a dark trough inside, so it shows on a light cover as on a dark one.
fn ripples(vis: &mut Vis, f: &Frame) {
    const MOST: usize = 80;
    let r = f.r;
    let side = r.width().min(r.height());
    // A bass line over the drums can hide most kicks from the beat's ear: without a ring for
    // a while, one anyway, while there's music, so it never stands still.
    let since = vis.ripples.iter().filter(|p| p.size >= 1.0).map(|p| p.age).fold(f32::INFINITY, f32::min);
    let lull = since > 0.9 && f.level() > 0.05;
    if (f.hit || lull) && vis.ripples.len() < MOST {
        // On the cover, from its middle; behind everything, off to its sides, where it shows.
        let at = if f.over {
            vec2(0.35 + vis.rand() * 0.3, 0.35 + vis.rand() * 0.3)
        } else {
            let away = 0.08 + vis.rand() * 0.22;
            vec2(if vis.rand() < 0.5 { away } else { 1.0 - away }, 0.15 + vis.rand() * 0.7)
        };
        let hue = vis.rand();
        let power = if f.hit { 1.0 } else { 0.55 + 0.6 * f.level() };
        vis.ripples.push(Ripple { at, age: 0.0, life: 2.6, power, speed: 0.3, size: 1.0, hue });
    }
    let drops = (band(&f.bars, 0.7) * 5.0 + f.level() * 1.5) * f.dt;
    if vis.rand() < drops && vis.ripples.len() < MOST {
        let (at, hue) = (vec2(vis.rand(), vis.rand()), vis.rand());
        vis.ripples.push(Ripple { at, age: 0.0, life: 1.4, power: 0.6, speed: 0.12, size: 0.6, hue });
    }
    vis.ripples.retain_mut(|p| {
        p.age += f.dt;
        p.age < p.life
    });
    let (ah, asat, _) = to_hsl(f.accent);
    for p in &vis.ripples {
        let c = pos2(r.left() + p.at.x * r.width(), r.top() + p.at.y * r.height());
        let left = (1.0 - p.age / p.life).powf(1.2);
        let color = match f.variant {
            0 => hsl(188.0 + p.hue * 34.0, 0.9, 0.78),
            1 => hsl(ah, asat.max(0.5), 0.7),
            _ => hsl(p.hue * 360.0, 0.95, 0.68),
        };
        // The wave in front, glowing, and two smaller behind it.
        for (k, strength) in [1.0, 0.55, 0.3].into_iter().enumerate() {
            let rad = p.age * p.speed * side - k as f32 * side * 0.025 * p.size;
            if rad > 1.0 {
                let a = (p.power * left * strength).min(1.0);
                let w = (4.0 - k as f32 * 0.9) * p.size.max(0.7);
                if k == 0 {
                    f.p.circle_stroke(c, rad, Stroke::new(16.0 * p.size, f.c(theme::with_alpha(color, a * 0.18))));
                }
                if rad > w * 1.5 {
                    f.p.circle_stroke(c, rad - w * 1.2, Stroke::new(w * 1.1, f.c(Color32::from_black_alpha((a * 90.0) as u8))));
                }
                f.p.circle_stroke(c, rad, Stroke::new(w, f.c(theme::with_alpha(color, a))));
            }
        }
    }
}

/// The waveform against itself a moment later and later again: a knot of light in three
/// dimensions, turning, with a fading trail like an old scope's screen.
fn oscilloscope(vis: &mut Vis, f: &Frame) {
    let r = f.r;
    let peak = f.wave.iter().fold(0.0f32, |m, v| m.max(v.abs())).max(0.06);
    vis.scope_peak = if peak > vis.scope_peak { peak } else { vis.scope_peak + (peak - vis.scope_peak) * (1.0 - (-f.dt * 3.0).exp()) };
    vis.scope_turn += f.dt * (0.35 + f.level() * 0.8);
    let (yaw, pitch) = (vis.scope_turn, 0.45 * (vis.scope_turn * 0.61).sin());
    let (cy, sy, cp, sp) = (yaw.cos(), yaw.sin(), pitch.cos(), pitch.sin());
    let gain = 1.0 / vis.scope_peak.max(0.06);
    let s = |i: usize| (f.wave[i] + f.wave[i + 1]) * 0.5 * gain;
    let trace: Vec<Vec2> = (0..WAVE - 2 * SCOPE_LAG - 1)
        .map(|i| {
            let (x, y, z) = (s(i), s(i + SCOPE_LAG), s(i + 2 * SCOPE_LAG));
            let (x1, z1) = (x * cy + z * sy, z * cy - x * sy);
            let (y1, z2) = (y * cp - z1 * sp, y * sp + z1 * cp);
            // A little nearer, a little bigger.
            vec2(x1, y1) / (1.0 - z2 * 0.18).max(0.3)
        })
        .collect();
    // The newest always now; the trail a frame of 50 a second each, however fast the screen.
    vis.scope_clock += f.dt;
    if vis.scope_clock >= 1.0 / 50.0 || vis.traces.is_empty() {
        vis.scope_clock = 0.0;
        vis.traces.push_back(trace);
        while vis.traces.len() > SCOPE_TRAILS {
            vis.traces.pop_front();
        }
    } else if let Some(newest) = vis.traces.back_mut() {
        *newest = trace;
    }
    let c = r.center();
    let scale = r.width().min(r.height()) * if f.over { 0.3 } else { 0.36 };
    let n = vis.traces.len();
    for (age, trace) in vis.traces.iter().enumerate() {
        let mut pts: Vec<Pos2> = trace.iter().map(|v| c + *v * scale).collect();
        // A line's corner between two points in one place has no direction: in silence, all
        // of them are in the middle.
        pts.dedup_by(|a, b| a.distance(*b) < 0.25);
        let strokes: &[(f32, f32)] = if age + 1 == n { &[(10.0, 0.07), (5.0, 0.2), (2.0, 1.0)] } else { &[(1.6, 0.35 * (age + 1) as f32 / n as f32)] };
        // The rainbow in pieces, each its own colour.
        let per = if f.variant == 2 { pts.len().div_ceil(18) } else { pts.len() }.max(1);
        let mut start = 0;
        while start + 1 < pts.len() {
            let end = (start + per).min(pts.len() - 1);
            let color = match f.variant {
                0 => hsl(125.0, 1.0, 0.6),
                1 => Color32::from_rgb(235, 245, 255),
                _ => hsl(start as f32 / pts.len() as f32 * 320.0 + f.t * 40.0, 1.0, 0.62),
            };
            for &(w, a) in strokes {
                f.p.add(Shape::line(pts[start..=end].to_vec(), Stroke::new(w, f.c(theme::with_alpha(color, a)))));
            }
            start = end;
        }
    }
}

/// A double helix across the middle, turning, its rungs lit by the music: the bass at either
/// end, the highs in the middle.
fn helix(vis: &mut Vis, f: &Frame) {
    const PAIRS: usize = 44;
    /// A base pair: across, its two ends (height, and nearness: -1 at the back, 1 in front),
    /// its band and hue.
    struct Pair {
        x: f32,
        ends: [(f32, f32); 2],
        v: f32,
        hue: f32,
    }
    enum Piece {
        Dot(Pos2, f32, Color32),
        Bar(Pos2, Pos2, f32, Color32),
    }
    let r = f.r;
    vis.helix_turn += f.dt * (0.7 + f.level() * 2.2);
    let (ah, asat, _) = to_hsl(f.accent);
    let (cy, margin) = (r.center().y, r.width() * 0.04);
    let step = (r.width() - 2.0 * margin) / (PAIRS - 1) as f32;
    let pairs: Vec<Pair> = (0..PAIRS)
        .map(|i| {
            let u = i as f32 / (PAIRS - 1) as f32;
            let v = band(&f.bars, (1.0 - (2.0 * u - 1.0).abs()) * 0.85);
            let th = i as f32 * 0.42 + vis.helix_turn;
            let amp = r.height() * 0.13 * (0.75 + 0.6 * v);
            Pair { x: r.left() + margin + i as f32 * step, ends: [(cy + th.sin() * amp, th.cos()), (cy - th.sin() * amp, -th.cos())], v, hue: u * 300.0 + f.t * 20.0 }
        })
        .collect();
    let strand = |hue: f32, second: bool| match f.variant {
        0 => hsl(hue + if second { 180.0 } else { 0.0 }, 0.95, 0.6),
        1 => hsl(ah + if second { 30.0 } else { 0.0 }, asat.max(0.55), if second { 0.5 } else { 0.66 }),
        _ => f.pal[if second { 2 } else { 0 }],
    };
    let rung = |hue: f32, v: f32| {
        let c = match f.variant {
            0 => hsl(hue + 90.0, 0.9, 0.35 + 0.35 * v),
            1 => hsl(ah, asat.max(0.5), 0.35 + 0.35 * v),
            _ => f.pal[1],
        };
        theme::with_alpha(c, 0.45 + 0.55 * v)
    };
    // Nearer is lighter, and drawn over what's behind.
    let lit = |z: f32| 0.4 + 0.3 * (z + 1.0);
    let mut pieces: Vec<(f32, Piece)> = Vec::with_capacity(PAIRS * 6);
    for (i, p) in pairs.iter().enumerate() {
        let mid = pos2(p.x, (p.ends[0].0 + p.ends[1].0) / 2.0);
        for (s, &(y, z)) in p.ends.iter().enumerate() {
            let (at, color) = (pos2(p.x, y), strand(p.hue, s == 1));
            pieces.push((z / 2.0, Piece::Bar(at, mid, 2.0 + 1.5 * p.v, dim(rung(p.hue, p.v), lit(z / 2.0)))));
            pieces.push((z, Piece::Dot(at, 2.5 + 1.25 * (z + 1.0) + 2.0 * p.v, dim(color, lit(z)))));
            if let Some(next) = pairs.get(i + 1) {
                let (ny, nz) = next.ends[s];
                pieces.push(((z + nz) / 2.0 - 0.01, Piece::Bar(at, pos2(next.x, ny), 2.6, dim(color, lit((z + nz) / 2.0)))));
            }
        }
    }
    pieces.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, piece) in pieces {
        match piece {
            Piece::Dot(at, rad, c) => f.p.circle_filled(at, rad, f.c(c)),
            Piece::Bar(a, b, w, c) => f.p.line_segment([a, b], Stroke::new(w, f.c(c))),
        };
    }
}

/// Flames licking up from the bottom, taller where the music's louder (the bass in the
/// middle), and embers flying off at every kick.
fn fire(vis: &mut Vis, f: &Frame) {
    let r = f.r;
    // Cold to white hot.
    let stops: [(f32, Color32); 5] = match f.variant {
        0 => [
            (0.0, Color32::from_rgb(40, 8, 4)),
            (0.35, Color32::from_rgb(200, 40, 8)),
            (0.65, Color32::from_rgb(255, 140, 30)),
            (0.88, Color32::from_rgb(255, 220, 120)),
            (1.0, Color32::from_rgb(255, 250, 222)),
        ],
        1 => [
            (0.0, Color32::from_rgb(4, 8, 40)),
            (0.35, Color32::from_rgb(20, 60, 200)),
            (0.65, Color32::from_rgb(40, 160, 255)),
            (0.88, Color32::from_rgb(160, 230, 255)),
            (1.0, Color32::from_rgb(240, 250, 255)),
        ],
        _ => {
            let (h, s, _) = to_hsl(f.accent);
            let s = s.max(0.6);
            [(0.0, hsl(h, s, 0.08)), (0.35, hsl(h, s, 0.35)), (0.65, hsl(h + 15.0, s, 0.55)), (0.88, hsl(h + 30.0, s * 0.8, 0.78)), (1.0, hsl(h + 30.0, 0.4, 0.95))]
        }
    };
    // New flames along the bottom, as many more as the music's louder.
    vis.flame_due += (260.0 + 900.0 * f.level()) * f.dt;
    while vis.flame_due >= 1.0 {
        vis.flame_due -= 1.0;
        if vis.flames.len() >= 1400 {
            continue;
        }
        let x = vis.rand();
        let up = 0.18 + 0.45 * band(&f.bars, (2.0 * x - 1.0).abs() * 0.75) + 0.08 * vis.rand();
        let (life, drift, size) = (0.55 + 0.6 * vis.rand(), (vis.rand() - 0.5) * 0.05, 0.6 + 0.6 * vis.rand());
        vis.flames.push(Flame { pos: vec2(x, 1.02), vel: vec2(drift, -up), life, max: life, size, ember: false });
    }
    if f.hit {
        for _ in 0..20 {
            let (x, drift, up, life) = (0.2 + 0.6 * vis.rand(), (vis.rand() - 0.5) * 0.25, 0.45 + 0.35 * vis.rand(), 1.2 + vis.rand());
            vis.flames.push(Flame { pos: vec2(x, 1.0), vel: vec2(drift, -up), life, max: life, size: 1.0, ember: true });
        }
    }
    // Rising, swaying as they go.
    let t = f.t;
    vis.flames.retain_mut(|p| {
        p.life -= f.dt;
        let sway = (p.pos.y * 9.0 + t * 2.3 + p.size * 7.0).sin() * 0.12 + (t * 1.1 + p.pos.x * 13.0).sin() * 0.05;
        p.vel.x = (p.vel.x + sway * f.dt) * (-f.dt * 1.5).exp();
        p.pos += p.vel * f.dt;
        p.life > 0.0
    });
    let (w, h) = (r.width(), r.height());
    vgrad(f.p, r.with_min_y(r.bottom() - h * 0.16), &[(0.0, Color32::TRANSPARENT), (1.0, f.c(light(ramp(&stops, 0.6), 0.25 + 0.35 * f.level())))]);
    let puff = w.min(h) * 0.065;
    let mut mesh = egui::Mesh::default();
    for p in &vis.flames {
        let heat = (p.life / p.max).clamp(0.0, 1.0);
        let at = pos2(r.left() + p.pos.x * w, r.top() + p.pos.y * h);
        if p.ember {
            glow(&mut mesh, at, 2.5 + 3.0 * heat, f.c(light(ramp(&stops, 0.7 + 0.3 * heat), heat)));
        } else {
            glow(&mut mesh, at, puff * p.size * (0.35 + 0.65 * heat), f.c(light(ramp(&stops, heat), 0.55 * heat.powf(0.7))));
        }
    }
    f.p.add(mesh);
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

/// A chip for each style, lit for those `layers` has, and under a heading of their own,
/// MilkDrop's slots; one that can't show here (MilkDrop without OpenGL) greyed out with
/// `why_not` over it. The style clicked, if any.
fn style_chips(ui: &mut Ui, layers: &[Style], can_show: impl Fn(Style) -> bool, why_not: &str) -> Option<Style> {
    let mut clicked = None;
    let mut row = |ui: &mut Ui, styles: &mut dyn Iterator<Item = Style>| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for s in styles {
                let on = if s == Style::Off { layers.is_empty() } else { layers.contains(&s) };
                let shows = can_show(s);
                // One on that can't show here stays to be turned off. `add_enabled`, not
                // `add_enabled_ui`: a row can't wrap a Ui of its own, so every chip after it
                // ran on in one line, past the window's edge.
                let chip = ui.add_enabled(shows || on, |ui: &mut Ui| widgets::default_chip(ui, s.label(), on));
                let chip = if shows { chip } else { chip.on_disabled_hover_text(why_not) };
                if chip.clicked() {
                    clicked = Some(s);
                }
            }
        });
    };
    row(ui, &mut Style::ALL.into_iter().filter(|s| !matches!(s, Style::Milk(_))));
    if milkdrop::BUILT_IN {
        heading(ui, crate::tr!("visualizer-milkdrop"));
        row(ui, &mut Kind::ALL.into_iter().map(Style::Milk));
    }
    clicked
}

/// The photosensitivity warning, the first time a visualizer is turned on: Turn on does what
/// waited for it, and it never asks again; Cancel (or Escape) leaves them off. Whether it shows.
pub(super) fn warning(app: &mut App, ctx: &egui::Context) -> bool {
    if app.vis.pending.is_none() {
        return false;
    }
    let answer = super::dialogs::question(ctx, crate::tr!("visualizer-warning-heading"), crate::tr!("visualizer-warning-body"), crate::tr!("visualizer-warning-ok"), app.accent_color());
    if let Some(agreed) = answer {
        // The audio thread follows on the next frame (`sync_spectrum`).
        app.vis.answer_warning(agreed);
    }
    true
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
    if app.vis.layers.iter().any(|s| matches!(s, Style::Milk(_))) {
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

    /// Settings with the photosensitivity warning already agreed to.
    fn warned() -> Vis {
        let mut v = Vis::load(&|_| None);
        v.warned = true;
        v
    }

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
        let mut v = warned();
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
        saved.insert("visualizer".into(), "bars, lazers,bars,off,ridges".into());
        assert_eq!(Vis::load(&|k| saved.get(k).cloned()).layers, [Style::Bars, Style::Ridges]);
        // MilkDrop from before it had slots is its Mix, and only one slot of it shows.
        saved.insert("visualizer".into(), "milkdrop,wavy,milkdrop-fractal".into());
        let back = Vis::load(&|k| saved.get(k).cloned());
        assert_eq!(back.layers, [Style::Milk(Kind::Mix), Style::Wavy]);
        assert_eq!(back.milk.kind, Kind::Mix);
        saved.insert("visualizer".into(), "lasers,milkdrop-sparkle".into());
        let back = Vis::load(&|k| saved.get(k).cloned());
        assert_eq!((back.layers.as_slice(), back.milk.kind), ([Style::Lasers, Style::Milk(Kind::Sparkle)].as_slice(), Kind::Sparkle));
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
        let mut v = warned();
        assert!(v.layers.is_empty());
        let cycle = v.cycle();
        // MilkDrop's slots where projectM is built in and draws, and every other style anywhere.
        assert_eq!(cycle.len(), Style::ALL.len() - if v.milk.available() { 0 } else { Kind::ALL.len() });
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
        let mut v = warned();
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
        let mut v = warned();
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
        assert!(matches!(all.first(), Some(Style::Milk(_))));
        assert_eq!(all.last(), Some(&Style::Wavy));
        assert!(Style::Aurora.depth() < Style::Starfield.depth() && Style::Ridges.depth() < Style::Fireworks.depth());
        // The scenes that fill it under the things that float, the scope's trace near the top.
        assert!(Style::Synthwave.depth() < Style::Tunnel.depth() && Style::LavaLamp.depth() < Style::Ripples.depth());
        assert!(Style::Fire.depth() < Style::Lasers.depth() && Style::Oscilloscope.depth() > Style::Helix.depth());
    }

    #[test]
    fn a_style_with_variants_is_named_with_its_variant() {
        let mut v = warned();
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
                    egui::ScrollArea::vertical().max_height(600.0).show(ui, |ui| style_chips(ui, &[Style::Wavy], |s| !matches!(s, Style::Milk(_)), "no OpenGL"));
                });
                let size = shown.expect("the menu shows").response.rect.size();
                assert!(size.x < 340.0, "frame {frame}: the menu grew {} wide", size.x);
                assert!(size.y > 100.0, "frame {frame}: the chips should take several rows, not {} high", size.y);
            });
            out.textures_delta.clear();
        }
    }

    #[test]
    fn the_first_visualizer_waits_for_the_warning_and_only_the_first() {
        let mut v = Vis::load(&|_| None);
        assert!(!v.warned);
        // A chip, or V: nothing yet, the warning instead.
        v.toggle(Style::Aurora);
        assert!(v.layers.is_empty());
        assert_eq!(v.pending, Some(Pending::Toggle(Style::Aurora)));
        assert!(!v.step_style(true));
        assert!(v.layers.is_empty() && v.pending == Some(Pending::Step(true)));
        // Cancel leaves them off, and asks again next time.
        v.answer_warning(false);
        assert!(v.layers.is_empty() && v.pending.is_none() && !v.warned);
        v.toggle(Style::Fire);
        v.answer_warning(true);
        assert_eq!(v.layers, [Style::Fire]);
        assert!(v.warned && v.pending.is_none());
        // Never again, and it's kept.
        v.toggle(Style::Wavy);
        assert!(v.step_style(true));
        assert!(v.pending.is_none());
        let mut saved = std::collections::HashMap::new();
        v.toggle(Style::Off);
        v.save(&mut |k, val| {
            saved.insert(k.to_owned(), val);
        });
        assert!(Vis::load(&|k| saved.get(k).cloned()).warned);
        // Someone with visualizers on from before the warning isn't asked.
        assert!(Vis::load(&|k| (k == "visualizer").then(|| "wavy".to_owned())).warned);
        assert!(!Vis::load(&|k| (k == "visualizer").then(|| "off".to_owned())).warned);
    }

    #[test]
    fn milkdrop_shows_one_slot_at_a_time() {
        let mut v = warned();
        v.toggle(Style::Milk(Kind::Fractal));
        v.toggle(Style::Wavy);
        v.toggle(Style::Milk(Kind::Sparkle));
        assert_eq!(v.layers, [Style::Wavy, Style::Milk(Kind::Sparkle)]);
        assert_eq!(v.milk.kind, Kind::Sparkle);
        if v.milk.available() {
            assert_eq!(v.name(), format!("{} + {} · {}", Style::Wavy.label(), crate::tr!("visualizer-milkdrop"), Kind::Sparkle.label()));
            // V on from it goes to the next slot in its place.
            v.step_style(true);
            assert_eq!(v.layers, [Style::Wavy, Style::Milk(Kind::Supernova)]);
            assert_eq!(v.milk.kind, Kind::Supernova);
            // With a slot under the newest, V takes the newest round the other styles only.
            v.toggle(Style::Tunnel);
            for _ in 0..Style::ALL.len() {
                v.step_style(true);
                assert_eq!(v.layers.iter().filter(|s| matches!(s, Style::Milk(_))).count(), 1, "{:?}", v.layers);
            }
        }
    }

    #[test]
    fn every_style_draws_only_finite_shapes_however_big_and_whatever_it_hears() {
        let ctx = egui::Context::default();
        let accent = Color32::from_rgb(200, 60, 90);
        let natives: Vec<Style> = Style::ALL.into_iter().filter(|s| !matches!(s, Style::Off | Style::Milk(_))).collect();
        for &style in &natives {
            for variant in 0..style.variants().len().max(1) {
                for over in [true, false] {
                    for (size, loud) in [(vec2(640.0, 360.0), true), (vec2(640.0, 360.0), false), (vec2(60.0, 500.0), true), (vec2(5.0, 5.0), true)] {
                        let mut v = warned();
                        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))), ..Default::default() };
                        let mut out = ctx.run_ui(input, |ui| {
                            let rect = Rect::from_min_size(pos2(10.0, 20.0), size);
                            for i in 0..12 {
                                // A kick every sixth frame over a steady middle, and a wave.
                                let bass = if i % 6 == 0 { 0.9 } else { 0.25 };
                                let bars = std::array::from_fn(|b| if !loud { 0.0 } else if b < 6 { bass } else { 0.5 - b as f32 / BARS as f32 * 0.4 });
                                let wave = std::array::from_fn(|n| if loud { (n as f32 * 0.07 + i as f32).sin() * 0.4 + (n as f32 * 0.31).sin() * 0.1 } else { 0.0 });
                                let f = Frame { p: ui.painter(), r: rect, bars, wave, dt: 1.0 / 60.0, t: 100.0 + i as f32 / 60.0, accent, pal: swatches(accent, None), k: 1.0, over, variant, hit: loud && i % 6 == 0 };
                                draw(&mut v, style, &f);
                            }
                        });
                        out.textures_delta.clear();
                        if loud && size.x > 100.0 {
                            assert!(!out.shapes.is_empty(), "{style:?} {variant} drew nothing");
                        }
                        for prim in ctx.tessellate(out.shapes, out.pixels_per_point) {
                            if let egui::epaint::Primitive::Mesh(mesh) = prim.primitive {
                                assert!(mesh.vertices.iter().all(|p| p.pos.x.is_finite() && p.pos.y.is_finite()), "{style:?} {variant} over {over} at {size:?}");
                            }
                        }
                    }
                }
            }
        }
    }
}
