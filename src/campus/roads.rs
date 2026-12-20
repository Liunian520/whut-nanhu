//! Ground traces from 56889 B / R / D / L / F and the later roof mosaic.
//! X/Z are campus metres. Road profiles are estimates, not measured levels.
use super::*;

const EAST: f32 = 82.;
const WEST: f32 = -86.;
const HALF: f32 = 5.3;
const VERGE: f32 = 9.85;
const TOE: f32 = 12.35;
const KERB: f32 = 0.145;
const ISLANDS: [(f32, f32, f32, f32); 4] = [
    (-250., -217., 26., 16.5),
    (254., -213., 23., 11.5),
    (359., -323., 34., 20.),
    (-426., 416., 14., 3.1),
];

pub(super) fn distance(r: Road, p: Vec2) -> f32 {
    let v = r.b - r.a;
    p.distance(r.a + v * ((p - r.a).dot(v) / v.length_squared()).clamp(0., 1.))
}
/// Paved carriageways use the same width cut-off as campus::road.
/// The radial approach segments extend underneath the planting islands.
pub fn on_road(s: &Scene, p: Vec2) -> bool {
    for (x, z, outer, inner) in ISLANDS {
        let r = p.distance_squared(pt(x, z));
        if r <= outer * outer {
            return r >= inner * inner;
        }
    }
    if (p.x + 7.).abs() <= 6.8 && ((500. ..517.).contains(&p.y) || (711. ..734.).contains(&p.y)) {
        return true;
    }
    s.roads
        .iter()
        .any(|r| r.width >= 7. && distance(*r, p) <= r.width * 0.5)
}

pub fn islands(mid: Vec2, k: f32) {
    for (x, z, r, inner) in ISLANDS {
        let p = mid + pt(x, z) * k;
        draw_circle(p.x, p.y, k * r, c(0xf6f0df));
        draw_circle(p.x, p.y, k * inner, c(0x749363));
    }
}

// Piecewise linear stations shared by the rendered profile, feet, camera and wheels.
// Kerbs drop to street level at the crossings and the lab's service path.
const STATIONS: &[f32] = &[
    94., 107., 109., 116., 166., 222., 277., 308., 317., 320., 325., 328., 344., 359., 361.5,
    366.5, 369., 379., 388., 390., 394., 396., 409., 412.,
];
fn lift(z: f32) -> f32 {
    if !(116. ..394.).contains(&z) {
        return 0.;
    }
    let knots = [
        (116., 0.),
        (166., 0.14),
        (222., 0.40),
        (277., 0.49),
        (308., 0.22),
        (320., 0.),
        (325., 0.),
        (344., 0.20),
        (361.5, 0.),
        (366.5, 0.),
        (379., 0.055),
        (390., 0.),
        (394., 0.),
    ];
    let i = knots.partition_point(|&(t, _)| t <= z);
    let (a, y) = knots[i - 1];
    let (b, h) = knots[i];
    y + (h - y) * (z - a) / (b - a)
}
fn lip(z: f32) -> f32 {
    KERB * ((z - 107.) / 2.)
        .min((390. - z) / 2.)
        .min(((z - 364.).abs() - 2.5) / 2.5)
        .min(((z - 322.5).abs() - 2.5) / 3.)
        .clamp(0., 1.)
}
pub(super) fn axial_grade(p: Vec2) -> f32 {
    if !(94. ..412.).contains(&p.y) {
        return 0.;
    }
    let d = (p.x - EAST).abs().min((p.x - WEST).abs());
    if d > TOE {
        return 0.;
    }
    let base = if p.x > 0. { lift(p.y) } else { 0. };
    if d <= HALF {
        return base;
    }
    (base + lip(p.y)) * ((TOE - d) / (TOE - VERGE)).min(1.)
}

fn axial(s: &mut Scene, x: f32) {
    let height = |z| if x == EAST { lift(z) } else { 0. };
    let a = pt(x, 94.);
    let b = pt(x, 412.);
    s.roads.push(Road {
        a,
        b,
        width: 2. * HALF,
    });
    for pair in STATIONS.windows(2) {
        let (z, t) = (pair[0], pair[1]);
        let band =
            |s: &mut Scene, l: f32, r: f32, lo: fn(f32) -> f32, hi: fn(f32) -> f32, color| {
                let p = |u, h: f32, z| vec3(x + u, h + height(z), z);
                s.quad(
                    [
                        p(l, lo(z), z),
                        p(r, hi(z), z),
                        p(r, hi(t), t),
                        p(l, lo(t), t),
                    ],
                    c(color),
                    geometry::surface(color),
                );
            };
        let low = |_| 0.022;
        let high = |q| 0.022 + lip(q);
        band(s, -HALF, HALF, low, low, TAR);
        for k in [-1., 1.] {
            band(s, k * HALF, k * HALF, low, high, 0x89887f);
            band(s, k * HALF, k * (HALF + 0.24), high, high, 0xc8bca7);
            band(s, k * (HALF + 0.24), k * VERGE, high, high, STONE);
            if lip(z) > 0. && lip(t) > 0. {
                band(
                    s,
                    k * (HALF + 2.83),
                    k * (HALF + 3.12),
                    |q| 0.031 + lip(q),
                    |q| 0.031 + lip(q),
                    0xcbab67,
                );
            }
            let edge = |j| vec3(x + k * VERGE, height(j) + high(j), j);
            let toe = |j| vec3(x + k * TOE, 0.003, j);
            s.quad([edge(z), toe(z), toe(t), edge(t)], c(0x94c876), 2.);
        }
    }
    for k in [-1., 1.] {
        // On 56889/D each small crown sits in a square pit inside the
        // paving. Lamps use a separate offset, clear of the guide strip.
        for j in 0..47 {
            let z = 112. + 6. * j as f32;
            if lip(z) < KERB || (z - 322.).abs() < 6. || (z - 364.).abs() < 6. {
                continue;
            }
            let p = pt(x + k * (HALF + 1.29), z);
            if !clear(&s.walls, p, 1.4) || street::POSTS.iter().any(|q| q.distance(p) < 3.2) {
                continue;
            }
            for (half, h, col) in [(0.81, 0.033, 0x988e79), (0.68, 0.038, 0x67563c)] {
                let rim = [pt(-1., -1.), pt(-1., 1.), Vec2::ONE, pt(1., -1.)].map(|v| {
                    let q = p + v * half;
                    xyz(q, axial_grade(q) + h)
                });
                s.face(rim, c(col));
            }
            s.origin.y = axial_grade(p);
            s.scaled_tree(
                p.x,
                z,
                [4, 1, 7, 4, 5][j % 5],
                [0.53, 0.62, 0.58, 0.66][j % 4],
            );
            s.origin.y = 0.;
            if j % 5 == 1 {
                let q = pt(x + k * (HALF + 0.51), z + 2.9);
                s.origin.y = axial_grade(q);
                lamp(s, q.x, q.y);
                s.origin.y = 0.;
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Crossing {
    p: Vec2,
    width: f32,
    yaw: f32,
}
const fn zebra(x: f32, z: f32, width: f32, yaw: f32) -> Crossing {
    Crossing {
        p: Vec2::new(x, z),
        width,
        yaw,
    }
}
const EW: f32 = PI * 0.5;
const ZEBRAS: &[Crossing] = &[
    zebra(-403.5, 87., 10.6, EW),
    zebra(-250., 73., 10., 0.),
    zebra(-264., 87., 10.5, EW),
    zebra(-80., 74., 11.2, 0.),
    zebra(WEST, 103., 10.25, 0.),
    zebra(EAST, 103., 10.25, 0.),
    zebra(98., 87., 10.5, EW),
    zebra(254., 74., 10.5, 0.),
    zebra(254., 102., 10.5, 0.),
    zebra(-80., -199., 11.5, 0.),
    zebra(84., -199., 11.5, 0.),
    zebra(-219., -217., 11.5, EW),
    zebra(224., -213.7, 11.5, EW - 0.0235),
    zebra(-255., 400., 10.5, 0.),
    zebra(-106., 412.1, 9.6, EW),
    zebra(WEST, 404., 10.3, 0.),
    zebra(EAST, 402., 10.3, 0.),
    zebra(254., 400., 10.4, 0.),
    zebra(-7., 551., 33., 0.),
    zebra(-7., 573., 33., 0.),
    zebra(-395.35, 44., 7.1, -0.01075),
];
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn export_markings(csv: &mut String) {
    use std::fmt::Write;
    for c in ZEBRAS {
        let d = dir(c.yaw).perp() * 0.5 * c.width;
        let (a, b) = (c.p - d, c.p + d);
        writeln!(csv, "Z,{},{},{},{},5.2", a.x, a.y, b.x, b.y).unwrap();
    }
    for (x, z, r, inner) in ISLANDS {
        writeln!(csv, "I,{x},{z},{r},{inner},0").unwrap();
    }
}

fn marking(s: &mut Scene, a: Vec2, b: Vec2, w: f32, col: u32) {
    let n = (b - a).normalize().perp() * w * 0.5;
    // Use the centreline level even for paint near the raised kerb.
    let (y, z) = (0.043 + grade(a), 0.043 + grade(b));
    s.face(
        [xyz(a - n, y), xyz(a + n, y), xyz(b + n, z), xyz(b - n, z)],
        c(col),
    );
}
pub(super) fn on_island(p: Vec2) -> bool {
    ISLANDS
        .iter()
        .any(|&(x, z, r, _)| p.distance_squared(pt(x, z)) < (r + 1.).powi(2))
}

fn clear_line(r: Road, p: Vec2, roads: &[Road]) -> bool {
    let d = (r.b - r.a).normalize();
    !ISLANDS
        .iter()
        .any(|&(x, z, rad, _)| p.distance_squared(pt(x, z)) < (rad + 2.).powi(2))
        && !ZEBRAS
            .iter()
            .any(|c| p.distance_squared(c.p) < (c.width * 0.5 + 2.).powi(2))
        && !street::HUMPS
            .iter()
            .any(|h| p.distance_squared(h.p) < 3.1 * 3.1)
        && !roads.iter().any(|b| {
            b.width >= 7.
                && d.dot((b.b - b.a).normalize()).abs() < 0.97
                && distance(*b, p) < b.width * 0.5 + 2.8
        })
}
fn paint(s: &mut Scene, r: Road) {
    let d = (r.b - r.a).normalize();
    let len = r.a.distance(r.b);
    if len < 5. || r.width < 9.5 || (r.a.x == lake::CENTER.x && r.a.y < -355.) {
        return;
    }
    if r.a == pt(-7., 548.) {
        return;
    }
    let divided = (r.a.x == 4. || r.a.x == -18.) && r.a.y >= 522.;
    let count = (len / 5.6).round().max(1.) as usize;
    for j in 0..count {
        let p = r.a.lerp(r.b, (j as f32 + 0.5) / count as f32);
        if !clear_line(r, p, &s.roads) {
            continue;
        }
        let h = d * (len / count as f32 * 0.5);
        let dash = d * 1.16;
        marking(
            s,
            p - dash,
            p + dash,
            0.145,
            if divided { LINE } else { 0xe5b34f },
        );
        for side in [-1., 1.] {
            let at = p + d.perp() * side * (r.width * 0.5 - 0.37);
            if clear_line(r, at, &s.roads) {
                marking(s, at - h, at + h, 0.125, LINE);
            }
        }
    }
}

fn furniture(s: &mut Scene) {
    // Diamonds on the approach lanes and small drain grates at the gutter.
    for (x, z) in [
        (EAST + 2.65, 119.),
        (EAST + 2.65, 139.),
        (EAST - 2.65, 356.),
        (EAST - 2.65, 379.),
        (WEST + 2.65, 120.),
        (WEST - 2.65, 381.),
    ] {
        for u in [-1., 1.] {
            for v in [-1., 1.] {
                marking(s, pt(x + u * 0.55, z), pt(x, z + v * 1.46), 0.13, LINE);
            }
        }
    }
    for x in [EAST, WEST] {
        for k in [-1., 1.] {
            for j in 0..9 {
                let z = 119. + j as f32 * 34.;
                let q = pt(x + k * (HALF - 0.36), z);
                s.origin = xyz(q, grade(q));
                s.floor(0., 0., 0.48, 0.87, 0.052, 0x444c4b);
                for idx in -4..=4 {
                    s.floor(0., idx as f32 * 0.09, 0.44, 0.041, 0.057, 0x888d88);
                }
                s.origin = Vec3::ZERO;
            }
        }
        for i in 0..6 {
            let z = 131. + i as f32 * 46.;
            let x = x + if i % 2 == 0 { 1.6 } else { -1.6 };
            let h = grade(pt(x, z));
            for (r, y, col) in [
                (0.39, 0.036, 0x525659),
                (0.335, 0.043, 0x898c88),
                (0.21, 0.048, 0x747674),
            ] {
                s.oval(x, h + y, z, r, r, col);
            }
        }
    }
    for &cross in ZEBRAS {
        let n = dir(cross.yaw);
        let count = (cross.width / 0.96).round() as i32;
        for j in 0..count {
            let p = cross.p + n.perp() * cross.width * ((j as f32 + 0.5) / count as f32 - 0.5);
            marking(s, p - n * 2.6, p + n * 2.6, 0.45, LINE);
        }
    }
}

pub(super) fn finish(s: &mut Scene) {
    for j in 0..s.roads.len() {
        paint(s, s.roads[j]);
    }
    furniture(s);
    verges::build(s);
}

pub(super) fn districts(s: &mut Scene) {
    // Campus service roads, through links and the return behind the east labs.
    chain(s, 8.4, &[(-250., -32.), (-80., -32.)]);
    chain(
        s,
        8.6,
        &[(84., -74.), (194., -74.), (236., -74.), (254., -65.)],
    );
    curve_road(
        s,
        &[
            pt(254., -213.),
            pt(286., -196.),
            pt(311., -193.),
            pt(345., -198.),
            pt(379., -216.),
            pt(402., -232.),
            pt(458., -254.),
            pt(501., -219.),
        ],
        9.,
    );
    curve_road(
        s,
        &[
            pt(371., -212.),
            pt(377., -179.),
            pt(381., -105.),
            pt(382., -30.),
            pt(382., 56.),
            pt(382., 94.),
        ],
        8.4,
    );
    chain(
        s,
        8.,
        &[(254., -101.), (329., -101.), (381., -105.), (411., -97.)],
    );
    chain(s, 7.4, &[(254., 7.), (382., 7.)]);
    chain(
        s,
        5.,
        &[(381., -153.), (421., -150.), (429., -160.), (461., -164.)],
    );
    chain(s, 7.4, &[(254., 60.), (382., 60.)]);
    // Turnaround outside the smaller east courtyard. The walk continues
    // through the garden between the two staggered blocks.
    s.oval(411., 0.029, -97., 6.5, 6.5, TAR);
    chain(
        s,
        3.2,
        &[(411., -97.), (421., -109.), (423., -136.), (415., -151.)],
    );
    chain(
        s,
        5.,
        &[
            (188., 87.),
            (188., 103.),
            (188., 242.),
            (188., 322.),
            (82., 322.),
        ],
    );
    chain(s, 5., &[(188., 322.), (254., 322.)]);
    chain(
        s,
        4.4,
        &[
            (-250., -129.),
            (-265., -135.),
            (-269., -158.),
            (-268., -177.),
            (-257., -196.),
        ],
    );
    chain(s, 5., &[(254., 231.), (188., 231.)]);
    // Southwest: separate the parking aisle from the road beneath the bridges.
    chain(
        s,
        10.,
        &[
            (-543., 435.),
            (-477., 425.),
            (-426., 416.),
            (-352., 414.),
            (-255., 413.),
            (WEST, 412.),
        ],
    );
    chain(
        s,
        9.,
        &[(-255., 566.), (-107., 566.), (-19., 562.), (5., 562.)],
    );
    chain(
        s,
        8.,
        &[
            (-111.5, 412.),
            (-114., 525.),
            (-114., 552.),
            (-107., 566.),
            (-107., 605.),
            (-107., 678.),
        ],
    );
    chain(s, 7.4, &[(-107., 605.), (-19., 605.)]);
    chain(s, 8., &[(-255., 678.), (-107., 678.)]);
    chain(s, 8., &[(-476., 687.), (-255., 692.)]);
    chain(s, 9., &[(EAST, 412.), (254., 412.), (350., 413.)]);
    chain(s, 7.4, &[(85., 668.), (250., 668.)]);
    chain(
        s,
        7.4,
        &[(82., 412.), (82., 474.), (83., 607.), (85., 668.)],
    );
    // Hui's lane tracks the gables rather than bisecting the courts.
    curve_road(
        s,
        &[
            pt(-402., 87.),
            pt(-412., 148.),
            pt(-429., 194.),
            pt(-446., 249.),
            pt(-453., 295.),
            pt(-450., 332.),
            pt(-439., 374.),
            pt(-426., 416.),
        ],
        7.5,
    );
    // Diagonal from the main gate. Add the formerly missing west island.
    let hub = pt(359., -323.);
    let aim = (GATE - hub).normalize();
    road(s, pt(254., -213.), hub, 19.);
    // The entrance avenue splits around a long planted island before the arch.
    for side in [-1., 1.] {
        let v = aim.perp() * side;
        let lane = [
            hub + aim * 24. + v * 9.,
            hub + aim * 39. + v * 9.,
            hub + aim * 65. + v * 9.,
            hub + aim * 79. + v * 5.3,
        ];
        curve_road(s, &lane, 11.);
        for i in 0..6 {
            let p = hub + aim * (36. + i as f32 * 6.) + v * 2.43;
            s.oval(p.x, 0.045, p.y, 0.81, 0.81, 0xaeafa0);
            s.origin.y = grade(p);
            s.scaled_tree(p.x, p.y, i + 1, 0.62);
            s.origin.y = 0.;
        }
    }
    road(s, hub + aim * 79., GATE, 19.);
    let center = hub + aim * 51.;
    let yaw = aim.y.atan2(aim.x);
    s.origin = xyz(center, 0.);
    s.yaw = yaw;
    s.floor(0., 0., 28., 6.8, 0.035, STONE);
    s.floor(0., 0., 28., 6.2, 0.041, GRASS);
    for k in [-1., 1.] {
        s.oval(k * 14., 0.036, 0., 3.4, 3.4, STONE);
        s.oval(k * 14., 0.042, 0., 3.1, 3.1, GRASS);
        s.cube(0., 0.29, k * 1.97, 28., 0.54, 0.91, HEDGE);
    }
    s.oriented_wall(center, yaw, 29., 4.4);
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
    for (x, z, r, inner) in ISLANDS {
        s.oval(x, 0.027, z, r, r, TAR);
        s.oval(x, 0.049, z, inner + 0.55, inner + 0.55, STONE);
        s.oval(x, 0.068, z, inner, inner, GRASS);
        if inner > 6. {
            s.oval(x, 0.073, z, inner - 1.6, inner - 1.6, 0x87514a);
            s.oval(x, 0.077, z, inner - 2.7, inner - 2.7, GRASS);
            let p = pt(x, z);
            s.origin.y = grade(p);
            s.tree(x, z, r as i32);
            s.origin.y = 0.;
        }
        let p = pt(x, z);
        for j in -4..=4 {
            let h = inner * 2. / 9.;
            let off = j as f32 * h;
            let half = (inner * inner - (off.abs() + h * 0.5).powi(2))
                .max(0.)
                .sqrt();
            if half > 0.1 {
                s.wall(x, z + off, 2. * half, h);
            }
        }
        for i in 0..32 {
            let a = i as f32 * TAU / 32.;
            let next = (i + 1) as f32 * TAU / 32.;
            let q = p + dir(a) * (inner + 0.13);
            let t = p + dir(next) * (inner + 0.13);
            let len = q.distance(t);
            s.origin = xyz((q + t) * 0.5, 0.);
            s.yaw = (a + next) * 0.5;
            s.cube(0., 0.085, 0., len + 0.04, 0.17, 0.39, 0xb7b1a5);
            s.origin = Vec3::ZERO;
            s.yaw = 0.;
        }
    }
}

pub(super) fn southern_arc(s: &mut Scene) {
    for side in [-1., 1.] {
        let x = if side > 0. { EAST } else { WEST };
        let a = if side > 0. { 84. } else { -80. };
        road(s, pt(a, 87.), pt(x, 94.), 10.6);
        axial(s, x);
        let mut arc = Vec::new();
        for j in 0..=22 {
            let t = j as f32 * PI / 44.;
            arc.push(pt(-2. + side * 84. * t.cos(), 412. + 84. * t.sin()));
        }
        curve_road(s, &arc, 10.6);
        let lane = -7. + side * 11.;
        let split = [
            arc[18],
            pt(-7. + side * 19., 499.),
            pt(-7. + side * 13., 505.),
            pt(lane, 513.),
            pt(lane, 522.),
        ];
        curve_road(s, &split, 11.8);
        road(s, pt(lane, 522.), pt(lane, 759.), 11.8);
        for j in 0..19 {
            let t = (j as f32 + 0.5) * PI / 38.;
            let p = pt(-2. + 73.45 * side * t.cos(), 412. + 73.45 * t.sin());
            s.origin.y = grade(p);
            s.scaled_tree(p.x, p.y, j, 0.61);
            s.origin.y = 0.;
        }
    }
    // A traversable Y junction, then two islands with an open break at the gym.
    s.oval(-7., 0.024, 500., 19., 10., TAR);
    s.floor(-7., 510.5, 13.6, 17., 0.026, TAR);
    s.floor(-7., 721., 13.6, 27., 0.026, TAR);
    // A median opening, shared by both carriageways and the transverse road.
    s.roads.push(Road {
        a: pt(-7., 548.),
        b: pt(-7., 576.),
        width: 10.2,
    });
    s.floor(-7., 562., 36., 30., 0.026, TAR);
    for (start, end) in [(517., 548.), (576., 711.)] {
        let len = end - start;
        let center = (start + end) * 0.5;
        s.wall(-7., center, 7.8, len - 4.);
        for (w, y, col) in [(10.2, 0.033, STONE), (9.5, 0.043, GRASS)] {
            s.floor(-7., center, w, len - w, y, col);
            for z in [start + w * 0.5, end - w * 0.5] {
                s.oval(-7., y, z, w * 0.5, w * 0.5, col);
            }
        }
        for i in 0..(len - 8.) as i32 {
            let z = start + 4. + i as f32;
            s.cube(
                -7. + 2.25 * (z * 0.20).sin(),
                0.37,
                z,
                2.2,
                0.67,
                1.38,
                HEDGE,
            );
            if i % 26 == 10 {
                lamp(s, -7., z);
            }
        }
    }
    for (z, k) in [(517., -1.), (711., 1.)] {
        for i in 0..9 {
            let p = pt(-7., z + k * (1. + i as f32 * 1.02));
            let v = pt(3.92 - 0.32 * i as f32, k * 1.55);
            strip(s, p - v, p + v, 0.28, 0.047, LINE);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crossings_fit_roads_and_bands_stay_outside_the_paint() {
        let s = world();
        for cross in ZEBRAS {
            let n = dir(cross.yaw);
            for k in [-0.49, 0., 0.49] {
                let p = cross.p + n.perp() * k * cross.width;
                assert!(
                    s.roads.iter().any(|r| r.width >= 7.
                        && distance(*r, p) <= r.width * 0.5
                        && (r.b - r.a).normalize().dot(n).abs() > 0.99),
                    "floating crosswalk {p:?}"
                );
            }
            for h in street::HUMPS {
                let d = h.p - cross.p;
                assert!(
                    d.dot(n).abs() > 3. || d.dot(n.perp()).abs() > (h.span + cross.width) * 0.5,
                    "bump {:?} on zebra",
                    h.p
                );
            }
        }
    }
    #[test]
    fn driving_lanes_have_clear_centres_and_tracks() {
        let s = world();
        for &(x, z, r, i) in &ISLANDS {
            for k in 0..120 {
                let p = pt(x, z) + dir(k as f32 * TAU / 120.) * (i + r) * 0.5;
                assert!(
                    clear(&s.walls, p, 1.3),
                    "island at {x},{z} blocked at {p:?}"
                );
                assert!(
                    !s.solids
                        .as_ref()
                        .unwrap()
                        .iter()
                        .any(|o| o.overlaps(p, 1.01, 0.095, 1.53)),
                    "island {x},{z} roadway obstacle at {p:?}"
                );
            }
        }
        for (j, r) in s.roads.iter().enumerate() {
            if r.width < 7. {
                continue;
            }
            let a = r.a;
            let b = r.b;
            let n = (b - a).normalize().perp();
            let steps = (a.distance(b) * 2.).ceil() as usize;

            let nearby: Vec<_> = s
                .solids
                .as_ref()
                .unwrap()
                .iter()
                .filter(|b| {
                    b.base < 2.25
                        && b.top > 0.095
                        && distance(*r, b.p) < r.width * 0.5 + b.radius.length() + 2.
                })
                .collect();
            for i in 0..=steps {
                let m = a.lerp(b, i as f32 / steps as f32);
                for f in [0., 0.24, -0.24] {
                    let q = m + n * f * r.width;
                    if ISLANDS
                        .iter()
                        .any(|&(x, z, _, i)| q.distance(pt(x, z)) < i + 2.)
                    {
                        continue;
                    }
                    let y = grade(q) + lake::deck(q);
                    let hit = nearby
                        .iter()
                        .find(|o| o.overlaps(q, 1.01, y + 0.095, y + 1.53));
                    assert!(hit.is_none(), "road {j} {a:?} to {b:?} at {q:?}: {hit:?}");
                    let obstruction = s.walls.iter().find(|w| w.hit(q, 1.18));
                    assert!(
                        obstruction.is_none(),
                        "road {j} {a:?} to {b:?} at {q:?} near {:?}",
                        obstruction.map(|o| o.p)
                    );
                }
            }
        }
    }
}
