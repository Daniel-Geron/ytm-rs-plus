//! The visualizer's bars: how loud the playing song is in each of `BARS` bands, from a
//! band-pass filter per band (log-spaced, 40 Hz up), its power averaged over ~21 ms and
//! smoothed like the level meter (fast up, slow down), and the waveform. Both are sent
//! every `HOP` frames (~3 ms), so the visualizer has new data at any screen's refresh
//! rate. Runs only while the visualizer is on (see `Meter`).

use std::f32::consts::PI;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

pub const BARS: usize = 48;
/// Mono samples in the waveform the Wavy visualizer draws: every 2nd frame of the last
/// window, oldest first.
pub const WAVE: usize = (WINDOW / 2) as usize;
const LOW_HZ: f32 = 40.0;
const HIGH_HZ: f32 = 16_000.0;
/// Frames the band power averages over: about 21 ms at 48 kHz.
const WINDOW: u32 = 1024;
/// Frames between sends to the UI: about 2.7 ms at 48 kHz.
const HOP: u32 = 128;
/// The bars' smoothing per send: up 0.6 and down 0.15 per window, as before sends came
/// every hop (1 - (1 - k)^(HOP / WINDOW)).
const RISE: f32 = 0.108;
const FALL: f32 = 0.0201;
/// The quietest band shown, in dB below full scale: anything under it is an empty bar.
const FLOOR_DB: f32 = 60.0;

/// The bars, 0..1 each (f32 bits), for the UI to read.
pub type Bars = Atoms<BARS>;
/// The last window's waveform, -1..1 each (f32 bits).
pub type Wave = Atoms<WAVE>;

/// f32s shared with the UI. Arrays past 32 have no `Default` of their own.
pub struct Atoms<const N: usize>(pub [AtomicU32; N]);

impl<const N: usize> Default for Atoms<N> {
    fn default() -> Self {
        Self(std::array::from_fn(|_| AtomicU32::new(0)))
    }
}

impl<const N: usize> Atoms<N> {
    pub fn read(&self) -> [f32; N] {
        std::array::from_fn(|i| f32::from_bits(self.0[i].load(Ordering::Relaxed)))
    }
}

/// Stereo frames kept for the MilkDrop visualizer: ~170 ms at 48 kHz, so a frame the UI is
/// late with still finds what played since the last.
pub const PCM_FRAMES: usize = 8192;

/// ytm-rs-plus: the sound itself, for the MilkDrop visualizer (projectM takes samples, not
/// bars): the last `PCM_FRAMES` frames played, interleaved left and right (f32 bits), and
/// how many frames were ever written. Filled only while MilkDrop shows.
pub struct Pcm {
    buf: Box<[AtomicU32]>,
    written: AtomicU64,
}

impl Default for Pcm {
    fn default() -> Self {
        Self { buf: (0..PCM_FRAMES * 2).map(|_| AtomicU32::new(0)).collect(), written: AtomicU64::new(0) }
    }
}

impl Pcm {
    /// One interleaved sample in: channel `channel` of a frame of `channels`. The first two of
    /// each frame are kept (a mono one twice), the frame going in with its last sample.
    pub fn push(&self, s: f32, channel: usize, channels: usize, frame: &mut [f32; 2]) {
        if channel < 2 {
            frame[channel] = s;
        }
        if channel + 1 < channels {
            return;
        }
        if channels == 1 {
            frame[1] = frame[0];
        }
        // One writer: the song playing (one fading out doesn't write).
        let n = self.written.load(Ordering::Relaxed);
        let i = (n % PCM_FRAMES as u64) as usize * 2;
        self.buf[i].store(frame[0].to_bits(), Ordering::Relaxed);
        self.buf[i + 1].store(frame[1].to_bits(), Ordering::Relaxed);
        self.written.store(n + 1, Ordering::Release);
    }

    /// The frames written since `from` (a count from an earlier call; at most the newest
    /// `PCM_FRAMES` of them) into `out`, interleaved; and the count to pass next time.
    #[cfg_attr(not(projectm), allow(dead_code))]
    pub fn read_since(&self, from: u64, out: &mut Vec<f32>) -> u64 {
        let to = self.written.load(Ordering::Acquire);
        out.clear();
        for n in from.max(to.saturating_sub(PCM_FRAMES as u64)).min(to)..to {
            let i = (n % PCM_FRAMES as u64) as usize * 2;
            out.push(f32::from_bits(self.buf[i].load(Ordering::Relaxed)));
            out.push(f32::from_bits(self.buf[i + 1].load(Ordering::Relaxed)));
        }
        to
    }
}

/// A band-pass biquad (Audio EQ Cookbook, 0 dB peak gain).
#[derive(Clone, Copy, Default)]
struct BandPass {
    b0: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl BandPass {
    fn new(hz: f32, q: f32, rate: f32) -> Self {
        let w = 2.0 * PI * hz / rate;
        let alpha = w.sin() / (2.0 * q);
        let a0 = 1.0 + alpha;
        Self { b0: alpha / a0, a1: -2.0 * w.cos() / a0, a2: (1.0 - alpha) / a0, ..Default::default() }
    }

    /// b1 is 0 and b2 is -b0 for this filter.
    fn run(&mut self, x: f32) -> f32 {
        let mut y = self.b0 * (x - self.x2) - self.a1 * self.y1 - self.a2 * self.y2;
        // Silence (pause) would otherwise ring it down into denormals, which are slow on x86.
        if y.abs() < 1e-20 {
            y = 0.0;
        }
        (self.x2, self.x1, self.y2, self.y1) = (self.x1, x, self.y1, y);
        y
    }
}

pub struct Spectrum {
    bands: [BandPass; BARS],
    power: [f32; BARS],
    shown: [f32; BARS],
    channels: usize,
    /// The frame being summed to mono, and how many of its samples are in.
    frame: f32,
    channel: usize,
    frames: u32,
    /// The waveform as a ring, `head` its oldest sample.
    wave: [f32; WAVE],
    head: usize,
}

impl Spectrum {
    pub fn new(rate: u32, channels: u16) -> Self {
        let rate = rate as f32;
        // Kept under 0.45 of the rate, where the filters stay stable (a 22.05 kHz device).
        let high = HIGH_HZ.min(rate * 0.45);
        let step = (high / LOW_HZ).powf(1.0 / (BARS - 1) as f32);
        // Each band as wide as the step between them.
        let q = step.sqrt() / (step - 1.0);
        let bands = std::array::from_fn(|i| BandPass::new(LOW_HZ * step.powi(i as i32), q, rate));
        Self { bands, power: [0.0; BARS], shown: [0.0; BARS], channels: channels.max(1) as usize, frame: 0.0, channel: 0, frames: 0, wave: [0.0; WAVE], head: 0 }
    }

    /// One interleaved sample in; every `HOP` frames, the bars out to `out` and the
    /// waveform to `wave`.
    pub fn push(&mut self, s: f32, out: &Bars, wave: &Wave) {
        self.frame += s;
        self.channel += 1;
        if self.channel < self.channels {
            return;
        }
        let x = self.frame / self.channels as f32;
        (self.frame, self.channel) = (0.0, 0);
        // A running average over about a window: a new reading every hop, no older than one.
        const A: f32 = 1.0 / WINDOW as f32;
        for (band, p) in self.bands.iter_mut().zip(&mut self.power) {
            let y = band.run(x);
            *p += (y * y - *p) * A;
            // Silence decays it toward denormals too.
            if *p < 1e-20 {
                *p = 0.0;
            }
        }
        if self.frames.is_multiple_of(2) {
            self.wave[self.head] = x;
            self.head = (self.head + 1) % WAVE;
        }
        self.frames += 1;
        if self.frames < HOP {
            return;
        }
        self.frames = 0;
        let (new, old) = self.wave.split_at(self.head);
        for (w, out) in old.iter().chain(new).zip(&wave.0) {
            out.store(w.to_bits(), Ordering::Relaxed);
        }
        for ((p, shown), out) in self.power.iter().zip(&mut self.shown).zip(&out.0) {
            // RMS in dB, over the floor, to 0..1; a sine at full scale reads about 1.
            let db = 10.0 * (p * 2.0).max(1e-12).log10();
            let v = ((db + FLOOR_DB) / FLOOR_DB).clamp(0.0, 1.0);
            let k = if v > *shown { RISE } else { FALL };
            *shown += (v - *shown) * k;
            out.store(shown.to_bits(), Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bars_for(hz: f32) -> [f32; BARS] {
        let out = Bars::default();
        let wave = Wave::default();
        let mut s = Spectrum::new(48_000, 2);
        for n in 0..48_000 {
            let x = (2.0 * PI * hz * n as f32 / 48_000.0).sin() * 0.5;
            s.push(x, &out, &wave);
            s.push(x, &out, &wave);
        }
        out.read()
    }

    #[test]
    fn a_tone_lights_its_own_band_most() {
        for hz in [60.0, 1000.0, 8000.0] {
            let bars = bars_for(hz);
            let top = (0..BARS).max_by(|&a, &b| bars[a].total_cmp(&bars[b])).unwrap();
            let centre = LOW_HZ * (HIGH_HZ / LOW_HZ).powf(top as f32 / (BARS - 1) as f32);
            assert!((centre / hz).log2().abs() < 0.5, "{hz} Hz lit the {centre:.0} Hz band: {bars:?}");
            // Far-off bands stay well down.
            assert!(bars[0].min(bars[BARS - 1]) < bars[top] - 0.2, "{hz} Hz: {bars:?}");
        }
    }

    #[test]
    fn the_waveform_follows_the_signal() {
        let out = Bars::default();
        let wave = Wave::default();
        let mut s = Spectrum::new(48_000, 1);
        (0..WINDOW).for_each(|n| s.push(if n < WINDOW / 2 { 0.5 } else { -0.5 }, &out, &wave));
        let w = wave.read();
        assert_eq!((w[0], w[WAVE - 1]), (0.5, -0.5));
    }

    #[test]
    fn milkdrop_gets_stereo_frames_and_only_the_newest() {
        let pcm = Pcm::default();
        let mut frame = [0.0; 2];
        // Stereo: left and right as they come.
        for (s, ch) in [(0.1, 0), (0.2, 1), (0.3, 0), (0.4, 1)] {
            pcm.push(s, ch, 2, &mut frame);
        }
        let mut out = Vec::new();
        let at = pcm.read_since(0, &mut out);
        assert_eq!((at, out.as_slice()), (2, [0.1, 0.2, 0.3, 0.4].as_slice()));
        // Nothing new: nothing read.
        assert_eq!(pcm.read_since(at, &mut out), 2);
        assert!(out.is_empty());
        // Mono doubles up; 5.1 keeps its front left and right.
        pcm.push(0.5, 0, 1, &mut frame);
        for (ch, s) in [0.6, 0.7, 0.0, 0.0, 0.0, 0.0].into_iter().enumerate() {
            pcm.push(s, ch, 6, &mut frame);
        }
        pcm.read_since(at, &mut out);
        assert_eq!(out, [0.5, 0.5, 0.6, 0.7]);
        // Far behind: only the last ring's worth.
        for _ in 0..PCM_FRAMES + 10 {
            pcm.push(1.0, 0, 1, &mut frame);
        }
        let to = pcm.read_since(0, &mut out);
        assert_eq!((to, out.len()), (4 + PCM_FRAMES as u64 + 10, PCM_FRAMES * 2));
    }

    #[test]
    fn silence_is_empty_bars() {
        assert!(bars_for(0.0).iter().all(|&v| v == 0.0));
    }

    #[test]
    fn silence_after_a_sound_doesnt_ring_down_into_denormals() {
        let out = Bars::default();
        let wave = Wave::default();
        let mut s = Spectrum::new(48_000, 1);
        s.push(1.0, &out, &wave);
        (0..48_000).for_each(|_| s.push(0.0, &out, &wave));
        assert!(s.bands.iter().all(|b| [b.y1, b.y2].iter().all(|v| *v == 0.0 || v.is_normal())));
    }
}
