//! One run of the app's function: drawing, input, focus and the tree for
//! screen readers. `Memory` is what stays between runs.

use crate::canvas::{Canvas, Rect};
use crate::icon::Icon;
use crate::input::{Clipboard, Cursor, Ime, Input, Key, Mods};
use crate::text::{Face, Fonts, Para, Style};
use accesskit::{Action, Node, NodeId, Role, TreeUpdate};
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::time::{Duration, Instant};
use suite_theme::Theme;

/// A widget, the same in every run. Also its number in the screen reader's tree.
pub type Id = NodeId;
pub(crate) const ROOT: Id = NodeId(1);

#[derive(PartialEq, Eq, Hash)]
struct TextKey {
    text: String,
    face: Face,
    size: u32,
    weight: u16,
    italic: bool,
    wrap: Option<u32>,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Field {
    pub anchor: usize,
    pub caret: usize,
    pub scroll: f32,
}

/// What stays between runs.
#[derive(Default)]
pub struct Memory {
    pub focus: Option<Id>,
    /// The widget that the mouse button went down on.
    pub active: Option<Id>,
    /// Pixels scrolled off, for each scrolling widget.
    pub scroll: HashMap<Id, f32>,
    /// The height of rows in lists and menus; 0 is the normal one.
    pub row: f32,
    pub(crate) fields: HashMap<Id, Field>,
    pub(crate) preedit: String,
    pub(crate) grab: f32,
    /// The widgets that take the focus with Tab, in the order of the last run.
    order: Vec<Id>,
    /// The focus came from the keyboard: show it.
    pub(crate) by_key: bool,
    texts: HashMap<TextKey, (Rc<Para>, u32)>,
    run: u32,
}

impl Memory {
    pub fn row_height(&self) -> f32 {
        if self.row > 0.0 { self.row } else { suite_tokens::height::COMPACT }
    }
}

/// What the window has to do after a run.
#[derive(Default)]
pub struct Output {
    pub cursor: Cursor,
    /// Something changed after it was drawn: run again now, without an event.
    pub again: bool,
    /// Run again at this time, even if nothing comes in.
    pub wake: Option<Instant>,
    /// Text can be typed here; the caret, in real pixels. An input method opens next to it.
    pub ime: Option<Rect>,
    pub tree: Vec<(Id, Node)>,
    pub focus: Option<Id>,
}

impl Output {
    pub fn tree_update(&self, title: &str) -> TreeUpdate {
        let has = |id: &Id| self.tree.iter().any(|n| n.0 == *id);
        let mut nodes = self.tree.clone();
        if let Some(root) = nodes.iter_mut().find(|n| n.0 == ROOT) {
            root.1.set_label(title);
        }
        TreeUpdate {
            nodes,
            tree: Some(accesskit::Tree::new(ROOT)),
            tree_id: accesskit::TreeId::ROOT,
            focus: self.focus.filter(has).unwrap_or(ROOT),
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Response {
    pub hovered: bool,
    /// The button is held on it.
    pub held: bool,
    pub clicked: bool,
    pub double: bool,
    pub right: bool,
    pub middle: bool,
    pub focused: bool,
}

pub struct Ui<'a> {
    pub canvas: &'a mut dyn Canvas,
    pub fonts: &'a Fonts,
    pub theme: &'a Theme,
    pub input: &'a mut Input,
    pub clip: &'a mut dyn Clipboard,
    pub mem: &'a mut Memory,
    pub out: Output,
    /// Real pixels for a logical one.
    pub scale: f32,
    /// The window, in logical pixels.
    pub size: (f32, f32),
    /// Off: widgets are drawn but take no input. For what lies under a dialog or a menu.
    pub enabled: bool,
    clips: Vec<Rect>,
    parents: Vec<(Id, Node, Vec<Id>)>,
}

impl<'a> Ui<'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn new(canvas: &'a mut dyn Canvas, size_px: (u32, u32), scale: f32, fonts: &'a Fonts, theme: &'a Theme, input: &'a mut Input, clip: &'a mut dyn Clipboard, mem: &'a mut Memory) -> Ui<'a> {
        let size = (size_px.0 as f32 / scale, size_px.1 as f32 / scale);
        mem.run = mem.run.wrapping_add(1);
        if input.pressed {
            mem.active = None;
            mem.by_key = false;
        }
        let order = std::mem::take(&mut mem.order);
        if input.key == Some(Key::Tab) && !input.mods.ctrl && !input.mods.alt && mem.focus.is_none_or(|f| order.contains(&f)) && !order.is_empty() {
            let at = mem.focus.and_then(|f| order.iter().position(|&o| o == f));
            let n = order.len();
            let next = match (at, input.mods.shift) {
                (None, false) => 0,
                (None, true) => n - 1,
                (Some(i), false) => (i + 1) % n,
                (Some(i), true) => (i + n - 1) % n,
            };
            mem.focus = Some(order[next]);
            mem.by_key = true;
            input.key = None;
            input.text.clear();
        }
        let root = Node::new(Role::Window);
        Ui {
            canvas,
            fonts,
            theme,
            input,
            clip,
            mem,
            out: Output::default(),
            scale,
            size,
            enabled: true,
            clips: vec![Rect::new(0.0, 0.0, size.0, size.1)],
            parents: vec![(ROOT, root, Vec::new())],
        }
    }

    /// Ends the run.
    pub fn finish(mut self) -> Output {
        while self.parents.len() > 1 {
            self.end();
        }
        let (id, mut node, children) = self.parents.pop().expect("root");
        node.set_children(children);
        self.out.tree.push((id, node));
        if self.input.released {
            self.mem.active = None;
        }
        self.out.focus = self.mem.focus;
        let run = self.mem.run;
        if self.mem.texts.len() > 1024 {
            self.mem.texts.retain(|_, t| t.1 == run);
        }
        self.out
    }

    // ------------------------------------------------------------ ids and tree

    /// An id for `name` inside the open group.
    pub fn id(&self, name: impl Hash) -> Id {
        let mut h = DefaultHasher::new();
        self.parents.last().map(|p| p.0 .0).hash(&mut h);
        name.hash(&mut h);
        NodeId(h.finish() | 1 << 63)
    }

    fn bounds(&self, r: Rect) -> accesskit::Rect {
        let r = r.scaled(self.scale);
        accesskit::Rect::new(r.x as f64, r.y as f64, r.right() as f64, r.bottom() as f64)
    }

    /// Opens a group for screen readers and for ids; close it with `end`.
    pub fn begin(&mut self, name: impl Hash, role: Role, label: &str, r: Rect) -> Id {
        let id = self.id(name);
        let mut n = Node::new(role);
        if !label.is_empty() {
            n.set_label(label);
        }
        n.set_bounds(self.bounds(r));
        self.parents.push((id, n, Vec::new()));
        id
    }

    pub fn end(&mut self) {
        if self.parents.len() > 1 {
            let (id, mut n, children) = self.parents.pop().expect("open group");
            n.set_children(children);
            self.add_node(id, n);
        }
    }

    pub fn add_node(&mut self, id: Id, node: Node) {
        if self.out.tree.iter().any(|n| n.0 == id) {
            debug_assert!(false, "two widgets have the id {id:?}: {:?}", node.label());
            return;
        }
        self.parents.last_mut().expect("root").2.push(id);
        self.out.tree.push((id, node));
    }

    /// Adds nodes that are not direct children of the open group, such as the lines of a text.
    pub fn add_nodes(&mut self, nodes: Vec<(Id, Node)>) {
        self.out.tree.extend(nodes);
    }

    /// Tells a screen reader about a widget.
    pub fn node(&mut self, id: Id, role: Role, label: &str, r: Rect, more: impl FnOnce(&mut Node)) {
        let mut n = Node::new(role);
        n.set_label(label);
        n.set_bounds(self.bounds(r));
        if !self.enabled {
            n.set_disabled();
        }
        more(&mut n);
        self.add_node(id, n);
    }

    // ------------------------------------------------------------ input

    pub fn mouse_in(&self, r: Rect) -> bool {
        self.enabled && r.and(*self.clips.last().expect("window")).contains(self.input.mouse)
    }

    /// Mouse, screen reader and, with `focusable`, keyboard use of a widget.
    pub fn interact(&mut self, id: Id, r: Rect, focusable: bool) -> Response {
        if !self.enabled {
            return Response::default();
        }
        if focusable {
            self.mem.order.push(id);
        }
        let over = self.mouse_in(r);
        let asked = self.input.action.as_ref().filter(|a| a.target_node == id).map(|a| a.action);
        if over && self.input.pressed {
            self.mem.active = Some(id);
        }
        if (over && self.input.pressed && focusable) || asked == Some(Action::Focus) {
            self.set_focus(Some(id));
        }
        let focused = self.mem.focus == Some(id);
        let mut clicked = (over && self.input.released && self.mem.active == Some(id)) || asked == Some(Action::Click);
        if focusable && focused && (self.input.key == Some(Key::Enter) || self.input.key == Some(Key::Letter(' '))) && !self.input.mods.ctrl && !self.input.mods.alt {
            clicked = true;
            self.input.key = None;
            self.input.text.clear();
        }
        self.out.again |= clicked;
        let free = self.mem.active.is_none_or(|a| a == id);
        Response {
            hovered: over && free,
            held: self.mem.active == Some(id) && self.input.down,
            clicked,
            double: over && self.input.pressed && self.input.clicks == 2,
            right: over && self.input.right,
            middle: over && self.input.middle,
            focused,
        }
    }

    pub fn set_focus(&mut self, id: Option<Id>) {
        if self.mem.focus != id {
            self.mem.focus = id;
            self.mem.preedit.clear();
            self.out.again = true;
        }
    }

    /// True once when this key came in, with exactly these modifiers.
    pub fn take_key(&mut self, key: Key, mods: Mods) -> bool {
        let hit = self.enabled && self.input.key == Some(key) && self.input.mods == mods;
        if hit {
            self.input.key = None;
            self.input.text.clear();
            self.out.again = true;
        }
        hit
    }

    /// The wheel over `r`, once.
    pub fn take_wheel(&mut self, r: Rect) -> (f32, f32) {
        if self.input.wheel != (0.0, 0.0) && self.mouse_in(r) {
            std::mem::take(&mut self.input.wheel)
        } else {
            (0.0, 0.0)
        }
    }

    pub fn wake_in(&mut self, d: Duration) {
        let t = self.input.now + d;
        self.out.wake = Some(self.out.wake.map_or(t, |w| w.min(t)));
    }

    pub(crate) fn ime_at(&mut self, caret: Rect) {
        self.out.ime = Some(caret.scaled(self.scale));
    }

    pub(crate) fn take_ime(&mut self) -> Option<Ime> {
        self.input.ime.take()
    }

    // ------------------------------------------------------------ drawing

    /// Draws and takes the mouse only inside `r` until `unclip`.
    pub fn clip(&mut self, r: Rect) {
        let r = r.and(*self.clips.last().expect("window"));
        self.clips.push(r);
        self.canvas.push(r.scaled(self.scale), false);
    }

    pub fn unclip(&mut self) {
        if self.clips.len() > 1 {
            self.clips.pop();
            self.canvas.pop();
        }
    }

    pub fn fill(&mut self, r: Rect, radius: f32, color: u32) {
        self.canvas.fill(r.scaled(self.scale), radius * self.scale, color);
    }

    pub fn frame(&mut self, r: Rect, radius: f32, color: u32) {
        self.canvas.frame(r.scaled(self.scale), radius * self.scale, self.scale, color);
    }

    /// The corner radius of buttons and fields: the theme sets that of cards.
    pub fn radius(&self) -> f32 {
        self.theme.radius as f32 / 2.0 + 2.0
    }

    /// An icon in the middle of `r`, `size` high.
    pub fn icon(&mut self, r: Rect, icon: Icon, size: f32, color: u32) {
        let b = r.center(size, size).scaled(self.scale);
        let k = b.w / 16.0;
        let mut lines = icon.lines();
        for p in lines.iter_mut().flatten() {
            *p = (b.x + p.0 * k, b.y + p.1 * k);
        }
        self.canvas.strokes(&lines, (1.4 * k).max(1.0), color);
    }

    /// Shaped text, kept between runs. `wrap` is in logical pixels; the result in real ones.
    pub fn shape(&mut self, text: &str, style: Style, wrap: Option<f32>) -> Rc<Para> {
        let style = Style { size: style.size * self.scale, ..style };
        let wrap = wrap.map(|w| w * self.scale);
        let key = TextKey { text: text.into(), face: style.face, size: style.size.to_bits(), weight: style.weight, italic: style.italic, wrap: wrap.map(f32::to_bits) };
        let run = self.mem.run;
        if let Some(t) = self.mem.texts.get_mut(&key) {
            t.1 = run;
            return t.0.clone();
        }
        let p = Rc::new(self.fonts.para(&text.encode_utf16().collect::<Vec<_>>(), style, wrap));
        self.mem.texts.insert(key, (p.clone(), run));
        p
    }

    /// After a font change.
    pub fn forget_texts(&mut self) {
        self.mem.texts.clear();
    }

    /// Width and height of a text.
    pub fn measure(&mut self, text: &str, style: Style, wrap: Option<f32>) -> (f32, f32) {
        let (w, h) = self.shape(text, style, wrap).size();
        ((w / self.scale).ceil(), h / self.scale)
    }

    /// Draws all rows of a shaped text from the corner `x`, `y` (logical).
    pub fn para(&mut self, p: &Para, x: f32, y: f32, color: u32) {
        let (x, mut y) = ((x * self.scale).round(), (y * self.scale).round());
        let view = self.canvas.visible();
        for r in &p.rows {
            if y + r.height > view.y && y < view.bottom() {
                self.fonts.draw(r, x, y + r.baseline, |_| color, self.canvas);
            }
            y += r.height;
        }
    }

    /// One line of text, in the middle of the height of `r`. `align`: 0 left, 0.5 middle, 1 right.
    /// Text that does not fit ends in "…".
    pub fn text(&mut self, r: Rect, text: &str, style: Style, color: u32, align: f32) {
        let mut p = self.shape(text, style, None);
        if p.size().0 > (r.w * self.scale).ceil() + 0.5 {
            let room = ((r.w - style.size) * self.scale).max(0.0);
            let (at, _) = p.hit(0, room);
            let units: Vec<u16> = text.encode_utf16().take(at).collect();
            let cut = format!("{}…", String::from_utf16_lossy(&units).trim_end());
            p = self.shape(&cut, style, None);
        }
        let (w, h) = p.size();
        let x = r.x + (r.w - w / self.scale).max(0.0) * align;
        self.para(&p, x, r.y + (r.h - h / self.scale) / 2.0, color);
    }
}
