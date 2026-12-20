//! Playable ground floor and two outdoor reading areas.
use super::*;
use traversal::Solid;
mod envelope;
mod houde;
const BLUE: u32 = 0x27547a;
const BRASS: u32 = 0xc49d65;
const OAK: u32 = 0x966941;
const GREY: u32 = 0xaba89f;
const IVORY: u32 = 0xe1d9cc;
const FRAME: u32 = 0x364553;
const GLASS: u32 = 0x45748a;
const LIGHT: u32 = 0xfff4cb;
// Offset from the historical campus origin. All hall, door and stair
// geometry is specified in metres relative to this one centre.
pub const CENTER: Vec2 = Vec2::new(-3.25, -1.);
pub const DOOR: f32 = 34.55;
pub const DECK: f32 = 5.4;
pub const HALF_WIDTH: f32 = 43.25;
pub const HALF_DEPTH: f32 = 36.;
pub const HEIGHT: f32 = 55.6;
pub const APRON: f32 = 48.;
pub const STAIR_END: f32 = 63.;
pub const BASE_X: f32 = 66.;
pub const STAIR_X: f32 = 10.8;
pub const SIGN_HEIGHT: f32 = DECK + 4.12;
pub const SIGN_Z: f32 = 36.39;
pub const SQUARE_Z: f32 = 76.;
pub const ARRIVAL: f32 = STAIR_END + 4.;
pub(crate) use houde::beds;
pub use houde::square;

pub fn map_footprint(mid: Vec2, k: f32) {
    let origin = mid + CENTER * k;
    let rect = |x: f32, z: f32, w: f32, d: f32, n| {
        let p = origin + pt(x - w * 0.5, z - d * 0.5) * k;
        draw_rectangle(p.x, p.y, w * k, d * k, c(n));
    };
    rect(0., 0., 2. * BASE_X, 2. * STAIR_END, 0x80966b);
    rect(0., 0., 2. * houde::PLANTER, 2. * STAIR_END, 0xc5bba2);
    rect(0., 0., 2. * STAIR_X, 2. * STAIR_END, 0xe2dacf);
    rect(0., 0., 105., 2. * APRON, 0xd1cbbc);
    rect(0., 0., HALF_WIDTH * 2., HALF_DEPTH * 2., 0x586c76);
    rect(0., 0., 45., 27., 0x9dbcca);
}

#[derive(Default)]
pub struct Library {
    pub open: bool,
    pub slide: f32,
    pub checked_out: bool,
}
impl Library {
    pub fn step(&mut self, dt: f32) {
        self.slide += if self.open { dt * 1.6 } else { -dt * 1.6 };
        self.slide = self.slide.clamp(0., 1.);
    }
    fn panes(&self) -> impl Iterator<Item = Vec2> {
        let x = 1.23 + self.slide * 2.53;
        [-1., 1.]
            .into_iter()
            .flat_map(move |k| [pt(x, k * DOOR), pt(-x, k * DOOR)])
    }
    pub fn contacts(&self, out: &mut Vec<Solid>) {
        for p in self.panes() {
            out.push(Solid::new(
                CENTER + p,
                0.,
                pt(2.46, 0.16),
                DECK,
                DECK + 3.45,
            ));
        }
    }
    pub fn draw(&self, s: &mut Scene, eye: Vec2) {
        s.origin = xyz(CENTER, DECK);
        let eye = eye - CENTER;
        s.yaw = 0.;
        for p in self.panes() {
            if eye.distance_squared(p) > 76. * 76. {
                continue;
            }
            let (x, z) = (p.x, p.y);
            s.cube(x, 1.72, z, 2.44, 3.44, 0.1, 0x36637a);
            for k in [-1., 1.] {
                s.cube(x + k * 1.191, 1.72, z, 0.073, 3.44, 0.164, FRAME);
                s.cube(x, 1.73 + k * 1.66, z, 2.42, 0.125, 0.16, FRAME);
                s.cube(x, 1.49, z + k * 0.053, 2.4, 0.145, 0.02, BLUE);
                s.cube(x, 1.59, z + k * 0.053, 2.4, 0.025, 0.02, BRASS);
                s.cube(
                    x - x.signum() * 1.04,
                    1.12,
                    z + k * 0.105,
                    0.045,
                    0.68,
                    0.048,
                    0xc2c4b9,
                );
            }
        }
        if !self.checked_out && eye.distance_squared(pt(0., 26.)) < 36. * 36. {
            s.cube(0.13, 1.067, 26., 0.48, 0.095, 0.32, 0xf5ead7);
            s.cube(0.13, 1.125, 26., 0.494, 0.021, 0.337, BLUE);
            s.cube(0.13, 1.138, 26., 0.25, 0.007, 0.072, BRASS);
        }
        s.origin = Vec3::ZERO;
    }
}
impl Game {
    pub fn in_doorway(&self) -> bool {
        let q = self.p - CENTER;
        q.x.abs() < 2.86 && (q.y.abs() - DOOR).abs() < 1.28
    }
    pub fn library_hint(&self) -> Option<&'static str> {
        if (self.h - DECK).abs() > 0.34 || self.bird || self.incident.is_some() {
            return None;
        }
        let q = self.p - CENTER;
        if q.x.abs() < 3.4 && (q.y.abs() - DOOR).abs() < 3.1 {
            return Some(if self.library.open {
                "G   关闭玻璃门"
            } else {
                "G   打开玻璃门"
            });
        }
        if q.x.abs() < 3.3 && (q.y - 26.).abs() < 2.36 {
            return Some(if self.library.checked_out {
                "G   归还图书"
            } else {
                "G   借阅图书"
            });
        }
        None
    }
    pub fn library_action(&mut self) -> bool {
        if self.library_hint().is_none() {
            return false;
        }
        if self.bike || self.driving {
            self.say("请下车后再进入".into());
            return true;
        }
        if (self.p - CENTER).y.abs() > 30. {
            if self.library.open && self.in_doorway() {
                self.say("请先离开门轨".into());
                return true;
            }
            self.library.open = !self.library.open;
            self.say(
                if self.library.open {
                    "图书馆   /   玻璃门打开"
                } else {
                    "图书馆   /   玻璃门关闭"
                }
                .into(),
            );
        } else {
            self.library.checked_out = !self.library.checked_out;
            self.say(
                if self.library.checked_out {
                    "已借阅   /   校园植物图鉴"
                } else {
                    "已归还   /   校园植物图鉴"
                }
                .into(),
            );
        }
        true
    }
}

fn lobby(s: &mut Scene) {
    s.floor(0., 0., 31., 69., 0.025, 0xe9deca);
    s.cube(0., 4.91, 0., 31., 0.19, 69., IVORY);
    let mut rng = light::Seed(850);
    for k in [-1., 1.] {
        s.cube(k * 26.75, 2.55, 0., 22.5, 5.1, 64.8, GLASS);
        s.cube(k * 15.51, 2.55, 0., 0.23, 5.1, 69., GLASS);
        s.cube(k * 15.37, 2.5, 0., 0.32, 5., 69., GREY);
        for side in [-1., 1.] {
            let z = k * 34.18;
            let x = side * 8.98;
            s.cube(x, 2.5, z, 13.05, 5., 0.53, GLASS);
            s.cube(side * 2.485, 1.8, z, 0.095, 3.6, 0.71, FRAME);
            for j in 0..6 {
                s.cube(
                    side * (2.54 + j as f32 * 2.54),
                    2.4,
                    k * 34.91,
                    0.145,
                    4.8,
                    0.91,
                    0x90999b,
                );
            }
        }
        s.cube(0., 4.2, k * 34.27, 5., 1.54, 0.5, FRAME);
        for side in [-1., 1.] {
            s.cube(0., 4.2, k * 34.27 + side * 0.26, 4.8, 0.89, 0.058, BLUE);
            s.cube(0., 3.62, k * 34.27 + side * 0.29, 4.7, 0.046, 0.11, LIGHT);
        }
        for j in -5..=5 {
            let z = j as f32 * 5.83;
            s.cube(6.3 * k, 4.786, z, 7., 0.085, 0.37, LIGHT);
            s.cube(k * 4.58, 2.36, z, 0.43, 4.72, 0.44, IVORY);
            s.cube(k * 4.58, 0.48, z, 0.48, 0.96, 0.49, GREY);
            s.cube(k * 4.58, 4.41, z, 0.74, 0.61, 0.74, OAK);
        }
        for j in -3..=3 {
            let z = 6.96 * j as f32;
            let x = k * 10.78;
            s.cube(x, 1.16, z, 7.34, 2.32, 0.18, OAK);
            for side in [-1., 1.] {
                s.cube(x + side * 3.67, 1.16, z, 0.11, 2.36, 0.89, OAK);
            }
            for row in 0..6 {
                let y = row as f32 * 0.452 + 0.078;
                s.cube(x, y, z, 7.32, 0.073, 0.88, OAK);
                if row == 5 {
                    continue;
                }
                for i in 0..25 {
                    let h = 0.238 + rng.unit() * 0.162;
                    let n = [0x425a71, 0x864a38, 0x3a655d, 0xb29167, 0xe4d9bf, 0x384053]
                        [(rng.unit() * 6.) as usize];
                    s.cube(
                        x - 3.486 + i as f32 * 0.29,
                        y + h * 0.5 + 0.037,
                        z,
                        0.263,
                        h,
                        0.72,
                        n,
                    );
                }
            }
        }
        for z in [26.9, -27.1] {
            let x = k * 9.8;
            s.cube(x, 0.825, z, 6., 0.105, 1.46, OAK);
            for m in [-1., 1.] {
                s.cube(x + m * 2.83, 0.399, z, 0.14, 0.8, 1.39, FRAME);
                for j in -1..=1 {
                    let a = x + j as f32 * 1.85;
                    s.cube(a, 0.45, z + m * 1.14, 0.62, 0.106, 0.59, BRASS);
                    s.cube(a, 0.23, z + m * 1.14, 0.094, 0.46, 0.09, FRAME);
                    s.cube(a, 0.67, z + m * 1.41, 0.62, 0.51, 0.078, OAK);
                }
            }
        }
    }
    s.board("南湖图书馆", vec3(0., 4.18, 34.59), 4.35, 0.82, BLUE);
    s.cube(0., 0.5, 26., 5.8, 1., 1.33, OAK);
    s.cube(0., 1., 26., 5.94, 0.055, 1.43, IVORY);
    s.board("图书借还", vec3(0., 0.592, 26.686), 2.85, 0.56, BLUE);
    for k in [-1., 1.] {
        s.cube(k * 1.65, 1.23, 26., 0.098, 0.4, 0.087, FRAME);
        s.cube(k * 1.65, 1.44, 26., 0.74, 0.47, 0.09, FRAME);
        s.cube(k * 1.65, 1.44, 26.052, 0.676, 0.411, 0.02, 0x82b4c7);
        for j in 0..3 {
            s.cube(
                k * 1.65,
                1.51 - j as f32 * 0.086,
                26.067,
                0.435,
                0.019,
                0.008,
                IVORY,
            );
        }
    }
    // Slatted canopy and broad stone planter adjoining the library awning.
    s.cube(-10., 0.495, 44.05, 5.75, 0.99, 2.67, 0x9c9b91);
    s.cube(-10., 1.019, 44.05, 5.89, 0.082, 2.72, IVORY);
    s.cube(-10., 3.162, 40.62, 5.78, 0.276, 4.24, FRAME);
    for j in -12..=12 {
        s.cube(-10. + j as f32 * 0.204, 1.54, 42.63, 0.15, 3.08, 0.18, OAK);
    }
    s.cube(-10., 4.035, 38.42, 5.64, 1.47, 0.16, GREY);
    s.cube(-10., 4.42, 38.517, 5.64, 0.065, 0.04, BRASS);
    for k in [-1., 1.] {
        s.cube(-10. + k * 2.64, 1.552, 42.5, 0.21, 3.104, 0.263, FRAME);
        s.cube(-10. + k * 2.64, 1.552, 38.72, 0.21, 3.104, 0.263, FRAME);
        s.cube(-10. + k * 2.63, 1.262, 44.06, 0.48, 0.43, 2.6, 0x61703b);
        s.cube(10. + k * 2.06, 1.66, 42.7, 0.19, 3.32, 0.21, FRAME);
        s.cube(10. + k * 2.06, 1.66, 39.16, 0.19, 3.32, 0.21, FRAME);
        for j in 0..5 {
            s.cube(
                -10. + k * 2.62,
                1.46,
                43.06 + j as f32 * 0.49,
                0.47,
                0.22,
                0.45,
                0x516933,
            );
        }
    }
    s.cube(10., 3.17, 40.92, 4.54, 0.26, 4.41, FRAME);
    for x in [-10., 10.] {
        for j in -8..=8 {
            s.cube(x + j as f32 * 0.248, 2.994, 40.77, 0.182, 0.07, 3.98, OAK);
        }
    }
    // Reading rail and long shared table with real overhead clearances.
    for (z, h, d) in [(44.1, 1.405, 0.58), (40.94, 0.817, 1.62)] {
        s.cube(10., h + 0.052, z, 4.42, 0.104, d, OAK);
        s.cube(10., h + 0.052, z + d * 0.5, 4.43, 0.062, 0.023, BRASS);
        for side in [-1., 1.] {
            s.cube(10. + side * 1.94, h * 0.5, z, 0.13, h, d, FRAME);
            s.cube(10. + side * 1.94, 0.046, z, 0.57, 0.092, d + 0.18, GREY);
        }
    }
}

pub fn build(s: &mut Scene) {
    s.wall(CENTER.x, CENTER.y, BASE_X * 2., STAIR_END * 2.);
    s.origin = xyz(CENTER, 0.);
    houde::podium(s);
    s.origin = xyz(CENTER, DECK);
    lobby(s);
    envelope::build(s);
    s.origin = Vec3::ZERO;
}
