//! SVG path data ("M3 3h8.5v8.5H3z") to a Direct2D geometry.
use crate::Result;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows_numerics::Vector2;

struct Nums<'a> {
    s: &'a [u8],
    i: usize,
}

impl Nums<'_> {
    fn skip(&mut self) {
        while self.i < self.s.len() && (self.s[self.i].is_ascii_whitespace() || self.s[self.i] == b',') {
            self.i += 1;
        }
    }
    fn command(&mut self) -> Option<u8> {
        self.skip();
        let c = *self.s.get(self.i)?;
        c.is_ascii_alphabetic().then(|| {
            self.i += 1;
            c
        })
    }
    fn more(&mut self) -> bool {
        self.skip();
        self.s.get(self.i).is_some_and(|c| !c.is_ascii_alphabetic())
    }
    fn num(&mut self) -> f32 {
        self.skip();
        let start = self.i;
        let (mut dot, mut exp) = (false, false);
        while let Some(&c) = self.s.get(self.i) {
            let ok = match c {
                b'0'..=b'9' => true,
                b'-' | b'+' => self.i == start || matches!(self.s[self.i - 1], b'e' | b'E'),
                b'.' if !dot && !exp => {
                    dot = true;
                    true
                }
                b'e' | b'E' if !exp && self.i > start => {
                    exp = true;
                    true
                }
                _ => false,
            };
            if !ok {
                break;
            }
            self.i += 1;
        }
        if self.i == start {
            self.i += 1; // malformed data: never loop forever
        }
        std::str::from_utf8(&self.s[start..self.i.min(self.s.len())]).ok().and_then(|t| t.parse().ok()).unwrap_or(0.0)
    }
    /// Arc flags may come glued together ("a1 1 0 01.5.5").
    fn flag(&mut self) -> bool {
        self.skip();
        let v = self.s.get(self.i) == Some(&b'1');
        self.i += 1;
        v
    }
}

pub fn parse(factory: &ID2D1Factory1, d: &str, filled: bool) -> Result<ID2D1PathGeometry1> {
    unsafe {
        let g = factory.CreatePathGeometry()?;
        let sink = g.Open()?;
        sink.SetFillMode(D2D1_FILL_MODE_WINDING);
        let mut n = Nums { s: d.as_bytes(), i: 0 };
        let v = |x: f32, y: f32| Vector2 { x, y };
        let (mut x, mut y, mut sx, mut sy) = (0f32, 0f32, 0f32, 0f32);
        let (mut px, mut py) = (0f32, 0f32); // last control point, for S and T
        let (mut open, mut last) = (false, 0u8);
        let begin = if filled { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW };
        while let Some(mut c) = n.command() {
            loop {
                let rel = c.is_ascii_lowercase();
                let (ox, oy) = if rel { (x, y) } else { (0.0, 0.0) };
                let up = c.to_ascii_uppercase();
                if !open && up != b'M' && up != b'Z' {
                    sink.BeginFigure(v(x, y), begin);
                    open = true;
                }
                match up {
                    b'M' => {
                        if open {
                            sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        }
                        (x, y) = (ox + n.num(), oy + n.num());
                        (sx, sy) = (x, y);
                        sink.BeginFigure(v(x, y), begin);
                        open = true;
                        c = if rel { b'l' } else { b'L' };
                    }
                    b'L' => {
                        (x, y) = (ox + n.num(), oy + n.num());
                        sink.AddLine(v(x, y));
                    }
                    b'H' => {
                        x = ox + n.num();
                        sink.AddLine(v(x, y));
                    }
                    b'V' => {
                        y = oy + n.num();
                        sink.AddLine(v(x, y));
                    }
                    b'C' | b'S' => {
                        let (x1, y1) = if up == b'C' {
                            (ox + n.num(), oy + n.num())
                        } else if matches!(last, b'C' | b'S') {
                            (2.0 * x - px, 2.0 * y - py)
                        } else {
                            (x, y)
                        };
                        (px, py) = (ox + n.num(), oy + n.num());
                        (x, y) = (ox + n.num(), oy + n.num());
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: v(x1, y1), point2: v(px, py), point3: v(x, y) });
                    }
                    b'Q' | b'T' => {
                        (px, py) = if up == b'Q' {
                            (ox + n.num(), oy + n.num())
                        } else if matches!(last, b'Q' | b'T') {
                            (2.0 * x - px, 2.0 * y - py)
                        } else {
                            (x, y)
                        };
                        (x, y) = (ox + n.num(), oy + n.num());
                        sink.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT { point1: v(px, py), point2: v(x, y) });
                    }
                    b'A' => {
                        let (rx, ry, rot) = (n.num(), n.num(), n.num());
                        let (large, sweep) = (n.flag(), n.flag());
                        (x, y) = (ox + n.num(), oy + n.num());
                        sink.AddArc(&D2D1_ARC_SEGMENT {
                            point: v(x, y),
                            size: D2D_SIZE_F { width: rx.abs(), height: ry.abs() },
                            rotationAngle: rot,
                            sweepDirection: if sweep { D2D1_SWEEP_DIRECTION_CLOCKWISE } else { D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE },
                            arcSize: if large { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL },
                        });
                    }
                    b'Z' => {
                        if open {
                            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                            open = false;
                        }
                        (x, y) = (sx, sy);
                    }
                    _ => {
                        n.num();
                    }
                }
                last = up;
                if up == b'Z' || !n.more() {
                    break;
                }
            }
        }
        if open {
            sink.EndFigure(D2D1_FIGURE_END_OPEN);
        }
        sink.Close()?;
        Ok(g)
    }
}
