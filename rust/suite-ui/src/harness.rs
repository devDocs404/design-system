//! Runs an app's function without a window, for tests on every system: find a
//! widget by what a screen reader would say, click it, type.

use crate::canvas::Pixels;
use crate::input::{Clipboard, Ime, Input, Key, Mods};
use crate::text::Fonts;
use crate::ui::{Id, Memory, Output, Ui};
use accesskit::{Node, Role};
use std::time::Instant;
use suite_theme::Theme;

#[derive(Default)]
pub struct Clip(pub Option<String>);

impl Clipboard for Clip {
    fn get(&mut self) -> Option<String> {
        self.0.clone()
    }
    fn set(&mut self, text: String) {
        self.0 = Some(text);
    }
}

pub struct Harness<A> {
    pub app: A,
    run: fn(&mut A, &mut Ui),
    pub mem: Memory,
    pub fonts: Fonts,
    pub theme: Theme,
    pub clip: Clip,
    pub size: (u32, u32),
    pub scale: f32,
    pub px: Vec<u32>,
    pub out: Output,
    pub now: Instant,
}

impl<A> Harness<A> {
    /// Runs once.
    pub fn new(app: A, fonts: Fonts, theme: Theme, size: (u32, u32), run: fn(&mut A, &mut Ui)) -> Harness<A> {
        let mut h = Harness { app, run, mem: Memory::default(), fonts, theme, clip: Clip::default(), size, scale: 1.0, px: Vec::new(), out: Output::default(), now: Instant::now() };
        h.idle();
        h
    }

    /// One event, then runs until nothing asks for another one.
    pub fn send(&mut self, mut input: Input) {
        self.px.resize((self.size.0 * self.size.1) as usize, 0);
        input.now = self.now;
        for _ in 0..8 {
            let mut cv = Pixels::new(&mut self.px, self.size.0 as usize);
            let mut ui = Ui::new(&mut cv, self.size, self.scale, &self.fonts, &self.theme, &mut input, &mut self.clip, &mut self.mem);
            (self.run)(&mut self.app, &mut ui);
            self.out = ui.finish();
            if !self.out.again {
                return;
            }
            input = Input { mouse: input.mouse, down: input.down, mods: input.mods, now: self.now, ..Input::default() };
        }
        panic!("the app asks for another run every time");
    }

    pub fn idle(&mut self) {
        self.send(Input::default());
    }

    pub fn key(&mut self, key: Key, mods: Mods) {
        self.send(Input { key: Some(key), mods, ..Input::default() });
    }

    /// `Ctrl` with a letter, or Command on a Mac.
    pub fn main_key(&mut self, c: char) {
        let mac = cfg!(target_os = "macos");
        self.key(Key::Letter(c), Mods { ctrl: !mac, logo: mac, ..Mods::default() });
    }

    pub fn type_text(&mut self, text: &str) {
        for c in text.chars() {
            self.send(Input { key: Some(Key::Letter(c.to_ascii_lowercase())), text: c.into(), ..Input::default() });
        }
    }

    pub fn ime(&mut self, ime: Ime) {
        self.send(Input { ime: Some(ime), ..Input::default() });
    }

    pub fn mouse_down(&mut self, at: (f32, f32), clicks: u32) {
        self.send(Input { mouse: at, pressed: true, down: true, clicks, ..Input::default() });
    }
    pub fn mouse_move(&mut self, at: (f32, f32), down: bool) {
        self.send(Input { mouse: at, moved: true, down, ..Input::default() });
    }
    pub fn mouse_up(&mut self, at: (f32, f32)) {
        self.send(Input { mouse: at, released: true, ..Input::default() });
    }
    pub fn click_at(&mut self, at: (f32, f32)) {
        self.mouse_down(at, 1);
        self.mouse_up(at);
    }

    /// The node with this label (or value), the last one if there are more: that one is on top.
    pub fn find(&self, label: &str) -> Option<&(Id, Node)> {
        self.out.tree.iter().rev().find(|n| n.1.label() == Some(label) || n.1.value() == Some(label))
    }

    pub fn has(&self, label: &str) -> bool {
        self.find(label).is_some()
    }

    pub fn labels(&self, role: Role) -> Vec<String> {
        self.out.tree.iter().filter(|n| n.1.role() == role).filter_map(|n| n.1.label().map(str::to_string)).collect()
    }

    /// The middle of a widget, in logical pixels.
    pub fn place(&self, label: &str) -> (f32, f32) {
        let all = || self.out.tree.iter().filter_map(|n| n.1.label()).collect::<Vec<_>>();
        let n = self.find(label).unwrap_or_else(|| panic!("no \"{label}\" in {:?}", all()));
        let b = n.1.bounds().expect("bounds");
        (((b.x0 + b.x1) / 2.0) as f32 / self.scale, ((b.y0 + b.y1) / 2.0) as f32 / self.scale)
    }

    pub fn click(&mut self, label: &str) {
        let at = self.place(label);
        self.click_at(at);
    }
}
