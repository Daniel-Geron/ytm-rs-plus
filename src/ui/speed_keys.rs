//! Speed keys, after the Video Speed Controller extension: S and D slow the song down and
//! speed it up, R goes back to 1× (and, pressed again, to the speed before), G to the
//! preferred speed (and back), and Z and X skip back and forward. The speed shows over
//! the window for a moment as it changes. A wheel over the player bar's speed button
//! moves it too.

use egui::{Align2, Event, Key, pos2, vec2};

use super::{Action, App};
use crate::audio::tempo::{MAX_SPEED, MIN_SPEED};
use crate::theme;

/// How long the speed stays over the window before it fades, and the fade (s).
const HOLD: f64 = 0.9;
const FADE: f64 = 0.35;

pub(super) struct State {
    pub on: bool,
    /// How much S and D change the speed by.
    pub step: f32,
    /// Where G goes.
    pub preferred: f32,
    /// How far Z and X skip (s).
    pub skip: f32,
    /// The speed is kept for the next launch.
    pub remember: bool,
    /// The speed shows over the window as it changes.
    pub show: bool,
    /// The speed R or G left, for pressing it again to go back to.
    back_to: Option<f32>,
    /// What shows over the window, and since when.
    flash: Option<(String, f64)>,
}

impl State {
    pub(super) fn load(get: &dyn Fn(&str) -> Option<String>) -> Self {
        let num = |k: &str, default: f32, lo: f32, hi: f32| get(k).and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).unwrap_or(default).clamp(lo, hi);
        Self {
            on: get("speed_keys").is_none_or(|v| v == "1"),
            step: num("speed_step", 0.1, 0.05, 0.5),
            preferred: num("speed_preferred", 1.5, MIN_SPEED, MAX_SPEED),
            skip: num("speed_skip", 10.0, 1.0, 60.0),
            remember: get("speed_remember").is_some_and(|v| v == "1"),
            show: get("speed_show").is_none_or(|v| v == "1"),
            back_to: None,
            flash: None,
        }
    }

    /// The speed to start at: the last one, when it's remembered.
    pub(super) fn initial_speed(&self, get: &dyn Fn(&str) -> Option<String>) -> f32 {
        if !self.remember {
            return 1.0;
        }
        get("speed_saved").and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).unwrap_or(1.0).clamp(MIN_SPEED, MAX_SPEED)
    }

    pub(super) fn save(&self, set: &mut dyn FnMut(&str, String), speed: f32) {
        let b = |v: bool| if v { "1" } else { "0" }.to_owned();
        set("speed_keys", b(self.on));
        set("speed_step", format!("{:.2}", self.step));
        set("speed_preferred", format!("{:.2}", self.preferred));
        set("speed_skip", format!("{:.0}", self.skip));
        set("speed_remember", b(self.remember));
        set("speed_show", b(self.show));
        set("speed_saved", format!("{:.2}", if self.remember { speed } else { 1.0 }));
    }
}

/// A speed on the steps the sliders use, within what playback can do.
fn snap(v: f32) -> f32 {
    ((v.clamp(MIN_SPEED, MAX_SPEED) * 100.0).round() / 100.0).clamp(MIN_SPEED, MAX_SPEED)
}

/// What R does: off 1× to it, remembering where from; at 1×, back there.
fn reset(speed: f32, back_to: &mut Option<f32>) -> f32 {
    if (speed - 1.0).abs() > 0.001 {
        *back_to = Some(speed);
        1.0
    } else {
        back_to.take().unwrap_or(1.0)
    }
}

/// What G does: to the preferred speed, remembering where from; at it, back there (or 1×).
fn preferred(speed: f32, pref: f32, back_to: &mut Option<f32>) -> f32 {
    if (speed - pref).abs() > 0.001 {
        *back_to = Some(speed);
        pref
    } else {
        back_to.take().unwrap_or(1.0)
    }
}

impl App {
    /// A new speed from a key or the wheel: speed changing turns the speed button on. Not in a
    /// jam or while a phone plays the music, where it wouldn't be heard (as in Settings).
    fn set_speed_from_key(&mut self, speed: f32, now: f64) {
        if let Some(why) = super::pages::tempo_unused(self.jam.active(), self.phone_plays()) {
            self.toast(why);
            return;
        }
        self.tempo_on = true;
        self.speed = snap(speed);
        self.flash_speed(super::pages::times(self.speed), now);
    }

    fn flash_speed(&mut self, text: String, now: f64) {
        if self.speed_keys.show {
            self.speed_keys.flash = Some((text, now));
        }
    }

    /// Nudges the speed a step up or down (the wheel over the speed button).
    pub(super) fn nudge_speed(&mut self, up: bool, now: f64) {
        let step = self.speed_keys.step;
        self.set_speed_from_key(self.current_speed() + if up { step } else { -step }, now);
    }

    /// V and Shift+V, and the wheel over the visualizer button: the next visualizer style, or
    /// the one before, its name shown for a moment.
    pub(super) fn step_visualizer(&mut self, forward: bool, now: f64) {
        // The audio thread follows on the next frame (`sync_spectrum`). The first time ever,
        // the photosensitivity warning comes first, and nothing has changed to show.
        if self.vis.step_style(forward) {
            self.speed_keys.flash = Some((self.vis.name(), now));
        }
    }

    /// B and Shift+B: MilkDrop's next preset, or the one before, its name shown for a moment.
    fn step_milkdrop(&mut self, forward: bool, now: f64) {
        if self.vis.milk_on()
            && let Some(name) = self.vis.milk.step(forward)
        {
            self.speed_keys.flash = Some((name, now));
        }
    }

    /// The keys, when nothing else has the keyboard (no text box, menu or dialog).
    pub(super) fn speed_keys(&mut self, ctx: &egui::Context, now: f64) {
        let vis: Vec<(Key, bool)> = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    Event::Key { key: key @ (Key::V | Key::B), pressed: true, repeat: false, modifiers, .. } if modifiers.is_none() || modifiers.matches_exact(egui::Modifiers::SHIFT) => Some((*key, !modifiers.shift)),
                    _ => None,
                })
                .collect()
        });
        for (key, forward) in vis {
            if key == Key::V {
                self.step_visualizer(forward, now);
            } else {
                self.step_milkdrop(forward, now);
            }
        }
        if !self.speed_keys.on {
            return;
        }
        // Holding S, D, Z or X keeps going; R and G go once per press.
        let presses: Vec<(Key, bool)> = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    Event::Key { key, pressed: true, repeat, modifiers, .. } if modifiers.is_none() => Some((*key, *repeat)),
                    _ => None,
                })
                .collect()
        });
        for (key, repeat) in presses {
            let step = self.speed_keys.step;
            match key {
                // From the speed heard: with the speed button off, that's 1×, not the one set aside.
                Key::S => self.set_speed_from_key(self.current_speed() - step, now),
                Key::D => self.set_speed_from_key(self.current_speed() + step, now),
                Key::R if !repeat => {
                    let to = reset(self.current_speed(), &mut self.speed_keys.back_to);
                    self.set_speed_from_key(to, now);
                }
                Key::G if !repeat => {
                    let to = preferred(self.current_speed(), self.speed_keys.preferred, &mut self.speed_keys.back_to);
                    self.set_speed_from_key(to, now);
                }
                // A full-screen video has Z for filling the screen (full-screen lyrics don't).
                Key::Z | Key::X if !(self.fullscreen && self.video_full && self.shown_video().is_some()) => self.skip_by(key == Key::Z, now),
                _ => {}
            }
        }
    }

    /// The speed playing now: 1× while the speed button is off.
    fn current_speed(&self) -> f32 {
        if self.tempo_on { self.speed } else { 1.0 }
    }

    /// Z and X: back or forward by Skip, within the song.
    fn skip_by(&mut self, back: bool, now: f64) {
        let played_out = self.ended && self.resume_at.is_none();
        if self.current().is_none() || played_out || self.jam.guest_without_control() {
            return;
        }
        let total = self.seek_length();
        let pos = self.seek_drag.unwrap_or(self.audio.status.position_smooth().as_secs_f32());
        let skip = self.speed_keys.skip;
        let to = if back { (pos - skip).max(0.0) } else { pos + skip };
        let to = if total > 0.0 { to.min((total - 0.5).max(0.0)) } else { to };
        self.apply(Action::Seek(to));
        self.flash_speed(format!("{}{} s", if back { "−" } else { "+" }, skip.round() as i32), now);
    }
}

/// The speed (or skip) just set, over the middle of the window, fading.
pub(super) fn overlay(app: &mut App, ctx: &egui::Context, now: f64) {
    let Some((text, at)) = &app.speed_keys.flash else { return };
    let age = now - at;
    if age > HOLD + FADE || age < 0.0 {
        app.speed_keys.flash = None;
        return;
    }
    let a = if age <= HOLD { 1.0 } else { (1.0 - (age - HOLD) / FADE) as f32 };
    let text = text.clone();
    let screen = ctx.content_rect();
    egui::Area::new(egui::Id::unique("speed-keys-flash"))
        .order(egui::Order::Tooltip)
        .interactable(false)
        .pivot(Align2::CENTER_CENTER)
        .fixed_pos(pos2(screen.center().x, screen.top() + screen.height() * 0.4))
        .show(ctx, |ui| {
            let font = theme::semibold(26.0);
            let galley = ui.painter().layout_no_wrap(text, font, theme::with_alpha(egui::Color32::WHITE, a));
            let size = galley.size() + vec2(36.0, 18.0);
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            ui.painter().rect_filled(rect, size.y / 2.0, theme::with_alpha(egui::Color32::from_rgb(16, 16, 20), 0.78 * a));
            ui.painter().galley(rect.center() - galley.size() / 2.0, galley, egui::Color32::WHITE);
        });
    ctx.request_repaint();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r_goes_to_normal_and_back() {
        let mut back = None;
        assert_eq!(reset(1.3, &mut back), 1.0);
        assert_eq!(reset(1.0, &mut back), 1.3);
        // Nothing to go back to: stays at 1×.
        assert_eq!(reset(1.0, &mut back), 1.0);
    }

    #[test]
    fn g_goes_to_the_preferred_speed_and_back() {
        let mut back = None;
        assert_eq!(preferred(1.2, 1.5, &mut back), 1.5);
        assert_eq!(preferred(1.5, 1.5, &mut back), 1.2);
        assert_eq!(preferred(1.5, 1.5, &mut back), 1.0);
    }

    #[test]
    fn speeds_stay_on_hundredths_within_range() {
        assert_eq!(snap(1.1 + 0.1), 1.2);
        assert_eq!(snap(0.1), MIN_SPEED);
        assert_eq!(snap(9.0), MAX_SPEED);
    }
}
