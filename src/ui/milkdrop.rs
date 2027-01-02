//! ytm-rs-plus: MilkDrop as one of Now playing's visualizers, through projectM (LGPL-2.1,
//! vendored in vendor/projectm and built by build.rs, for Windows). The presets of projectM's
//! "Cream of the Crop" pack are built in (assets/milkdrop), less those that flash; each kind
//! of them (Fractal, Supernova...) is a slot of the visualizer picker of its own, and Mix is
//! all of them. projectM draws at up to 60 frames a second into a texture
//! of its own, which each frame of the window lays where the visualizer goes: behind
//! everything, or over the cover or a video, lighting it up where MilkDrop draws and leaving
//! it be where MilkDrop is black. A new preset of the slot fades in every half minute (or as
//! set); B and Shift+B go to the next one and back. OpenGL only: with wgpu, or on a driver
//! projectM can't start on, it isn't offered.

use std::sync::Arc;

use egui::{Painter, Rect, RichText, Ui, vec2};

use super::widgets;
use crate::audio::AudioStatus;
use crate::theme::{self, icon};

/// Whether this build has MilkDrop in it at all.
pub const BUILT_IN: bool = cfg!(projectm);

/// How long each preset shows (s), as the picker offers them; 0 keeps one until B.
const SECS: [u32; 5] = [15, 30, 60, 120, 0];

/// MilkDrop's slots in the visualizer picker, each a style of its own: one kind of preset
/// (a top folder of the pack's), or every kind mixed. projectM draws one preset at a time, so
/// one slot shows at a time.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Kind {
    Mix,
    Dancer,
    Drawing,
    Fractal,
    Geometric,
    Hypnotic,
    Particles,
    Reaction,
    Sparkle,
    Supernova,
    Waveform,
}

impl Kind {
    pub const ALL: [Self; 11] = [
        Self::Mix,
        Self::Dancer,
        Self::Drawing,
        Self::Fractal,
        Self::Geometric,
        Self::Hypnotic,
        Self::Particles,
        Self::Reaction,
        Self::Sparkle,
        Self::Supernova,
        Self::Waveform,
    ];

    /// Its folder in the pack; none for the mix of them all.
    #[cfg_attr(not(any(projectm, test)), allow(dead_code))]
    pub fn folder(self) -> Option<&'static str> {
        Some(match self {
            Self::Mix => return None,
            Self::Dancer => "Dancer",
            Self::Drawing => "Drawing",
            Self::Fractal => "Fractal",
            Self::Geometric => "Geometric",
            Self::Hypnotic => "Hypnotic",
            Self::Particles => "Particles",
            Self::Reaction => "Reaction",
            Self::Sparkle => "Sparkle",
            Self::Supernova => "Supernova",
            Self::Waveform => "Waveform",
        })
    }

    /// As the visualizer setting saves it: the mix as MilkDrop was saved before it had slots.
    pub fn key(self) -> &'static str {
        match self {
            Self::Mix => "milkdrop",
            Self::Dancer => "milkdrop-dancer",
            Self::Drawing => "milkdrop-drawing",
            Self::Fractal => "milkdrop-fractal",
            Self::Geometric => "milkdrop-geometric",
            Self::Hypnotic => "milkdrop-hypnotic",
            Self::Particles => "milkdrop-particles",
            Self::Reaction => "milkdrop-reaction",
            Self::Sparkle => "milkdrop-sparkle",
            Self::Supernova => "milkdrop-supernova",
            Self::Waveform => "milkdrop-waveform",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Mix => crate::tr!("milkdrop-mix"),
            Self::Dancer => crate::tr!("milkdrop-dancer"),
            Self::Drawing => crate::tr!("milkdrop-drawing"),
            Self::Fractal => crate::tr!("milkdrop-fractal"),
            Self::Geometric => crate::tr!("milkdrop-geometric"),
            Self::Hypnotic => crate::tr!("milkdrop-hypnotic"),
            Self::Particles => crate::tr!("milkdrop-particles"),
            Self::Reaction => crate::tr!("milkdrop-reaction"),
            Self::Sparkle => crate::tr!("milkdrop-sparkle"),
            Self::Supernova => crate::tr!("milkdrop-supernova"),
            Self::Waveform => crate::tr!("milkdrop-waveform"),
        }
    }

    #[cfg_attr(not(projectm), allow(dead_code))]
    fn index(self) -> usize {
        Self::ALL.iter().position(|&k| k == self).unwrap_or(0)
    }
}

/// What the listener chose for it, saved with the other visualizer settings.
pub struct Settings {
    /// Seconds before the next preset fades in; 0 keeps the one showing.
    pub secs: u32,
    /// The preset showing last, to start from next time.
    pub last: String,
}

impl Settings {
    pub fn load(get: &dyn Fn(&str) -> Option<String>) -> Self {
        Self { secs: get("visualizer_milk_secs").and_then(|v| v.parse().ok()).filter(|s| SECS.contains(s)).unwrap_or(30), last: get("visualizer_milk_last").unwrap_or_default() }
    }

    pub fn save(&self, set: &mut dyn FnMut(&str, String)) {
        set("visualizer_milk_secs", self.secs.to_string());
        set("visualizer_milk_last", self.last.clone());
    }
}

/// Where and how it draws: `k` how much of it shows, `over` lit onto the cover or a video
/// rather than laid behind everything, `radius` the corners it's cut to (points).
#[derive(Clone, Copy)]
#[cfg_attr(not(projectm), allow(dead_code))]
pub struct Place {
    pub k: f32,
    pub over: bool,
    pub radius: f32,
}

/// MilkDrop's side of the visualizer: its settings, the slot on (which kind of preset) and,
/// where it's built in, projectM and which preset shows.
pub struct Milk {
    pub settings: Settings,
    pub kind: Kind,
    #[cfg(projectm)]
    live: live::Live,
}

#[cfg(projectm)]
impl Milk {
    pub fn new(settings: Settings) -> Self {
        let live = live::Live::new(settings.secs);
        Self { settings, kind: Kind::Mix, live }
    }

    /// Whether it can show: built in, drawn with OpenGL, and started (or not tried yet).
    pub fn available(&self) -> bool {
        self.live.available()
    }

    /// Draws it in `rect`, as `place` says: a preset of the slot on.
    pub fn paint(&mut self, painter: &Painter, rect: Rect, place: Place, status: &Arc<AudioStatus>) {
        self.live.paint(&mut self.settings, self.kind, painter, rect, place, status);
    }

    /// B and Shift+B: the slot's next preset, or the one before; its name.
    pub fn step(&mut self, forward: bool) -> Option<String> {
        self.live.step(&mut self.settings, forward)
    }

    /// Every frame: the next preset when projectM's timer asks for one or a preset failed to
    /// load, and projectM taken down after a while unseen.
    pub fn tidy(&mut self, ctx: &egui::Context) {
        self.live.tidy(&mut self.settings, ctx);
    }

    /// The app closing: projectM and its textures go.
    pub fn destroy(&self, gl: &eframe::glow::Context) {
        self.live.destroy(gl);
    }

    /// The preset showing, by its name.
    pub fn title(&self) -> Option<String> {
        self.live.title()
    }

    /// Dev hook: the flash scan's next bit of work (`YTM_MILK_SCAN`, see `live::scan`).
    pub fn scan(&mut self, ctx: &egui::Context) {
        live::scan::frame(ctx);
    }
}

#[cfg(not(projectm))]
impl Milk {
    pub fn new(settings: Settings) -> Self {
        Self { settings, kind: Kind::Mix }
    }

    pub fn available(&self) -> bool {
        false
    }

    pub fn paint(&mut self, _painter: &Painter, _rect: Rect, _place: Place, _status: &Arc<AudioStatus>) {}

    pub fn step(&mut self, _forward: bool) -> Option<String> {
        None
    }

    pub fn tidy(&mut self, _ctx: &egui::Context) {}

    pub fn destroy(&self, _gl: &eframe::glow::Context) {}

    pub fn title(&self) -> Option<String> {
        None
    }

    pub fn scan(&mut self, _ctx: &egui::Context) {}
}

impl Milk {
    /// Why it can't show here, for the picker.
    pub fn why_not(&self) -> &'static str {
        if crate::renderer::active() == crate::renderer::Renderer::Wgpu { crate::tr!("milkdrop-needs-opengl") } else { crate::tr!("milkdrop-unavailable") }
    }

    /// Its part of the visualizer picker, while one of its slots is on: the preset showing
    /// with buttons for the one before and the next, and how long each shows.
    pub fn picker(&mut self, ui: &mut Ui) {
        super::visualizer::heading(ui, crate::tr!("milkdrop-preset"));
        if !self.available() {
            ui.add(egui::Label::new(RichText::new(self.why_not()).font(theme::regular(12.0)).color(theme::text_dim())).wrap());
            return;
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            if widgets::icon_button(ui, icon::SKIP_BACK, 14.0, crate::tr!("milkdrop-previous"), false).clicked() {
                self.step(false);
            }
            if widgets::icon_button(ui, icon::SKIP_FORWARD, 14.0, crate::tr!("milkdrop-next"), false).clicked() {
                self.step(true);
            }
            ui.add_space(6.0);
            ui.add(egui::Label::new(RichText::new(self.title().unwrap_or_default()).font(theme::regular(12.5)).color(theme::text())).truncate());
        });
        super::visualizer::heading(ui, crate::tr!("milkdrop-change"));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for s in SECS {
                let label = match s {
                    0 => crate::tr!("milkdrop-never").to_owned(),
                    s if s < 60 => crate::tr!("milkdrop-seconds", n = s),
                    s => crate::tr!("milkdrop-minutes", n = s / 60),
                };
                if widgets::default_chip(ui, &label, self.settings.secs == s).clicked() {
                    self.settings.secs = s;
                }
            }
        });
    }
}

/// The presets built in: `assets/milkdrop/make_pack.py`'s file, its index read once, each
/// preset unpacked as it's needed.
#[cfg(any(projectm, test))]
#[cfg_attr(not(projectm), allow(dead_code))]
mod pack {
    use std::sync::{Mutex, OnceLock, PoisonError};

    static DATA: &[u8] = include_bytes!("../../assets/milkdrop/presets.bin");

    pub(super) struct Pack {
        data: &'static [u8],
        /// Each preset's path in the pack without ".milk", sorted: "Fractal/Nested/Martin - Twirl".
        names: Vec<String>,
        /// Where each one is: its run, and its offset and length in the run unpacked.
        at: Vec<(u16, u32, u32)>,
        /// Each run's offset and length in the file.
        runs: Vec<(usize, usize)>,
        /// The pack's top folders, sorted, and each preset's among them.
        pub(super) kinds: Vec<String>,
        kind_of: Vec<u8>,
        /// The run unpacked last: ~1 MB of presets that sort together.
        open: Mutex<Option<(u16, Vec<u8>)>>,
    }

    /// The pack, or none if it can't be read (it always can, unless the build is broken).
    pub(super) fn get() -> Option<&'static Pack> {
        static PACK: OnceLock<Option<Pack>> = OnceLock::new();
        PACK.get_or_init(|| {
            let pack = Pack::read(DATA);
            if pack.is_none() {
                log::warn!("the MilkDrop presets built in are unreadable");
            }
            pack
        })
        .as_ref()
    }

    struct Reader<'a> {
        bytes: &'a [u8],
        at: usize,
    }

    impl<'a> Reader<'a> {
        fn take(&mut self, n: usize) -> Option<&'a [u8]> {
            let s = self.bytes.get(self.at..self.at.checked_add(n)?)?;
            self.at += n;
            Some(s)
        }

        fn u16(&mut self) -> Option<u16> {
            Some(u16::from_le_bytes(self.take(2)?.try_into().ok()?))
        }

        fn u32(&mut self) -> Option<u32> {
            Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
        }
    }

    impl Pack {
        fn read(data: &'static [u8]) -> Option<Self> {
            let mut r = Reader { bytes: data, at: 0 };
            if r.take(8)? != b"MILKPAK1" {
                return None;
            }
            let (count, run_count, index_len) = (r.u32()? as usize, r.u32()? as usize, r.u32()? as usize);
            let index = liblzma::decode_all(r.take(index_len)?).ok()?;
            let runs = (0..run_count).map(|_| Some((r.u32()? as usize, r.u32()? as usize))).collect::<Option<Vec<_>>>()?;
            if runs.iter().any(|&(offset, len)| offset.checked_add(len).is_none_or(|end| end > data.len())) {
                return None;
            }
            let mut r = Reader { bytes: &index, at: 0 };
            let (mut names, mut at, mut kinds, mut kind_of) = (Vec::with_capacity(count), Vec::with_capacity(count), Vec::<String>::new(), Vec::with_capacity(count));
            for _ in 0..count {
                let len = r.u16()? as usize;
                let name = std::str::from_utf8(r.take(len)?).ok()?.to_owned();
                let (run, offset, len) = (r.u16()?, r.u32()?, r.u32()?);
                if run as usize >= runs.len() {
                    return None;
                }
                let kind = name.split_once('/').map_or("", |(k, _)| k);
                let k = kinds.iter().position(|x| x == kind).unwrap_or_else(|| {
                    kinds.push(kind.to_owned());
                    kinds.len() - 1
                });
                kind_of.push(u8::try_from(k).ok()?);
                names.push(name);
                at.push((run, offset, len));
            }
            // Found by name with a binary search.
            if !names.is_sorted() {
                return None;
            }
            Some(Self { data, names, at, runs, kinds, kind_of, open: Mutex::new(None) })
        }

        pub(super) fn len(&self) -> usize {
            self.names.len()
        }

        pub(super) fn name(&self, i: usize) -> &str {
            &self.names[i]
        }

        /// Its file's name alone: "Martin - Twirl".
        pub(super) fn title(&self, i: usize) -> &str {
            self.names[i].rsplit('/').next().unwrap_or_default()
        }

        pub(super) fn kind(&self, i: usize) -> &str {
            &self.kinds[self.kind_of[i] as usize]
        }

        pub(super) fn find(&self, name: &str) -> Option<usize> {
            self.names.binary_search_by(|n| n.as_str().cmp(name)).ok()
        }

        /// Its text, unpacked with the rest of its run (kept for the next).
        pub(super) fn text(&self, i: usize) -> Option<Vec<u8>> {
            let &(run, offset, len) = self.at.get(i)?;
            let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
            if open.as_ref().is_none_or(|(r, _)| *r != run) {
                let (o, l) = self.runs[run as usize];
                *open = Some((run, liblzma::decode_all(&self.data[o..o + l]).ok()?));
            }
            let (_, unpacked) = open.as_ref()?;
            let offset = offset as usize;
            unpacked.get(offset..offset.checked_add(len as usize)?).map(<[u8]>::to_vec)
        }
    }
}

/// Which preset comes next: one at random, never one of the last few, one that failed to
/// load or one of a kind left out; and back along the ones shown for Shift+B.
#[cfg(any(projectm, test))]
#[cfg_attr(not(projectm), allow(dead_code))]
mod chooser {
    use std::collections::HashSet;

    /// How many presets back a new pick doesn't repeat.
    const FRESH: usize = 64;
    /// How many presets shown Shift+B can go back through.
    const HISTORY: usize = 256;

    pub(super) struct Chooser {
        /// The presets shown, oldest first, and which of them shows now.
        shown: Vec<usize>,
        at: usize,
        failed: HashSet<usize>,
        rng: u64,
    }

    /// 64 random bits, xorshift: a shuffle needs no better.
    fn next(rng: &mut u64) -> u64 {
        *rng ^= *rng << 13;
        *rng ^= *rng >> 7;
        *rng ^= *rng << 17;
        *rng
    }

    impl Chooser {
        pub(super) fn new(seed: u64) -> Self {
            Self { shown: Vec::new(), at: 0, failed: HashSet::new(), rng: seed | 1 }
        }

        /// The preset showing.
        pub(super) fn current(&self) -> Option<usize> {
            self.shown.get(self.at).copied()
        }

        /// `i` shows now, after the one before it: the last preset, at the start.
        pub(super) fn show(&mut self, i: usize) {
            self.shown.truncate(self.at + 1);
            self.shown.push(i);
            if self.shown.len() > HISTORY {
                self.shown.remove(0);
            }
            self.at = self.shown.len() - 1;
        }

        /// The preset after the one showing, of `n`: the next of those shown if Shift+B went
        /// back, or else a new one from those `allowed`.
        pub(super) fn forward(&mut self, n: usize, allowed: &dyn Fn(usize) -> bool) -> Option<usize> {
            while self.at + 1 < self.shown.len() {
                self.at += 1;
                let i = self.shown[self.at];
                if allowed(i) && !self.failed.contains(&i) {
                    return Some(i);
                }
                self.shown.remove(self.at);
                self.at -= 1;
            }
            let i = self.pick(n, allowed)?;
            self.show(i);
            Some(i)
        }

        /// The preset shown before the one showing, if there was one.
        pub(super) fn back(&mut self, allowed: &dyn Fn(usize) -> bool) -> Option<usize> {
            while self.at > 0 {
                self.at -= 1;
                let i = self.shown[self.at];
                if allowed(i) && !self.failed.contains(&i) {
                    return Some(i);
                }
                self.shown.remove(self.at);
            }
            None
        }

        /// `i` wouldn't load: never again, and out of those to go back to. The one showing is
        /// the one before it, which projectM kept.
        pub(super) fn failed(&mut self, i: usize) {
            self.failed.insert(i);
            let kept_to_here = self.shown.iter().take(self.at + 1).filter(|&&s| s != i).count();
            self.shown.retain(|&s| s != i);
            self.at = kept_to_here.saturating_sub(1);
        }

        fn pick(&mut self, n: usize, allowed: &dyn Fn(usize) -> bool) -> Option<usize> {
            if n == 0 {
                return None;
            }
            let recent: HashSet<usize> = self.shown.iter().rev().take(FRESH).copied().collect();
            let (rng, failed) = (&mut self.rng, &self.failed);
            let fits = |i: usize, recent_too: bool| allowed(i) && !failed.contains(&i) && (recent_too || !recent.contains(&i));
            for _ in 0..512 {
                let i = (next(rng) % n as u64) as usize;
                if fits(i, false) {
                    return Some(i);
                }
            }
            // Few allowed: the first that fits from somewhere at random, a recent one if need be.
            let start = (next(rng) % n as u64) as usize;
            [false, true].into_iter().find_map(|recent_too| (0..n).map(|j| (start + j) % n).find(|&i| fits(i, recent_too)))
        }
    }
}

/// projectM itself, run in egui's paint callbacks, and which preset it shows.
#[cfg(projectm)]
mod live {
    use std::collections::HashSet;
    use std::ffi::{CStr, CString, c_char, c_void};
    use std::sync::{Arc, Mutex, MutexGuard, Once, PoisonError};
    use std::time::{Duration, Instant};

    use eframe::glow::{self, HasContext};
    use egui::{Painter, Rect};

    use super::chooser::Chooser;
    use super::pack::{self, Pack};
    use super::{Kind, Place, Settings};
    use crate::audio::AudioStatus;
    use crate::audio::spectrum::Pcm;

    /// projectM's frames a second: presets move by the frame, so any faster and they'd race.
    const FPS: u64 = 60;
    const FRAME: Duration = Duration::from_nanos(1_000_000_000 / FPS);
    /// A frame this early is near enough: at 60 Hz, every one of the screen's draws one.
    const EARLY: Duration = Duration::from_millis(2);
    /// No side of the texture is bigger: past this, more pixels only cost the GPU.
    const MAX_SIDE: f32 = 1920.0;
    /// How long a new size holds before projectM takes it up (which starts its picture over):
    /// a window being resized, or Now playing opening, asks for a new one every frame.
    const RESIZE_AFTER: Duration = Duration::from_millis(150);
    /// Unseen this long, projectM is taken down and its textures freed, to start again when
    /// it next shows.
    const IDLE: Duration = Duration::from_secs(60);
    /// After this many presets in a row fail to load, no more are tried until one does.
    const GIVE_UP: u32 = 30;
    /// How strongly it's lit onto the cover or a video: at full strength a bright preset
    /// washed a music video out until it could hardly be watched.
    const OVER: f32 = 0.6;

    #[repr(C)]
    struct Projectm {
        _private: [u8; 0],
    }

    type Handle = *mut Projectm;
    type SwitchRequested = unsafe extern "C" fn(is_hard_cut: bool, user: *mut c_void);
    type SwitchFailed = unsafe extern "C" fn(file: *const c_char, message: *const c_char, user: *mut c_void);
    type LogFn = unsafe extern "C" fn(message: *const c_char, level: i32, user: *mut c_void);

    const LOG_WARN: i32 = 4;
    const LOG_ERROR: i32 = 5;
    const STEREO: i32 = 2;

    // projectM's C API (vendor/projectm/src/api/include/projectM-4), and the calls that could
    // throw through vendor/projectm/ytm-rs-shim.cpp, which catches what they throw.
    unsafe extern "C" {
        fn projectm_create() -> Handle;
        fn projectm_destroy(pm: Handle);
        fn projectm_set_fps(pm: Handle, fps: i32);
        fn projectm_set_mesh_size(pm: Handle, width: usize, height: usize);
        fn projectm_set_preset_duration(pm: Handle, seconds: f64);
        fn projectm_set_soft_cut_duration(pm: Handle, seconds: f64);
        fn projectm_set_hard_cut_enabled(pm: Handle, enabled: bool);
        fn projectm_set_preset_locked(pm: Handle, lock: bool);
        fn projectm_pcm_get_max_samples() -> u32;
        fn projectm_pcm_add_float(pm: Handle, samples: *const f32, count: u32, channels: i32);
        fn projectm_set_preset_switch_requested_event_callback(pm: Handle, callback: Option<SwitchRequested>, user: *mut c_void);
        fn projectm_set_preset_switch_failed_event_callback(pm: Handle, callback: Option<SwitchFailed>, user: *mut c_void);
        fn projectm_set_log_callback(callback: Option<LogFn>, current_thread_only: bool, user: *mut c_void);
        fn projectm_set_log_level(level: i32, current_thread_only: bool);
        fn projectm_set_frame_time(pm: Handle, seconds_since_first_frame: f64);
        fn ytm_projectm_render(pm: Handle, fbo: u32) -> bool;
        fn ytm_projectm_resize(pm: Handle, width: usize, height: usize) -> bool;
        fn ytm_projectm_load(pm: Handle, data: *const c_char, smooth: bool) -> bool;
    }

    /// What projectM's callbacks tell, read after each call into it.
    struct Events {
        /// Its timer ran out: the next preset, please.
        asked: bool,
        /// The preset just loaded failed, and why.
        failed: Option<String>,
    }

    unsafe extern "C" fn on_switch_requested(_is_hard_cut: bool, user: *mut c_void) {
        // SAFETY: `user` is the engine's `Events`, freed only after projectM is.
        if let Some(events) = unsafe { user.cast::<Events>().as_mut() } {
            events.asked = true;
        }
    }

    unsafe extern "C" fn on_switch_failed(_file: *const c_char, message: *const c_char, user: *mut c_void) {
        // SAFETY: as above; `message` is a C string while the callback runs, or null.
        if let Some(events) = unsafe { user.cast::<Events>().as_mut() } {
            events.failed = Some(if message.is_null() { String::new() } else { unsafe { CStr::from_ptr(message) }.to_string_lossy().into_owned() });
        }
    }

    unsafe extern "C" fn on_log(message: *const c_char, level: i32, _user: *mut c_void) {
        if message.is_null() {
            return;
        }
        // SAFETY: a C string while the callback runs.
        let message = unsafe { CStr::from_ptr(message) }.to_string_lossy();
        match level {
            l if l > LOG_ERROR => log::warn!("projectM: {message}"),
            // A preset whose shaders don't compile, mostly: the next one is picked.
            LOG_ERROR => log::info!("projectM: {message}"),
            _ => log::debug!("projectM: {message}"),
        }
    }

    const BLIT_VERTEX: &str = r#"
out vec2 v_uv;
void main() {
  vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
  v_uv = p;
  gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}
"#;

    const BLIT_FRAGMENT: &str = r#"
precision highp float;
in vec2 v_uv;
out vec4 frag_color;
uniform sampler2D u_tex;
uniform vec2 u_size;
uniform float u_radius;
uniform float u_alpha;
uniform float u_key;
void main() {
  vec3 c = texture(u_tex, v_uv).rgb;
  // The cover's or the video's rounded corners, smoothed.
  vec2 q = abs((v_uv - 0.5) * u_size) - u_size * 0.5 + u_radius;
  float d = length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - u_radius;
  float a = clamp(0.5 - d, 0.0, 1.0) * u_alpha;
  // Behind everything (u_key 1): its dark parts let the backdrop under them show and its
  // bright ones cover it, so a dark preset doesn't black the view out.
  float covers = mix(1.0, smoothstep(0.0, 0.5, max(c.r, max(c.g, c.b))), u_key);
  frag_color = vec4(c * a, covers * a);
}
"#;

    /// The state projectM starts from, as in a frame of a window of its own: egui's
    /// scissor, for one, would cut into projectM's own textures.
    unsafe fn before_projectm(gl: &glow::Context) {
        unsafe {
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::BLEND);
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::STENCIL_TEST);
            gl.disable(glow::CULL_FACE);
            gl.blend_equation(glow::FUNC_ADD);
            gl.blend_func(glow::ONE, glow::ZERO);
            gl.color_mask(true, true, true, true);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_vertex_array(None);
            gl.use_program(None);
        }
    }

    /// What projectM may leave that egui doesn't set again after a paint callback (egui_glow's
    /// `prepare_painting` sees to blending, the scissor, the viewport, its program and its
    /// buffers), put back as egui and the app's own shaders expect it.
    unsafe fn after_projectm(gl: &glow::Context) {
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            // A sampler left bound would filter egui's own textures its way.
            for unit in 0..16 {
                gl.bind_sampler(unit, None);
            }
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 4);
            gl.pixel_store_i32(glow::UNPACK_ROW_LENGTH, 0);
            gl.pixel_store_i32(glow::PACK_ALIGNMENT, 4);
            gl.pixel_store_i32(glow::PACK_ROW_LENGTH, 0);
            gl.disable(glow::STENCIL_TEST);
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            gl.use_program(None);
            // Its errors are its own: egui's check after the callback would blame the callback.
            for _ in 0..64 {
                if gl.get_error() == glow::NO_ERROR {
                    break;
                }
            }
        }
    }

    /// The texture's size for a rect `w`×`h` pixels: the same, but no side over `MAX_SIDE`.
    fn size_for(w: i32, h: i32) -> [i32; 2] {
        let (w, h) = (w.max(1) as f32, h.max(1) as f32);
        let s = (MAX_SIDE / w.max(h)).min(1.0);
        [((w * s).round() as i32).max(8), ((h * s).round() as i32).max(8)]
    }

    /// Whether a frame of projectM's is due at `now`.
    fn due(due: Option<Instant>, now: Instant) -> bool {
        due.is_none_or(|due| now + EARLY >= due)
    }

    /// When the frame after one drawn at `now` is due: a steady 60 a second, unless drawing
    /// fell far behind (a busy PC, or a frame long in coming).
    fn next_due(due: Option<Instant>, now: Instant) -> Instant {
        match due {
            Some(due) if now.saturating_duration_since(due) < FRAME * 3 => due + FRAME,
            _ => now + FRAME,
        }
    }

    /// projectM, and the texture it draws into.
    struct Engine {
        pm: Handle,
        events: *mut Events,
        fbo: glow::Framebuffer,
        tex: glow::Texture,
        /// The texture's size, and projectM's.
        size: [i32; 2],
        /// A size asked for, and since when.
        resize_to: Option<([i32; 2], Instant)>,
        blit: glow::Program,
        vao: glow::VertexArray,
        /// u_tex, u_size, u_radius, u_alpha, u_key.
        loc: [Option<glow::UniformLocation>; 5],
        /// When its next frame is.
        due: Option<Instant>,
        /// The sound read so far (`Pcm::read_since`), and the last of it.
        pcm_at: u64,
        pcm: Vec<f32>,
        /// The most samples projectM takes at once.
        max_samples: usize,
    }

    // SAFETY: only ever touched on the thread with the GL context (in egui's paint callbacks
    // and `on_exit`), behind `Shared`'s lock.
    unsafe impl Send for Engine {}

    impl Engine {
        unsafe fn new(gl: &glow::Context, size: [i32; 2]) -> Result<Self, String> {
            static LOG: Once = Once::new();
            unsafe {
                LOG.call_once(|| {
                    projectm_set_log_callback(Some(on_log), false, std::ptr::null_mut());
                    projectm_set_log_level(LOG_WARN, false);
                });
                before_projectm(gl);
                let made = Self::make(gl, size);
                after_projectm(gl);
                made
            }
        }

        unsafe fn make(gl: &glow::Context, [w, h]: [i32; 2]) -> Result<Self, String> {
            unsafe {
                let version = eframe::egui_glow::ShaderVersion::get(gl);
                if !version.is_new_shader_interface() {
                    return Err("it needs OpenGL 3.3".into());
                }
                let pm = projectm_create();
                if pm.is_null() {
                    return Err("projectM couldn't start (it needs OpenGL 3.3)".into());
                }
                let blit = match program(gl, &format!("{}\n", version.version_declaration())) {
                    Ok(p) => p,
                    Err(e) => {
                        projectm_destroy(pm);
                        return Err(e);
                    }
                };
                let loc = ["u_tex", "u_size", "u_radius", "u_alpha", "u_key"].map(|n| gl.get_uniform_location(blit, n));
                let vao = gl.create_vertex_array()?;
                let tex = gl.create_texture()?;
                gl.bind_texture(glow::TEXTURE_2D, Some(tex));
                for (p, v) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] {
                    gl.tex_parameter_i32(glow::TEXTURE_2D, p, v as i32);
                }
                gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, w, h, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
                let fbo = gl.create_framebuffer()?;
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
                gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex), 0);
                let complete = gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
                gl.clear_color(0.0, 0.0, 0.0, 1.0);
                gl.clear(glow::COLOR_BUFFER_BIT);
                let events = Box::into_raw(Box::new(Events { asked: false, failed: None }));
                let e = Self {
                    pm,
                    events,
                    fbo,
                    tex,
                    size: [w, h],
                    resize_to: None,
                    blit,
                    vao,
                    loc,
                    due: None,
                    pcm_at: 0,
                    pcm: Vec::new(),
                    max_samples: projectm_pcm_get_max_samples().clamp(1, 4096) as usize,
                };
                if !complete {
                    e.free(gl);
                    return Err("its texture can't be drawn into".into());
                }
                projectm_set_preset_switch_requested_event_callback(pm, Some(on_switch_requested), events.cast());
                projectm_set_preset_switch_failed_event_callback(pm, Some(on_switch_failed), events.cast());
                projectm_set_fps(pm, FPS as i32);
                projectm_set_mesh_size(pm, 48, 36);
                projectm_set_soft_cut_duration(pm, 3.0);
                projectm_set_hard_cut_enabled(pm, false);
                if !ytm_projectm_resize(pm, w as usize, h as usize) {
                    e.free(gl);
                    return Err("projectM couldn't make its textures".into());
                }
                Ok(e)
            }
        }

        /// A new preset every `secs` seconds, or (0) the one showing kept.
        unsafe fn set_secs(&mut self, secs: u32) {
            unsafe {
                projectm_set_preset_locked(self.pm, secs == 0);
                if secs > 0 {
                    projectm_set_preset_duration(self.pm, f64::from(secs));
                }
            }
        }

        /// Loads a preset, fading into it (`smooth`) or cutting to it.
        unsafe fn load(&mut self, gl: &glow::Context, text: &CStr, smooth: bool) -> Result<(), String> {
            unsafe {
                (*self.events).failed = None;
                before_projectm(gl);
                let ok = ytm_projectm_load(self.pm, text.as_ptr(), smooth);
                after_projectm(gl);
                match (*self.events).failed.take() {
                    Some(why) => Err(why),
                    None if !ok => Err("projectM threw".into()),
                    None => Ok(()),
                }
            }
        }

        /// A frame of projectM's into the texture, when one is due. Whether its timer asked for
        /// the next preset; an error if projectM broke down.
        unsafe fn frame(&mut self, gl: &glow::Context, pcm: &Pcm, want: [i32; 2], now: Instant) -> Result<bool, &'static str> {
            if !due(self.due, now) {
                return Ok(false);
            }
            self.due = Some(next_due(self.due, now));
            unsafe {
                before_projectm(gl);
                let drawn = self.draw(gl, pcm, want, now);
                after_projectm(gl);
                drawn
            }
        }

        unsafe fn draw(&mut self, gl: &glow::Context, pcm: &Pcm, want: [i32; 2], now: Instant) -> Result<bool, &'static str> {
            unsafe {
                if want == self.size {
                    self.resize_to = None;
                } else if self.resize_to.is_some_and(|(to, since)| to == want && now.duration_since(since) >= RESIZE_AFTER) {
                    self.resize_to = None;
                    gl.bind_texture(glow::TEXTURE_2D, Some(self.tex));
                    gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, want[0], want[1], 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
                    self.size = want;
                    if !ytm_projectm_resize(self.pm, want[0] as usize, want[1] as usize) {
                        return Err("projectM couldn't take the new size");
                    }
                } else if self.resize_to.is_none_or(|(to, _)| to != want) {
                    self.resize_to = Some((want, now));
                }
                // The newest of the sound since the last frame: projectM keeps only so much.
                self.pcm_at = pcm.read_since(self.pcm_at, &mut self.pcm);
                let frames = self.pcm.len() / 2;
                let n = frames.min(self.max_samples);
                if n > 0 {
                    projectm_pcm_add_float(self.pm, self.pcm[(frames - n) * 2..].as_ptr(), n as u32, STEREO);
                }
                if !ytm_projectm_render(self.pm, self.fbo.0.get()) {
                    return Err("projectM failed to draw");
                }
                Ok(std::mem::take(&mut (*self.events).asked))
            }
        }

        /// The scan's frame (`scan`): projectM's clock at `t` seconds, `sound` (stereo, as
        /// much as a frame's worth) in, a frame drawn, and its pixels read back into `pixels`
        /// (RGBA, bottom row first). Whether projectM drew it.
        unsafe fn scan_frame(&mut self, gl: &glow::Context, sound: &[f32], t: f64, pixels: &mut [u8]) -> bool {
            unsafe {
                before_projectm(gl);
                projectm_set_frame_time(self.pm, t);
                for chunk in sound.chunks(self.max_samples * 2) {
                    projectm_pcm_add_float(self.pm, chunk.as_ptr(), (chunk.len() / 2) as u32, STEREO);
                }
                let drawn = ytm_projectm_render(self.pm, self.fbo.0.get());
                if drawn {
                    gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(self.fbo));
                    gl.read_pixels(0, 0, self.size[0], self.size[1], glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(pixels)));
                }
                after_projectm(gl);
                drawn
            }
        }

        /// The texture onto the frame, over the callback's rect: behind everything, laid on
        /// where it's bright (the backdrop showing through its dark parts); on the cover or a
        /// video, lit onto the picture under it (screen blending).
        unsafe fn blit(&self, gl: &glow::Context, info: &egui::PaintCallbackInfo, place: Place) {
            unsafe {
                let vp = info.viewport_in_pixels();
                let clip = info.clip_rect_in_pixels();
                gl.viewport(vp.left_px, vp.from_bottom_px, vp.width_px, vp.height_px);
                gl.enable(glow::SCISSOR_TEST);
                gl.scissor(clip.left_px, clip.from_bottom_px, clip.width_px, clip.height_px);
                gl.enable(glow::BLEND);
                gl.blend_equation(glow::FUNC_ADD);
                if place.over {
                    gl.blend_func_separate(glow::ONE, glow::ONE_MINUS_SRC_COLOR, glow::ZERO, glow::ONE);
                } else {
                    gl.blend_func_separate(glow::ONE, glow::ONE_MINUS_SRC_ALPHA, glow::ONE_MINUS_DST_ALPHA, glow::ONE);
                }
                gl.use_program(Some(self.blit));
                gl.bind_vertex_array(Some(self.vao));
                gl.active_texture(glow::TEXTURE0);
                gl.bind_texture(glow::TEXTURE_2D, Some(self.tex));
                let [tex, size, radius, alpha, key] = self.loc.each_ref();
                gl.uniform_1_i32(tex.as_ref(), 0);
                gl.uniform_2_f32(size.as_ref(), vp.width_px as f32, vp.height_px as f32);
                gl.uniform_1_f32(radius.as_ref(), (place.radius * info.pixels_per_point).min(vp.width_px.min(vp.height_px) as f32 / 2.0).max(0.0));
                // Beside lyrics or a list (k under 1) it's dimmed more than the other styles:
                // it fills the whole view, and a bright preset made the lyrics hard to read.
                let (k, key_on) = if place.over { (place.k * OVER, 0.0) } else { (place.k.max(0.0).powf(1.5), 1.0) };
                gl.uniform_1_f32(alpha.as_ref(), k.clamp(0.0, 1.0));
                gl.uniform_1_f32(key.as_ref(), key_on);
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
                gl.bind_vertex_array(None);
            }
        }

        /// projectM and everything of it gone.
        unsafe fn destroy(self, gl: &glow::Context) {
            unsafe {
                before_projectm(gl);
                self.free(gl);
                after_projectm(gl);
            }
        }

        unsafe fn free(self, gl: &glow::Context) {
            unsafe {
                projectm_destroy(self.pm);
                drop(Box::from_raw(self.events));
                gl.delete_framebuffer(self.fbo);
                gl.delete_texture(self.tex);
                gl.delete_program(self.blit);
                gl.delete_vertex_array(self.vao);
            }
        }
    }

    /// The blit's program, after `header` (the GLSL version egui uses).
    unsafe fn program(gl: &glow::Context, header: &str) -> Result<glow::Program, String> {
        unsafe {
            let program = gl.create_program()?;
            let mut shaders = Vec::new();
            let mut failed = None;
            for (kind, src) in [(glow::VERTEX_SHADER, BLIT_VERTEX), (glow::FRAGMENT_SHADER, BLIT_FRAGMENT)] {
                let s = gl.create_shader(kind)?;
                gl.shader_source(s, &format!("{header}{src}"));
                gl.compile_shader(s);
                if !gl.get_shader_compile_status(s) {
                    failed = Some(format!("shader: {}", gl.get_shader_info_log(s)));
                }
                gl.attach_shader(program, s);
                shaders.push(s);
            }
            if failed.is_none() {
                gl.link_program(program);
                if !gl.get_program_link_status(program) {
                    failed = Some(format!("link: {}", gl.get_program_info_log(program)));
                }
            }
            for s in shaders {
                gl.detach_shader(program, s);
                gl.delete_shader(s);
            }
            match failed {
                Some(e) => {
                    gl.delete_program(program);
                    Err(e)
                }
                None => Ok(program),
            }
        }
    }

    /// What the UI and the paint callbacks share.
    #[derive(Default)]
    struct Shared {
        engine: Option<Engine>,
        /// projectM couldn't start, or broke down: not tried again this run.
        broken: bool,
        /// The preset to load at the next paint: its index, text, and whether it fades in.
        load: Option<(usize, CString, bool)>,
        /// The preset showing, to load again into a projectM started anew.
        current: Option<(usize, CString)>,
        /// projectM's timer asked for the next preset.
        asked: bool,
        /// Presets that wouldn't load, and how many have failed in a row.
        failed: Vec<usize>,
        fails_in_row: u32,
        /// Seconds per preset (0 keeps it), and whether projectM has yet to hear them.
        secs: u32,
        secs_new: bool,
        /// When it last drew.
        drawn: Option<Instant>,
    }

    impl Shared {
        /// A paint callback's work: projectM started if it isn't, the preset asked for loaded,
        /// a frame drawn if one's due, and the texture laid onto the window.
        unsafe fn paint(&mut self, gl: &glow::Context, info: &egui::PaintCallbackInfo, pcm: &Pcm, place: Place) {
            let now = Instant::now();
            let vp = info.viewport_in_pixels();
            let want = size_for(vp.width_px, vp.height_px);
            unsafe {
                if self.engine.is_none() {
                    if self.broken {
                        return;
                    }
                    match Engine::new(gl, want) {
                        Ok(e) => {
                            log::info!("MilkDrop: started at {}x{}", want[0], want[1]);
                            self.engine = Some(e);
                            self.secs_new = true;
                            // Started anew after a while unseen: the preset it showed.
                            if self.load.is_none()
                                && let Some((i, text)) = &self.current
                            {
                                self.load = Some((*i, text.clone(), false));
                            }
                        }
                        Err(why) => {
                            log::warn!("MilkDrop unavailable: {why}");
                            self.broken = true;
                            return;
                        }
                    }
                }
                let Some(e) = self.engine.as_mut() else { return };
                if std::mem::take(&mut self.secs_new) {
                    e.set_secs(self.secs);
                }
                if let Some((i, text, smooth)) = self.load.take() {
                    match e.load(gl, &text, smooth) {
                        Ok(()) => self.fails_in_row = 0,
                        Err(why) => {
                            log::info!("MilkDrop preset {i} didn't load: {why}");
                            self.failed.push(i);
                            self.fails_in_row += 1;
                        }
                    }
                }
                match e.frame(gl, pcm, want, now) {
                    Ok(asked) => self.asked |= asked,
                    Err(why) => {
                        log::warn!("MilkDrop stopped: {why}");
                        self.broken = true;
                        if let Some(e) = self.engine.take() {
                            e.destroy(gl);
                        }
                        return;
                    }
                }
                e.blit(gl, info, place);
                self.drawn = Some(now);
            }
        }
    }

    /// The UI's side: which preset shows, and what it asks of the paint callbacks.
    pub(super) struct Live {
        shared: Arc<Mutex<Shared>>,
        /// Each slot's own presets shown (`Kind::ALL`'s order), so going back to one goes on
        /// where it was.
        choosers: Vec<Chooser>,
        /// The slot showing.
        kind: Kind,
        /// Presets that wouldn't load, in any slot.
        failed: HashSet<usize>,
        /// The preset showing (or on its way), by its index in the pack.
        showing: Option<usize>,
        /// Whether it faded in: one that fails is replaced the same way.
        smooth: bool,
        /// The seconds per preset last handed over.
        secs: u32,
    }

    impl Live {
        pub(super) fn new(secs: u32) -> Self {
            let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0x9e37_79b9_7f4a_7c15, |d| d.as_nanos() as u64);
            let shared = Shared { secs, secs_new: true, ..Default::default() };
            let choosers = (0..Kind::ALL.len() as u64).map(|k| Chooser::new(seed ^ k.wrapping_mul(0x9e37_79b9_7f4a_7c15))).collect();
            Self { shared: Arc::new(Mutex::new(shared)), choosers, kind: Kind::Mix, failed: HashSet::new(), showing: None, smooth: false, secs }
        }

        fn shared(&self) -> MutexGuard<'_, Shared> {
            self.shared.lock().unwrap_or_else(PoisonError::into_inner)
        }

        pub(super) fn available(&self) -> bool {
            crate::renderer::active() == crate::renderer::Renderer::OpenGl && pack::get().is_some() && !self.shared().broken
        }

        pub(super) fn title(&self) -> Option<String> {
            Some(pack::get()?.title(self.showing?).to_owned())
        }

        /// Shows preset `i`: loaded at the next paint.
        fn queue(&mut self, settings: &mut Settings, pack: &Pack, i: usize, smooth: bool) {
            let Some(text) = pack.text(i).and_then(|t| CString::new(t).ok()) else {
                self.failed.insert(i);
                self.choosers[self.kind.index()].failed(i);
                return;
            };
            settings.last = pack.name(i).to_owned();
            self.showing = Some(i);
            self.smooth = smooth;
            let mut s = self.shared();
            s.load = Some((i, text.clone(), smooth));
            s.current = Some((i, text));
        }

        /// The slot's next preset (B, or projectM's timer), or the one before (Shift+B).
        fn go(&mut self, settings: &mut Settings, forward: bool, smooth: bool) -> Option<usize> {
            let pack = pack::get()?;
            let (folder, failed) = (self.kind.folder(), &self.failed);
            let allowed = |i: usize| folder.is_none_or(|f| pack.kind(i) == f) && !failed.contains(&i);
            let chooser = &mut self.choosers[self.kind.index()];
            let i = if forward { chooser.forward(pack.len(), &allowed) } else { chooser.back(&allowed) }?;
            self.queue(settings, pack, i, smooth);
            Some(i)
        }

        pub(super) fn step(&mut self, settings: &mut Settings, forward: bool) -> Option<String> {
            let i = self.go(settings, forward, false)?;
            Some(pack::get()?.title(i).to_owned())
        }

        /// The slot's first preset: the one it showed last this run, else the one shown last
        /// of all if it's of this slot, else a new one. Fading in from another slot's.
        fn start(&mut self, settings: &mut Settings, smooth: bool) {
            let Some(pack) = pack::get() else { return };
            let folder = self.kind.folder();
            let chooser = &mut self.choosers[self.kind.index()];
            if let Some(i) = chooser.current().filter(|i| !self.failed.contains(i)) {
                self.queue(settings, pack, i, smooth);
            } else if let Some(i) = pack.find(&settings.last).filter(|&i| folder.is_none_or(|f| pack.kind(i) == f) && !self.failed.contains(&i)) {
                chooser.show(i);
                self.queue(settings, pack, i, smooth);
            } else {
                self.go(settings, true, smooth);
            }
        }

        pub(super) fn paint(&mut self, settings: &mut Settings, kind: Kind, painter: &Painter, rect: Rect, place: Place, status: &Arc<AudioStatus>) {
            if self.showing.is_none() || self.kind != kind {
                let smooth = self.showing.is_some();
                self.kind = kind;
                self.start(settings, smooth);
            }
            if self.secs != settings.secs {
                self.secs = settings.secs;
                let mut s = self.shared();
                (s.secs, s.secs_new) = (settings.secs, true);
            }
            let (shared, status) = (self.shared.clone(), status.clone());
            let cb = eframe::egui_glow::CallbackFn::new(move |info, painter| {
                let mut s = shared.lock().unwrap_or_else(PoisonError::into_inner);
                // SAFETY: egui runs paint callbacks with its GL context current.
                unsafe { s.paint(painter.gl(), &info, &status.pcm, place) };
            });
            painter.add(egui::PaintCallback { rect, callback: Arc::new(cb) });
        }

        pub(super) fn tidy(&mut self, settings: &mut Settings, ctx: &egui::Context) {
            let (failed, asked, give_up, idle) = {
                let mut s = self.shared();
                let idle = s.engine.is_some() && s.drawn.is_none_or(|d| d.elapsed() > IDLE);
                (std::mem::take(&mut s.failed), std::mem::take(&mut s.asked), s.fails_in_row >= GIVE_UP, idle)
            };
            let mut again = false;
            let chooser = &mut self.choosers[self.kind.index()];
            for i in failed {
                self.failed.insert(i);
                chooser.failed(i);
                if self.showing == Some(i) {
                    // projectM kept the one before.
                    self.showing = chooser.current();
                    again = !give_up;
                }
            }
            if again {
                let smooth = self.smooth;
                self.go(settings, true, smooth);
            } else if asked {
                self.go(settings, true, true);
            }
            if idle {
                let shared = self.shared.clone();
                let cb = eframe::egui_glow::CallbackFn::new(move |_info, painter| {
                    let mut s = shared.lock().unwrap_or_else(PoisonError::into_inner);
                    if s.drawn.is_none_or(|d| d.elapsed() > IDLE)
                        && let Some(e) = s.engine.take()
                    {
                        log::info!("MilkDrop: put away, unseen for a minute");
                        // SAFETY: egui runs paint callbacks with its GL context current.
                        unsafe { e.destroy(painter.gl()) };
                    }
                });
                ctx.layer_painter(egui::LayerId::background()).add(egui::PaintCallback { rect: Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1.0, 1.0)), callback: Arc::new(cb) });
            }
        }

        pub(super) fn destroy(&self, gl: &glow::Context) {
            if let Some(e) = self.shared().engine.take() {
                // SAFETY: the app closing hands over the GL context, current.
                unsafe { e.destroy(gl) };
            }
        }
    }

    /// Dev hook: `YTM_MILK_SCAN=<file>` measures how each built-in preset's brightness swings,
    /// to find the ones that flash (they go in assets/milkdrop/skip.txt). Each plays eleven
    /// seconds of made-up dance music (see `Synth`) at 60 frames a second, as fast as the GPU
    /// draws (projectM's clock set by the frame), into a small texture read back after every
    /// frame. The file gets a line per preset: its name, `ok` (or `failed` to load, or
    /// `crashed` if the app died on it), then tab-separated series of a number for each frame
    /// (space-separated), as `measure` lists them. A file already there is carried on.
    /// `YTM_MILK_SCAN_PART=k/n` takes every n-th preset from the k-th,
    /// `YTM_MILK_SCAN_ONLY=<file>` the presets named in it (one a line), and
    /// `YTM_MILK_SCAN_SHOTS=<dir>` saves a sheet of each one's frames there. The app quits
    /// when it's done.
    pub(in crate::ui::milkdrop) mod scan {
        use std::collections::HashSet;
        use std::io::Write;
        use std::path::PathBuf;

        use super::*;

        const SIZE: [i32; 2] = [192, 108];
        /// Frames each preset plays; the first second only settles it.
        const FRAMES: u32 = 660;
        const RATE: f64 = 48_000.0;
        /// The sound in a frame at 60 a second.
        const PER_FRAME: usize = 800;
        /// The frame is measured whole and in a grid of this many across and down.
        const GRID: usize = 4;
        /// Series in a line (see `measure`).
        const SERIES: usize = 1 + GRID * GRID + 3 + 3;
        /// How much lighter or darker (CIE L*, 0 to 100) a pixel has to get, and within how many
        /// frames, to count as flashing.
        const JUMP: f32 = 20.0;
        const JUMP_FRAMES: u32 = 2;
        /// The sheet: every 2nd frame from the second one on, 20 across and 15 down.
        const SHEET: (u32, u32, u32, u32) = (60, 2, 20, 15);

        /// Made-up dance music, the same for every preset, at 126 beats a minute: three bars of
        /// a kick on every beat, a snare on two and four, hats on the eighths, a bass line, a
        /// chord and a little arpeggio; a bar without the kick and bass that ends in a snare
        /// roll; then the drop, louder, with a crash. After the quiet bar projectM hears the
        /// drop's kicks as much bigger beats than before, as with real music.
        struct Synth {
            n: u64,
            rng: u32,
            lp: f32,
        }

        impl Synth {
            fn new() -> Self {
                Self { n: 0, rng: 0x1234_5678, lp: 0.0 }
            }

            fn fill(&mut self, frames: usize, out: &mut Vec<f32>) {
                use std::f64::consts::TAU;
                const BEAT: f64 = 60.0 / 126.0;
                out.clear();
                for _ in 0..frames {
                    let t = self.n as f64 / RATE;
                    self.n += 1;
                    let b = t / BEAT;
                    let tb = b.fract() * BEAT;
                    let beat = b as u64;
                    // Bars 1-3 the groove, bar 4 the break, the drop from bar 5.
                    let (groove, gain) = match beat / 4 {
                        0..=2 => (true, 1.0),
                        3 => (false, 1.0),
                        _ => (true, 1.15),
                    };
                    // A falling sine: 148 Hz down to 48.
                    let kick = if groove { (TAU * (48.0 * tb + 3.5 * (1.0 - (-tb / 0.035).exp()))).sin() * (-tb / 0.13).exp() * 0.9 } else { 0.0 };
                    self.rng = self.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let noise = f64::from(self.rng >> 8) / f64::from(1u32 << 24) * 2.0 - 1.0;
                    let hit = |since: f64, loud: f64| noise * (-since / 0.08).exp() * 0.35 * loud + (TAU * 190.0 * since).sin() * (-since / 0.05).exp() * 0.2 * loud;
                    let t8 = (b * 2.0).fract() * BEAT / 2.0;
                    let snare = if groove {
                        if beat % 2 == 1 { hit(tb, 1.0) } else { 0.0 }
                    } else if beat % 4 >= 2 {
                        // The roll: every eighth, getting louder.
                        hit(t8, 0.4 + 0.6 * ((b % 4.0) - 2.0) / 2.0)
                    } else {
                        0.0
                    };
                    self.lp += (noise as f32 - self.lp) * 0.35;
                    let hat = f64::from(noise as f32 - self.lp) * (-t8 / 0.02).exp() * 0.14;
                    // A second of crash from the drop.
                    let drop_at = 16.0 * BEAT;
                    let crash = if t >= drop_at { f64::from(noise as f32 - self.lp) * (-(t - drop_at) / 0.4).exp() * 0.3 } else { 0.0 };
                    let f = [55.0, 55.0, 65.41, 49.0][(b / 2.0) as usize % 4];
                    let bass = if groove { (2.0 * (t * f).fract() - 1.0) * 0.2 * (1.0 - 0.7 * (-tb / 0.1).exp()) } else { 0.0 };
                    let chord = [220.0, 277.18, 329.63].iter().map(|f| (TAU * f * t).sin()).sum::<f64>() * 0.04 * (0.7 + 0.3 * (TAU * 0.25 * t).sin());
                    let t16 = (b * 4.0).fract() * BEAT / 4.0;
                    let lead = (TAU * [880.0, 1108.73, 1318.51, 1760.0][(b * 4.0) as usize % 4] * t).sin() * (-t16 / 0.08).exp() * 0.08;
                    let both = (kick + snare + bass) * gain + chord + crash;
                    out.push((both + hat * 0.8 + lead).clamp(-1.0, 1.0) as f32);
                    out.push((both + hat + lead * 0.7).clamp(-1.0, 1.0) as f32);
                }
            }
        }

        /// The preset playing: its index, its next frame, the series so far and the sheet of its
        /// frames.
        struct Current {
            i: usize,
            frame: u32,
            series: Vec<Vec<u16>>,
            sheet: Option<image::RgbaImage>,
        }

        pub(super) struct Scan {
            out: std::fs::File,
            todo: Vec<usize>,
            at: usize,
            engine: Option<Engine>,
            /// Presets loaded into this projectM: a new one every so many.
            loaded: usize,
            current: Option<Current>,
            synth: Synth,
            sound: Vec<f32>,
            pixels: Vec<u8>,
            /// sRGB to linear light.
            lin: [f32; 256],
            /// Relative luminance (in 4096ths) to CIE lightness, L*.
            lightness: Vec<f32>,
            /// Each pixel's lightness in the last three frames, a frame after another.
            history: Vec<f32>,
            shots: Option<PathBuf>,
            started: Instant,
            done: usize,
        }

        impl Scan {
            fn new() -> Option<Self> {
                let var = crate::ui::dev::dev_var;
                let path = PathBuf::from(var("YTM_MILK_SCAN")?);
                let pack = pack::get()?;
                // What an earlier run finished; one it started on and never finished crashed it.
                let (mut done, mut started) = (HashSet::new(), Vec::new());
                for line in std::fs::read_to_string(&path).unwrap_or_default().lines() {
                    let mut cols = line.split('\t');
                    match (cols.next(), cols.next()) {
                        (Some(name), Some("started")) => started.push(name.to_owned()),
                        (Some(name), Some(_)) => {
                            done.insert(name.to_owned());
                        }
                        _ => {}
                    }
                }
                let mut out = std::fs::OpenOptions::new().create(true).append(true).open(&path).ok()?;
                for name in started {
                    if done.insert(name.clone()) {
                        log::warn!("MilkDrop scan: {name} crashed the last run");
                        writeln!(out, "{name}\tcrashed").ok()?;
                    }
                }
                let part = var("YTM_MILK_SCAN_PART").and_then(|p| p.split_once('/')).and_then(|(k, n)| Some((k.parse::<usize>().ok()?, n.parse::<usize>().ok()?.max(1))));
                let only: Option<HashSet<String>> = var("YTM_MILK_SCAN_ONLY").map(|f| std::fs::read_to_string(f).unwrap_or_default().lines().filter(|l| !l.is_empty()).map(str::to_owned).collect());
                let todo: Vec<usize> = (0..pack.len())
                    .filter(|&i| part.is_none_or(|(k, n)| i % n == k))
                    .filter(|&i| only.as_ref().is_none_or(|o| o.contains(pack.name(i))))
                    .filter(|&i| !done.contains(pack.name(i)))
                    .collect();
                log::info!("MilkDrop scan: {} presets to go into {}", todo.len(), path.display());
                let lin = std::array::from_fn(|v| {
                    let c = v as f32 / 255.0;
                    if c <= 0.040_45 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
                });
                let lightness = (0..4096)
                    .map(|v| {
                        let y = v as f32 / 4095.0;
                        if y > 216.0 / 24389.0 { 116.0 * y.cbrt() - 16.0 } else { y * 24389.0 / 27.0 }
                    })
                    .collect();
                let shots = var("YTM_MILK_SCAN_SHOTS").map(PathBuf::from);
                Some(Self {
                    out,
                    todo,
                    at: 0,
                    engine: None,
                    loaded: 0,
                    current: None,
                    synth: Synth::new(),
                    sound: Vec::new(),
                    pixels: vec![0; (SIZE[0] * SIZE[1] * 4) as usize],
                    lin,
                    lightness,
                    history: vec![0.0; (SIZE[0] * SIZE[1] * 3) as usize],
                    shots,
                    started: Instant::now(),
                    done: 0,
                })
            }

            /// As much of the scan as fits in a second, then back to the window. A frame can be
            /// that far apart: Windows holds back a covered window's frames, and several copies
            /// scanning side by side cover one another.
            unsafe fn work(&mut self, gl: &glow::Context) {
                let until = Instant::now() + Duration::from_millis(1000);
                while Instant::now() < until {
                    if self.current.is_none() && !unsafe { self.begin(gl) } {
                        log::info!("MilkDrop scan: done, {} presets in {:.0} s", self.done, self.started.elapsed().as_secs_f32());
                        if let Some(e) = self.engine.take() {
                            unsafe { e.destroy(gl) };
                        }
                        std::process::exit(0);
                    }
                    unsafe { self.step(gl) };
                }
            }

            /// The next preset loaded; false when there are none left.
            unsafe fn begin(&mut self, gl: &glow::Context) -> bool {
                let Some(pack) = pack::get() else { return false };
                while let Some(&i) = self.todo.get(self.at) {
                    self.at += 1;
                    let name = pack.name(i);
                    // Written first, so a preset that takes the app down is known for one.
                    if writeln!(self.out, "{name}\tstarted").is_err() {
                        return false;
                    }
                    if self.loaded >= 150
                        && let Some(e) = self.engine.take()
                    {
                        unsafe { e.destroy(gl) };
                    }
                    if self.engine.is_none() {
                        match unsafe { Engine::new(gl, SIZE) } {
                            Ok(mut e) => {
                                unsafe { e.set_secs(0) };
                                self.engine = Some(e);
                                self.loaded = 0;
                            }
                            Err(why) => {
                                log::warn!("MilkDrop scan: projectM won't start: {why}");
                                return false;
                            }
                        }
                    }
                    let Some(e) = self.engine.as_mut() else { return false };
                    self.loaded += 1;
                    let text = pack.text(i).and_then(|t| CString::new(t).ok());
                    let loaded = match text {
                        Some(text) => unsafe { e.load(gl, &text, false) },
                        None => Err("unreadable".into()),
                    };
                    if let Err(why) = loaded {
                        let _ = writeln!(self.out, "{name}\tfailed\t{}", why.replace(['\t', '\n', '\r'], " "));
                        self.done += 1;
                        continue;
                    }
                    self.synth = Synth::new();
                    let (_, _, across, down) = SHEET;
                    let sheet = self.shots.as_ref().map(|_| image::RgbaImage::new(SIZE[0] as u32 * across, SIZE[1] as u32 * down));
                    let series = (0..SERIES).map(|_| Vec::with_capacity(FRAMES as usize)).collect();
                    self.current = Some(Current { i, frame: 0, series, sheet });
                    return true;
                }
                false
            }

            /// The playing preset's next frame, measured; its line once it has played.
            unsafe fn step(&mut self, gl: &glow::Context) {
                let (Some(cur), Some(e), Some(pack)) = (self.current.as_mut(), self.engine.as_mut(), pack::get()) else { return };
                self.synth.fill(PER_FRAME, &mut self.sound);
                if !unsafe { e.scan_frame(gl, &self.sound, f64::from(cur.frame) / 60.0, &mut self.pixels) } {
                    let _ = writeln!(self.out, "{}\tfailed\tprojectM stopped drawing", pack.name(cur.i));
                    self.current = None;
                    if let Some(e) = self.engine.take() {
                        unsafe { e.destroy(gl) };
                    }
                    return;
                }
                let [w, h] = SIZE.map(|v| v as usize);
                measure(&self.pixels, &self.lin, &self.lightness, &mut self.history, cur);
                let (first, every, across, down) = SHEET;
                if let Some(sheet) = cur.sheet.as_mut()
                    && cur.frame >= first
                    && (cur.frame - first).is_multiple_of(every)
                    && (cur.frame - first) / every < across * down
                {
                    let k = (cur.frame - first) / every;
                    let (ox, oy) = ((k % across) * w as u32, (k / across) * h as u32);
                    for (n, p) in self.pixels.as_chunks::<4>().0.iter().enumerate() {
                        // Read back bottom row first.
                        let (x, y) = ((n % w) as u32, (h - 1 - n / w) as u32);
                        sheet.put_pixel(ox + x, oy + y, image::Rgba([p[0], p[1], p[2], 255]));
                    }
                }
                cur.frame += 1;
                if cur.frame < FRAMES {
                    return;
                }
                let name = pack.name(cur.i);
                let series: Vec<String> = cur.series.iter().map(|s| s.iter().map(u16::to_string).collect::<Vec<_>>().join(" ")).collect();
                let _ = writeln!(self.out, "{name}\tok\t{}", series.join("\t"));
                if let (Some(dir), Some(sheet)) = (self.shots.as_ref(), cur.sheet.as_ref()) {
                    let file: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect();
                    if let Err(e) = sheet.save(dir.join(format!("{file}.png"))) {
                        log::warn!("MilkDrop scan: sheet for {name} not saved: {e}");
                    }
                }
                self.current = None;
                self.done += 1;
                if self.done.is_multiple_of(50) {
                    let secs = self.started.elapsed().as_secs_f32();
                    log::info!("MilkDrop scan: {} of {} in {secs:.0} s", self.done, self.todo.len());
                }
            }
        }

        /// A frame's numbers onto the preset's series: the relative luminance (in 10,000ths) of
        /// the whole frame, then of each square of the grid, row by row from the top; the whole
        /// frame's mean red, green and blue (linear, in 10,000ths); the share of its pixels (‰)
        /// that got `JUMP` lighter, and darker, than they were `JUMP_FRAMES` (1 or 2) frames
        /// before; and how much the pixels' lightness changed since the frame before, on average
        /// (L* in 100ths). `pixels` are as read back: RGBA, the bottom row first.
        fn measure(pixels: &[u8], lin: &[f32; 256], lightness: &[f32], history: &mut [f32], cur: &mut Current) {
            let [w, h] = SIZE.map(|v| v as usize);
            let area = w * h;
            let (mut all, mut rgb, mut squares) = (0.0f64, [0.0f64; 3], [0.0f64; GRID * GRID]);
            let (mut lighter, mut darker, mut moved) = (0usize, 0usize, 0.0f64);
            // `history` holds the last three frames in turn.
            let at = |frame: u32| (frame % 3) as usize * area;
            let (now, last, back) = (at(cur.frame), at(cur.frame + 2), at(cur.frame + 3 - JUMP_FRAMES));
            for (n, p) in pixels.as_chunks::<4>().0.iter().enumerate() {
                let [r, g, b] = [p[0], p[1], p[2]].map(|c| lin[c as usize]);
                let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                all += f64::from(y);
                for (sum, c) in rgb.iter_mut().zip([r, g, b]) {
                    *sum += f64::from(c);
                }
                let (x, row) = (n % w, h - 1 - n / w);
                squares[row * GRID / h * GRID + x * GRID / w] += f64::from(y);
                let l = lightness[(y.clamp(0.0, 1.0) * 4095.0).round() as usize];
                history[now + n] = l;
                if cur.frame >= JUMP_FRAMES {
                    let d = l - history[back + n];
                    if d >= JUMP {
                        lighter += 1;
                    } else if d <= -JUMP {
                        darker += 1;
                    }
                }
                if cur.frame >= 1 {
                    moved += f64::from((l - history[last + n]).abs());
                }
            }
            let mean = |sum: f64, of: usize, scale: f64| (sum / of as f64 * scale).round().clamp(0.0, f64::from(u16::MAX)) as u16;
            let values = std::iter::once(mean(all, area, 10_000.0))
                .chain(squares.iter().map(|&s| mean(s, area / (GRID * GRID), 10_000.0)))
                .chain(rgb.iter().map(|&s| mean(s, area, 10_000.0)))
                .chain([mean(lighter as f64, area, 1000.0), mean(darker as f64, area, 1000.0), mean(moved, area, 100.0)]);
            for (series, v) in cur.series.iter_mut().zip(values) {
                series.push(v);
            }
        }

        /// Every frame of the window: the scan's next bit of work, when `YTM_MILK_SCAN` is set.
        pub(in crate::ui::milkdrop) fn frame(ctx: &egui::Context) {
            static SCAN: std::sync::OnceLock<Option<Arc<Mutex<Scan>>>> = std::sync::OnceLock::new();
            let Some(scan) = SCAN.get_or_init(|| Scan::new().map(|s| Arc::new(Mutex::new(s)))) else { return };
            ctx.request_repaint();
            let scan = scan.clone();
            let cb = eframe::egui_glow::CallbackFn::new(move |_info, painter| {
                let mut s = scan.lock().unwrap_or_else(PoisonError::into_inner);
                // SAFETY: egui runs paint callbacks with its GL context current.
                unsafe { s.work(painter.gl()) };
            });
            ctx.layer_painter(egui::LayerId::background()).add(egui::PaintCallback { rect: Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1.0, 1.0)), callback: Arc::new(cb) });
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn a_big_window_draws_milkdrop_at_most_1920_wide() {
            assert_eq!(size_for(800, 600), [800, 600]);
            assert_eq!(size_for(3840, 2160), [1920, 1080]);
            assert_eq!(size_for(1000, 4000), [480, 1920]);
            assert_eq!(size_for(0, -5), [8, 8]);
        }

        #[test]
        fn milkdrop_moves_at_60_frames_a_second_on_any_screen() {
            for hz in [60.0, 75.0, 144.0, 240.0, 280.0] {
                let start = Instant::now();
                let (mut next, mut frames) = (None, 0);
                for f in 0..(hz as u32 * 4) {
                    let now = start + Duration::from_secs_f64(f as f64 / hz);
                    if due(next, now) {
                        next = Some(next_due(next, now));
                        frames += 1;
                    }
                }
                assert!((frames as f64 / 4.0 - 60.0).abs() <= 1.5, "{hz} Hz: {} a second", frames as f64 / 4.0);
            }
            // A slower screen draws a frame at each of its own.
            let start = Instant::now();
            let mut next = None;
            for f in 0..120 {
                let now = start + Duration::from_secs_f64(f as f64 / 30.0);
                assert!(due(next, now));
                next = Some(next_due(next, now));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::chooser::Chooser;
    use super::*;

    #[test]
    fn the_presets_built_in_read() {
        let pack = pack::get().expect("assets/milkdrop/presets.bin reads");
        assert!(pack.len() > 5000, "{} presets", pack.len());
        assert_eq!(pack.kinds, ["Dancer", "Drawing", "Fractal", "Geometric", "Hypnotic", "Particles", "Reaction", "Sparkle", "Supernova", "Waveform"]);
        for i in [0, pack.len() / 2, pack.len() - 1] {
            assert_eq!(pack.find(pack.name(i)), Some(i));
            let text = String::from_utf8_lossy(&pack.text(i).expect("unpacks")).into_owned();
            assert!(text.contains("[preset"), "{}: {text:.200}", pack.name(i));
            assert!(!pack.title(i).contains('/'));
            assert!(pack.name(i).starts_with(pack.kind(i)));
        }
        assert_eq!(pack.find("Fractal/no such preset"), None);
    }

    #[test]
    fn every_folder_of_the_pack_is_a_slot_of_its_own_with_presets_in_it() {
        let pack = pack::get().unwrap();
        let folders: Vec<&str> = Kind::ALL.iter().filter_map(|k| k.folder()).collect();
        assert_eq!(pack.kinds, folders);
        for kind in Kind::ALL {
            let n = (0..pack.len()).filter(|&i| kind.folder().is_none_or(|f| pack.kind(i) == f)).count();
            assert!(n >= 100, "{kind:?} has only {n} presets");
            assert!(!kind.label().is_empty());
        }
        // The mix keeps the key MilkDrop had before it had slots.
        assert_eq!(Kind::Mix.key(), "milkdrop");
    }

    #[test]
    fn milkdrop_settings_survive_a_save() {
        let mut saved = std::collections::HashMap::new();
        let mut s = Settings::load(&|_| None);
        assert_eq!((s.secs, s.last.as_str()), (30, ""));
        s.secs = 0;
        s.last = "Fractal/a/b".into();
        s.save(&mut |k, v| {
            saved.insert(k.to_owned(), v);
        });
        let back = Settings::load(&|k| saved.get(k).cloned());
        assert_eq!((back.secs, back.last), (0, "Fractal/a/b".to_owned()));
        // Something the picker doesn't offer is the usual half minute.
        saved.insert("visualizer_milk_secs".into(), "7".into());
        assert_eq!(Settings::load(&|k| saved.get(k).cloned()).secs, 30);
    }

    #[test]
    fn a_new_preset_is_none_of_the_last_few() {
        let mut c = Chooser::new(42);
        let mut picked = Vec::new();
        for _ in 0..500 {
            picked.push(c.forward(1000, &|_| true).unwrap());
        }
        for window in picked.windows(64) {
            let mut seen = std::collections::HashSet::new();
            assert!(window.iter().all(|i| seen.insert(*i)), "a repeat within 64");
        }
    }

    #[test]
    fn back_and_forward_again_shows_the_same_presets() {
        let mut c = Chooser::new(7);
        let first: Vec<usize> = (0..5).map(|_| c.forward(100, &|_| true).unwrap()).collect();
        assert_eq!(c.back(&|_| true), Some(first[3]));
        assert_eq!(c.back(&|_| true), Some(first[2]));
        assert_eq!(c.forward(100, &|_| true), Some(first[3]));
        assert_eq!(c.forward(100, &|_| true), Some(first[4]));
        assert_eq!(c.current(), Some(first[4]));
        // Past the newest, a new one.
        let new = c.forward(100, &|_| true).unwrap();
        assert!(!first.contains(&new));
        // Back past the first, nothing: the first stays.
        for _ in 0..10 {
            c.back(&|_| true);
        }
        assert_eq!(c.back(&|_| true), None);
        assert_eq!(c.current(), Some(first[0]));
    }

    #[test]
    fn a_preset_that_failed_never_comes_up_again() {
        let mut c = Chooser::new(3);
        let a = c.forward(4, &|_| true).unwrap();
        let b = c.forward(4, &|_| true).unwrap();
        c.failed(b);
        // The one before it shows again: projectM kept it.
        assert_eq!(c.current(), Some(a));
        for _ in 0..50 {
            assert_ne!(c.forward(4, &|_| true), Some(b));
        }
        // With every one failed, none.
        let mut c = Chooser::new(5);
        for i in 0..3 {
            c.failed(i);
        }
        assert_eq!(c.forward(3, &|_| true), None);
    }

    #[test]
    fn only_the_kinds_on_come_up_even_when_few() {
        let mut c = Chooser::new(11);
        for _ in 0..200 {
            let i = c.forward(1000, &|i| i % 250 == 0).unwrap();
            assert_eq!(i % 250, 0);
        }
    }
}
