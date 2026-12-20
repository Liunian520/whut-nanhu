//! Traced wings in campus metres. See docs/SURVEY.md for evidence and uncertainty.
use super::*;
use zhiyuan::PLACES;

impl Scene {
    // Route and inset use axis-aligned slices; the walking collider stays oriented.
    pub fn oriented_wall(&mut self, center: Vec2, angle: f32, w: f32, d: f32) {
        let u = dir(angle).perp();
        let (u, long, short) = if w >= d { (u, w, d) } else { (u.perp(), d, w) };
        let n = if angle.abs() < 0.001 {
            1
        } else {
            (long / 3.).ceil() as usize
        };
        let step = long / n as f32;
        let dim = u.abs() * step + u.perp().abs() * short;
        for k in 0..n {
            let q = center + u * ((k as f32 + 0.5) * step - long * 0.5);
            self.wall(q.x, q.y, dim.x, dim.y);
        }
    }
}

pub fn dorm_ids() -> impl Iterator<Item = usize> {
    PLACES.iter().filter_map(|p| p.residence)
}

// Floor counts are estimates where the elevations cannot be identified.
pub fn levels(i: usize) -> i32 {
    match i {
        1..=11 | 14..=19 => 6,
        20..=26 => 7,
        27..=31 => 9,
        39 | 40 | 42 => 6,
        _ => unreachable!("not a residence"),
    }
}

#[derive(Clone, Copy)]
pub struct Wing {
    pub center: Vec2,
    pub size: Vec2,
    pub angle: f32,
    pub floors: i32,
}
const fn wing(x: f32, z: f32, w: f32, d: f32, angle: f32, floors: i32) -> Wing {
    Wing {
        center: Vec2::new(x, z),
        size: Vec2::new(w, d),
        angle,
        floors,
    }
}

// Separate courtyards and skewed rows around the eastern perimeter.
pub const ACADEMIC: &[Wing] = &[
    wing(318., 35., 86., 21., 0., 6),
    wing(319., -69., 93., 21., 0., 6),
    wing(319., -16., 93., 21., 0., 6),
    wing(329., -42.5, 12., 32., 0., 6),
    wing(292., -128., 46., 20., 0., 6),
    wing(339., -128., 48., 20., 0., 5),
    wing(319., -151., 11., 26., 0., 5),
    wing(294., -168., 46., 20., 0.025, 5),
    wing(420., -202., 41., 19., -0.23, 4),
    wing(454., -211., 37., 26., -0.18, 5),
    wing(478., -188., 18., 59., -0.04, 4),
    wing(407., -176., 17., 33., 0.10, 3),
    wing(453., -137., 55., 18., 0.075, 5),
    wing(453., -104., 42., 19., 0.39, 4),
    wing(439., -76., 57., 18., 0.31, 5),
    wing(416., -51., 54., 16., 0.17, 4),
    // D1: three bars and two links of the civil engineering complex.
    wing(142., 135., 81., 26., 0., 6),
    wing(142., 181., 81., 19., 0., 6),
    wing(142., 226., 81., 19., 0., 6),
    wing(108., 160., 13., 23., 0., 5),
    wing(176., 203.5, 13., 26., 0., 5),
    // D2 and D3: long and short laboratory buildings, department unconfirmed.
    wing(216., 173., 41., 107., 0., 4),
    wing(216., 263., 38., 57., 0., 4),
    // Roof breaks, set-back returns and the spine of the business park.
    wing(338., -170., 45., 20., -0.11, 5),
    wing(346., -43., 23., 12., -0.09, 4),
    wing(295., 21., 36., 8., 0., 5),
    wing(338., 21., 45., 9., 0., 6),
    wing(441., -120., 11., 21., 0.28, 3),
    wing(437., -94., 12., 27., 0.33, 3),
    wing(427., -64., 10., 15., 0.29, 3),
];

// C2–C4: construction masses. Names and the canteen's exact site are unresolved.
pub const SITE: &[Wing] = &[
    wing(128., 480., 59., 63., 0., 4),
    wing(207., 438., 69., 22., 0., 11),
    wing(207., 507., 69., 22., 0., 11),
    wing(207., 575., 65., 22., 0., 10),
    wing(207., 638., 65., 22., 0., 10),
    wing(125., 576., 57., 22., 0., 9),
    wing(125., 633., 57., 22., 0., 9),
];

// Each traced wing belongs to one destination. Keep the same mapping for
// the map, hover, and navigation, including the oblique eastern rows.
pub fn academic_wings() -> impl Iterator<Item = (usize, Wing)> {
    let [civil, long, short] = zhiyuan::LABS;
    let [resources, chemistry, physics, design, park] = zhiyuan::EAST;
    [
        (physics, 0..1),
        (chemistry, 1..4),
        (resources, 4..8),
        (design, 8..12),
        (park, 12..16),
        (civil, 16..21),
        (long, 21..22),
        (short, 22..23),
        (resources, 23..24),
        (chemistry, 24..25),
        (physics, 25..27),
        (park, 27..30),
    ]
    .into_iter()
    .flat_map(|(id, range)| ACADEMIC[range].iter().map(move |&wing| (id, wing)))
}

fn academic_entrances(s: &mut Scene) {
    for i in zhiyuan::LABS.into_iter().chain(zhiyuan::EAST) {
        let p = PLACES[i];
        let front = p.center + p.along().perp() * (p.depth * 0.5);
        s.origin = xyz(front, 0.);
        s.yaw = p.angle;
        let w = if i == zhiyuan::LABS[0] { 17. } else { 12. };
        let blue = if zhiyuan::EAST.contains(&i) {
            0x255960
        } else {
            0x234864
        };
        s.cube(0., 1.8, 0.3, 9., 3.6, 0.64, 0x244860);
        for x in [-4.5, -2.25, 0., 2.25, 4.5] {
            s.cube(x, 1.8, 0.66, 0.12, 3.6, 0.1, 0xd8cbbb);
        }
        s.cube(0., 3.69, 1.34, w + 0.9, 0.28, 3.1, 0xece5d6);
        s.cube(0., 4.72, 0.63, w, 1.81, 0.65, blue);
        s.board(p.name, vec3(0., 4.72, 0.99), w - 0.12, 1.72, blue);
        s.floor(0., 3.55, 10., 7., 0.034, 0xd5d7cc);
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
    }
}

pub fn districts(s: &mut Scene) {
    for (i, b) in ACADEMIC.iter().enumerate() {
        s.origin = xyz(b.center, 0.);
        s.yaw = b.angle;
        landmarks::wing(s, 0., 0., b.size.x, b.size.y, b.floors);
        elevation(s, i, *b);
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
    }
    courtyards(s);
    academic_entrances(s);
    // C1: the building south of the last residence, name unconfirmed.
    landmarks::wing(s, 302., 669., 65., 24., 10);
    landmarks::wing(s, 314., 713., 41., 64., 10);
    landmarks::wing(s, 281., 700., 24., 36., 4);
    s.floor(163., 534., 158., 244., 0.013, 0xb9a78d);
    for (i, b) in SITE.iter().enumerate() {
        let (x, z) = (b.center.x, b.center.y);
        let (w, d) = (b.size.x, b.size.y);
        let rise = if i == 0 { 6. } else { 3.35 };
        let h = rise * b.floors as f32;
        s.wall(x, z, w, d);
        s.cube(
            x,
            h * 0.5,
            z,
            w - 0.3,
            h,
            d - 0.3,
            if i == 0 {
                0x899da9
            } else if i % 2 == 1 {
                0x537799
            } else {
                0x959690
            },
        );
        for j in 1..=b.floors {
            let y = j as f32 * rise;
            s.cube(x, y - 0.15, z, w, 0.3, d, 0xc9c5bd);
            if i % 2 == 0 && i > 0 {
                for k in 0..9 {
                    s.cube(
                        x + (k as f32 - 4.) * w / 10.,
                        y - 1.58,
                        z,
                        w / 16.,
                        2.1,
                        d + 0.03,
                        0x394652,
                    );
                }
            }
        }
        for j in -4..=4 {
            s.cube(
                x + j as f32 * w * 0.1,
                h * 0.5,
                z,
                0.13,
                h + 1.1,
                d + 0.45,
                0xbbc1c1,
            );
        }
    }
    for (x, z, w, d) in [
        (89., 535., 0.2, 236.),
        (245., 535., 0.2, 236.),
        (167., 417., 156., 0.2),
        (167., 653., 156., 0.2),
    ] {
        s.wall(x, z, w, d);
        s.cube(x, 1.28, z, w, 2.56, d, 0x446782);
        s.cube(x, 2.56, z, w + 0.12, 0.14, d + 0.12, 0xf5c06b);
    }
    for (x, z) in [(163., 458.), (164., 607.)] {
        s.cube(x, 24., z, 1.5, 48., 1.5, 0xc69639);
        s.wall(x, z, 1.5, 1.5);
        s.cube(x, 46., z, 78., 1.1, 1.2, 0xe5a633);
        s.cube(x - 34., 45., z, 8., 2., 2.3, 0x5d626b);
        s.cube(x + 26., 38., z, 0.1, 15., 0.1, 0x494644);
    }
}

fn elevation(s: &mut Scene, i: usize, b: Wing) {
    let h = b.floors as f32 * 3.6;
    let w = b.size.x;
    let d = b.size.y;
    let z = d * 0.5;
    let top = h + 0.68;
    match i {
        // The physics building has a broken rear edge and a dense service roof.
        0..=2 => {
            for side in [-1., 1.] {
                for bay in 0..4 {
                    let x = side * (9. + bay as f32 * 8.);
                    s.cube(x, top + 0.43, -1., 4.36, 0.86, 2.31, 0xb7b3a8);
                    for offset in [-1., 1.] {
                        s.rod(
                            vec3(x + offset, top + 0.84, -1.),
                            vec3(x + offset, top + 1.14, -1.),
                            0.81,
                            0.81,
                            0x566268,
                            10,
                        );
                        s.oval(x + offset, top + 1.16, -1., 0.72, 0.72, 0x394851);
                    }
                }
                let x = side * (w * 0.5 - 8.25);
                s.cube(x, h * 0.5, z + 0.7, 5.08, h + 0.56, 1.62, 0x45748a);
                for j in -2..=2 {
                    s.cube(
                        x + j as f32 * 1.2,
                        h * 0.5,
                        z + 1.61,
                        0.17,
                        h + 0.5,
                        0.39,
                        0xd8cbbb,
                    );
                }
                s.oriented_wall(
                    b.center + b.size.y * 0.5 * Vec2::Y + pt(x, 0.7),
                    b.angle,
                    5.08,
                    1.62,
                );
                if i == 0 {
                    s.cube(x, top + 0.4, z + 0.6, 6.81, 0.36, 3.55, 0xb37956);
                }
            }
        }
        4 | 5 | 7 | 23 => {
            // Lawn-coloured roof areas, with a lower terrace at the east end.
            s.floor(-2., 0., w - 7., d - 4., top, 0x637c4f);
            for j in [-1., 1.] {
                s.cube(-2., top + 0.065, j * 4.2, w - 7., 0.12, 0.53, 0xb5b4a6);
            }
            for j in 0..6 {
                s.cube(
                    -14. + 4.2 * j as f32,
                    top + 0.24,
                    -2.6,
                    1.45,
                    0.48,
                    2.46,
                    0xe1d9cc,
                );
            }
            for x in [-w * 0.5 + 2., w * 0.5 - 2.] {
                s.cube(x, h * 0.5, z + 0.54, 2.46, h + 0.4, 1.6, 0xb39580);
            }
        }
        8..=11 => {
            // A deep reveal behind the fins and a broad studio roof monitor.
            let n = (w / 2.1) as i32;
            for j in 0..=n {
                let x = (w - 1.6) * (j as f32 / n as f32 - 0.5);
                s.cube(x, 0.5 * h + 1.9, z + 0.74, 0.21, h - 3.36, 1.36, 0xb37956);
            }
            s.cube(0., top + 0.71, 0., w * 0.56, 1.42, d * 0.52, 0x45748a);
            s.cube(0., top + 1.5, 0., w * 0.58, 0.19, d * 0.54, 0xebe9df);
        }
        12..=15 => {
            for j in 1..=b.floors {
                s.cube(0., 3.6 * j as f32, z + 0.87, w + 0.92, 0.24, 2.03, 0xe1d9cc);
            }
            s.cube(-w * 0.34, h * 0.5, z + 0.87, 3.74, h, 1.74, 0x45748a);
        }
        16..=18 => {
            for side in [-1., 1.] {
                let x = side * (w * 0.5 - 6.);
                s.cube(x, 0.5 * h, z + 0.77, 7.6, h + 1.6, 2., 0xb39580);
                s.cube(x, 0.5 * h, z + 1.81, 4.1, h - 0.26, 0.09, 0x45748a);
                s.cube(x, top + 0.36, z - 1.44, 8.23, 0.32, 7.2, 0xebe9df);
                s.wall(b.center.x + x, b.center.y + z + 0.77, 7.6, 2.);
            }
        }
        21 | 22 => {
            // Long workshop sides face the approach road. Break up blank end
            // walls with glazed bands, projecting portal ribs and rooflights.
            for k in [-1., 1.] {
                let x = k * (w * 0.5 + 0.64);
                for y in [6.7, 11.7] {
                    s.cube(x, y, 0., 0.19, 2.55, d - 1.22, 0x45748a);
                    s.cube(x, y + 1.37, 0., 0.76, 0.18, d - 1.22, 0xebe9df);
                }
                let n = (d / 7.2).round() as i32;
                for j in 0..=n {
                    let u = (d - 1.) * (j as f32 / n as f32 - 0.5);
                    s.cube(x, h * 0.5, u, 1.32, h + 0.5, 0.62, 0xebe9df);
                }
                for j in 0..n / 2 {
                    let u = (d - 12.) * ((j as f32 + 0.5) / (n / 2) as f32 - 0.5);
                    s.cube(k * w * 0.24, top + 0.47, u, 9.2, 0.96, 4.32, 0x45748a);
                    s.cube(k * w * 0.24, top + 1.01, u, 9.54, 0.14, 4.63, 0xc7c0b1);
                }
            }
        }
        _ => {}
    }
}

fn courtyards(s: &mut Scene) {
    for (x, z, w, d) in [
        (293., -149., 31., 11.),
        (342., -149., 23., 12.),
        (299., -43., 33., 17.),
        (441., -176., 35., 22.),
        (401., -123., 22., 26.),
        (406., -84., 12., 8.),
    ] {
        s.floor(x, z, w + 5., d + 5., 0.027, 0xe9deca);
        s.floor(x, z, w, d, 0.033, 0x94c876);
        for k in [-1., 1.] {
            let q = pt(x + k * w * 0.32, z);
            s.tree(q.x, q.y, 3);
            s.cube(q.x, 0.34, q.y + d * 0.4, 4.5, 0.62, 0.76, 0x4b652f);
        }
    }
    // Continue the existing verge around the east bend and between courtyards.
    for (i, (x, z)) in [
        (391., -191.),
        (393., -169.),
        (405., -138.),
        (400., -90.),
        (390., -73.),
        (431., -154.),
        (454., -155.),
        (460., -48.),
        (484., -118.),
        (484., -150.),
        (278., -109.),
        (297., -109.),
        (349., -95.),
        (358., -112.),
        (284., -1.),
        (340., -1.),
        (121., 205.),
        (141., 205.),
        (155., 205.),
        (154., 158.),
        (174., 158.),
    ]
    .into_iter()
    .enumerate()
    {
        s.tree(x, z, i as i32 + 2);
    }
    // Sheltered walkway following the northern edge of the arts court.
    s.cube(441., 3.95, -191., 47., 0.29, 5.1, 0xebe9df);
    for j in 0..=7 {
        let x = 418. + j as f32 * 6.56;
        s.cube(x, 1.95, -189., 0.42, 3.9, 0.42, 0xb37956);
        s.wall(x, -189., 0.42, 0.42);
    }
    s.oval(441., 0.045, -176., 6., 6., 0xe9deca);
    s.oval(441., 0.055, -176., 4.6, 4.6, 0x709053);
    for i in 0..6 {
        let q = pt(441., -176.) + dir(i as f32 * TAU / 6.) * 5.5;
        s.cube(q.x, 0.22, q.y, 1.48, 0.44, 0.44, 0x795443);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dorm_frontages_and_roads_do_not_cross_residence_bars() {
        let scene = world();
        assert_eq!(dorm_ids().count(), 32);
        for i in dorm_ids() {
            let p = PLACES[i];
            let u = p.along();
            let local = |v: Vec2| pt((v - p.center).dot(u), (v - p.center).dot(u.perp()));
            let half = pt(p.width, p.depth) * 0.5;
            for j in dorm_ids().filter(|j| *j > i) {
                let b = PLACES[j];
                let v = b.along();
                let gap = b.center - p.center;
                assert!(
                    [u, u.perp(), v, v.perp()]
                        .iter()
                        .any(|&axis| gap.dot(axis).abs()
                            >= half.x * axis.dot(u).abs()
                                + half.y * axis.dot(u.perp()).abs()
                                + 0.5
                                    * (b.width * axis.dot(v).abs()
                                        + b.depth * axis.dot(v.perp()).abs())),
                    "{} overlaps {}",
                    p.name,
                    b.name
                );
            }
            for r in &scene.roads {
                let a = local(r.a);
                let b = local(r.b);
                let normal = (b - a).perp();
                let mid = (a + b) * 0.5;
                let delta = mid.abs() - half - (a - b).abs() * 0.5;
                assert!(
                    delta.max_element() >= 0. || mid.dot(normal).abs() >= normal.abs().dot(half),
                    "{} intersects {:?} to {:?}",
                    p.name,
                    r.a,
                    r.b
                );
            }
            assert!(!clear(&scene.walls, p.center, 0.1));
            assert!(clear(&scene.walls, p.approach(), 2.2));
        }
    }
    #[test]
    fn construction_and_linked_courts() {
        let scene = world();
        for w in SITE {
            assert!(!clear(&scene.walls, w.center, 0.1));
            assert!(w.center.x > 84. && w.center.x < 254.);
        }
        for i in [39, 40] {
            let b = PLACES[i].center;
            assert!(clear(&scene.walls, b - pt(0., 19.), 2.));
            for v in [pt(0., 38.), pt(19., 19.)] {
                assert!(!clear(&scene.walls, b - v, 0.1));
            }
        }
        assert!(clear(&scene.walls, pt(305., 550.), 2.2));
    }
}
