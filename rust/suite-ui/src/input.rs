//! What came in: one event for each run of the app's function.

use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Backspace,
    Delete,
    Insert,
    Enter,
    Tab,
    Escape,
    F(u8),
    /// The sign on a key, in lower case and without Shift. Its text comes in `Input::text`.
    Letter(char),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Mods {
    pub shift: bool,
    pub ctrl: bool,
    /// Option on a Mac.
    pub alt: bool,
    /// Command on a Mac.
    pub logo: bool,
}

impl Mods {
    /// Command on a Mac, Ctrl elsewhere.
    pub fn main(&self) -> bool {
        if cfg!(target_os = "macos") {
            self.logo
        } else {
            self.ctrl
        }
    }
}

/// The system's clipboard. Text only.
pub trait Clipboard {
    fn get(&mut self) -> Option<String>;
    fn set(&mut self, text: String);
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ime {
    /// Text being composed, and the caret in it as a byte range. Empty: none any more.
    Preedit(String, Option<(usize, usize)>),
    Commit(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cursor {
    #[default]
    Arrow,
    Text,
    Hand,
    ResizeH,
    ResizeV,
    /// From the top left to the bottom right corner, and the other way.
    ResizeNwse,
    ResizeNesw,
}

#[derive(Clone, Debug)]
pub struct Input {
    /// Logical pixels. Far outside when the mouse is not over the window.
    pub mouse: (f32, f32),
    /// The mouse moved in this event.
    pub moved: bool,
    /// The left button is held.
    pub down: bool,
    /// The left button went down or up in this event.
    pub pressed: bool,
    pub released: bool,
    pub right: bool,
    pub middle: bool,
    /// 1, 2 or 3 with `pressed`.
    pub clicks: u32,
    /// Logical pixels: above 0 shows what is further down or right.
    pub wheel: (f32, f32),
    /// Take it with `Ui::take_key` once handled.
    pub key: Option<Key>,
    pub mods: Mods,
    /// Typed text that comes with `key`, or alone.
    pub text: String,
    pub ime: Option<Ime>,
    /// What a screen reader asks for.
    pub action: Option<accesskit::ActionRequest>,
    pub now: Instant,
}

impl Default for Input {
    fn default() -> Input {
        Input {
            mouse: (-1e6, -1e6),
            moved: false,
            down: false,
            pressed: false,
            released: false,
            right: false,
            middle: false,
            clicks: 0,
            wheel: (0.0, 0.0),
            key: None,
            mods: Mods::default(),
            text: String::new(),
            ime: None,
            action: None,
            now: Instant::now(),
        }
    }
}
