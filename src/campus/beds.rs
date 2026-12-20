//! Raised stone-edged planting beds. The distance to the nearest side is
//! also the inset of each mesh ring, so contact has the same breaklines.
use super::*;
use std::sync::OnceLock;
#[derive(Clone, Copy)]
pub(crate) struct Bed {
    center: Vec2,
    half: Vec2,
}
impl Bed {
    pub(crate) fn new(x: f32, z: f32, w: f32, d: f32) -> Self {
        Self {
            center: pt(x, z),
            half: pt(w, d) * 0.5,
        }
    }
    fn height(self, p: Vec2) -> f32 {
        let d = (self.half - (p - self.center).abs()).min_element();
        if d < 0. {
            0.
        } else {
            0.154 + (d - 0.185).clamp(0., self.half.min_element() * 0.82 - 0.185) * 0.061
        }
    }
    fn draw(self, s: &mut Scene) {
        let ring = |inset: f32, y: f32| {
            let r = self.half - Vec2::splat(inset);
            [pt(-1., -1.), pt(-1., 1.), Vec2::ONE, pt(1., -1.)].map(|d| xyz(self.center + d * r, y))
        };
        let crest = self.half.min_element() * 0.82;
        let high = self.height(self.center) + 0.026;
        let mut outer = ring(0., 0.012);
        for (inset, y, col, kind) in [
            (0., 0.165, 0x978d7b, 0.),
            (0.018, 0.18, 0xd6cdbb, 0.),
            (0.185, 0.18, 0xc7bbaa, 0.),
            (crest, high, GRASS, 25.),
        ] {
            let inner = ring(inset, y);
            for j in 0..4 {
                let k = (j + 1) % 4;
                s.quad([outer[j], outer[k], inner[k], inner[j]], c(col), kind);
            }
            outer = inner;
        }
        s.quad(outer, c(GRASS), 25.);
    }
}

fn plan() -> &'static [Bed] {
    static PLAN: OnceLock<Vec<Bed>> = OnceLock::new();
    PLAN.get_or_init(|| {
        let mut beds = Vec::new();
        boxue::beds(&mut beds);
        library::beds(&mut beds);
        beds
    })
}
pub(super) fn height(p: Vec2) -> f32 {
    if p.x.abs() > 77. || !(-211. ..110.).contains(&p.y) {
        return 0.;
    }
    plan()
        .iter()
        .find_map(|b| {
            let h = b.height(p);
            (h > 0.).then_some(h)
        })
        .unwrap_or(0.)
}
pub(super) fn build(s: &mut Scene) {
    for b in plan() {
        b.draw(s);
    }
}
pub(super) fn map(mid: Vec2, k: f32) {
    for b in plan() {
        let a = mid + (b.center - b.half) * k;
        draw_rectangle(a.x, a.y, 2. * b.half.x * k, 2. * b.half.y * k, c(0x789e58));
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn export_beds(folder: &str) {
    use std::fmt::Write;
    let mut out = String::from("x,z,width,depth,crest_height\n");
    for &b in plan() {
        writeln!(
            out,
            "{:.3},{:.3},{:.3},{:.3},{:.3}",
            b.center.x,
            b.center.y,
            b.half.x * 2.,
            b.half.y * 2.,
            b.height(b.center)
        )
        .unwrap();
    }
    std::fs::write(format!("{folder}/beds.csv"), out).unwrap();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn beds_leave_the_stairs_ramps_and_central_promenade_open() {
        for (i, b) in plan().iter().enumerate() {
            for other in &plan()[..i] {
                assert!(
                    ((b.center - other.center).abs() - b.half - other.half).max_element() >= -0.001,
                    "overlap {:?} {:?}",
                    b.center,
                    other.center
                );
            }
            for x in -2..=2 {
                for z in -2..=2 {
                    let p = b.center + b.half * pt(x as f32, z as f32) * 0.499;
                    assert_eq!(boxue::grade(p), 0., "opening at {p:?}");
                    assert!(height(p) > 0.15);
                }
            }
        }
        for x in -6..=6 {
            for z in -210..=109 {
                assert_eq!(height(pt(x as f32, z as f32)), 0.);
            }
        }
    }
}
