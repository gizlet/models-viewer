//! The Gizlet buttons from `gizlet-device-input` plus desktop mouse drag and
//! wheel, merged into one control state each frame.
//!
//! Keys, controllers and, on Gizlet OS (`gizlet-os` feature), the handheld's
//! own evdev devices follow the player's mapping in `GIZLET_INPUT_CONFIG`, or
//! the defaults with `GIZLET_SWAP_AB`. Default keys: arrows or WASD move;
//! Space, Enter or K is A; Backspace or J is B; I is X; U is Y; Q and E are
//! L1 and R1; Z and C are L2 and R2; R and F push the right stick up and down;
//! O is Select; P is Start. Escape, Tab, F1–F12 and modifiers are reserved and
//! never bound. On the desktop, dragging with the mouse turns the model and
//! the wheel zooms.

pub use gizlet_device_input::Button;
use gizlet_device_input::{self as device, Frame, InputConfig, BUTTONS};
use raylib_sys as ffi;
use std::sync::OnceLock;

const DIRS: [Button; 4] = [Button::Up, Button::Down, Button::Left, Button::Right];
const SHOULDERS: [Button; 2] = [Button::L1, Button::R1];
/// The left stick also steers menus past this far, and never inside its dead zone.
const STEER: f32 = 0.6;

/// Menu auto-repeat: how long a button has now been held, and whether it
/// repeats this frame. It repeats only while still held, first after 0.38 s
/// and then every 0.11 s.
fn repeat(held: f32, down: bool, dt: f32) -> (f32, bool) {
    const FIRST: f32 = 0.38;
    const EVERY: f32 = 0.11;
    if !down {
        return (0.0, false);
    }
    let now = held + dt;
    let fires = held >= FIRST && ((held - FIRST) / EVERY).floor() != ((now - FIRST) / EVERY).floor();
    (now, fires)
}

/// Ramps a dead-zoned stick quadratically from zero so small pushes give
/// fine control, keeping full deflection at magnitude 1.
fn shape((x, y): (f32, f32)) -> (f32, f32) {
    let m = x.hypot(y);
    if m > 0.0 {
        let k = m.min(1.0);
        let s = k * k / m;
        (x * s, y * s)
    } else {
        (0.0, 0.0)
    }
}

/// Presses the D-pad direction the left stick is pushed past 0.6, or
/// past its dead zone when that is larger, so menus move with the stick.
fn stick_directions(buttons: &mut [bool; BUTTONS], (x, y): (f32, f32), dead: f32) {
    let edge = dead.max(STEER);
    if y < -edge {
        buttons[Button::Up as usize] = true;
    }
    if y > edge {
        buttons[Button::Down as usize] = true;
    }
    if x < -edge {
        buttons[Button::Left as usize] = true;
    }
    if x > edge {
        buttons[Button::Right as usize] = true;
    }
}

pub struct Controls {
    input: device::Input,
    cur: [bool; BUTTONS],
    prev: [bool; BUTTONS],
    /// Pressed and released again between two polls.
    taps: [bool; BUTTONS],
    /// Seconds each direction and shoulder button has been held, for auto-repeat.
    held: [f32; 6],
    repeat: [bool; 6],
    stick: (f32, f32),
    look: (f32, f32),
    triggers: (f32, f32),
    /// Mouse drag in canvas pixels and wheel steps this frame.
    pub drag: (f32, f32),
    pub wheel: f32,
    /// Buttons a scripted run holds down.
    pub scripted: Vec<Button>,
}

impl Controls {
    pub fn new() -> Controls {
        Controls::with_config(InputConfig::load())
    }

    fn with_config(config: InputConfig) -> Controls {
        Controls {
            input: device::Input::new(config),
            cur: [false; BUTTONS],
            prev: [false; BUTTONS],
            taps: [false; BUTTONS],
            held: [0.0; 6],
            repeat: [false; 6],
            stick: (0.0, 0.0),
            look: (0.0, 0.0),
            triggers: (0.0, 0.0),
            drag: (0.0, 0.0),
            wheel: 0.0,
            scripted: Vec::new(),
        }
    }

    pub fn poll(&mut self, dt: f32, time: f64, zoom: f32) {
        let frame = self.input.read(time, false);
        self.update(&frame, dt);
        unsafe {
            self.drag = if ffi::IsMouseButtonDown(ffi::MouseButton::MOUSE_BUTTON_LEFT as i32) {
                let d = ffi::GetMouseDelta();
                (d.x / zoom, d.y / zoom)
            } else {
                (0.0, 0.0)
            };
            self.wheel = ffi::GetMouseWheelMove();
        }
    }

    fn update(&mut self, frame: &Frame, dt: f32) {
        let mut buttons = frame.mapped.buttons;
        let mut triggers = (frame.mapped.triggers[0], frame.mapped.triggers[1]);
        for &b in &self.scripted {
            buttons[b as usize] = true;
            if b == Button::L2 {
                triggers.0 = 1.0;
            } else if b == Button::R2 {
                triggers.1 = 1.0;
            }
        }
        self.stick = shape(frame.mapped.sticks[0]);
        self.look = shape(frame.mapped.sticks[1]);
        self.triggers = triggers;
        stick_directions(&mut buttons, frame.mapped.raw[0], self.input.config.deadzone[0]);
        self.prev = self.cur;
        self.cur = buttons;
        self.taps = frame.presses;
        for (i, b) in DIRS.iter().chain(SHOULDERS.iter()).enumerate() {
            let prev_held = if self.taps[*b as usize] { 0.0 } else { self.held[i] };
            (self.held[i], self.repeat[i]) = repeat(prev_held, self.cur[*b as usize], dt);
        }
    }

    pub fn down(&self, b: Button) -> bool {
        self.cur[b as usize]
    }

    /// Pressed since the last poll: newly held, or tapped between two polls.
    pub fn pressed(&self, b: Button) -> bool {
        (self.cur[b as usize] && !self.prev[b as usize]) || self.taps[b as usize]
    }

    /// Pressed, or repeating while held: for moving through lists.
    pub fn nav(&self, b: Button) -> bool {
        self.pressed(b) || DIRS.iter().chain(SHOULDERS.iter()).position(|d| *d == b).is_some_and(|i| self.repeat[i])
    }

    /// Any button went down this frame.
    pub fn any_pressed(&self) -> bool {
        (0..BUTTONS).any(|i| (self.cur[i] && !self.prev[i]) || self.taps[i])
    }

    /// Something is being held or moved.
    pub fn active(&self) -> bool {
        self.cur.iter().any(|&b| b)
            || self.taps.iter().any(|&b| b)
            || self.stick != (0.0, 0.0)
            || self.look != (0.0, 0.0)
            || self.drag != (0.0, 0.0)
            || self.wheel != 0.0
    }

    /// Turning: the left stick when pushed, else the D-pad, right (+x) and down (+y).
    pub fn turn(&self) -> (f32, f32) {
        if self.stick != (0.0, 0.0) {
            return self.stick;
        }
        let axis = |neg: Button, pos: Button| self.down(pos) as i32 as f32 - self.down(neg) as i32 as f32;
        (axis(Button::Left, Button::Right), axis(Button::Up, Button::Down))
    }

    /// The right stick, right (+x) and down (+y).
    pub fn look(&self) -> (f32, f32) {
        self.look
    }

    /// Zooming in (+) or out (-): R2 and L2, analog triggers where present.
    pub fn zoom(&self) -> f32 {
        self.triggers.1 - self.triggers.0
    }
}

fn swapped() -> bool {
    static SWAPPED: OnceLock<bool> = OnceLock::new();
    *SWAPPED.get_or_init(|| {
        let has_config = std::env::var_os("GIZLET_INPUT_CONFIG").is_some_and(|path| !path.is_empty());
        !has_config && std::env::var("GIZLET_SWAP_AB").is_ok_and(|v| v == "1")
    })
}

fn label_with(b: Button, swap_ab: bool) -> &'static str {
    match (b, swap_ab) {
        (Button::A, false) | (Button::B, true) => "A",
        (Button::A, true) | (Button::B, false) => "B",
        (Button::X, _) => "X",
        (Button::Y, _) => "Y",
        (Button::L1, _) => "L",
        (Button::R1, _) => "R",
        (Button::L2, _) => "L2",
        (Button::R2, _) => "R2",
        (Button::Start, _) => "Start",
        (Button::Select, _) => "Select",
        _ => "",
    }
}

/// The label printed on the button that does `b`'s job, after the A/B swap.
pub fn label_for(b: Button) -> &'static str {
    label_with(b, swapped())
}

#[cfg(test)]
mod tests {
    use super::*;
    use gizlet_device_input::{deadzone, Pad, Raw};

    fn frame(config: &InputConfig, keys: &[&str], pad: Option<Pad>) -> Frame {
        let mut raw = Raw::default();
        for k in keys {
            raw.set_key(k);
        }
        raw.pads.extend(pad);
        Frame { mapped: config.resolve(&raw), ..Frame::default() }
    }

    #[test]
    fn profile_rebinding_drives_controls_without_default_keys_leaking() {
        let config = InputConfig::parse(
            r#"{"version":1,"keyboard":{"a":["KeyA"],"b":["KeyD"],"left":["ArrowLeft"],"right":["ArrowRight"]}}"#,
        )
        .unwrap();
        let mut controls = Controls::with_config(config.clone());
        let mut sample = |key: &str| {
            controls.update(&frame(&config, &[key], None), 1.0 / 60.0);
            (controls.pressed(Button::A), controls.pressed(Button::B), controls.turn())
        };
        assert_eq!(sample("KeyA"), (true, false, (0.0, 0.0)));
        assert_eq!(sample("KeyA"), (false, false, (0.0, 0.0)));
        assert_eq!(sample("KeyD"), (false, true, (0.0, 0.0)));
        assert_eq!(sample("Space"), (false, false, (0.0, 0.0)));
        assert_eq!(sample("ArrowLeft"), (false, false, (-1.0, 0.0)));
    }

    #[test]
    fn default_start_and_select_avoid_reserved_keys() {
        let config = InputConfig::default();
        let mut controls = Controls::with_config(config.clone());
        controls.update(&frame(&config, &["KeyP", "KeyO"], None), 1.0 / 60.0);
        assert!(controls.pressed(Button::Start) && controls.pressed(Button::Select));

        let mut controls = Controls::with_config(config.clone());
        controls.update(&frame(&config, &["Escape", "Tab", "F1", "ShiftLeft"], None), 1.0 / 60.0);
        assert!(!controls.down(Button::Start) && !controls.down(Button::Select) && !controls.active());

        // Even a config file cannot bind reserved keys; all-reserved keeps defaults.
        let parsed =
            InputConfig::parse(r#"{"version":1,"keyboard":{"start":["Escape"],"select":["Tab","AltLeft"]}}"#).unwrap();
        assert_eq!(parsed.keys_for(Button::Start as usize), ["KeyP"]);
        assert_eq!(parsed.keys_for(Button::Select as usize), ["KeyO"]);
    }

    #[test]
    fn swapping_a_and_b_swaps_controller_only_and_ignores_file_config() {
        let mut config = InputConfig::default();
        config.swap_ab(true);
        let mut controls = Controls::with_config(config.clone());
        let mut east = Pad::default();
        east.buttons[device::position_index("east").unwrap()] = true;
        controls.update(&frame(&config, &[], Some(east)), 1.0 / 60.0);
        assert!(controls.pressed(Button::B) && !controls.down(Button::A));
        assert_eq!(label_with(Button::A, true), "B");
        assert_eq!(label_with(Button::B, true), "A");

        // Keyboard keeps its default keys when GIZLET_SWAP_AB is active.
        controls.update(&frame(&config, &["KeyK"], None), 1.0 / 60.0);
        assert!(controls.pressed(Button::A) && !controls.down(Button::B));

        // A config from GIZLET_INPUT_CONFIG is left alone by swap_ab.
        let mut from_file = InputConfig::parse(r#"{"version":1}"#).unwrap();
        from_file.swap_ab(true);
        let mut controls = Controls::with_config(from_file.clone());
        controls.update(&frame(&from_file, &[], Some(east)), 1.0 / 60.0);
        assert!(controls.pressed(Button::A) && !controls.down(Button::B));
    }

    #[test]
    fn a_tap_between_polls_counts_as_pressed_and_active() {
        let config = InputConfig::default();
        let mut controls = Controls::with_config(config);
        let mut f = Frame::default();
        f.presses[Button::A as usize] = true;
        controls.update(&f, 1.0 / 60.0);
        assert!(controls.pressed(Button::A) && !controls.down(Button::A));
        assert!(controls.any_pressed() && controls.active());
    }

    #[test]
    fn sticks_ignore_drift_and_reach_full_speed() {
        assert_eq!(shape(deadzone((0.1, 0.1), 0.2)), (0.0, 0.0));
        let (x, y) = shape(deadzone((1.0, 0.0), 0.2));
        assert!((x - 1.0).abs() < 1e-6 && y == 0.0);
        let (x, _) = shape(deadzone((0.5, 0.0), 0.2));
        assert!(x > 0.0 && x < 0.5);
        // Right-stick keys R / F work directly without a dead zone.
        let config = InputConfig::default();
        let mut controls = Controls::with_config(config.clone());
        controls.update(&frame(&config, &["KeyR"], None), 1.0 / 60.0);
        assert_eq!(controls.look(), (0.0, -1.0));
    }

    #[test]
    fn triggers_and_scripted_buttons_drive_zoom() {
        let config = InputConfig::default();
        let mut controls = Controls::with_config(config.clone());
        let mut pad = Pad::default();
        pad.axes[4] = 0.25;
        pad.axes[5] = 0.75;
        controls.update(&frame(&config, &[], Some(pad)), 1.0 / 60.0);
        assert!((controls.zoom() - 0.5).abs() < 1e-6);

        controls.scripted = vec![Button::R2];
        controls.update(&Frame::default(), 1.0 / 60.0);
        assert!((controls.zoom() - 1.0).abs() < 1e-6);
    }

    fn directions(x: f32, y: f32, dead: f32) -> [bool; 4] {
        let mut buttons = [false; BUTTONS];
        stick_directions(&mut buttons, (x, y), dead);
        [Button::Up, Button::Down, Button::Left, Button::Right].map(|b| buttons[b as usize])
    }

    #[test]
    fn menu_directions_respect_the_stick_dead_zone() {
        assert_eq!(directions(0.7, 0.0, 0.2), [false, false, false, true]);
        assert_eq!(directions(-0.5, -0.65, 0.2), [true, false, false, false]);
        assert_eq!(directions(0.7, 0.0, 0.8), [false; 4]);
        assert_eq!(directions(0.0, 0.85, 0.8), [false, true, false, false]);
    }

    /// Counts repeats over `frames` held frames, then one released frame.
    fn run(frames: usize) -> (usize, bool) {
        let (mut held, mut n) = (0.0, 0);
        for _ in 0..frames {
            let (h, fires) = repeat(held, true, 1.0 / 60.0);
            held = h;
            n += fires as usize;
        }
        (n, repeat(held, false, 1.0 / 60.0).1)
    }

    #[test]
    fn repeats_while_held_only() {
        assert_eq!(run(20).0, 0, "no repeat before 0.38 s");
        let (n, on_release) = run(60);
        assert!((5..=6).contains(&n), "about one repeat per 0.11 s after 0.38 s, got {n}");
        assert!(!on_release, "releasing a held direction must not step the list");
    }
}
