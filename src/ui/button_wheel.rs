//! The wheel over the player bar's speed button (a step a notch) and over a visualizer
//! button (the next style a notch). Taken from the window's events before smooth
//! scrolling, which would spread a notch out into small moves, the way the wheel over a
//! cover sets the volume.

use egui::{Event, MouseWheelSource, MouseWheelUnit, Pos2, Rect};

use super::App;

/// A touchpad's scroll that makes one notch (points).
const NOTCH_PX: f32 = 50.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Target {
    Speed,
    Visualizer,
}

#[derive(Default)]
pub(super) struct ButtonWheel {
    /// The buttons drawn this frame, for the next frame's events.
    drawn: Vec<(Rect, Target)>,
    /// A touchpad's scroll so far, adding up to a notch, and over which button.
    pixels: f32,
    over: Option<Target>,
}

impl ButtonWheel {
    /// A button the wheel works over, as it's drawn.
    pub(super) fn button(&mut self, rect: Rect, target: Target) {
        self.drawn.push((rect, target));
    }

    /// Takes the wheel events over a button drawn last frame out of `events`, the pointer
    /// starting at `pointer`; returns each notch as its button and whether it turned up.
    fn take(&mut self, events: &mut Vec<Event>, mut pointer: Option<Pos2>) -> Vec<(Target, bool)> {
        let drawn = std::mem::take(&mut self.drawn);
        let mut notches = Vec::new();
        events.retain(|e| {
            match e {
                Event::PointerMoved(p) => pointer = Some(*p),
                Event::PointerGone => pointer = None,
                // Ctrl+wheel still zooms; momentum after a touchpad lifts isn't a turn.
                Event::MouseWheel { unit, delta, modifiers, source, .. } if !modifiers.any() => {
                    let Some(&(_, target)) = pointer.and_then(|p| drawn.iter().find(|(r, _)| r.contains(p))) else { return true };
                    if *source == MouseWheelSource::Momentum {
                        return false;
                    }
                    if self.over != Some(target) {
                        (self.over, self.pixels) = (Some(target), 0.0);
                    }
                    match unit {
                        MouseWheelUnit::Line | MouseWheelUnit::Page => {
                            if delta.y != 0.0 {
                                notches.push((target, delta.y > 0.0));
                            }
                        }
                        MouseWheelUnit::Point => {
                            self.pixels += delta.y;
                            while self.pixels.abs() >= NOTCH_PX {
                                let up = self.pixels > 0.0;
                                self.pixels -= NOTCH_PX.copysign(self.pixels);
                                notches.push((target, up));
                            }
                        }
                    }
                    return false;
                }
                _ => {}
            }
            true
        });
        notches
    }
}

impl App {
    /// Before smooth scrolling: the wheel over the speed or a visualizer button.
    pub(super) fn button_wheel_input(&mut self, ctx: &egui::Context, events: &mut Vec<Event>, now: f64) {
        let pointer = ctx.input(|i| i.pointer.latest_pos());
        let notches = self.button_wheel.take(events, pointer);
        if !notches.is_empty() {
            // Nor does a page gliding under it scroll on.
            self.wheel.stop();
            ctx.request_repaint();
        }
        for (target, up) in notches {
            match target {
                Target::Speed => self.nudge_speed(up, now),
                // Down is the next one, as down a list.
                Target::Visualizer => self.step_visualizer(!up, now),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Modifiers, TouchPhase, pos2, vec2};

    const BUTTON: Rect = Rect { min: pos2(0.0, 0.0), max: pos2(30.0, 30.0) };

    fn wheel(unit: MouseWheelUnit, y: f32, modifiers: Modifiers) -> Event {
        Event::MouseWheel { unit, delta: vec2(0.0, y), phase: TouchPhase::Move, modifiers, source: MouseWheelSource::Wheel }
    }

    #[test]
    fn a_notch_over_a_button_is_one_step_and_is_taken() {
        let mut w = ButtonWheel::default();
        w.button(BUTTON, Target::Visualizer);
        let mut events = vec![wheel(MouseWheelUnit::Line, -1.0, Modifiers::NONE)];
        assert_eq!(w.take(&mut events, Some(pos2(10.0, 10.0))), vec![(Target::Visualizer, false)]);
        assert!(events.is_empty());
    }

    #[test]
    fn elsewhere_or_with_ctrl_the_wheel_is_left_alone() {
        let mut w = ButtonWheel::default();
        w.button(BUTTON, Target::Speed);
        let mut events = vec![wheel(MouseWheelUnit::Line, 1.0, Modifiers::NONE)];
        assert!(w.take(&mut events, Some(pos2(100.0, 10.0))).is_empty());
        assert_eq!(events.len(), 1);
        w.button(BUTTON, Target::Speed);
        let mut events = vec![wheel(MouseWheelUnit::Line, 1.0, Modifiers::CTRL)];
        assert!(w.take(&mut events, Some(pos2(10.0, 10.0))).is_empty());
        assert_eq!(events.len(), 1);
    }

    #[test]
    fn a_touchpad_adds_up_to_a_notch() {
        let mut w = ButtonWheel::default();
        let mut steps = Vec::new();
        for _ in 0..6 {
            w.button(BUTTON, Target::Speed);
            let mut events = vec![wheel(MouseWheelUnit::Point, 20.0, Modifiers::NONE)];
            steps.extend(w.take(&mut events, Some(pos2(10.0, 10.0))));
        }
        assert_eq!(steps, vec![(Target::Speed, true), (Target::Speed, true)]);
    }

    #[test]
    fn the_pointer_moving_in_the_same_frame_counts() {
        let mut w = ButtonWheel::default();
        w.button(BUTTON, Target::Speed);
        let mut events = vec![Event::PointerMoved(pos2(10.0, 10.0)), wheel(MouseWheelUnit::Line, 1.0, Modifiers::NONE)];
        assert_eq!(w.take(&mut events, None), vec![(Target::Speed, true)]);
        assert_eq!(events.len(), 1);
    }
}
