//! Longyun Lake. The shoreline field drives the mesh, wetness and route exclusions.
//! Heights use the same datum as the player and vehicle contact points.
use super::*;
mod gardens;

pub const CENTER: Vec2 = Vec2::new(1., -395.);
pub const WIDTH: f32 = 15.2;
pub const HALF_RUN: f32 = 24.;
pub const ROAD: f32 = 17.6;
const STONE: u32 = 0xcac7bc;
const COPING: u32 = 0xebe9df;
const RAIL: u32 = 0xa9a89f;

// Sections sampled perpendicular to the campus axis on the rectified
// imagery. Each sample holds X, the north shore and the south shore.
// The west arm opens early, the east arm turns south past the lookout.
const BANKS: &[(f32, f32, f32)] = &[
    (-212., -348., -348.),
    (-206., -353., -342.),
    (-189., -354., -335.),
    (-173., -356., -337.),
    (-154., -362., -344.),
    (-141., -362., -340.),
    (-129., -365., -336.),
    (-110., -373., -334.),
    (-99., -377., -335.),
    (-91., -379., -340.),
    (-85., -381., -354.),
    (-78., -383., -364.),
    (-69., -388., -370.),
    (-54., -395., -376.),
    (-41., -397., -380.),
    (-29., -400., -384.),
    (-15., -402., -387.),
    (1., -403., -387.),
    (21., -404., -385.),
    (38., -401., -383.),
    (53., -399., -381.),
    (64., -397., -378.),
    (77., -393., -372.),
    (88., -386., -365.),
    (98., -380., -355.),
    (106., -377., -355.),
    (113., -377., -354.),
    (118., -374., -353.8),
    (127., -365., -329.),
    (139., -356., -323.),
    (151., -349., -322.),
    (167., -343., -325.),
    (179., -346., -320.),
    (191., -353., -318.),
    (200., -355., -316.),
    (208., -352., -329.),
    (214., -342., -342.),
];
fn section(x: f32) -> Vec2 {
    let i = BANKS.partition_point(|p| p.0 < x).clamp(1, BANKS.len() - 1);
    let (x0, a, b) = BANKS[i - 1];
    let (x1, c, d) = BANKS[i];
    pt(a, b).lerp(pt(c, d), ((x - x0) / (x1 - x0)).clamp(0., 1.))
}
fn shore(p: Vec2) -> f32 {
    let edges = section(p.x);
    let ripple = (p.x * 0.33 + p.y * 0.28).sin() * 0.42 + (p.x * 0.89 - p.y * 0.44).sin() * 0.18;
    (p.y - edges.x)
        .min(edges.y - p.y)
        .min(p.x + 212.)
        .min(214. - p.x)
        + ripple * ((p.x - CENTER.x).abs() * 0.05).min(1.)
}
pub fn depth(p: Vec2) -> f32 {
    if p.x.abs() > 215. || !(-412. ..-310.).contains(&p.y) {
        return 0.;
    }
    let t = (shore(p) / 4.6).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub fn reserved(p: Vec2) -> bool {
    p.x.abs() < 166. && (-440. ..-300.).contains(&p.y)
}
fn rise(z: f32) -> f32 {
    0.045 + 2.86 * (1. - (z / HALF_RUN).powi(2)).max(0.)
}
pub fn deck(p: Vec2) -> f32 {
    let q = (p - CENTER).abs();
    if q.x <= WIDTH && q.y <= HALF_RUN {
        rise(q.y)
    } else {
        0.
    }
}
// A swimmer can pass through the central arch, independently of bridge traffic.
pub fn support(p: Vec2, ceiling: f32) -> f32 {
    let y = deck(p);
    if y <= ceiling + 0.008 { y } else { 0. }
}
fn underside(z: f32) -> f32 {
    if z.abs() >= 9. {
        -0.055
    } else {
        2.23 * (1. - (z / 9.).powi(2)).sqrt()
    }
}
pub fn camera_hit(p: Vec2, y: f32) -> bool {
    let top = deck(p);
    top > 0. && y < top && y > underside(p.y - CENTER.y) - 0.10
}

fn water(s: &mut Scene) {
    // Signed shore distance packed into the red vertex channel. Interpolate
    // across a single continuous mesh instead of overlapping water planes.
    let row = |j: i32| -> Vec<_> {
        (-143..=144)
            .map(|i| {
                let p = pt(i as f32 * 1.5, -412. + 1.5 * j as f32);
                (xyz(p, 0.024), shore(p))
            })
            .collect()
    };
    let mut a = row(0);
    for j in 1..=69 {
        let b = row(j);
        for i in 0..a.len() - 1 {
            let vs = [a[i], b[i], b[i + 1], a[i + 1]];
            if vs.iter().all(|v| v.1 < -1.3) {
                continue;
            }
            s.quad(vs.map(|v| v.0), WHITE, 4.);
            let vertices = &mut s.parts.last_mut().unwrap().vertices;
            for (v, (_, d)) in vertices.iter_mut().rev().take(4).zip(vs.into_iter().rev()) {
                v.color[0] = ((d + 2.) * 32.).clamp(0., 255.) as u8;
            }
        }
        a = b;
    }
    // Route planning keeps to the causeway, while movement uses depth directly.
    for i in -54..54 {
        let x = CENTER.x + 4. * i as f32 + 2.;
        if (x - CENTER.x).abs() < WIDTH {
            continue;
        }
        let mut start = None;
        for z in -412..=-309 {
            if [-2., 0., 2.]
                .into_iter()
                .any(|dx| shore(pt(x + dx, z as f32)) > -0.65)
            {
                start.get_or_insert(z);
            } else if let Some(z0) = start.take() {
                s.wall(x, (z0 + z - 1) as f32 * 0.5, 4.15, (z - z0) as f32 + 0.48);
            }
        }
    }
}

fn sloping_rail(s: &mut Scene, x: f32, z: f32, off: f32, w: f32, h: f32, color: u32) {
    let corners = |t: f32| {
        let p = vec3(x, rise(t) + off, t);
        let a = Vec3::X * w * 0.5;
        let b = Vec3::Y * h * 0.5;
        [p - a - b, p + a - b, p + a + b, p - a + b]
    };
    let a = corners(z);
    let b = corners(z + 2.4);
    for i in 0..4 {
        let j = (i + 1) % 4;
        s.face(
            [a[i], a[j], b[j], b[i]],
            shade(color, [0.62, 0.83, 1., 0.79][i]),
        );
    }
    s.face(a, c(color));
    s.face(b, c(color));
    for i in 0..3 {
        let t = z + 0.4 + i as f32 * 0.8;
        s.collider(vec3(x, rise(t) + off, t), vec3(w, h, 0.81));
    }
}

fn arch(s: &mut Scene) {
    s.origin = xyz(CENTER, 0.);
    let surface = |x: f32, z: f32, h: f32| vec3(x, rise(z) + h, z);
    for j in -48_i32..48 {
        let a = j as f32 * 0.5;
        let b = a + 0.5;
        let mut band = |x: f32, u: f32, h: f32, col: u32| {
            s.quad(
                [
                    surface(x, a, h),
                    surface(x, b, h),
                    surface(u, b, h),
                    surface(u, a, h),
                ],
                c(col),
                geometry::surface(col),
            );
        };
        band(-8.8, 8.8, 0., 0x788698);
        if j.rem_euclid(12) < 6 {
            band(-0.068, 0.068, 0.009, 0xf1d286);
        }
        for k in [-1., 1.] {
            band(k * 8.39, k * 8.51, 0.012, 0xf3efe4);
            band(k * 8.8, k * WIDTH, 0.08, 0xe9deca);
            band(k * 8.8, k * 9.07, 0.108, STONE);
            band(k * 13.3, k * 13.49, 0.098, 0x8f8f87);
        }
        let lo = |x: f32, z: f32| vec3(x, underside(z), z);
        if a >= -9. && b <= 9. {
            s.face(
                [lo(-WIDTH, a), lo(WIDTH, a), lo(WIDTH, b), lo(-WIDTH, b)],
                c(0x716e68),
            );
        }
        for k in [-1., 1.] {
            let x = WIDTH * k;
            s.face(
                [surface(x, a, 0.08), surface(x, b, 0.08), lo(x, b), lo(x, a)],
                c(0x999992),
            );
            s.face(
                [
                    surface(k * 8.8, a, 0.08),
                    surface(k * 8.8, b, 0.08),
                    surface(k * 8.8, b, 0.),
                    surface(k * 8.8, a, 0.),
                ],
                c(RAIL),
            );
            if a >= -9. && b <= 9. {
                let p = lo(x + k * 0.035, a);
                let q = lo(x + k * 0.035, b);
                let up = Vec3::Y * 0.36;
                s.face(
                    [p, q, q + up, p + up],
                    shade(COPING, if j % 3 == 0 { 0.76 } else { 0.92 }),
                );
            }
        }
    }
    for d in [-1., 1.] {
        s.collider(vec3(0., 0.48, d * 8.62), vec3(2. * WIDTH - 0.4, 1., 0.84));
    }
    for k in [-1., 1.] {
        let x = k * (WIDTH - 0.34);
        s.wall(CENTER.x + x, CENTER.y, 0.58, 2. * HALF_RUN);
        // Stop lateral entry through solid spandrels, leaving a clear swim channel.
        for d in [-1., 1.] {
            s.collider(vec3(x, 0.62, d * 15.6), vec3(0.53, 1.26, 14.9));
        }
        // The bright stone balustrades occupy the middle 33.6 m. Lower
        // wing walls follow the last 7.2 m of each approach.
        for i in -10_i32..=10 {
            let z = i as f32 * 2.4;
            let h = rise(z);
            if i.abs() > 7 {
                let z0 = if i > 0 { z - 2.4 } else { z };
                let height = 0.46 + 0.15 * (10 - i.abs()) as f32;
                for (y, w, h, n) in [
                    (height * 0.5, 0.55, height, STONE),
                    (height + 0.06, 0.66, 0.12, COPING),
                ] {
                    sloping_rail(s, x, z0, y, w, h, n);
                }
                continue;
            }
            let end = i.abs() == 7;
            let w = if end { 0.8 } else { 0.39 };
            s.cube(x, h + 0.72, z, w, 1.4, w, STONE);
            s.cube(x, h + 1.36, z, w + 0.09, 0.12, w + 0.09, COPING);
            s.ball(vec3(x, h + 1.51, z), Vec3::splat(w * 0.47), COPING);
            if i == 7 {
                continue;
            }
            for (off, w, r, n) in [(0.20, 0.49, 0.24, RAIL), (1.12, 0.32, 0.16, COPING)] {
                sloping_rail(s, x, z, off, w, r, n);
            }
            for j in 1..=4 {
                let u = z + 0.48 * j as f32;
                s.cube(x, rise(u) + 0.67, u, 0.16, 0.8, 0.14, STONE);
            }
        }
        // A stone name tablet at either end faces arriving visitors.
        s.yaw = if k > 0. { 0. } else { PI };
        s.cube(12.74, 0.82, 23.6, 2.89, 1.64, 0.66, STONE);
        s.cube(12.74, 1.69, 23.6, 3.04, 0.18, 0.79, COPING);
        s.board("将军桥", vec3(12.74, 1., 23.955), 2.64, 0.86, 0x565b5b);
        s.yaw = 0.;
    }
    s.origin = Vec3::ZERO;
}

// Long, fine sprays of hanging foliage around the two bridgeheads.
fn willow(s: &mut Scene, base: Vec2, seed: u32) {
    let mut rng = light::Seed(seed);
    s.wall(base.x, base.y, 0.59, 0.59);
    let root = xyz(base, 0.);
    let fork = root + vec3(0.42, 3.2, 0.17);
    s.rod(root, fork, 0.31, 0.19, 0x655441, 8);
    for i in 0..10 {
        let d = dir(i as f32 * 2.4);
        let b = fork + xyz(d * 1.55, 1.8 + rng.unit() * 1.73);
        let tip = b + xyz(d * (1.6 + rng.unit() * 1.3), 0.4);
        s.rod(fork, b, 0.13, 0.062, 0x614e38, 5);
        s.rod(b, tip, 0.062, 0.018, 0x665d49, 4);
        for j in 0..5 {
            let m = b.lerp(tip, j as f32 / 5.) + Vec3::Y * 0.28;
            let a = xyz(dir(j as f32 * 2.4), 0.22) * 1.75;
            let v = vec3(0.25, 1.27, -0.16);
            s.quad(
                [m - a - v, m + a - v, m + a + v, m - a + v],
                shade(0x778b44, 0.83 + rng.unit() * 0.23),
                6.,
            );
        }
        for _ in 0..12 {
            let top =
                b.lerp(tip, rng.unit()) + vec3(rng.signed(), rng.signed() * 0.6, rng.signed());
            let tail = top + xyz(d * (0.35 + rng.unit() * 0.81), -2.1 - rng.unit() * 3.25);
            let w = xyz(dir(rng.unit() * TAU), 0.) * (0.15 + rng.unit() * 0.36);
            let col = shade(
                [0x86944e, 0x8c9a54, 0x526836, 0xa2a55a][i % 4],
                0.76 + rng.unit() * 0.39,
            );
            s.quad([top - w, top + w, tail + w * 0.3, tail - w * 0.3], col, 6.);
        }
    }
}

// Two low, unnamed footprints between the northern path and the campus edge.
fn banks(s: &mut Scene) {
    for (x, z, w, d, angle, floors) in [
        (-74., -442., 69., 22., -0.184, 3),
        (-132., -420., 33., 19., -0.31, 2),
    ] {
        s.origin = vec3(x, 0., z);
        s.yaw = angle;
        landmarks::wing(s, 0., 0., w, d, floors);
        s.cube(0., 3.58, d * 0.5 + 1.06, 11.1, 0.36, 2.85, 0xe1d9cc);
        s.cube(0., 1.62, d * 0.5 + 0.55, 6., 3.24, 1.16, 0x45748a);
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
    }
    gardens::build(s);
    for (x, z) in [(-130., -323.), (53., -369.), (92., -337.), (139., -309.8)] {
        s.wall(x, z, 2.55, 0.67);
        for k in [-1., 1.] {
            s.cube(x + k * 0.87, 0.21, z, 0.17, 0.42, 0.56, 0x4e544f);
            s.cube(x + k * 0.87, 0.62, z + 0.26, 0.095, 0.7, 0.10, 0x4e544f);
        }
        for j in -1..=1 {
            s.cube(x, 0.46, z + j as f32 * 0.19, 2.55, 0.077, 0.168, 0x795443);
            s.cube(
                x,
                0.8 + j as f32 * 0.12,
                z + 0.245,
                2.55,
                0.1,
                0.065,
                0x795443,
            );
        }
    }
}

pub fn build(s: &mut Scene) {
    water(s);
    banks(s);
    arch(s);
    for (i, (x, z)) in [
        (-18., -383.),
        (24., -382.),
        (-19., -405.),
        (22., -407.),
        (63., -374.),
        (-69., -366.),
        (83., -364.),
        (129., -324.),
    ]
    .into_iter()
    .enumerate()
    {
        willow(s, pt(x, z), 1249 + 413 * i as u32);
    }
    for k in [-1., 1.] {
        for j in [-1., 1.] {
            let p = CENTER + pt(k * (WIDTH + 0.55), j * 24.56);
            campus::lamp(s, p.x, p.y);
            let mut rng = light::Seed(p.y.to_bits() ^ p.x.to_bits());
            for i in 0..46 {
                let x = CENTER.x + k * (15.7 + i as f32 * 0.66);
                let banks = section(x);
                let mut q = pt(x, if j < 0. { banks.x } else { banks.y });
                q.y += rng.signed() * 0.35;
                let r = 0.29 + rng.unit() * 0.52;
                s.ball(
                    xyz(q, 0.052),
                    vec3(r, r * 0.47, r * 0.83),
                    [0x8f8b75, 0x756d5b, 0xaca18b][i % 3],
                );
                for _ in 0..4 {
                    let a = xyz(q + pt(rng.signed() * 0.4, j * 0.45), 0.);
                    let b = a + vec3(
                        rng.signed() * 0.23,
                        0.25 + rng.unit() * 0.68,
                        rng.signed() * 0.31,
                    );
                    s.face(
                        [a - Vec3::X * 0.04, a + Vec3::X * 0.04, b, b],
                        shade(0x7b8544, 0.7 + 0.5 * rng.unit()),
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_end_walks_join_the_bridge_without_crossing_planting_or_water() {
        let scene = world();
        for k in [-1., 1.] {
            let points = [
                pt(0., -305.),
                pt(0., -319.4),
                pt(k * 36., -319.4),
                pt(k * 36., -345.8),
                pt(k * 21., -351.6),
                pt(k * 6., -353.4),
                pt(CENTER.x, -354.),
                CENTER + pt(0., 30.),
            ];
            for pair in points.windows(2) {
                let mut g = Game {
                    p: pair[0],
                    ..Game::default()
                };
                for i in 0..120 {
                    if i % 18 == 0 {
                        g.nearby_solids(&scene);
                    }
                    g.velocity = (pair[1] - pair[0]) * 0.5;
                    g.foot_step(1. / 60., false, false);
                    assert!(clear(&scene.walls, g.p, 0.45), "blocked at {:?}", g.p);
                    assert!(g.motion.water == 0. && g.h == 0.);
                }
                assert!(
                    g.p.distance(pair[1]) < 0.03,
                    "stopped at {:?} before {:?}",
                    g.p,
                    pair[1]
                );
            }
        }
    }
    #[test]
    fn traffic_crosses_dry_and_swimmers_pass_below() {
        let scene = world();
        for mode in 0..3 {
            for sign in [-1., 1.] {
                let mut g = Game {
                    p: CENTER + pt(0., 30. * sign),
                    bike: mode == 1,
                    driving: mode == 2,
                    face: if sign > 0. { 0. } else { PI },
                    ..Default::default()
                };
                let mut height = 0_f32;
                for _ in 0..300 {
                    g.nearby_solids(&scene);
                    g.velocity = dir(g.face) * 6.;
                    if mode == 0 {
                        g.foot_step(1. / 30., false, false)
                    } else {
                        g.vehicle_step(1. / 30.);
                    }
                    height = height.max(g.h);
                    assert_eq!(
                        g.motion.water, 0.,
                        "mode {mode}, pos {:?}, height {}",
                        g.p, g.h
                    );
                }
                assert!(
                    height > 2.8 && g.h < 0.01 && (g.p.y - CENTER.y) * sign < -29.,
                    "{} {:?} {}",
                    mode,
                    g.p,
                    g.h
                );
            }
        }
        let mut swimmer = Game {
            p: CENTER + pt(-17., 0.),
            face: PI * 0.5,
            ..Default::default()
        };
        for _ in 0..540 {
            swimmer.nearby_solids(&scene);
            swimmer.velocity = Vec2::X * 2.;
            swimmer.foot_step(1. / 30., true, true);
            assert!(swimmer.motion.water > 0.9 && swimmer.h == 0. && swimmer.vy == 0.);
        }
        assert!(swimmer.p.x > CENTER.x + 18.);
        assert_eq!(swimmer.motion.name(), "游泳");
        swimmer.velocity = Vec2::ZERO;
        for _ in 0..60 {
            swimmer.foot_step(1. / 60., false, false);
        }
        assert_eq!(swimmer.motion.name(), "踩水");
        assert!(!swimmer.vehicle_room(&scene, true));
        swimmer.change_stance(traversal::Stance::Crawl);
        assert_eq!(swimmer.motion.stance, traversal::Stance::Stand);
        swimmer.visit(zhiyuan::BRIDGE, true);
        assert!(swimmer.vehicle_room(&scene, true));
        assert_eq!(swimmer.motion.fx.ring(), Vec4::ZERO);
    }
    #[test]
    fn leaving_the_bank_releases_water_and_vehicle_state() {
        let scene = world();
        let mut g = Game {
            p: pt(113., -347.),
            driving: true,
            velocity: pt(0., -22.),
            ..Default::default()
        };
        let mut splash = false;
        for _ in 0..210 {
            g.nearby_solids(&scene);
            g.vehicle_step(1. / 60.);
            splash |= g.motion.fx.ring().w > 0.;
        }
        assert!(
            splash && g.motion.water > 0.72 && g.motion.fx.sink > 0.73,
            "pos {:?}, wet {}",
            g.p,
            g.motion.water
        );
        assert_eq!(g.velocity, Vec2::ZERO);
        g.driving = false;
        for _ in 0..460 {
            g.nearby_solids(&scene);
            g.velocity = Vec2::Y * g.motion.speed(false);
            g.foot_step(1. / 60., false, false);
            if g.p.y > -351. {
                break;
            }
        }
        assert!(g.motion.can_ride() && g.motion.immersion() == 0. && g.motion.fx.sink == 0.);
    }

    #[test]
    fn wall_impact_rebounds_and_settles_without_clipping() {
        for fps in [30., 60., 120.] {
            let mut g = Game {
                p: Vec2::ZERO,
                velocity: pt(0., -18.),
                driving: true,
                ..Default::default()
            };
            g.motion.solids.push(traversal::Solid::new(
                pt(0., -4.),
                0.,
                pt(12., 0.28),
                0.,
                4.,
            ));
            let mut peak = 0_f32;
            for _ in 0..(fps * 1.5) as i32 {
                g.vehicle_step(1. / fps);
                assert!(g.p.y > -1.6);
                peak = peak.max(g.motion.fx.shake().length());
            }
            assert!(peak > 0.06 && g.velocity.y > 0. && g.motion.fx.shake() == Vec3::ZERO);
        }
    }
}
