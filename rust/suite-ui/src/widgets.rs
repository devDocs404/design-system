//! The widgets. All sizes are logical pixels.

use crate::canvas::Rect;
use crate::icon::Icon;
use crate::input::{Cursor, Ime, Key, Mods};
use crate::text::{Face, Style};
use crate::ui::{Field, Id, Response, Ui};
use accesskit::{Action, Role, Toggled};
use suite_theme::ink_tab;
use suite_tokens::{space, text_size};
use unicode_segmentation::UnicodeSegmentation;

pub const BODY: Style = Style::new(Face::Sans, text_size::SM);
pub const SMALL: Style = Style::new(Face::Sans, text_size::XS);
pub const TITLE: Style = Style::new(Face::Sans, text_size::LG).weight(600);
const BAR: f32 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// The one main action.
    Primary,
    Normal,
    /// No border until the mouse is over it.
    Quiet,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MenuItem {
    pub label: String,
    pub keys: String,
    pub checked: Option<bool>,
    pub disabled: bool,
    /// A line above it.
    pub separate: bool,
}

impl MenuItem {
    pub fn new(label: impl Into<String>, keys: impl Into<String>) -> MenuItem {
        MenuItem { label: label.into(), keys: keys.into(), ..MenuItem::default() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuEvent {
    Pick(usize),
    Close,
    /// Left or Right: the menu bar opens the menu beside it.
    Beside(i32),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tab {
    pub title: String,
    pub hint: String,
    pub modified: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabEvent {
    Select(usize),
    Close(usize),
    New,
    /// Dragged from one place to another.
    Move(usize, usize),
    /// Right click.
    Menu(usize),
}

/// A row of a `list`.
#[derive(Clone, Debug, Default)]
pub struct ListRow {
    pub icon: Option<Icon>,
    pub label: String,
    /// Quiet text on the right.
    pub note: String,
    /// Steps from the left.
    pub depth: u32,
    /// Folders: open or closed.
    pub open: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListEvent {
    /// Click, or the arrow keys while the list has the focus.
    Select(usize),
    /// Double-click or Enter.
    Open(usize),
    Menu(usize),
}

impl Ui<'_> {
    fn focus_ring(&mut self, r: Rect, focused: bool) {
        if focused && self.mem.by_key {
            let c = self.theme.colors.accent;
            self.frame(r.inset(-2.0, -2.0), self.radius() + 2.0, c);
        }
    }

    pub fn label(&mut self, r: Rect, text: &str, style: Style, color: u32) {
        self.text(r, text, style, color, 0.0);
        let id = self.id(("label", text, r.x as i32, r.y as i32));
        self.node(id, Role::Label, text, r, |n| n.set_value(text));
    }

    /// Text that wraps. Returns its height.
    pub fn paragraph(&mut self, r: Rect, text: &str, style: Style, color: u32) -> f32 {
        let mut y = r.y;
        for part in text.split('\n') {
            let p = self.shape(part, style, Some(r.w));
            self.para(&p, r.x, y, color);
            y += p.size().1 / self.scale;
        }
        let id = self.id(("text", text));
        self.node(id, Role::Label, text, Rect { h: y - r.y, ..r }, |n| n.set_value(text));
        y - r.y
    }

    pub fn button(&mut self, r: Rect, label: &str, look: Look) -> bool {
        let id = self.id(("button", label));
        let a = self.interact(id, r, true);
        let c = self.theme.colors;
        let rad = self.radius();
        let (bg, fg) = match look {
            Look::Primary => (Some(c.accent), c.on_accent),
            _ if a.held => (Some(c.surface_3), c.text),
            _ if a.hovered => (Some(c.surface_2), c.text),
            Look::Normal => (Some(c.surface), c.text),
            Look::Quiet => (None, c.text_2),
        };
        if let Some(bg) = bg {
            self.fill(r, rad, bg);
        }
        if look == Look::Normal || (look == Look::Primary && a.hovered) {
            self.frame(r, rad, if look == Look::Primary { c.text } else { c.border_strong });
        }
        self.focus_ring(r, a.focused);
        self.text(r.inset(space::S8, 0.0), label, BODY.weight(500), fg, 0.5);
        self.node(id, Role::Button, label, r, |n| n.add_action(Action::Click));
        a.clicked
    }

    /// `label` is for screen readers. `on` marks a button that is switched on.
    pub fn icon_button(&mut self, r: Rect, icon: Icon, label: &str, on: bool) -> bool {
        let id = self.id(("icon", label));
        let a = self.interact(id, r, true);
        let c = self.theme.colors;
        if a.held || a.hovered || on {
            let bg = if a.held { c.surface_3 } else { c.surface_2 };
            self.fill(r, self.radius(), bg);
        }
        self.focus_ring(r, a.focused);
        self.icon(r, icon, 16.0, if on { c.accent_text } else if a.hovered { c.text } else { c.text_2 });
        self.node(id, Role::Button, label, r, |n| {
            n.add_action(Action::Click);
            if on {
                n.set_toggled(Toggled::True);
            }
        });
        a.clicked
    }

    /// A switch with its label on the left of `r`. True when it was changed.
    pub fn switch(&mut self, r: Rect, label: &str, on: &mut bool) -> bool {
        let id = self.id(("switch", label));
        let a = self.interact(id, r, true);
        if a.clicked {
            *on = !*on;
        }
        let c = self.theme.colors;
        let s = Rect::new(r.right() - 36.0, r.y + (r.h - 20.0) / 2.0, 36.0, 20.0);
        self.text(Rect { w: r.w - 44.0, ..r }, label, BODY, c.text, 0.0);
        self.fill(s, 10.0, if *on { c.accent } else { c.surface_3 });
        if !*on {
            self.frame(s, 10.0, c.border_strong);
        }
        let x = if *on { s.right() - 17.0 } else { s.x + 3.0 };
        self.fill(Rect::new(x, s.y + 3.0, 14.0, 14.0), 7.0, if *on { c.on_accent } else { c.text_2 });
        self.focus_ring(s, a.focused);
        let state = if *on { Toggled::True } else { Toggled::False };
        self.node(id, Role::Switch, label, r, |n| {
            n.add_action(Action::Click);
            n.set_toggled(state);
        });
        a.clicked
    }

    /// Shows the choice made; a click asks the app to open a menu at `r`.
    pub fn select(&mut self, r: Rect, label: &str, value: &str) -> bool {
        let id = self.id(("select", label));
        let a = self.interact(id, r, true);
        let c = self.theme.colors;
        self.fill(r, self.radius(), if a.hovered { c.surface_2 } else { c.surface });
        self.frame(r, self.radius(), c.border_strong);
        self.focus_ring(r, a.focused);
        self.text(Rect::new(r.x + space::S8, r.y, r.w - 32.0, r.h), value, BODY, c.text, 0.0);
        self.icon(Rect::new(r.right() - 24.0, r.y, 20.0, r.h), Icon::Down, 12.0, c.text_2);
        self.node(id, Role::ComboBox, label, r, |n| {
            n.add_action(Action::Click);
            n.set_value(value);
        });
        a.clicked
    }

    /// Places of a panel in the middle of the window, over a dimmed window. Escape is the app's.
    pub fn dialog(&mut self, title: &str, w: f32, h: f32) -> Rect {
        let c = self.theme.colors;
        let all = Rect::new(0.0, 0.0, self.size.0, self.size.1);
        self.canvas.shade(all.scaled(self.scale), 0, 110);
        let r = all.center(w.min(self.size.0 - 16.0), h.min(self.size.1 - 16.0));
        self.panel(r);
        let mut inner = r.inset(space::S24, space::S20);
        self.begin(("dialog", title), Role::Dialog, title, r);
        let t = inner.take_top(28.0);
        self.text(t, title, TITLE, c.text, 0.0);
        inner.take_top(space::S8);
        inner
    }

    /// The box of menus, dialogs and the palette.
    pub fn panel(&mut self, r: Rect) {
        let c = self.theme.colors;
        let rad = self.theme.radius as f32;
        // A soft edge below, so it stands off the text.
        for i in 1..=4 {
            let i = i as f32;
            self.canvas.shade(Rect::new(r.x + 4.0 - i, r.y + 4.0, r.w - 8.0 + i * 2.0, r.h - 4.0 + i * 2.0).scaled(self.scale), 0, 14);
        }
        self.fill(r, rad, c.surface);
        self.frame(r, rad, c.border_strong);
    }

    // ------------------------------------------------------------ text field

    /// One line of text. True when it changed. Enter, Escape, Up and Down are left to the app.
    pub fn text_field(&mut self, r: Rect, label: &str, hint: &str, text: &mut String) -> bool {
        self.field(r, label, hint, text, false)
    }

    /// A text field that shows dots, also to screen readers, and copies nothing.
    pub fn password_field(&mut self, r: Rect, label: &str, text: &mut String) -> bool {
        self.field(r, label, "", text, true)
    }

    fn field(&mut self, r: Rect, label: &str, hint: &str, text: &mut String, secret: bool) -> bool {
        let id = self.field_id(label);
        let mut a = self.interact_field(id, r);
        let before = text.clone();
        let len = text.encode_utf16().count();
        let mut f = self.mem.fields.get(&id).copied().unwrap_or(Field { anchor: 0, caret: len, scroll: 0.0 });
        f.anchor = f.anchor.min(len);
        f.caret = f.caret.min(len);
        let inner = r.inset(space::S8, 0.0);
        if a.focused {
            if secret && self.input.mods.main() && matches!(self.input.key, Some(Key::Letter('c' | 'x'))) {
                self.input.key = None;
            }
            self.field_keys(text, &mut f);
            let asked = self.input.action.take_if(|q| q.target_node == id && q.action == Action::SetValue);
            if let Some(accesskit::ActionData::Value(v)) = asked.and_then(|q| q.data) {
                *text = v.into();
                f.caret = text.encode_utf16().count();
                f.anchor = f.caret;
            }
        }
        // What shows: with the text of an input method in it.
        let pre: Vec<u16> = if a.focused { self.mem.preedit.encode_utf16().collect() } else { Vec::new() };
        let mut shown: Vec<u16> = text.encode_utf16().collect();
        let at = f.caret.min(shown.len());
        shown.splice(at..at, pre.iter().copied());
        let shown = if secret { "\u{2022}".repeat(shown.len()) } else { String::from_utf16_lossy(&shown) };
        let p = self.shape(&shown, BODY, None);
        let sc = self.scale;
        if a.hovered {
            self.out.cursor = Cursor::Text;
        }
        if a.held || (self.input.pressed && a.hovered) {
            let (pos, _) = p.hit(0, (self.input.mouse.0 - inner.x + f.scroll) * sc);
            f.caret = pos;
            if self.input.pressed && !self.input.mods.shift {
                f.anchor = pos;
            }
            if a.double {
                let (s, e) = word_at(text, pos);
                (f.anchor, f.caret) = (s, e);
                self.mem.active = None;
                a.held = false;
            }
        }
        let caret_x = p.x_of(0, f.caret + pre.len()) / sc;
        f.scroll = f.scroll.clamp((caret_x - inner.w + 2.0).max(0.0), caret_x.max(0.0));
        let c = self.theme.colors;
        let rad = self.radius();
        self.fill(r, rad, c.editor_bg);
        self.frame(r, rad, if a.focused { c.accent } else { c.border_strong });
        self.clip(inner.inset(-2.0, 0.0));
        let x = inner.x - f.scroll;
        let y = r.y + (r.h - 20.0) / 2.0;
        if text.is_empty() && pre.is_empty() {
            self.text(inner, hint, BODY, c.text_3, 0.0);
        } else {
            let (s, e) = (f.anchor.min(f.caret), f.anchor.max(f.caret));
            if a.focused && s != e {
                let (x0, x1) = (p.x_of(0, s) / sc, p.x_of(0, e) / sc);
                self.fill(Rect::new(x + x0.min(x1), y, (x1 - x0).abs(), 20.0), 0.0, c.selection);
            }
            self.para(&p, x, r.y + (r.h - p.size().1 / sc) / 2.0, c.text);
            if !pre.is_empty() {
                let x0 = p.x_of(0, f.caret) / sc;
                self.fill(Rect::new(x + x0, y + 18.0, caret_x - x0, 1.0), 0.0, c.text);
            }
        }
        if a.focused {
            let caret = Rect::new(x + caret_x, y + 1.0, 1.5, 18.0);
            self.fill(caret, 0.0, c.accent);
            self.ime_at(caret);
        }
        self.unclip();
        self.mem.fields.insert(id, f);
        let value = if secret { "\u{2022}".repeat(text.encode_utf16().count()) } else { text.clone() };
        self.node(id, if secret { Role::PasswordInput } else { Role::TextInput }, label, r, |n| {
            n.set_value(value);
            n.set_placeholder(hint);
            n.add_action(Action::Focus);
            n.add_action(Action::SetValue);
        });
        let changed = *text != before;
        self.out.again |= changed;
        changed
    }

    /// The id of `text_field(label)` in the open group, to give it the focus.
    pub fn field_id(&self, label: &str) -> Id {
        self.id(("field", label))
    }

    /// Gives a field the focus and selects all of its text.
    pub fn focus_field(&mut self, label: &str) {
        let id = self.field_id(label);
        self.mem.fields.insert(id, Field { anchor: 0, caret: usize::MAX, scroll: 0.0 });
        self.set_focus(Some(id));
    }

    // Space and Enter are not clicks here.
    fn interact_field(&mut self, id: Id, r: Rect) -> Response {
        let key = self.input.key.take();
        let text = std::mem::take(&mut self.input.text);
        let a = self.interact(id, r, true);
        self.input.key = key;
        self.input.text = text;
        a
    }

    fn field_keys(&mut self, text: &mut String, f: &mut Field) {
        let mut u: Vec<u16> = text.encode_utf16().collect();
        match self.take_ime() {
            Some(Ime::Preedit(s, _)) => {
                self.mem.preedit = s;
                self.out.again = true;
            }
            Some(Ime::Commit(s)) => {
                self.mem.preedit.clear();
                put(&mut u, f, &s);
            }
            None => {}
        }
        let m = self.input.mods;
        let mac = cfg!(target_os = "macos");
        let word = if mac { m.alt } else { m.ctrl };
        let s = String::from_utf16_lossy(&u);
        let mut stops: Vec<usize> = vec![0];
        for g in s.graphemes(true) {
            stops.push(stops[stops.len() - 1] + g.encode_utf16().count());
        }
        let prev = |p: usize| if word { word_edge(&s, p, false) } else { stops.iter().rev().find(|&&x| x < p).copied().unwrap_or(0) };
        let next = |p: usize| if word { word_edge(&s, p, true) } else { stops.iter().find(|&&x| x > p).copied().unwrap_or(p) };
        let sel = (f.anchor.min(f.caret), f.anchor.max(f.caret));
        let mut used = true;
        let go = |f: &mut Field, to: usize| {
            f.caret = to;
            if !m.shift {
                f.anchor = to;
            }
        };
        match self.input.key {
            Some(Key::Left) if sel.0 != sel.1 && !m.shift => go(f, sel.0),
            Some(Key::Right) if sel.0 != sel.1 && !m.shift => go(f, sel.1),
            Some(Key::Left) if mac && m.logo => go(f, 0),
            Some(Key::Right) if mac && m.logo => go(f, u.len()),
            Some(Key::Left) => go(f, prev(f.caret)),
            Some(Key::Right) => go(f, next(f.caret)),
            Some(Key::Home) => go(f, 0),
            Some(Key::End) => go(f, u.len()),
            Some(Key::Backspace) => {
                if sel.0 == sel.1 {
                    f.anchor = prev(f.caret);
                }
                put(&mut u, f, "");
            }
            Some(Key::Delete) => {
                if sel.0 == sel.1 {
                    f.anchor = next(f.caret);
                }
                put(&mut u, f, "");
            }
            Some(Key::Letter(c @ ('a' | 'c' | 'x' | 'v'))) if m.main() && !m.shift && !(m.ctrl && m.alt) => match c {
                'a' => (f.anchor, f.caret) = (0, u.len()),
                'v' => {
                    if let Some(t) = self.clip.get() {
                        put(&mut u, f, t.lines().next().unwrap_or(""));
                    }
                }
                _ if sel.0 != sel.1 => {
                    self.clip.set(String::from_utf16_lossy(&u[sel.0..sel.1]));
                    if c == 'x' {
                        put(&mut u, f, "");
                    }
                }
                _ => {}
            },
            _ => {
                let typed: String = self.input.text.chars().filter(|c| !c.is_control()).collect();
                used = !typed.is_empty();
                if used {
                    put(&mut u, f, &typed);
                }
            }
        }
        if used {
            self.input.key = None;
            self.input.text.clear();
        }
        *text = String::from_utf16_lossy(&u);
    }

    // ------------------------------------------------------------ scrolling and lists

    /// A scroll bar at the right of `r` for content `total` high. Returns how far it is scrolled.
    pub fn scroll(&mut self, id: Id, r: Rect, total: f32) -> f32 {
        let max = (total - r.h).max(0.0);
        let mut at = self.mem.scroll.get(&id).copied().unwrap_or(0.0) + self.take_wheel(r).1;
        if max > 0.0 {
            let track = Rect::new(r.right() - BAR, r.y, BAR, r.h);
            let len = (r.h * r.h / total).max(24.0).min(r.h);
            let room = (r.h - len).max(1.0);
            let bar = Id::from(id.0 ^ 0x5C);
            let a = self.interact(bar, track, false);
            let y = r.y + at.clamp(0.0, max) / max * room;
            if self.input.pressed && a.held {
                let on = self.input.mouse.1 >= y && self.input.mouse.1 < y + len;
                self.mem.grab = if on { self.input.mouse.1 - y } else { len / 2.0 };
            }
            if a.held {
                at = (self.input.mouse.1 - self.mem.grab - r.y) / room * max;
            }
            at = at.clamp(0.0, max);
            let c = self.theme.colors;
            let y = r.y + at / max * room;
            self.fill(Rect::new(track.x + 2.0, y, BAR - 4.0, len), 3.0, if a.held || a.hovered { c.text_3 } else { c.border_strong });
        }
        let at = at.clamp(0.0, max);
        self.mem.scroll.insert(id, at);
        at
    }

    /// Scrolls `id` so that `y..y + h` of its content shows in a view `view` high.
    pub fn scroll_to(&mut self, id: Id, y: f32, h: f32, view: f32) {
        let at = self.mem.scroll.entry(id).or_default();
        *at = at.min(y).max(y + h - view).max(0.0);
    }

    /// Rows of the same height; `row` is asked only for those that show.
    /// `keys`: Up, Down, Home, End and Enter work even without the focus (the palette).
    pub fn list(&mut self, r: Rect, label: &str, count: usize, selected: Option<usize>, keys: bool, mut row: impl FnMut(usize) -> ListRow) -> Option<ListEvent> {
        let row_h = self.mem.row_height();
        let id = self.begin(("list", label), Role::ListBox, label, r);
        let mut event = None;
        // The list itself takes the focus, not each row.
        let key = self.input.key.take();
        let a = self.interact(id, r, !keys);
        self.input.key = key;
        if (a.focused || keys) && self.enabled && count > 0 && self.input.mods == Mods::default() {
            let at = selected.unwrap_or(0).min(count - 1);
            let page = ((r.h / row_h) as usize).max(1);
            let to = match self.input.key {
                Some(Key::Up) => Some(at.saturating_sub(1)),
                Some(Key::Down) => Some(if selected.is_none() { 0 } else { (at + 1).min(count - 1) }),
                Some(Key::PageUp) => Some(at.saturating_sub(page)),
                Some(Key::PageDown) => Some((at + page).min(count - 1)),
                Some(Key::Home) if !keys => Some(0),
                Some(Key::End) if !keys => Some(count - 1),
                _ => None,
            };
            if let Some(to) = to {
                event = Some(ListEvent::Select(to));
                self.scroll_to(id, to as f32 * row_h, row_h, r.h);
            } else if self.input.key == Some(Key::Enter) && selected.is_some() {
                event = Some(ListEvent::Open(at));
            }
            if event.is_some() {
                self.input.key = None;
                self.input.text.clear();
            }
        }
        let off = self.scroll(id, r, count as f32 * row_h);
        let bar = if count as f32 * row_h > r.h { BAR } else { 0.0 };
        self.clip(r);
        let c = self.theme.colors;
        let first = (off / row_h) as usize;
        let last = (((off + r.h) / row_h).ceil() as usize).min(count);
        for i in first..last {
            let b = Rect::new(r.x, r.y + i as f32 * row_h - off, r.w - bar, row_h);
            let item = row(i);
            let on = selected == Some(i);
            let rid = self.id(i);
            let a = self.interact(rid, b, false);
            if a.right {
                event = Some(ListEvent::Menu(i));
            } else if a.double {
                event = Some(ListEvent::Open(i));
            } else if a.clicked {
                event = event.or(Some(ListEvent::Select(i)));
            }
            if on || a.hovered {
                self.fill(b, 0.0, if on { c.selection } else { c.surface_2 });
            }
            if on {
                self.fill(Rect::new(b.x, b.y + ink_tab::INSET, ink_tab::THICKNESS, row_h - ink_tab::INSET * 2.0), ink_tab::RADIUS, c.accent);
            }
            let mut x = b.x + space::S12 + item.depth as f32 * space::S12;
            if let Some(open) = item.open {
                self.icon(Rect::new(x - 2.0, b.y, 12.0, row_h), if open { Icon::Down } else { Icon::Right }, 10.0, c.text_3);
            }
            if item.open.is_some() || item.depth > 0 {
                x += space::S12;
            }
            if let Some(ic) = item.icon {
                self.icon(Rect::new(x, b.y, 16.0, row_h), ic, 14.0, c.text_2);
                x += 22.0;
            }
            let mut right = b.right() - space::S8;
            if !item.note.is_empty() {
                let w = self.measure(&item.note, SMALL, None).0.min(b.w / 2.0);
                right -= w;
                self.text(Rect::new(right, b.y, w, row_h), &item.note, SMALL, c.text_3, 1.0);
                right -= space::S8;
            }
            self.text(Rect::new(x, b.y, right - x, row_h), &item.label, BODY, if on { c.text } else { c.text_2 }, 0.0);
            self.node(rid, Role::ListBoxOption, &item.label, b.and(r), |n| {
                n.set_selected(on);
                n.set_position_in_set(i);
                n.set_size_of_set(count);
                n.add_action(Action::Click);
                if let Some(o) = item.open {
                    n.set_expanded(o);
                }
            });
        }
        self.unclip();
        self.end();
        self.out.again |= event.is_some();
        event
    }

    // ------------------------------------------------------------ menus

    /// A menu that opens at the corner `at` and stays in the window. Draw it last,
    /// with the rest not `enabled`. `selected` is the row the arrow keys are on.
    pub fn menu(&mut self, label: &str, at: (f32, f32), items: &[MenuItem], selected: &mut Option<usize>) -> Option<MenuEvent> {
        let row_h = self.mem.row_height();
        const GAP: f32 = 9.0;
        let mut w: f32 = 180.0;
        for i in items {
            let keys = if i.keys.is_empty() { 0.0 } else { self.measure(&i.keys, SMALL, None).0 + space::S24 };
            w = w.max(self.measure(&i.label, BODY, None).0 + keys + 28.0 + space::S16 + 8.0);
        }
        let total = items.iter().map(|i| row_h + if i.separate { GAP } else { 0.0 }).sum::<f32>();
        let h = (total + 8.0).min(self.size.1 - 8.0);
        let r = Rect::new(at.0.min(self.size.0 - w - 4.0).max(4.0), at.1.min(self.size.1 - h - 4.0).max(4.0), w, h);
        let mut event = None;
        let step = |from: Option<usize>, by: i32| {
            let n = items.len() as i32;
            let mut i = from.map_or(if by > 0 { -1 } else { n }, |f| f as i32);
            for _ in 0..n {
                i = (i + by).rem_euclid(n);
                if !items[i as usize].disabled {
                    return Some(i as usize);
                }
            }
            None
        };
        if self.enabled {
            let mut used = true;
            match self.input.key {
                Some(Key::Down) => *selected = step(*selected, 1),
                Some(Key::Up) => *selected = step(*selected, -1),
                Some(Key::Home) => *selected = step(None, 1),
                Some(Key::End) => *selected = step(None, -1),
                Some(Key::Left) => event = Some(MenuEvent::Beside(-1)),
                Some(Key::Right) => event = Some(MenuEvent::Beside(1)),
                Some(Key::Escape) => event = Some(MenuEvent::Close),
                Some(Key::Enter) => event = selected.filter(|&i| !items[i].disabled).map(MenuEvent::Pick),
                Some(Key::Letter(c)) if self.input.mods == Mods::default() => {
                    // A letter goes to the next item that starts with it.
                    let n = items.len();
                    let from = selected.map_or(0, |s| s + 1);
                    let hit = (0..n).map(|i| (from + i) % n).find(|&i| !items[i].disabled && items[i].label.to_lowercase().starts_with(c));
                    *selected = hit.or(*selected);
                }
                _ => used = false,
            }
            if used {
                self.input.key = None;
                self.input.text.clear();
                self.out.again = true;
            }
            if (self.input.pressed || self.input.right) && !r.contains(self.input.mouse) {
                event = Some(MenuEvent::Close);
            }
        }
        self.panel(r);
        let id = self.begin(("menu", label), Role::Menu, label, r);
        let c = self.theme.colors;
        let view = r.inset(4.0, 4.0);
        let off = self.scroll(id, view, total);
        self.clip(view);
        let mut y = view.y - off;
        for (i, item) in items.iter().enumerate() {
            if item.separate {
                self.fill(Rect::new(view.x + space::S8, y + 4.0, view.w - space::S16, 1.0), 0.0, c.border);
                y += GAP;
            }
            let b = Rect::new(view.x, y, view.w, row_h);
            y += row_h;
            let mid = self.id(i);
            let a = if item.disabled { Response::default() } else { self.interact(mid, b, false) };
            if a.hovered && self.input.moved {
                *selected = Some(i);
            }
            if a.clicked {
                event = Some(MenuEvent::Pick(i));
            }
            if *selected == Some(i) {
                self.fill(b, self.radius(), if a.held { c.surface_3 } else { c.surface_2 });
            }
            if item.checked == Some(true) {
                self.icon(Rect::new(b.x + 4.0, b.y, 20.0, row_h), Icon::Check, 14.0, c.accent_text);
            }
            let fg = if item.disabled { c.text_3 } else { c.text };
            self.text(Rect::new(b.x + 28.0, b.y, b.w - 28.0 - space::S8, row_h), &item.label, BODY, fg, 0.0);
            self.text(Rect::new(b.x + 28.0, b.y, b.w - 28.0 - space::S8, row_h), &item.keys, SMALL, c.text_3, 1.0);
            let role = if item.checked.is_some() { Role::MenuItemCheckBox } else { Role::MenuItem };
            self.node(mid, role, &item.label, b, |n| {
                n.add_action(Action::Click);
                if let Some(on) = item.checked {
                    n.set_toggled(if on { Toggled::True } else { Toggled::False });
                }
                if item.disabled {
                    n.set_disabled();
                }
                if !item.keys.is_empty() {
                    n.set_keyboard_shortcut(item.keys.as_str());
                }
            });
        }
        self.unclip();
        self.end();
        self.out.again |= event.is_some();
        event
    }

    // ------------------------------------------------------------ tabs

    /// The tabs from the left of `r`, then a button for a new one. Returns the
    /// width used too: what is right of it can move the window.
    pub fn tabs(&mut self, r: Rect, tabs: &[Tab], current: usize) -> (f32, Option<TabEvent>) {
        const PLUS: f32 = 36.0;
        let c = self.theme.colors;
        let mut event = None;
        let w = ((r.w - PLUS) / tabs.len().max(1) as f32).clamp(56.0, 200.0);
        let all = w * tabs.len() as f32;
        let id = self.begin("tabs", Role::TabList, "Tabs", r);
        let view = Rect { w: (r.w - PLUS).min(all).max(0.0), ..r };
        let max = (all - view.w).max(0.0);
        let wheel = self.take_wheel(view);
        // Brings the current tab into view when it changes, not after each scroll.
        let last = Id::from(id.0 ^ 1);
        let mut off = self.mem.scroll.get(&id).copied().unwrap_or(0.0) + wheel.0 + wheel.1;
        let now = current as f32 + tabs.len() as f32 * 1000.0;
        if self.mem.scroll.insert(last, now) != Some(now) {
            let x = current as f32 * w;
            off = off.min(x).max(x + w - view.w);
        }
        let off = off.clamp(0.0, max);
        self.mem.scroll.insert(id, off);
        self.clip(view);
        for (i, t) in tabs.iter().enumerate() {
            let b = Rect::new(r.x + i as f32 * w - off, r.y, w, r.h);
            if b.right() < view.x || b.x > view.right() {
                continue;
            }
            let on = i == current;
            let tid = self.id(i);
            let close = Rect::new(b.right() - 28.0, b.y + (b.h - 20.0) / 2.0, 20.0, 20.0);
            let over_close = (on || w > 90.0) && self.mouse_in(close);
            let a = self.interact(tid, b, false);
            if a.middle {
                event = Some(TabEvent::Close(i));
            } else if a.right {
                event = Some(TabEvent::Menu(i));
            } else if self.input.pressed && self.mouse_in(b) && !over_close && !on {
                event = Some(TabEvent::Select(i));
            } else if a.clicked && (over_close || self.input.action.is_some()) {
                event = Some(if over_close { TabEvent::Close(i) } else { TabEvent::Select(i) });
            }
            if a.held && self.input.moved && !over_close {
                let to = (((self.input.mouse.0 - r.x + off) / w).max(0.0) as usize).min(tabs.len() - 1);
                // Only once the mouse is well inside the other tab.
                let inside = ((self.input.mouse.0 - r.x + off) / w).fract();
                if (to > i && inside > 0.4) || (to < i && inside < 0.6) {
                    event = Some(TabEvent::Move(i, to));
                }
            }
            let top = Rect::new(b.x + 2.0, b.y + 5.0, b.w - 4.0, b.h);
            if on {
                self.fill(top, self.theme.radius as f32, c.editor_bg);
                self.fill(Rect::new(top.x + space::S12, top.y, top.w - space::S24, 2.0), 1.0, c.accent);
            } else if a.hovered {
                self.fill(Rect { h: b.h - 10.0, ..top }, self.radius(), c.surface_2);
            }
            let show_close = on || a.hovered;
            let label = Rect::new(b.x + space::S12, b.y + 2.0, b.w - space::S12 - 32.0, b.h - 2.0);
            self.text(label, &t.title, BODY, if on { c.text } else { c.text_2 }, 0.0);
            if t.modified && !over_close {
                self.fill(close.center(7.0, 7.0), 4.0, c.accent);
            } else if show_close {
                if over_close {
                    self.fill(close, 4.0, c.surface_3);
                }
                self.icon(close, Icon::Close, 12.0, c.text_2);
            }
            self.node(tid, Role::Tab, &t.title, b.and(view), |n| {
                n.set_selected(on);
                n.set_position_in_set(i);
                n.set_size_of_set(tabs.len());
                n.add_action(Action::Click);
                if !t.hint.is_empty() {
                    n.set_description(t.hint.as_str());
                }
                if t.modified {
                    n.set_state_description("not saved");
                }
            });
        }
        self.unclip();
        if self.icon_button(Rect::new(view.right() + 4.0, r.y + 6.0, 28.0, 28.0), Icon::Plus, "New tab", false) {
            event = Some(TabEvent::New);
        }
        self.end();
        self.out.again |= event.is_some();
        (view.w + PLUS, event)
    }

    /// A part of the status bar, right of `x`. With `click` it is a button. Returns its width.
    pub fn status(&mut self, x: f32, bar: Rect, name: &str, value: &str, click: bool) -> (f32, bool) {
        let c = self.theme.colors;
        let w = self.measure(value, SMALL, None).0 + space::S16;
        let r = Rect::new(x, bar.y, w, bar.h);
        let id = self.id(("status", name));
        let a = if click { self.interact(id, r, false) } else { Response::default() };
        if a.hovered {
            self.fill(r.inset(0.0, 2.0), 4.0, if a.held { c.surface_3 } else { c.surface_2 });
        }
        self.text(r, value, SMALL, if a.hovered { c.text } else { c.text_2 }, 0.5);
        self.node(id, if click { Role::Button } else { Role::Label }, name, r, |n| {
            n.set_value(value);
            if click {
                n.add_action(Action::Click);
            }
        });
        (w, a.clicked)
    }

    /// The line between two panes: drag it. Returns how far it moved in this event.
    pub fn splitter(&mut self, r: Rect, label: &str) -> f32 {
        let id = self.id(("splitter", label));
        let a = self.interact(id, r.inset(-3.0, 0.0), false);
        let c = self.theme.colors;
        self.fill(r, 0.0, if a.held || a.hovered { c.accent } else { c.border });
        if a.held || a.hovered {
            self.out.cursor = Cursor::ResizeH;
        }
        self.node(id, Role::Splitter, label, r, |_| {});
        if a.held { self.input.mouse.0 - r.x } else { 0.0 }
    }
}

fn put(u: &mut Vec<u16>, f: &mut Field, s: &str) {
    let (a, b) = (f.anchor.min(f.caret).min(u.len()), f.anchor.max(f.caret).min(u.len()));
    let new: Vec<u16> = s.encode_utf16().collect();
    f.caret = a + new.len();
    f.anchor = f.caret;
    u.splice(a..b, new);
}

/// The words of `s` with their places in UTF-16 units.
fn words(s: &str) -> Vec<(usize, usize, bool)> {
    let mut at = 0;
    let each = |w: &str| {
        let from = at;
        at += w.encode_utf16().count();
        (from, at, w.trim().is_empty())
    };
    s.split_word_bounds().map(each).collect()
}

fn word_at(s: &str, pos: usize) -> (usize, usize) {
    words(s).into_iter().rev().find(|w| w.0 <= pos).map_or((0, 0), |w| (w.0, w.1))
}

fn word_edge(s: &str, pos: usize, forward: bool) -> usize {
    let w = words(s);
    if forward {
        w.iter().find(|w| w.0 > pos && !w.2).map(|w| w.0).unwrap_or_else(|| s.encode_utf16().count())
    } else {
        w.iter().rev().find(|w| w.0 < pos && !w.2).map_or(0, |w| w.0)
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
