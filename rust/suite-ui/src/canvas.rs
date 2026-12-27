//! What widgets draw on. `Canvas` is all a drawing library has to offer, so it
//! can be changed without touching a widget. `Pixels` draws in memory.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect { x, y, w, h }
    }
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub fn contains(&self, p: (f32, f32)) -> bool {
        p.0 >= self.x && p.0 < self.right() && p.1 >= self.y && p.1 < self.bottom()
    }
    pub fn inset(&self, dx: f32, dy: f32) -> Rect {
        Rect::new(self.x + dx, self.y + dy, (self.w - dx * 2.0).max(0.0), (self.h - dy * 2.0).max(0.0))
    }
    pub fn and(&self, o: Rect) -> Rect {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        Rect::new(x, y, (self.right().min(o.right()) - x).max(0.0), (self.bottom().min(o.bottom()) - y).max(0.0))
    }
    pub fn scaled(&self, s: f32) -> Rect {
        Rect::new(self.x * s, self.y * s, self.w * s, self.h * s)
    }
    /// Cut a part off one side: returns it and keeps the rest.
    pub fn take_top(&mut self, h: f32) -> Rect {
        let h = h.min(self.h);
        let r = Rect::new(self.x, self.y, self.w, h);
        self.y += h;
        self.h -= h;
        r
    }
    pub fn take_bottom(&mut self, h: f32) -> Rect {
        let h = h.min(self.h);
        self.h -= h;
        Rect::new(self.x, self.bottom(), self.w, h)
    }
    pub fn take_left(&mut self, w: f32) -> Rect {
        let w = w.min(self.w);
        let r = Rect::new(self.x, self.y, w, self.h);
        self.x += w;
        self.w -= w;
        r
    }
    pub fn take_right(&mut self, w: f32) -> Rect {
        let w = w.min(self.w);
        self.w -= w;
        Rect::new(self.right(), self.y, w, self.h)
    }
    /// A box of this size in the middle.
    pub fn center(&self, w: f32, h: f32) -> Rect {
        Rect::new(self.x + (self.w - w) / 2.0, self.y + (self.h - h) / 2.0, w, h)
    }
}

/// Real pixels, colors `0x00RRGGBB`.
pub trait Canvas {
    fn fill(&mut self, r: Rect, radius: f32, color: u32);
    /// A border of this width, inside `r`.
    fn frame(&mut self, r: Rect, radius: f32, width: f32, color: u32);
    /// Lines with round ends and joints.
    fn strokes(&mut self, lines: &[Vec<(f32, f32)>], width: f32, color: u32);
    /// How much of `color` each pixel gets, 0 to 255.
    fn mask(&mut self, x: i32, y: i32, w: i32, h: i32, data: &[u8], color: u32);
    /// Red, green, blue, alpha for each pixel; the color is not multiplied by alpha.
    fn rgba(&mut self, x: i32, y: i32, w: i32, h: i32, data: &[u8]);
    /// Blends `color` over a box: `alpha` 0 to 255.
    fn shade(&mut self, r: Rect, color: u32, alpha: u8);
    /// Until `pop`, draw only inside `r`; with `origin`, its corner is also (0, 0).
    fn push(&mut self, r: Rect, origin: bool);
    fn pop(&mut self);
    /// The part that shows, in the coordinates in use.
    fn visible(&self) -> Rect;
}

/// Left, top, right, bottom.
type Edges = (i32, i32, i32, i32);

pub struct Pixels<'a> {
    px: &'a mut [u32],
    width: usize,
    /// Left, top, right, bottom.
    clip: (i32, i32, i32, i32),
    origin: (i32, i32),
    stack: Vec<(Edges, (i32, i32))>,
}

impl Pixels<'_> {
    /// `0x00RRGGBB`, row by row.
    pub fn new(px: &mut [u32], width: usize) -> Pixels<'_> {
        let height = px.len() / width.max(1);
        Pixels { px, width, clip: (0, 0, width as i32, height as i32), origin: (0, 0), stack: Vec::new() }
    }

    fn edges(&self, r: Rect) -> (i32, i32, i32, i32) {
        let (ox, oy) = self.origin;
        (r.x.round() as i32 + ox, r.y.round() as i32 + oy, r.right().round() as i32 + ox, r.bottom().round() as i32 + oy)
    }

    /// `f` gives the color and its alpha for a pixel of the box.
    #[inline(always)]
    fn blend(&mut self, x: i32, y: i32, w: i32, h: i32, f: impl Fn(i32, i32) -> (u32, u32)) {
        let c = self.clip;
        let (x0, x1) = (x.max(c.0), (x + w).min(c.2));
        if x0 >= x1 {
            return;
        }
        for py in y.max(c.1)..(y + h).min(c.3) {
            let at = py as usize * self.width;
            for (i, d) in self.px[at + x0 as usize..at + x1 as usize].iter_mut().enumerate() {
                let (color, a) = f(x0 - x + i as i32, py - y);
                if a == 255 {
                    *d = color;
                } else if a > 0 {
                    *d = mix(*d, color, a);
                }
            }
        }
    }

    fn round(&mut self, r: Rect, radius: f32, color: u32, border: Option<f32>) {
        let (x0, y0, x1, y1) = self.edges(r);
        let (w, h) = (x1 - x0, y1 - y0);
        if w <= 0 || h <= 0 {
            return;
        }
        let (hw, hh) = (w as f32 / 2.0, h as f32 / 2.0);
        let rad = radius.clamp(0.0, hw.min(hh));
        // Distance to the edge, below 0 inside.
        let dist = move |x: i32, y: i32| {
            let qx = (x as f32 + 0.5 - hw).abs() - hw + rad;
            let qy = (y as f32 + 0.5 - hh).abs() - hh + rad;
            (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - rad
        };
        let cover = |d: f32| (0.5 - d).clamp(0.0, 1.0);
        if let Some(b) = border {
            let edge = (rad.max(b)).ceil() as i32 + 1;
            let ring = |x, y| (color, ((cover(dist(x, y)) - cover(dist(x, y) + b)) * 255.0 + 0.5) as u32);
            // Only the edges: the middle of a big box has nothing to draw.
            let e = edge.min(h);
            self.blend(x0, y0, w, e, ring);
            if h > e {
                let low = (h - e).max(e);
                self.blend(x0, y0 + low, w, h - low, |x, y| ring(x, y + low));
                let side = edge.min(w);
                self.blend(x0, y0 + e, side, low - e, |x, y| ring(x, y + e));
                let left = (w - side).max(side);
                self.blend(x0 + left, y0 + e, w - left, low - e, |x, y| ring(x + left, y + e));
            }
            return;
        }
        let e = (rad.ceil() as i32).min(h / 2);
        let c = self.clip;
        if e > 0 {
            self.blend(x0, y0, w, e, |x, y| (color, (cover(dist(x, y)) * 255.0 + 0.5) as u32));
            self.blend(x0, y1 - e, w, e, |x, y| (color, (cover(dist(x, y + h - e)) * 255.0 + 0.5) as u32));
        }
        let (a, b) = (x0.clamp(c.0, c.2), x1.clamp(c.0, c.2));
        if a < b {
            for y in (y0 + e).max(c.1)..(y1 - e).min(c.3) {
                let at = y as usize * self.width;
                self.px[at + a as usize..at + b as usize].fill(color);
            }
        }
    }
}

impl Canvas for Pixels<'_> {
    fn fill(&mut self, r: Rect, radius: f32, color: u32) {
        self.round(r, radius, color, None);
    }

    fn frame(&mut self, r: Rect, radius: f32, width: f32, color: u32) {
        self.round(r, radius, color, Some(width.round().max(1.0)));
    }

    fn strokes(&mut self, lines: &[Vec<(f32, f32)>], width: f32, color: u32) {
        let all = lines.iter().flatten();
        let (mut a, mut b) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
        for p in all {
            a = (a.0.min(p.0), a.1.min(p.1));
            b = (b.0.max(p.0), b.1.max(p.1));
        }
        if a.0 > b.0 {
            return;
        }
        let m = width / 2.0 + 1.0;
        let (x, y) = ((a.0 - m).floor(), (a.1 - m).floor());
        let (w, h) = ((b.0 + m - x).ceil() as i32, (b.1 + m - y).ceil() as i32);
        let (ox, oy) = self.origin;
        self.blend(x as i32 + ox, y as i32 + oy, w, h, |px, py| {
            let p = (x + px as f32 + 0.5, y + py as f32 + 0.5);
            let near = lines.iter().flat_map(|l| l.windows(2)).map(|s| to_line(p, s[0], s[1])).fold(f32::MAX, f32::min);
            (color, ((width / 2.0 + 0.5 - near).clamp(0.0, 1.0) * 255.0) as u32)
        });
    }

    fn mask(&mut self, x: i32, y: i32, w: i32, h: i32, data: &[u8], color: u32) {
        let (ox, oy) = self.origin;
        self.blend(x + ox, y + oy, w, h, |px, py| (color, data[(py * w + px) as usize] as u32));
    }

    fn rgba(&mut self, x: i32, y: i32, w: i32, h: i32, data: &[u8]) {
        let (ox, oy) = self.origin;
        self.blend(x + ox, y + oy, w, h, |px, py| {
            let i = (py * w + px) as usize * 4;
            let d = &data[i..i + 4];
            ((d[0] as u32) << 16 | (d[1] as u32) << 8 | d[2] as u32, d[3] as u32)
        });
    }

    fn shade(&mut self, r: Rect, color: u32, alpha: u8) {
        let (x0, y0, x1, y1) = self.edges(r);
        self.blend(x0, y0, x1 - x0, y1 - y0, |_, _| (color, alpha as u32));
    }

    fn push(&mut self, r: Rect, origin: bool) {
        self.stack.push((self.clip, self.origin));
        let (e, c) = (self.edges(r), self.clip);
        let (x, y) = (e.0.clamp(c.0, c.2), e.1.clamp(c.1, c.3));
        self.clip = (x, y, e.2.clamp(x, c.2), e.3.clamp(y, c.3));
        if origin {
            self.origin = (e.0, e.1);
        }
    }

    fn pop(&mut self) {
        if let Some((c, o)) = self.stack.pop() {
            self.clip = c;
            self.origin = o;
        }
    }

    fn visible(&self) -> Rect {
        let (c, o) = (self.clip, self.origin);
        Rect::new((c.0 - o.0) as f32, (c.1 - o.1) as f32, (c.2 - c.0) as f32, (c.3 - c.1) as f32)
    }
}

fn to_line(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx * dx + dy * dy;
    let t = if len > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len).clamp(0.0, 1.0) } else { 0.0 };
    ((a.0 + t * dx - p.0).powi(2) + (a.1 + t * dy - p.1).powi(2)).sqrt()
}

#[inline(always)]
fn mix(under: u32, over: u32, a: u32) -> u32 {
    let ch = |s: u32| {
        let (u, o) = (under >> s & 255, over >> s & 255);
        ((u * (255 - a) + o * a + 127) / 255) << s
    };
    ch(16) | ch(8) | ch(0)
}
