/// Damped spring towards a target. Interruptible: changing the target keeps the current speed.
#[derive(Clone, Copy, Debug)]
pub struct Spring {
    pub value: f32,
    pub velocity: f32,
    pub target: f32,
}

impl Spring {
    pub fn new(v: f32) -> Spring {
        Spring { value: v, velocity: 0.0, target: v }
    }

    /// `response` is roughly the seconds to arrive; `damping` 1 = no overshoot, 0.7 = a lively one.
    pub fn step(&mut self, dt: f32, response: f32, damping: f32) -> bool {
        let w = std::f32::consts::TAU / response.max(0.01);
        // Fixed small steps keep the spring stable when a frame arrives late.
        let mut left = dt.min(0.1);
        while left > 0.0 {
            let h = left.min(1.0 / 240.0).min(0.35 / w);
            let acc = w * w * (self.target - self.value) - 2.0 * damping * w * self.velocity;
            self.velocity += acc * h;
            self.value += self.velocity * h;
            left -= h;
        }
        let scale = self.target.abs().max(1.0);
        if (self.target - self.value).abs() < 0.001 * scale && self.velocity.abs() < 0.01 * scale {
            self.value = self.target;
            self.velocity = 0.0;
            return false;
        }
        true
    }
}

pub struct Ease;

impl Ease {
    pub fn out(t: f32) -> f32 {
        1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(4)
    }
    pub fn in_(t: f32) -> f32 {
        t.clamp(0.0, 1.0).powi(3)
    }
    pub fn in_out(t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0 }
    }
    pub fn back(t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0) - 1.0;
        1.0 + 2.2 * t * t * t + 1.2 * t * t
    }
    /// Progress of a piece that starts at `from` and ends at `to` inside a longer animation.
    pub fn span(t: f32, from: f32, to: f32) -> f32 {
        ((t - from) / (to - from)).clamp(0.0, 1.0)
    }
}

#[test]
fn quick_springs_do_not_run_away() {
    for (response, damping) in [(0.01, 1.0), (0.04, 0.9), (0.05, 1.0), (0.3, 0.7)] {
        let mut s = Spring::new(0.0);
        s.target = 1.0;
        for _ in 0..240 {
            s.step(1.0 / 60.0, response, damping);
            assert!((-0.01..1.2).contains(&s.value), "{response}: {}", s.value);
        }
        assert_eq!(s.value, 1.0, "{response}");
    }
}

#[test]
fn spring_settles_on_target() {
    let mut s = Spring::new(0.0);
    s.target = 100.0;
    let mut n = 0;
    while s.step(1.0 / 60.0, 0.3, 1.0) {
        n += 1;
        assert!(n < 200, "never settles");
        assert!(s.value <= 100.5, "critically damped: no overshoot");
    }
    assert_eq!(s.value, 100.0);
}
