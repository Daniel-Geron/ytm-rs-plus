//! ytm-rs-plus: MilkDrop as one of Now playing's visualizers, through projectM (LGPL-2.1,
//! vendored in vendor/projectm and built by build.rs, for Windows). The presets of projectM's
//! "Cream of the Crop" pack are built in (assets/milkdrop). projectM draws at up to 60 frames
//! a second into a texture of its own, which each frame of the window lays where the
//! visualizer goes: behind everything, or over the cover or a video, lighting it up where
//! MilkDrop draws and leaving it be where MilkDrop is black. A new preset fades in every half
//! minute (or as set); B and Shift+B go to the next one and back. OpenGL only: with wgpu, or
//! on a driver projectM can't start on, it isn't offered.

use std::sync::Arc;

use egui::{Painter, Rect, RichText, Ui, vec2};

use super::widgets;
use crate::audio::AudioStatus;
use crate::theme::{self, icon};

/// Whether this build has MilkDrop in it at all.
pub const BUILT_IN: bool = cfg!(projectm);

/// How long each preset shows (s), as the picker offers them; 0 keeps one until B.
const SECS: [u32; 5] = [15, 30, 60, 120, 0];

/// What the listener chose for it, saved with the other visualizer settings.
pub struct Settings {
    /// Seconds before the next preset fades in; 0 keeps the one showing.
    pub secs: u32,
    /// Kinds of preset (the pack's folders) left out when the next is picked.
    pub kinds_off: Vec<String>,
    /// The preset showing last, to start from next time.
    pub last: String,
}

impl Settings {
    pub fn load(get: &dyn Fn(&str) -> Option<String>) -> Self {
        Self {
            secs: get("visualizer_milk_secs").and_then(|v| v.parse().ok()).filter(|s| SECS.contains(s)).unwrap_or(30),
            kinds_off: get("visualizer_milk_kinds_off").map(|v| v.split(',').filter(|k| !k.is_empty()).map(str::to_owned).collect()).unwrap_or_default(),
            last: get("visualizer_milk_last").unwrap_or_default(),
        }
    }

    pub fn save(&self, set: &mut dyn FnMut(&str, String)) {
        set("visualizer_milk_secs", self.secs.to_string());
        set("visualizer_milk_kinds_off", self.kinds_off.join(","));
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

/// MilkDrop's side of the visualizer: its settings and, where it's built in, projectM and
/// which preset shows.
pub struct Milk {
    pub settings: Settings,
    #[cfg(projectm)]
    live: live::Live,
}

#[cfg(projectm)]
impl Milk {
    pub fn new(settings: Settings) -> Self {
        let live = live::Live::new(settings.secs);
        Self { settings, live }
    }

    /// Whether it can show: built in, drawn with OpenGL, and started (or not tried yet).
    pub fn available(&self) -> bool {
        self.live.available()
    }

    /// Draws it in `rect`, as `place` says.
    pub fn paint(&mut self, painter: &Painter, rect: Rect, place: Place, status: &Arc<AudioStatus>) {
        self.live.paint(&mut self.settings, painter, rect, place, status);
    }

    /// B and Shift+B: the next preset, or the one before; its name.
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

    fn kinds(&self) -> Vec<&'static str> {
        live::kinds()
    }
}

#[cfg(not(projectm))]
impl Milk {
    pub fn new(settings: Settings) -> Self {
        Self { settings }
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

    fn kinds(&self) -> Vec<&'static str> {
        Vec::new()
    }
}

impl Milk {
    /// Why it can't show here, for the picker.
    pub fn why_not(&self) -> &'static str {
        if crate::renderer::active() == crate::renderer::Renderer::Wgpu { crate::tr!("milkdrop-needs-opengl") } else { crate::tr!("milkdrop-unavailable") }
    }

    /// Its part of the visualizer picker, while it's one of the styles on: the preset showing
    /// with buttons for the one before and the next, how long each shows, and which kinds of
    /// preset come up.
    pub fn picker(&mut self, ui: &mut Ui) {
        super::visualizer::heading(ui, crate::tr!("visualizer-milkdrop"));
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
        let kinds = self.kinds();
        if kinds.len() > 1 {
            super::visualizer::heading(ui, crate::tr!("milkdrop-kinds"));
            let all = kinds.len();
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for kind in kinds {
                    let on = !self.settings.kinds_off.iter().any(|k| k == kind);
                    if widgets::default_chip(ui, kind_label(kind), on).clicked() {
                        if !on {
                            self.settings.kinds_off.retain(|k| k != kind);
                        } else if self.settings.kinds_off.len() + 1 < all {
                            // At least one kind stays on.
                            self.settings.kinds_off.push(kind.to_owned());
                        }
                    }
                }
            });
        }
    }
}

/// A kind of preset (a folder of the pack's) as the picker names it.
fn kind_label(kind: &str) -> &str {
    kind_name(kind).unwrap_or(kind)
}

fn kind_name(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "Dancer" => crate::tr!("milkdrop-dancer"),
        "Drawing" => crate::tr!("milkdrop-drawing"),
        "Fractal" => crate::tr!("milkdrop-fractal"),
        "Geometric" => crate::tr!("milkdrop-geometric"),
        "Hypnotic" => crate::tr!("milkdrop-hypnotic"),
        "Particles" => crate::tr!("milkdrop-particles"),
        "Reaction" => crate::tr!("milkdrop-reaction"),
        "Sparkle" => crate::tr!("milkdrop-sparkle"),
        "Supernova" => crate::tr!("milkdrop-supernova"),
        "Waveform" => crate::tr!("milkdrop-waveform"),
        _ => return None,
    })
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
    use std::ffi::{CStr, CString, c_char, c_void};
    use std::sync::{Arc, Mutex, MutexGuard, Once, PoisonError};
    use std::time::{Duration, Instant};

    use eframe::glow::{self, HasContext};
    use egui::{Painter, Rect};

    use super::chooser::Chooser;
    use super::pack::{self, Pack};
    use super::{Place, Settings};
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

    /// The kinds of preset in the pack, for the picker.
    pub(super) fn kinds() -> Vec<&'static str> {
        pack::get().map(|p| p.kinds.iter().map(String::as_str).collect()).unwrap_or_default()
    }

    /// The UI's side: which preset shows, and what it asks of the paint callbacks.
    pub(super) struct Live {
        shared: Arc<Mutex<Shared>>,
        chooser: Chooser,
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
            Self { shared: Arc::new(Mutex::new(shared)), chooser: Chooser::new(seed), showing: None, smooth: false, secs }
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
                self.chooser.failed(i);
                return;
            };
            settings.last = pack.name(i).to_owned();
            self.showing = Some(i);
            self.smooth = smooth;
            let mut s = self.shared();
            s.load = Some((i, text.clone(), smooth));
            s.current = Some((i, text));
        }

        /// The next preset (B, or projectM's timer), or the one before (Shift+B).
        fn go(&mut self, settings: &mut Settings, forward: bool, smooth: bool) -> Option<usize> {
            let pack = pack::get()?;
            let allowed = |i: usize| !settings.kinds_off.iter().any(|k| k == pack.kind(i));
            let i = if forward {
                // With every preset of the kinds on failed, any other.
                self.chooser.forward(pack.len(), &allowed).or_else(|| self.chooser.forward(pack.len(), &|_| true))
            } else {
                self.chooser.back(&allowed)
            }?;
            self.queue(settings, pack, i, smooth);
            Some(i)
        }

        pub(super) fn step(&mut self, settings: &mut Settings, forward: bool) -> Option<String> {
            let i = self.go(settings, forward, false)?;
            Some(pack::get()?.title(i).to_owned())
        }

        /// The first preset: the one last shown, if it's still of a kind on.
        fn start(&mut self, settings: &mut Settings) {
            let Some(pack) = pack::get() else { return };
            let last = pack.find(&settings.last).filter(|&i| !settings.kinds_off.iter().any(|k| k == pack.kind(i)));
            match last {
                Some(i) => {
                    self.chooser.show(i);
                    self.queue(settings, pack, i, false);
                }
                None => {
                    self.go(settings, true, false);
                }
            }
        }

        pub(super) fn paint(&mut self, settings: &mut Settings, painter: &Painter, rect: Rect, place: Place, status: &Arc<AudioStatus>) {
            if self.showing.is_none() {
                self.start(settings);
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
            for i in failed {
                self.chooser.failed(i);
                if self.showing == Some(i) {
                    // projectM kept the one before.
                    self.showing = self.chooser.current();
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
        assert!(pack.len() > 7000, "{} presets", pack.len());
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
    fn every_kind_of_preset_has_its_own_name() {
        let pack = pack::get().unwrap();
        for kind in &pack.kinds {
            assert!(kind_name(kind).is_some(), "{kind} has no name in locales/");
        }
    }

    #[test]
    fn milkdrop_settings_survive_a_save() {
        let mut saved = std::collections::HashMap::new();
        let mut s = Settings::load(&|_| None);
        assert_eq!((s.secs, s.kinds_off.len(), s.last.as_str()), (30, 0, ""));
        s.secs = 0;
        s.kinds_off = vec!["Reaction".into(), "Waveform".into()];
        s.last = "Fractal/a/b".into();
        s.save(&mut |k, v| {
            saved.insert(k.to_owned(), v);
        });
        let back = Settings::load(&|k| saved.get(k).cloned());
        assert_eq!((back.secs, back.kinds_off, back.last), (0, vec!["Reaction".to_owned(), "Waveform".to_owned()], "Fractal/a/b".to_owned()));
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
