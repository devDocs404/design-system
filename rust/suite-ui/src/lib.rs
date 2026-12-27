//! A small UI layer for the suite's apps.
//!
//! Immediate mode: the app runs one function for each event, which draws the
//! whole window and gets back what was clicked or typed. Nothing runs when no
//! event comes in. The same run makes the tree for screen readers, and tests use
//! that tree to find and click things without a window (`Harness`).
//!
//! `Ui` rectangles are in logical pixels of the window; `Canvas` is in real ones.
//! Colors come from the theme, sizes from `suite-tokens`. Widgets get state and
//! return events: they open no files and read no settings.

mod canvas;
mod harness;
mod icon;
mod input;
mod text;
mod ui;
mod widgets;

pub use accesskit;
pub use canvas::{Canvas, Pixels, Rect};
pub use harness::Harness;
pub use icon::Icon;
pub use input::{Clipboard, Cursor, Ime, Input, Key, Mods};
pub use suite_theme::{Mode, Theme};
pub use suite_tokens::{height, radius, space, text_size};
pub use text::{Face, Fonts, Para, Row, Span, Style};
pub use ui::{Id, Memory, Output, Response, Ui};
pub use widgets::*;
