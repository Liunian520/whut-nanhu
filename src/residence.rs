//! Residence entrances use the campus X/Z plane. The long axis of a wing
//! and the direction a visitor looks when arriving are independent.
use super::*;
use std::f32::consts::FRAC_PI_2;
use zhiyuan::PLACES;

#[derive(Clone, Copy)]
pub struct Entry {
    pub center: Vec2,
    pub yaw: f32,
    // Adjacent addresses on one canopy share an opening, with their
    // respective names and approach lanes on the sides nearest each wing.
    pub label: f32,
}
impl Entry {
    pub fn point(self, x: f32, z: f32) -> Vec2 {
        self.center + Vec2::from_angle(self.yaw).rotate(pt(x, z))
    }
    pub fn lane(self) -> f32 {
        self.label * 0.5
    }
    pub fn approach(self) -> Vec2 {
        self.point(self.lane(), 6.)
    }
}

// The gable at the street end is staggered. Setback is measured from the
// shorter of the two front edges along the wing axis. The two three-wing
// groups have two court mouths apiece.
#[derive(Clone, Copy)]
struct Court {
    north: usize,
    setback: f32,
    depth: f32,
}
const fn court(north: usize, setback: f32, depth: f32) -> Court {
    Court {
        north,
        setback,
        depth,
    }
}
const COURTS: [Court; 13] = [
    court(2, 1.7, 6.),
    court(4, 0.3, 6.),
    court(6, 0.4, 6.),
    // Low eaves in 56889 R recede between the first two pairs.
    court(14, 5.5, 6.),
    court(16, 5.5, 5.),
    court(18, 1.0, 16.),
    // L: canopy edge just beyond the west gables. A narrower roof
    // continues eastwards from the two one-storey porter rooms.
    court(20, 4.0, 5.6),
    court(22, 4.1, 22.),
    court(23, 4.1, 22.),
    court(25, 3.5, 23.),
    court(27, 2.7, 15.6),
    court(28, 2.7, 15.6),
    court(30, 2.8, 15.6),
];
impl Court {
    fn opening(self) -> (Entry, f32) {
        let a = PLACES[self.north];
        let b = PLACES[self.north + 1];
        let u = a.along();
        let gap = b.center - a.center;
        let east = self.north < 20;
        let edge = if east {
            (a.width * 0.5).min(gap.dot(u) + b.width * 0.5) - self.setback
        } else {
            (-a.width * 0.5).max(gap.dot(u) - b.width * 0.5) + self.setback
        };
        // The first Hui wing steps south before the gate.
        let south = a.depth * 0.5
            + if self.north == 14 {
                wing::HUI_RETURN
            } else {
                0.
            };
        let width = gap.dot(u.perp()) - south - b.depth * 0.5;
        let center = a.center + u * edge + u.perp() * (south + width * 0.5);
        (
            Entry {
                center,
                yaw: a.angle + if east { -FRAC_PI_2 } else { FRAC_PI_2 },
                label: 0.,
            },
            width,
        )
    }
    fn shared(self) -> bool {
        !matches!(self.north, 23 | 28)
    }
}

pub fn entry(i: usize) -> Entry {
    let p = PLACES[i];
    let (x, z, turn) = match i {
        // The tree-lined south walks meet the end bays here. These offsets
        // are estimates, as the old panorama does not show the thresholds.
        1 => (-16., p.depth * 0.5, 0.),
        8 => (16., p.depth * 0.5, 0.),
        9 => (-25., p.depth * 0.5, 0.),
        10 => (-18.5, p.depth * 0.5, 0.),
        11 => (-16., p.depth * 0.5, 0.),
        39 | 40 => return zhiyuan_court::Plan::of(i).gate(),
        42 => (16., -p.depth * 0.5, PI),
        _ => {
            let court = COURTS
                .into_iter()
                .find(|q| i == q.north || i == q.north + 1)
                .expect("unknown residence");
            let (mut e, _) = court.opening();
            if court.shared() {
                e.label = if (i == court.north) == (court.north < 20) {
                    2.65
                } else {
                    -2.65
                };
            }
            return e;
        }
    };
    Entry {
        center: p.center + Vec2::from_angle(p.angle).rotate(pt(x, z)),
        yaw: p.angle + turn,
        label: 0.,
    }
}

mod wing;
mod zhiyuan_court;

pub fn courtyard_height(p: Vec2) -> f32 {
    zhiyuan_court::grade(p)
}

pub fn court_center(i: usize) -> Vec2 {
    zhiyuan_court::Plan::of(i).center()
}

pub const SIGN_Z: f32 = 2.83;
pub const SIGN_Y: f32 = 3.91;
const STONE: u32 = 0xd8cbbb;
const IVORY: u32 = 0xebe9df;
const METAL: u32 = 0x394851;
const GLASS: u32 = 0x45748a;
const LAMP: u32 = 0xfff4cb;

impl Entry {
    pub fn sign_width(self) -> f32 {
        if self.label == 0. { 5.72 } else { 4.95 }
    }
}
fn reset(s: &mut Scene) {
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}
fn local_wall(s: &mut Scene, x: f32, z: f32, w: f32, d: f32) {
    let center = s.origin.xz() + Vec2::from_angle(s.yaw).rotate(pt(x, z));
    s.oriented_wall(center, s.yaw, w, d);
}

// Door on the wing wall after passing through the shared gate. Distance
// along the court is an estimate from the landing bays and porch returns.
pub fn lobby(i: usize) -> Option<Entry> {
    let p = PLACES[i];
    let e = entry(i);
    let run = match i {
        2 | 4 | 6 => 9.6,
        3 | 5 | 7 => 11.1,
        14 => 11.8,
        15 => 8.9,
        16 | 17 => 10.,
        18 | 19 => 8.2,
        20 | 21 => 11.9,
        22..=26 => 10.7,
        27..=31 => 8.1,
        39 | 40 => return Some(zhiyuan_court::Plan::of(i).door()),
        _ => return None,
    };
    let u = p.along();
    let along = (e.point(0., -run) - p.center).dot(u);
    let sign = (e.center - p.center).dot(u.perp()).signum();
    let center = p.center + u * along + u.perp() * sign * p.depth * 0.5;
    Some(Entry {
        center,
        yaw: p.angle + if sign > 0. { 0. } else { PI },
        label: 0.,
    })
}
pub const INNER_Z: f32 = 1.19;
pub const INNER_Y: f32 = 2.84;
fn inner_door(s: &mut Scene, i: usize, l: Entry) {
    s.yaw = l.yaw;
    s.origin = xyz(l.center, 0.);
    let color = sign_color(i);
    if matches!(i, 39 | 40) {
        s.origin.y = zhiyuan_court::SILL;
        s.cube(0., 0.032, 0.83, 4.24, 0.064, 0.28, METAL);
        for k in [-1., 1.] {
            s.cube(k * 0.67, 1.44, 0.697, 0.97, 0.08, 0.038, 0xd4e7e6);
            s.cube(k * 1.55, 1.44, 0.697, 0.69, 0.08, 0.038, 0xd4e7e6);
            s.cube(k * 2.24, 1.36, 0.931, 0.13, 0.19, 0.05, 0x335259);
            s.cube(k * 2.24, 1.305, 0.962, 0.08, 0.024, 0.02, 0x85ddb8);
            for j in 0..6 {
                s.cube(
                    k * 2.49,
                    1.4,
                    0.24 + j as f32 * 0.13,
                    0.082,
                    2.73,
                    0.059,
                    0x9f7c57,
                );
            }
        }
    } else {
        s.floor(0., 2.35, 5.8, 4.6, 0.067, 0xd5d7cc);
    }
    s.cube(0., 1.59, 0.26, 4.65, 3.18, 0.52, 0xb9b3aa);
    // Narrow slices keep the approach clear on the tilted western rows.
    for j in -3..=3 {
        local_wall(s, j as f32 * 0.67, 0.33, 0.67, 0.66);
    }
    s.cube(0., 1.26, 0.56, 3.96, 2.52, 0.16, 0x244860);
    for x in [-1.96, -1.17, 0., 1.17, 1.96] {
        s.cube(x, 1.26, 0.69, 0.083, 2.52, 0.11, METAL);
    }
    for k in [-1., 1.] {
        s.cube(k * 0.17, 1.15, 0.78, 0.047, 0.58, 0.12, IVORY);
        s.cube(k * 2.25, 1.64, 0.52, 0.43, 3.28, 0.65, STONE);
        s.cube(k * 2.25, 1.34, 0.86, 0.21, 0.29, 0.1, METAL);
        s.cube(k * 1.87, 2.85, 1.07, 0.22, 0.32, 0.13, LAMP);
    }
    let trim = match i {
        2..=7 | 14..=19 => 0x8b6246,
        27..=31 => METAL,
        _ => IVORY,
    };
    for side in [-1., 1.] {
        s.cube(side * 2.06, 1.3, 0.89, 0.083, 2.6, 0.095, trim);
        s.cube(side * 1.54, 0.21, 0.68, 0.72, 0.36, 0.092, trim);
    }
    s.cube(0., 1.42, 0.663, 3.88, 0.079, 0.025, 0x9bbdcd);
    s.cube(0., 3.27, 0.93, 5.35, 0.24, 1.98, IVORY);
    s.cube(0., 3.26, 1.93, 5.37, 0.145, 0.09, trim);
    s.cube(0., INNER_Y, 0.91, 3.3, 0.66, 0.53, color);
    if i > 11 {
        s.board(
            PLACES[i].name,
            vec3(0., INNER_Y, INNER_Z),
            3.21,
            0.59,
            color,
        );
    }
    reset(s);
}

fn sign_color(i: usize) -> u32 {
    match i {
        1..=11 => 0x1d3943,
        14..=19 => 0x903931,
        20..=26 => 0x23605d,
        _ => 0x27547a,
    }
}
fn front_edge(i: usize) -> f32 {
    match i {
        20 | 21 => 2.1,
        22..=26 => 3.3,
        14..=19 | 27..=31 => 0.3,
        _ => 0.,
    }
}
fn plate(s: &mut Scene, i: usize) {
    let e = entry(i);
    let color = sign_color(i);
    let w = e.sign_width();
    let face = front_edge(i) + SIGN_Z;
    s.cube(e.label, SIGN_Y, face - 0.095, w + 0.13, 1.08, 0.16, color);
    if i > 11 {
        s.board(PLACES[i].name, vec3(e.label, SIGN_Y, face), w, 0.97, color);
    }
}

// Shared low porches open through to the court. The flanking porter rooms
// are solid. The gate leaves are slid to the sides of the central passage.
fn portal(s: &mut Scene, i: usize, e: Entry, width: f32, depth: f32) {
    s.origin = xyz(e.center, 0.);
    s.yaw = e.yaw;
    let through = depth > 0.;
    let trim = match i {
        1..=8 | 14..=19 => 0x9c5541,
        9..=11 => 0xc06444,
        27..=31 => 0x515e61,
        _ => 0xc9b187,
    };
    let span = match i {
        14..=19 => width - 1.,
        20 => 14.2,
        21..=26 => 12.5,
        27..=31 => 14.,
        _ if through => 11.4,
        _ => 10.4,
    };
    let roof = if matches!(i, 27..=31) {
        0x94a39c
    } else {
        0xaaa79a
    };
    s.floor(0., 3.7, span, 8., 0.04, 0xd5d7cc);
    s.floor(0., 3.62, 5.94, 8., 0.043, 0xe9deca);
    for k in [-1., 1.] {
        s.floor(k * 3.04, 3.65, 0.13, 7.95, 0.048, 0x666c6b);
        if through {
            let w = width * 0.5 - 3.48;
            let x = k * (3.48 + w * 0.5);
            let d = depth.min(5.6);
            local_wall(s, x, -d * 0.5, w, d);
            s.cube(x, 1.71, -d * 0.5, w, 3.42, d, STONE);
            s.cube(x, 0.39, 0.06, w, 0.78, 0.15, trim);
            s.cube(x + k * 0.4, 2., 0.075, w - 1.94, 1.98, 0.16, GLASS);
            for m in [-1., 0., 1.] {
                s.cube(
                    x + k * 0.4 + m * (w * 0.5 - 1.),
                    2.,
                    0.185,
                    0.09,
                    2.11,
                    0.1,
                    IVORY,
                );
            }
            s.cube(x, 1.06, 0.14, w - 0.2, 0.13, 0.36, IVORY);
            s.cube(x, 3.37, 0.28, w, 0.18, 0.75, trim);
            s.cube(3.51 * k, 1.94, -d * 0.5, 0.15, 1.66, d * 0.69, GLASS);
            if depth > 8. {
                for j in 1..=3 {
                    let z = -depth * j as f32 / 3. + 0.21;
                    s.cube(k * (width * 0.5 - 2.63), 1.76, z, 0.38, 3.52, 0.38, STONE);
                    local_wall(s, k * (width * 0.5 - 2.63), z, 0.38, 0.38);
                }
            }
        }
        // Glazed leaves have a clear centre when retracted.
        let x = if through { k * 2.98 } else { k * 1.53 };
        let w = if through { 0.98 } else { 3.02 };
        s.cube(x, 1.45, 0.16, w, 2.9, 0.12, 0x244860);
        s.cube(x, 1.27, 0.242, w, 0.135, 0.052, 0x9bbdcd);
        for m in [-1., 1.] {
            s.cube(x + m * w * 0.5, 1.46, 0.24, 0.09, 2.92, 0.11, METAL);
        }
        s.cube(
            x - k * (w * 0.5 - 0.19),
            1.21,
            0.34,
            0.046,
            0.75,
            0.1,
            IVORY,
        );
        if through {
            local_wall(s, k * 3., 0.23, 1.04, 0.32);
        }
        s.cube(k * 3.42, 1.72, 0.2, 0.47, 3.44, 0.62, trim);
        s.cube(k * 4.33, 1.72, 0.21, 1.39, 3.44, 0.56, IVORY);
        s.cube(k * 4.34, 2.79, 0.57, 0.27, 0.55, 0.17, METAL);
        s.cube(k * 4.34, 2.79, 0.68, 0.18, 0.43, 0.06, LAMP);
        s.cube(k * 3.2, 1.38, 0.59, 0.24, 0.42, 0.17, METAL);
        s.cube(k * 3.2, 1.43, 0.69, 0.155, 0.17, 0.04, 0x83b9c2);
        if through {
            s.cube(k * 5.38, 1.73, 2.18, 0.33, 3.46, 0.37, IVORY);
            s.cube(k * 5.38, 0.34, 2.18, 0.47, 0.68, 0.49, trim);
            local_wall(s, k * 5.38, 2.18, 0.48, 0.5);
        }
    }
    s.cube(0., 3.17, 0.21, 6.5, 0.56, 0.26, GLASS);
    for x in [-2., 0., 2.] {
        s.cube(x, 3.16, 0.37, 0.09, 0.55, 0.12, METAL);
    }
    s.cube(0., 2.94, 0.26, 6.57, 0.09, 0.24, METAL);
    s.cube(0., 3.47, 1.28, span, 0.23, 3.35, IVORY);
    s.cube(
        0.,
        3.94,
        2.52 + front_edge(i),
        span - 0.23,
        0.96,
        0.33,
        trim,
    );
    s.cube(
        0.,
        4.48,
        2.57 + front_edge(i),
        span + 0.07,
        0.12,
        0.67,
        IVORY,
    );
    for x in [-2.5, 0., 2.5] {
        s.cube(x, 3.337, 1.52, 0.65, 0.04, 0.32, LAMP);
    }
    // Yue's long, projecting flat canopy is visible below both gables
    // in the L face. Hui has a shallower, continuous lintel to the returns.
    match i {
        20..=26 => {
            let tip = 2.57 + front_edge(i);
            let post = if i == 20 { 6.14 } else { 5.38 };
            s.cube(0., 3.49, (tip + 2.52) * 0.5, span, 0.22, tip - 2.5, IVORY);
            s.cube(0., 3.43, tip, span + 0.24, 0.19, 0.19, STONE);
            for k in [-1., 1.] {
                s.cube(k * post, 1.72, tip - 0.58, 0.36, 3.44, 0.4, IVORY);
                local_wall(s, k * post, tip - 0.58, 0.36, 0.4);
                s.cube(
                    k * post,
                    3.24,
                    (tip + 1.87) * 0.5,
                    0.32,
                    0.29,
                    tip - 1.45,
                    IVORY,
                );
                if i == 20 {
                    // Two open slots and a narrow central rib in the flat roof.
                    s.floor(k * 3.12, 2.38, 5.46, 4.32, 3.616, 0xc4c7c3);
                    s.cube(k * 0.46, 3.66, 2.39, 0.18, 0.12, 4.46, IVORY);
                }
            }
        }
        14..=19 => {
            s.cube(0., 4.6, 1.26, span + 0.38, 0.24, 3.12, STONE);
            for k in [-1., 1.] {
                let w = (span - 11.) * 0.5;
                s.cube(k * (5.48 + w * 0.5), 3.91, 2.73, w, 0.42, 0.13, IVORY);
            }
        }
        27..=31 => {
            s.cube(0., 4.74, 0.84, span + 0.42, 0.56, 4.38, METAL);
            for k in [-1., 1.] {
                s.cube(k * 6.5, 2.28, 1.13, 1.14, 4.56, 3.12, 0x797d7b);
                local_wall(s, k * 6.5, 1.13, 1.14, 3.12);
                for j in -2..=2 {
                    s.cube(
                        k * 6.5 + 0.22 * j as f32,
                        2.26,
                        2.75,
                        0.088,
                        4.5,
                        0.17,
                        STONE,
                    );
                }
            }
        }
        _ => (),
    }
    if through {
        s.cube(
            0.,
            3.54,
            -depth * 0.5,
            width + 0.32,
            0.32,
            depth + 0.74,
            IVORY,
        );
        s.floor(0., -depth * 0.5, width - 0.3, depth - 0.2, 3.716, roof);
        for k in [-1., 1.] {
            s.cube(
                0.,
                3.88,
                -depth * 0.5 + k * depth * 0.5,
                width,
                0.38,
                0.16,
                STONE,
            );
        }
        if i == 18 || i == 20 {
            porch_extension(s, i, depth);
        } else if depth > 8. {
            let len = depth - 4.;
            s.cube(0., 3.88, -depth * 0.55, 5.83, 0.39, len, 0x83b9c2);
            for j in 0..=5 {
                s.cube(
                    0.,
                    4.12,
                    -depth * 0.55 + len * (j as f32 * 0.2 - 0.5),
                    6.,
                    0.13,
                    0.15,
                    IVORY,
                );
            }
        }
    }
}
// Beyond the lintel the two visible roofs have different footprints.
// Hui 5/6 has a long striped roof. Yue 1/2 narrows at the two side rooms.
fn porch_extension(s: &mut Scene, i: usize, depth: f32) {
    let hui = i == 18;
    let (w, len) = if hui { (16., 24.) } else { (15.4, 14.6) };
    let z = -depth - len * 0.5;
    s.cube(0., 3.54, z, w, 0.32, len, IVORY);
    s.floor(
        0.,
        z,
        w - 0.25,
        len - 0.15,
        3.72,
        if hui { 0x9c8d79 } else { 0xd8d9cf },
    );
    for k in [-1., 1.] {
        s.cube(k * (w * 0.5 - 0.1), 3.87, z, 0.18, 0.43, len, IVORY);
        for j in 1..=2 {
            let x = k * (w * 0.5 - 0.5);
            // Keep the first column clear of both turns to the lobby.
            let t = if !hui && j == 1 { 0.28 } else { j as f32 * 0.5 };
            let pz = -depth - len * t + 0.45;
            s.cube(x, 1.7, pz, 0.37, 3.4, 0.37, STONE);
            local_wall(s, x, pz, 0.38, 0.38);
        }
    }
    if hui {
        for j in -3..=3 {
            s.cube(j as f32 * 2.16, 3.82, z, 0.19, 0.21, len, STONE);
        }
        s.cube(0., 3.89, z - len * 0.5, w, 0.54, 0.22, STONE);
    } else {
        for k in [-1., 1.] {
            let x = k * (w * 0.5 - 1.06);
            s.floor(x, z, 1.13, len - 0.74, 3.74, METAL);
            for j in -2..=2 {
                s.cube(x, 3.81, z + j as f32 * 2.9, 1.36, 0.18, 0.17, IVORY);
            }
        }
    }
}

fn court_yard(s: &mut Scene, i: usize, e: Entry, width: f32, depth: f32, len: f32) {
    portal(s, i, e, width, depth);
    // Keep the entrance axis open to the rear. Side planting is confined to
    // the part of the court beyond the end of the porch.
    s.floor(0., -len * 0.5, width, len, 0.028, 0xd5d7cc);
    s.floor(0., -len * 0.5, 5.87, len, 0.035, 0xe9deca);
    let start = match i {
        18 => 43.,
        20 => 24.,
        _ => (depth + 3.).max(15.),
    };
    let l = len - start - 2.;
    for side in [-1., 1.] {
        let x = side * (width * 0.25 + 0.7);
        let w = (width * 0.5 - 6.7).clamp(1.7, 4.);
        if l < 5. {
            continue;
        }
        let z = -start - l * 0.5;
        s.floor(x, z, w + 0.48, l, 0.051, 0xa19d90);
        s.floor(x, z, w, l - 0.42, 0.062, 0x759459);
        for j in 0..(l / 9.).ceil() as i32 {
            let p = e.point(x, -start - l * (j as f32 + 0.5) / (l / 9.).ceil());
            reset(s);
            if clear(&s.walls, p, 1.45) {
                s.scaled_tree(p.x, p.y, i as i32 + j, 0.7);
            }
            s.origin = xyz(e.center, 0.);
            s.yaw = e.yaw;
        }
    }
    reset(s);
}

// Connect the centre of each actual opening to the front walk. The long
// axes of the bars are not arrival lanes.
fn walks(s: &mut Scene) {
    for (i, x) in [
        (2, -505.),
        (4, -468.),
        (6, -428.),
        (14, -431.),
        (16, -451.),
        (18, -441.),
        (39, -250.),
        (40, -250.),
    ] {
        let e = entry(i);
        let n = -dir(e.yaw);
        campus::road(
            s,
            e.point(0., 2.),
            e.center + n * ((x - e.center.x) / n.x),
            4.9,
        );
    }
    for i in [20, 22, 24, 25, 27, 29, 30] {
        let e = entry(i);
        let x = 254. - (e.center.y - 412.).max(0.) * 5. / 316.;
        campus::road(s, e.point(0., 2.), pt(x, e.center.y), 5.4);
    }
    for (i, edge) in [(1, -518.), (10, -390.), (11, -396.)] {
        let e = entry(i);
        let a = e.approach();
        let u = PLACES[i].along();
        campus::road(s, a - u * 8., a + u * ((edge - a.x) / u.x), 3.8);
    }
    campus::road(s, entry(42).approach(), pt(-338., -3.), 4.4);
    // Cross walks lie in the gaps between compounds.
    for (z, x) in [(190., 377.), (325., 363.), (548., 349.), (642., 342.)] {
        campus::road(
            s,
            pt(254. - (z - 412_f32).max(0.) * 5. / 316., z),
            pt(x, z),
            4.6,
        );
    }
    for (i, x) in [(15, -442.), (17, -452.), (19, -430.)] {
        let p = PLACES[i];
        let a = p.center + p.along().perp() * (p.depth * 0.5 + 8.);
        campus::road(
            s,
            a - p.along() * (p.width * 0.5 + 2.),
            a + p.along() * ((x - a.x) / p.along().x),
            4.,
        );
    }
}
fn gardens(s: &mut Scene) {
    // Rows on the court side of the Hui road bend with the frontage.
    // Leave breaks across every gate and branch path.
    for (from, to) in [
        (pt(-418., 169.), pt(-437., 228.)),
        (pt(-437., 228.), pt(-449., 291.)),
        (pt(-449., 291.), pt(-443., 365.)),
        (pt(-443., 365.), pt(-425., 422.)),
        // Long band of canopy along the gables on the R face.
        (pt(-522., -205.), pt(-491., -139.)),
        (pt(-491., -139.), pt(-462., -83.)),
        (pt(-462., -83.), pt(-411., 17.)),
        (pt(-452., -89.), pt(-401., -93.)),
        (pt(-482., -169.), pt(-518., -164.)),
        (pt(-382., 48.), pt(-266., 48.)),
        // Two rows flanking the crosswalk between Zhiyuan 12 and 13.
        (pt(-312., -37.2), pt(-259., -37.2)),
        (pt(-310., -24.8), pt(-259., -24.8)),
        (pt(-382., 7.), pt(-348., 7.)),
        (pt(284., 183.), pt(346., 183.)),
        (pt(281., 318.), pt(338., 318.)),
        (pt(275., 543.), pt(324., 543.)),
        (pt(337., 430.), pt(334., 626.)),
    ] {
        let count = (from.distance(to) / 8.).round() as i32;
        for j in 0..count {
            let p = from.lerp(to, (j as f32 + 0.5) / count as f32);
            if !clear(&s.walls, p, 3.6)
                || reserved(p)
                || s.roads.iter().any(|r| {
                    let d = r.b - r.a;
                    p.distance(r.a + d * ((p - r.a).dot(d) / d.length_squared()).clamp(0., 1.))
                        < r.width * 0.5 + 1.3
                })
            {
                continue;
            }
            if campus::grade(p) > 0. {
                continue;
            }
            if p.x < -410. && p.y < 20. {
                s.scaled_tree(p.x, p.y, [1, 4, 7, 6][j as usize % 4], 1.08);
            } else {
                s.scaled_tree(p.x, p.y, j + 2, 0.94);
            }
        }
    }
}
pub fn walk(i: usize) -> (Vec2, Vec2) {
    let e = entry(i);
    // Leave a separate strip for the arriving player on each side.
    let lane = if e.label == 0. { 0.95 } else { e.lane() * 0.38 };
    (
        e.point(lane, if i < 20 { 17. } else { 10. }),
        e.point(lane, -14.),
    )
}

pub fn build(s: &mut Scene) {
    for i in buildings::dorm_ids() {
        if matches!(i, 39 | 40) {
            zhiyuan_court::Plan::of(i).build(s);
        } else {
            wing::main_wing(s, i);
        }
    }
    for i in [27, 28, 30] {
        wing::eastern_link(s, i);
    }
    for q in COURTS {
        let i = q.north;
        let (e, width) = q.opening();
        let len = match i {
            2 | 4 | 6 => 39.,
            14 => 41.,
            16 => 45.,
            18 => 62.,
            20 => 73.,
            22 | 23 => 61.,
            25 => 57.,
            27 | 28 => 34.,
            30 => 29.,
            _ => unreachable!(),
        };
        court_yard(s, i, e, width, q.depth, len);
    }
    for i in [1, 8, 9, 10, 11, 42] {
        portal(s, i, entry(i), 0., 0.);
        reset(s);
    }
    for i in buildings::dorm_ids() {
        let e = entry(i);
        s.origin = xyz(e.center, 0.);
        s.yaw = e.yaw;
        plate(s, i);
        reset(s);
        if let Some(l) = lobby(i) {
            inner_door(s, i, l);
        }
    }
    walks(s);
    gardens(s);
    for i in buildings::dorm_ids() {
        // The L face shows a clear apron across both yellow gables.
        if matches!(i, 20 | 21 | 39 | 40) {
            continue;
        }
        let b = PLACES[i];
        for k in [-1., 1.] {
            let p = if !(12..39).contains(&i) {
                b.center
                    + b.along() * k * (b.width * 0.5 - 6.)
                    + b.along().perp()
                        * (b.depth * 0.5 + if matches!(i, 1 | 10 | 11) { 3.1 } else { 4. })
            } else {
                let sign = if i < 20 { 1. } else { -1. };
                b.center + b.along() * sign * (b.width * 0.5 + 5.) + b.along().perp() * k * 5.6
            };
            if clear(&s.walls, p, 2.6) && !reserved(p) && campus::grade(p) == 0. {
                s.scaled_tree(p.x, p.y, i as i32, 0.89);
            }
        }
    }
}
pub fn reserved(p: Vec2) -> bool {
    buildings::dorm_ids().any(|i| {
        let e = entry(i);
        let delta = p - e.center;
        let inward = dir(e.yaw);
        (-18.0..=2.0).contains(&delta.dot(inward)) && delta.dot(inward.perp()).abs() < 6.4
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn yue_entry_lines_up_with_the_two_west_gables() {
        let (gate, gap) = COURTS.iter().find(|q| q.north == 20).unwrap().opening();
        let (a, b) = (PLACES[20], PLACES[21]);
        let apron = gate.point(0., SIGN_Z + front_edge(20));
        for p in [a, b] {
            let projection = p.center.x - p.width * 0.5 - apron.x;
            assert!((0.3..1.6).contains(&projection));
        }
        assert!((gate.center.y - gap * 0.5 - a.center.y - a.depth * 0.5).abs() < 0.01);
        assert!((gate.center.y + gap * 0.5 - b.center.y + b.depth * 0.5).abs() < 0.01);
    }

    #[test]
    fn hui_first_gate_begins_at_the_return() {
        let (e, gap) = COURTS.iter().find(|q| q.north == 14).unwrap().opening();
        let a = PLACES[14];
        let b = PLACES[15];
        let n = a.along().perp();
        assert!(
            ((e.center - a.center).dot(n) - a.depth * 0.5 - wing::HUI_RETURN - gap * 0.5).abs()
                < 0.01
        );
        assert!(((b.center - e.center).dot(n) - b.depth * 0.5 - gap * 0.5).abs() < 0.01);
    }

    #[test]
    fn routes_reach_both_sides_of_shared_gates() {
        let s = world();
        let mut bad = Vec::new();
        for i in buildings::dorm_ids() {
            let e = entry(i);
            let p = PLACES[i];
            let a = e.approach();
            assert!(clear(&s.walls, a, 2.2), "{}", p.name);
            for r in [2.2, 0.38] {
                let path = route(&s.walls, pt(-395., 101.), a, r);
                if path.windows(2).any(|w| !open_line(&s.walls, w[0], w[1], r)) {
                    bad.push((p.name, r));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }

    #[test]
    fn pedestrian_lines_clear_the_gate_and_arrival_positions() {
        let s = world();
        for i in buildings::dorm_ids().filter(|i| (14..=31).contains(i)) {
            let (a, b) = walk(i);
            let p = PLACES[i];
            assert!(open_line(&s.walls, a, b, 0.38), "{}", p.name);
            let dx = (p.approach() - a).dot((b - a).normalize().perp()).abs();
            assert!(dx > 0.75, "{}", p.name);
        }
    }
    #[test]
    fn labels_line_up_with_court_sides() {
        let mut gates = Vec::new();
        for i in buildings::dorm_ids() {
            let e = entry(i);
            let b = PLACES[i];
            if !gates.contains(&e.center) {
                gates.push(e.center);
            }
            let label = e.point(e.label, SIGN_Z + front_edge(i));
            assert!(e.approach().distance(b.approach()) < 0.01);
            if e.label.abs() > 0. {
                assert!(
                    label.distance(b.center)
                        < e.point(-e.label, SIGN_Z + front_edge(i)).distance(b.center),
                    "{}",
                    b.name
                );
            }
            if matches!(i, 2..=7 | 14..=19 | 39 | 40) {
                assert!(dir(e.yaw).x < -0.96);
            } else if matches!(i, 20..=31) {
                assert!(dir(e.yaw).x > 0.99);
            }
        }
        assert_eq!(gates.len(), 21);
    }
}
