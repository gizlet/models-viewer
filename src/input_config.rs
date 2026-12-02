//! Gizlet desktop input mapping, version 1.
//!
//! The Gizlet Launchers for macOS and Windows let each profile choose which
//! keys and controller buttons act as each Gizlet button, and pass that file
//! to apps in `GIZLET_INPUT_CONFIG`. Without it, and on Gizlet OS, the
//! defaults below apply. [`read_raylib`] samples the keyboard and raylib's
//! gamepads; [`InputConfig::resolve`] turns that into Gizlet buttons, sticks
//! and triggers. The app decides what each Gizlet button does.
//!
//! Copied from gizlet/skill, `skills/gizlet-dev/assets/desktop-input/`,
//! whose `references/desktop-input.md` defines the rules and whose
//! `cases.json` the tests below run. Update this file from there rather than
//! changing the rules here.

use raylib_sys::{self as ffi, GamepadAxis as Axis, GamepadButton as G, KeyboardKey as K};
use serde_json::{Map, Value};
use std::sync::atomic::{AtomicU8, Ordering};

/// What keys can drive: the Gizlet buttons, then the stick directions.
pub const TARGETS: [&str; 24] = [
    "up",
    "down",
    "left",
    "right",
    "a",
    "b",
    "x",
    "y",
    "l1",
    "r1",
    "l2",
    "r2",
    "select",
    "start",
    "l3",
    "r3",
    "left_stick_up",
    "left_stick_down",
    "left_stick_left",
    "left_stick_right",
    "right_stick_up",
    "right_stick_down",
    "right_stick_left",
    "right_stick_right",
];

/// The Gizlet buttons are the first targets, in [`Mapped::buttons`] order.
pub const BUTTONS: usize = 16;
const L2: usize = 10;

/// Physical keys by their W3C `KeyboardEvent.code` name, which names a key by
/// its place on a US keyboard whatever the layout.
pub const KEYS: [(&str, K); 62] = [
    ("KeyA", K::KEY_A),
    ("KeyB", K::KEY_B),
    ("KeyC", K::KEY_C),
    ("KeyD", K::KEY_D),
    ("KeyE", K::KEY_E),
    ("KeyF", K::KEY_F),
    ("KeyG", K::KEY_G),
    ("KeyH", K::KEY_H),
    ("KeyI", K::KEY_I),
    ("KeyJ", K::KEY_J),
    ("KeyK", K::KEY_K),
    ("KeyL", K::KEY_L),
    ("KeyM", K::KEY_M),
    ("KeyN", K::KEY_N),
    ("KeyO", K::KEY_O),
    ("KeyP", K::KEY_P),
    ("KeyQ", K::KEY_Q),
    ("KeyR", K::KEY_R),
    ("KeyS", K::KEY_S),
    ("KeyT", K::KEY_T),
    ("KeyU", K::KEY_U),
    ("KeyV", K::KEY_V),
    ("KeyW", K::KEY_W),
    ("KeyX", K::KEY_X),
    ("KeyY", K::KEY_Y),
    ("KeyZ", K::KEY_Z),
    ("Digit0", K::KEY_ZERO),
    ("Digit1", K::KEY_ONE),
    ("Digit2", K::KEY_TWO),
    ("Digit3", K::KEY_THREE),
    ("Digit4", K::KEY_FOUR),
    ("Digit5", K::KEY_FIVE),
    ("Digit6", K::KEY_SIX),
    ("Digit7", K::KEY_SEVEN),
    ("Digit8", K::KEY_EIGHT),
    ("Digit9", K::KEY_NINE),
    ("ArrowUp", K::KEY_UP),
    ("ArrowDown", K::KEY_DOWN),
    ("ArrowLeft", K::KEY_LEFT),
    ("ArrowRight", K::KEY_RIGHT),
    ("Enter", K::KEY_ENTER),
    ("Space", K::KEY_SPACE),
    ("Escape", K::KEY_ESCAPE),
    ("Backspace", K::KEY_BACKSPACE),
    ("Tab", K::KEY_TAB),
    ("Minus", K::KEY_MINUS),
    ("Equal", K::KEY_EQUAL),
    ("BracketLeft", K::KEY_LEFT_BRACKET),
    ("BracketRight", K::KEY_RIGHT_BRACKET),
    ("Backslash", K::KEY_BACKSLASH),
    ("Semicolon", K::KEY_SEMICOLON),
    ("Quote", K::KEY_APOSTROPHE),
    ("Backquote", K::KEY_GRAVE),
    ("Comma", K::KEY_COMMA),
    ("Period", K::KEY_PERIOD),
    ("Slash", K::KEY_SLASH),
    ("ShiftLeft", K::KEY_LEFT_SHIFT),
    ("ShiftRight", K::KEY_RIGHT_SHIFT),
    ("ControlLeft", K::KEY_LEFT_CONTROL),
    ("ControlRight", K::KEY_RIGHT_CONTROL),
    ("AltLeft", K::KEY_LEFT_ALT),
    ("AltRight", K::KEY_RIGHT_ALT),
];

/// Controller buttons by position, named after SDL's `SDL_GAMEPAD_BUTTON_*`
/// and in its order, with raylib's names. The triggers are read from their
/// axes, so they press past half-way however the controller reports them.
pub const POSITIONS: [(&str, Option<G>); 17] = [
    ("south", Some(G::GAMEPAD_BUTTON_RIGHT_FACE_DOWN)),
    ("east", Some(G::GAMEPAD_BUTTON_RIGHT_FACE_RIGHT)),
    ("west", Some(G::GAMEPAD_BUTTON_RIGHT_FACE_LEFT)),
    ("north", Some(G::GAMEPAD_BUTTON_RIGHT_FACE_UP)),
    ("back", Some(G::GAMEPAD_BUTTON_MIDDLE_LEFT)),
    ("guide", Some(G::GAMEPAD_BUTTON_MIDDLE)),
    ("start", Some(G::GAMEPAD_BUTTON_MIDDLE_RIGHT)),
    ("left_stick", Some(G::GAMEPAD_BUTTON_LEFT_THUMB)),
    ("right_stick", Some(G::GAMEPAD_BUTTON_RIGHT_THUMB)),
    ("left_shoulder", Some(G::GAMEPAD_BUTTON_LEFT_TRIGGER_1)),
    ("right_shoulder", Some(G::GAMEPAD_BUTTON_RIGHT_TRIGGER_1)),
    ("dpad_up", Some(G::GAMEPAD_BUTTON_LEFT_FACE_UP)),
    ("dpad_down", Some(G::GAMEPAD_BUTTON_LEFT_FACE_DOWN)),
    ("dpad_left", Some(G::GAMEPAD_BUTTON_LEFT_FACE_LEFT)),
    ("dpad_right", Some(G::GAMEPAD_BUTTON_LEFT_FACE_RIGHT)),
    ("left_trigger", None),
    ("right_trigger", None),
];
const LEFT_TRIGGER: usize = 15;

const DEFAULT_KEYBOARD: [&[&str]; 24] = [
    &["ArrowUp", "KeyW"],
    &["ArrowDown", "KeyS"],
    &["ArrowLeft", "KeyA"],
    &["ArrowRight", "KeyD"],
    &["Space", "Enter", "KeyK"],
    &["Backspace", "KeyJ"],
    &["KeyI"],
    &["KeyU"],
    &["KeyQ"],
    &["KeyE"],
    &["KeyZ"],
    &["KeyC"],
    &["Tab"],
    &["Escape", "KeyP"],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[],
    &["KeyR"],
    &["KeyF"],
    &[],
    &[],
];

const DEFAULT_GAMEPAD: [&[&str]; BUTTONS] = [
    &["dpad_up"],
    &["dpad_down"],
    &["dpad_left"],
    &["dpad_right"],
    &["east"],
    &["south"],
    &["north"],
    &["west"],
    &["left_shoulder"],
    &["right_shoulder"],
    &["left_trigger"],
    &["right_trigger"],
    &["back"],
    &["start"],
    &["left_stick"],
    &["right_stick"],
];

/// The left and right sticks' default dead zones.
pub const DEFAULT_DEADZONE: [f32; 2] = [0.2, 0.18];

/// A key's index in [`KEYS`].
pub fn key_index(name: &str) -> Option<usize> {
    KEYS.iter().position(|(n, _)| *n == name)
}

/// A controller button's index in [`POSITIONS`].
pub fn position_index(name: &str) -> Option<usize> {
    POSITIONS.iter().position(|(n, _)| *n == name)
}

/// The known names among `names`, as indexes, without repeats.
fn indexes<'a>(names: impl IntoIterator<Item = &'a str>, index: fn(&str) -> Option<usize>) -> Vec<usize> {
    let mut out = Vec::new();
    for i in names.into_iter().filter_map(index) {
        if !out.contains(&i) {
            out.push(i);
        }
    }
    out
}

/// The names listed for `target` in a section, when it holds an array.
fn listed<'a>(section: &'a Map<String, Value>, target: &str) -> Option<impl Iterator<Item = &'a str>> {
    Some(section.get(target)?.as_array()?.iter().filter_map(Value::as_str))
}

#[derive(Clone, Debug, PartialEq)]
pub struct InputConfig {
    /// Indexes into [`KEYS`] for each of [`TARGETS`].
    pub keyboard: [Vec<usize>; 24],
    /// Indexes into [`POSITIONS`] for each Gizlet button.
    pub gamepad: [Vec<usize>; BUTTONS],
    /// The left and right sticks' dead zones, 0 to 0.9.
    pub deadzone: [f32; 2],
    /// `GIZLET_INPUT_CONFIG` was set: the mapping then decides which keys
    /// and buttons are A and B, so `GIZLET_SWAP_AB` does not apply.
    pub from_launcher: bool,
}

impl Default for InputConfig {
    fn default() -> InputConfig {
        InputConfig {
            keyboard: std::array::from_fn(|t| indexes(DEFAULT_KEYBOARD[t].iter().copied(), key_index)),
            gamepad: std::array::from_fn(|t| indexes(DEFAULT_GAMEPAD[t].iter().copied(), position_index)),
            deadzone: DEFAULT_DEADZONE,
            from_launcher: false,
        }
    }
}

impl InputConfig {
    /// The mapping the Launcher passed in `GIZLET_INPUT_CONFIG`, or the
    /// defaults when it passed none or the file cannot be read.
    pub fn load() -> InputConfig {
        let Some(path) = std::env::var_os("GIZLET_INPUT_CONFIG").filter(|path| !path.is_empty()) else {
            return InputConfig::default();
        };
        let mut config =
            std::fs::read_to_string(&path).ok().and_then(|text| InputConfig::parse(&text)).unwrap_or_default();
        config.from_launcher = true;
        config
    }

    /// A configuration file's mapping: the defaults with each target it
    /// lists replaced. `None` when the file is not a version 1 configuration.
    pub fn parse(text: &str) -> Option<InputConfig> {
        let root: Value = serde_json::from_str(text).ok()?;
        let root = root.as_object()?;
        if root.get("version").and_then(Value::as_u64) != Some(1) {
            return None;
        }
        let mut config = InputConfig::default();
        if let Some(keyboard) = root.get("keyboard").and_then(Value::as_object) {
            for (t, target) in TARGETS.iter().enumerate() {
                if let Some(names) = listed(keyboard, target) {
                    config.keyboard[t] = indexes(names, key_index);
                }
            }
        }
        if let Some(gamepad) = root.get("gamepad").and_then(Value::as_object) {
            for (t, target) in TARGETS[..BUTTONS].iter().enumerate() {
                if let Some(names) = listed(gamepad, target) {
                    config.gamepad[t] = indexes(names, position_index);
                }
            }
        }
        if let Some(sticks) = root.get("sticks").and_then(Value::as_object) {
            for (s, side) in ["left", "right"].into_iter().enumerate() {
                if let Some(dead) = sticks.get(side).and_then(|stick| stick.get("deadzone")).and_then(Value::as_f64) {
                    config.deadzone[s] = (dead as f32).clamp(0.0, 0.9);
                }
            }
        }
        Some(config)
    }

    /// Whether to swap A and B: `GIZLET_SWAP_AB=1`, unless the Launcher's
    /// mapping already decides them.
    pub fn swap_ab(&self) -> bool {
        !self.from_launcher && std::env::var("GIZLET_SWAP_AB").is_ok_and(|v| v == "1")
    }

    /// The Gizlet buttons, sticks and triggers for this frame's raw state.
    pub fn resolve(&self, raw: &Raw) -> Mapped {
        let held = |t: usize| self.keyboard[t].iter().any(|&k| raw.keys >> k & 1 == 1);
        let mut pad = Pad::default();
        for each in &raw.pads {
            for (merged, down) in pad.buttons.iter_mut().zip(each.buttons) {
                *merged |= down;
            }
            for (merged, value) in pad.axes.iter_mut().zip(each.axes) {
                if value.abs() > merged.abs() {
                    *merged = value;
                }
            }
        }
        let value =
            |p: usize| if p >= LEFT_TRIGGER { pad.axes[4 + p - LEFT_TRIGGER] } else { pad.buttons[p] as u8 as f32 };
        let mut mapped = Mapped::default();
        for b in 0..BUTTONS {
            let pressed = self.gamepad[b].iter().map(|&p| value(p)).fold(held(b) as u8 as f32, f32::max);
            mapped.buttons[b] = pressed >= 0.5;
            if b == L2 || b == L2 + 1 {
                mapped.triggers[b - L2] = pressed;
            }
        }
        for s in 0..2 {
            let direction = |d: usize| held(BUTTONS + 4 * s + d) as u8 as f32;
            let keys = (direction(3) - direction(2), direction(1) - direction(0));
            if keys != (0.0, 0.0) {
                mapped.raw[s] = keys;
                mapped.sticks[s] = keys;
            } else {
                mapped.raw[s] = (pad.axes[2 * s], pad.axes[2 * s + 1]);
                mapped.sticks[s] = deadzone(mapped.raw[s], self.deadzone[s]);
            }
        }
        mapped
    }
}

/// One controller's state: buttons by [`POSITIONS`] (the triggers' entries
/// unused), then its axes: left x and y and right x and y, right and down
/// positive in -1..1, then the left and right triggers in 0..1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pad {
    pub buttons: [bool; 17],
    pub axes: [f32; 6],
}

/// The physical state of a frame.
#[derive(Clone, Debug, Default)]
pub struct Raw {
    /// The keys held, one bit for each of [`KEYS`]. Clear it while the app
    /// takes text, so typing does not press buttons.
    pub keys: u64,
    pub pads: Vec<Pad>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mapped {
    /// Which Gizlet buttons are down, in [`TARGETS`] order.
    pub buttons: [bool; BUTTONS],
    /// The left and right sticks as reported, right (+x) and down (+y), or
    /// the directions of the stick keys held, which replace them.
    pub raw: [(f32, f32); 2],
    /// The sticks past their dead zones.
    pub sticks: [(f32, f32); 2],
    /// L2 and R2, 0..1.
    pub triggers: [f32; 2],
}

/// A stick past a round dead zone: zero inside it, then rising evenly to 1
/// at full deflection, in the same direction.
pub fn deadzone((x, y): (f32, f32), dead: f32) -> (f32, f32) {
    let magnitude = x.hypot(y);
    if magnitude <= dead || magnitude == 0.0 {
        return (0.0, 0.0);
    }
    let scale = ((magnitude - dead) / (1.0 - dead)).min(1.0) / magnitude;
    (x * scale, y * scale)
}

/// Which of the four gamepads' triggers have reported a value other than 0
/// since the gamepad connected, two bits a gamepad.
static TRIGGERS_SEEN: AtomicU8 = AtomicU8::new(0);

/// A raylib trigger axis as 0..1. raylib reports a trigger from -1, released,
/// to 1, and keeps one the controller does not have at 0. So a trigger reads
/// as released until it has reported anything but 0, which `seen` records;
/// after that 0 is half pulled.
fn trigger(axis: f32, seen: &mut bool) -> f32 {
    *seen |= axis != 0.0;
    if !*seen {
        return 0.0;
    }
    ((axis + 1.0) * 0.5).clamp(0.0, 1.0)
}

/// This frame's keys and up to four of raylib's gamepads. With `pads` false
/// the gamepads are left out, for example on Gizlet OS, where the handheld's
/// own devices replace raylib's view of them.
pub fn read_raylib(pads: bool) -> Raw {
    let mut raw = Raw::default();
    unsafe {
        for (k, (_, key)) in KEYS.iter().enumerate() {
            if ffi::IsKeyDown(*key as i32) {
                raw.keys |= 1 << k;
            }
        }
        if !pads {
            return raw;
        }
        let mut seen = TRIGGERS_SEEN.load(Ordering::Relaxed);
        for g in 0..4 {
            let bits = 0b11 << (2 * g);
            if !ffi::IsGamepadAvailable(g) {
                seen &= !bits;
                continue;
            }
            let mut pad = Pad::default();
            for (p, (_, button)) in POSITIONS.iter().enumerate() {
                if let Some(button) = button {
                    pad.buttons[p] = ffi::IsGamepadButtonDown(g, *button as i32);
                }
            }
            let axes = [
                Axis::GAMEPAD_AXIS_LEFT_X,
                Axis::GAMEPAD_AXIS_LEFT_Y,
                Axis::GAMEPAD_AXIS_RIGHT_X,
                Axis::GAMEPAD_AXIS_RIGHT_Y,
                Axis::GAMEPAD_AXIS_LEFT_TRIGGER,
                Axis::GAMEPAD_AXIS_RIGHT_TRIGGER,
            ];
            for (a, axis) in axes.into_iter().enumerate() {
                let v = ffi::GetGamepadAxisMovement(g, axis as i32);
                if a < 4 {
                    pad.axes[a] = v.clamp(-1.0, 1.0);
                } else {
                    let bit = 1 << (2 * g + a as i32 - 4);
                    let mut this = seen & bit != 0;
                    pad.axes[a] = trigger(v, &mut this);
                    if this {
                        seen |= bit;
                    }
                }
            }
            raw.pads.push(pad);
        }
        TRIGGERS_SEEN.store(seen, Ordering::Relaxed);
    }
    raw
}

#[cfg(test)]
mod tests {
    use super::*;

    const AXES: [&str; 6] = ["left_x", "left_y", "right_x", "right_y", "left_trigger", "right_trigger"];
    const CASES: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/desktop-input-cases.json"));

    fn pair(value: &Value) -> (f32, f32) {
        let at = |i: usize| value.get(i).and_then(Value::as_f64).unwrap_or(0.0) as f32;
        (at(0), at(1))
    }

    #[test]
    fn follows_the_shared_cases() {
        let cases: Value = serde_json::from_str(CASES).unwrap();
        for case in cases["cases"].as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            let config = match &case["config"] {
                Value::Null => InputConfig::default(),
                Value::String(text) => InputConfig::parse(text).unwrap_or_default(),
                other => InputConfig::parse(&other.to_string()).unwrap_or_default(),
            };
            let input = &case["input"];
            let mut raw = Raw::default();
            for key in input["keys"].as_array().into_iter().flatten() {
                raw.keys |= 1 << key_index(key.as_str().unwrap()).unwrap();
            }
            for each in input["pads"].as_array().into_iter().flatten() {
                let mut pad = Pad::default();
                for button in each["buttons"].as_array().into_iter().flatten() {
                    pad.buttons[position_index(button.as_str().unwrap()).unwrap()] = true;
                }
                for (a, axis) in AXES.iter().enumerate() {
                    pad.axes[a] = each["axes"][axis].as_f64().unwrap_or(0.0) as f32;
                }
                raw.pads.push(pad);
            }
            let mapped = config.resolve(&raw);
            let expect = &case["expect"];
            let mut want: Vec<&str> =
                expect["buttons"].as_array().unwrap().iter().map(|b| b.as_str().unwrap()).collect();
            let mut got: Vec<&str> = (0..BUTTONS).filter(|&b| mapped.buttons[b]).map(|b| TARGETS[b]).collect();
            want.sort_unstable();
            got.sort_unstable();
            assert_eq!(got, want, "{name}: buttons");
            let close = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4;
            for (s, side) in ["left", "right"].into_iter().enumerate() {
                let stick = pair(&expect[format!("{side}_stick")]);
                assert!(
                    close(mapped.sticks[s], stick),
                    "{name}: {side} stick {:?}, expected {stick:?}",
                    mapped.sticks[s]
                );
                if !expect[format!("{side}_raw")].is_null() {
                    let raw = pair(&expect[format!("{side}_raw")]);
                    assert!(close(mapped.raw[s], raw), "{name}: {side} raw {:?}, expected {raw:?}", mapped.raw[s]);
                }
            }
            for (t, trigger) in ["l2", "r2"].into_iter().enumerate() {
                let want = expect[trigger].as_f64().unwrap_or(0.0) as f32;
                assert!(
                    (mapped.triggers[t] - want).abs() < 1e-4,
                    "{name}: {trigger} {}, expected {want}",
                    mapped.triggers[t]
                );
            }
        }
    }

    #[test]
    fn the_launchers_default_file_is_the_default() {
        let text = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/desktop-input-default.json"));
        assert_eq!(InputConfig::parse(text), Some(InputConfig::default()));
    }

    #[test]
    fn a_missing_trigger_axis_is_released() {
        let mut missing = false;
        assert_eq!(trigger(0.0, &mut missing), 0.0);
        assert_eq!(trigger(0.0, &mut missing), 0.0);
        assert!(!missing);
        let mut raw = Raw::default();
        raw.pads.push(Pad::default());
        raw.pads[0].axes[4] = trigger(0.0, &mut missing);
        raw.pads[0].axes[5] = trigger(0.0, &mut missing);
        let mapped = InputConfig::default().resolve(&raw);
        assert_eq!(mapped.triggers, [0.0, 0.0]);
        assert!(!mapped.buttons[TARGETS.iter().position(|t| *t == "l2").unwrap()]);
        assert!(!mapped.buttons[TARGETS.iter().position(|t| *t == "r2").unwrap()]);
    }

    #[test]
    fn a_present_trigger_reads_its_midpoint() {
        let mut present = false;
        assert_eq!(trigger(-1.0, &mut present), 0.0);
        assert!(present);
        assert_eq!(trigger(0.0, &mut present), 0.5);
        assert_eq!(trigger(0.5, &mut present), 0.75);
        assert_eq!(trigger(1.0, &mut present), 1.0);
    }
}
