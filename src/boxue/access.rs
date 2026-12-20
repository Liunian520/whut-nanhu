//! The long roofs meet the side streets. The short roofs open onto footpaths.
//! X below is distance from the square axis, mirrored across the plaza.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Opening {
    z: f32,
    start: f32,
    end: f32,
    half: f32,
}

pub(super) const DRIVES: [f32; 2] = [-163., -74.];
const STEPS: usize = 18;
const SITES: [Opening; 4] = [
    Opening {
        z: DRIVES[0],
        start: 73.,
        end: 47.,
        half: 3.66,
    },
    Opening {
        z: DRIVES[1],
        start: 73.,
        end: 47.,
        half: 3.66,
    },
    Opening {
        z: -202.,
        start: 28.,
        end: 39.8,
        half: 2.37,
    },
    Opening {
        z: -122.,
        start: 45.6,
        end: 56.8,
        half: 2.37,
    },
];
const CURB: u32 = 0xa6a293;
const IRON: u32 = 0x385354;
const PAINT: u32 = 0xf6cc51;

impl Opening {
    fn drive(self) -> bool {
        self.start > self.end
    }
    fn x(self, t: f32) -> f32 {
        self.start + t * (self.end - self.start)
    }
    fn height(self, t: f32) -> f32 {
        if self.drive() {
            -3.34 * ((t - 0.045) / 0.885).clamp(0., 1.)
        } else {
            -0.158
                * ((t - 0.07) * STEPS as f32 / 0.78)
                    .floor()
                    .clamp(0., STEPS as f32)
        }
    }
    fn level(self, p: Vec2) -> Option<f32> {
        let t = (p.x.abs() - self.start) / (self.end - self.start);
        ((0. ..=1.).contains(&t) && (p.y - self.z).abs() <= self.half).then(|| self.height(t))
    }
}

// Cut the same holes in the terrain, paving and planted beds. All are real
// mesh boundaries so the sunken floors also work in the reflection pass.
pub(super) fn panels(rect: [f32; 4], mut draw: impl FnMut(f32, f32, f32, f32)) {
    fn split([l, r, a, b]: [f32; 4], sites: &[Opening], draw: &mut impl FnMut(f32, f32, f32, f32)) {
        if r <= l || b <= a {
            return;
        }
        for (i, &o) in sites.iter().enumerate() {
            let top = o.z - o.half;
            let bottom = o.z + o.half;
            if a >= bottom || b <= top {
                continue;
            }
            let inner = o.start.min(o.end);
            let outer = o.start.max(o.end);
            let rest = &sites[i + 1..];
            split([l, r, a, top], rest, draw);
            split([l, r, bottom, b], rest, draw);
            for (x, u) in [
                (l, r.min(-outer)),
                (l.max(-inner), r.min(inner)),
                (l.max(outer), r),
            ] {
                if u > x {
                    draw(
                        (x + u) * 0.5,
                        (a.max(top) + b.min(bottom)) * 0.5,
                        u - x,
                        b.min(bottom) - a.max(top),
                    );
                }
            }
            return;
        }
        draw((l + r) * 0.5, (a + b) * 0.5, r - l, b - a);
    }
    split(rect, &SITES, &mut draw);
}

pub fn grade(p: Vec2) -> f32 {
    if p.y > -69. || p.y < -205. || p.x.abs() > 73. {
        return 0.;
    }
    SITES.iter().find_map(|o| o.level(p)).unwrap_or(0.)
}

fn driveway(s: &mut Scene, o: Opening, k: f32) {
    let w = o.half;
    let p = |t, side, dy| vec3(k * o.x(t), o.height(t) + dy, o.z + side);
    for (a, b) in [(0., 0.045), (0.045, 0.93), (0.93, 1.)] {
        let mut line =
            |l, r, h, col| s.face([p(a, l, h), p(b, l, h), p(b, r, h), p(a, r, h)], c(col));
        line(-w, w, 0., 0x626664);
        for j in [-1., 1.] {
            line(j * (w - 0.26), j * (w - 0.35), 0.012, 0xf3efdd);
            line(j * 0.055, j * 0.12, 0.012, PAINT);
        }
    }
    // Transverse grooves, a trench drain at the crest and two direction arrows.
    for i in 0..57 {
        let t = 0.065 + i as f32 * 0.015;
        for j in [-1., 1.] {
            let a = j * 0.22;
            let b = j * (w - 0.41);
            s.face(
                [
                    p(t, a, 0.008),
                    p(t + 0.002, a, 0.008),
                    p(t + 0.009, b, 0.008),
                    p(t + 0.007, b, 0.008),
                ],
                c(0x858783),
            );
        }
    }
    for j in [-1., 1.] {
        let center = -j * k * 1.76;
        let arrow = |u, v| p(0.29 + j * 0.038 * u, center + v, 0.022);
        s.face(
            [
                arrow(-1.6, -0.12),
                arrow(0.52, -0.12),
                arrow(0.52, 0.12),
                arrow(-1.6, 0.12),
            ],
            c(0xf4f0d9),
        );
        s.face(
            [
                arrow(0.35, -0.61),
                arrow(1.62, 0.),
                arrow(0.35, 0.61),
                arrow(0.5, 0.),
            ],
            c(0xf4f0d9),
        );
    }
    let street = if k > 0. { 78. } else { 74. };
    let d = street - o.start + 0.22;
    s.floor(
        k * (o.start + d * 0.5),
        o.z,
        d,
        2. * w + 0.95,
        0.038,
        0x747b81,
    );
    for i in 0..9 {
        s.floor(
            k * (o.start + 0.08 + i as f32 * 0.038),
            o.z,
            0.021,
            2. * w,
            0.046,
            0x343d3b,
        );
    }
    for j in [-1., 1.] {
        let edge = o.z + j * (w + 0.17);
        s.floor(k * (o.start + d * 0.5), edge, d, 0.14, 0.043, 0xdcd7be);
        for i in 0..4 {
            s.cube(
                k * (o.start - 0.63),
                0.155 + i as f32 * 0.23,
                edge,
                0.32,
                0.23,
                0.35,
                if i % 2 == 0 { 0x262f31 } else { PAINT },
            );
        }
    }
}

fn stair(s: &mut Scene, o: Opening, k: f32) {
    let p = |t, y, z| vec3(k * o.x(t), y, o.z + z);
    let w = o.half;
    // A flush stone threshold bridges the gap in the grass border.
    s.floor(k * (o.start - 0.68), o.z, 1.44, 2. * w + 0.64, 0.042, STONE);
    let t = |i| 0.07 + i as f32 * 0.78 / STEPS as f32;
    for i in 0..=STEPS {
        let a = if i == 0 { 0. } else { t(i) };
        let b = if i == STEPS { 1. } else { t(i + 1) };
        let h = o.height((a + b) * 0.5);
        s.face(
            [p(a, h, -w), p(a, h, w), p(b, h, w), p(b, h, -w)],
            c(0xc6c3b5),
        );
        if i < STEPS {
            s.face(
                [
                    p(b, h, -w),
                    p(b, h, w),
                    p(b, h - 0.158, w),
                    p(b, h - 0.158, -w),
                ],
                c(0x726e63),
            );
            s.floor(
                k * o.x(b) - k * 0.034,
                o.z,
                0.06,
                w * 2.,
                h + 0.007,
                0x988864,
            );
        }
    }
    for j in [-1., 1.] {
        let z = j * (w - 0.19);
        let rail = |i| p(t(i), 0.96 - 0.158 * i as f32, z);
        s.rod(rail(0), rail(STEPS), 0.045, 0.045, IRON, 6);
        for i in (0..=STEPS).step_by(3) {
            s.rod(rail(i) - Vec3::Y * 1.06, rail(i), 0.035, 0.035, IRON, 5);
        }
    }
}

fn shelter(s: &mut Scene, o: Opening, k: f32) {
    let drive = o.drive();
    let w = o.half;
    let length = (o.end - o.start).abs();
    let mid = k * o.x(0.5);
    let sign = (k * (o.start - o.end)).signum();
    let height = o.height(1.);
    // Retaining walls continue below the datum. A closed shutter bounds
    // the model at the foot of each run. No invented underground floor plan.
    for j in [-1., 1.] {
        let z = o.z + j * (w + 0.16);
        s.wall(mid, z, length, 0.32);
        s.cube(
            mid,
            height * 0.5 + 0.22,
            z,
            length,
            0.44 - height,
            0.32,
            CURB,
        );
        s.cube(mid, 0.46, z, length + 0.09, 0.09, 0.41, TRIM);
        s.cube(mid, 0.87, z, length, 0.07, 0.071, IRON);
        s.cube(mid, 1.10, z, length, 0.084, 0.085, IRON);
        if drive {
            for i in 0..13 {
                let t = (i as f32 + 0.5) / 13.;
                let pos = vec3(k * o.x(t), o.height(t) + 0.31, o.z + j * (w - 0.018));
                s.cube(
                    pos.x,
                    pos.y,
                    pos.z,
                    2.,
                    0.17,
                    0.038,
                    if i % 2 == 0 { PAINT } else { 0x383833 },
                );
                if i % 3 == 1 {
                    s.cube(pos.x, pos.y + 0.55, pos.z, 0.56, 0.093, 0.074, 0xfff4cb);
                }
            }
        }
    }
    let end = k * o.end - sign * 0.16;
    s.wall(end, o.z, 0.34, 2. * w + 0.64);
    s.cube(
        end,
        height * 0.5 + 0.775,
        o.z,
        0.34,
        1.55 - height,
        2. * w + 0.64,
        CURB,
    );
    let lintel = height + if drive { 2.68 } else { 2.36 };
    s.cube(end, 1.56, o.z, 0.47, 0.10, 2. * w + 0.78, TRIM);
    s.cube(
        end + sign * 0.18,
        (lintel + height) * 0.5,
        o.z,
        0.04,
        lintel - height,
        w * 2. - 0.14,
        0x233236,
    );
    for i in 1..=15 {
        s.cube(
            end + sign * 0.21,
            height + (lintel - height) * i as f32 / 16.,
            o.z,
            0.048,
            0.024,
            2. * w - 0.16,
            0x485151,
        );
    }
    s.cube(
        end + sign * 0.2,
        lintel + 0.13,
        o.z,
        0.15,
        0.074,
        w,
        0xfff4cb,
    );
    // Stepped glazed panels, with the high lip at the street on both sides.
    let n = if drive { 3 } else { 1 };
    for i in 0..n {
        let start = i as f32 / n as f32;
        let roof = |u: f32, v: f32| {
            let t = start + u / n as f32;
            let y = if drive {
                3.93 - 0.93 * i as f32 - u * 0.62
            } else {
                3.24 - 1.76 * u
            };
            vec3(k * o.x(t), y - v.abs() * 0.19, o.z + v * (w + 0.57))
        };
        for j in [-1., 1.] {
            for u in [0.02, 0.5, 0.98] {
                let q = roof(u, j * 0.90);
                s.rod(vec3(q.x, 0.43, q.z), q, 0.081, 0.081, IRON, 6);
            }
            for f in [0., 0.5, 1.] {
                s.rod(roof(0., f * j), roof(1., f * j), 0.067, 0.067, IRON, 5);
            }
            for b in 0..=7 {
                let u = b as f32 / 7.;
                let v = (b + 1) as f32 / 7.;
                s.rod(roof(u, 0.), roof(u, j), 0.052, 0.052, FRAME, 5);
                if b == 7 {
                    continue;
                }
                s.quad(
                    [roof(u, 0.), roof(v, 0.), roof(v, j), roof(u, j)],
                    shade(0x66a897, if b % 2 == 0 { 0.99 } else { 1.08 }),
                    12.,
                );
                s.rod(
                    roof(u, j) - Vec3::Y * 0.08,
                    roof(v, j) - Vec3::Y * 0.08,
                    0.105,
                    0.105,
                    IRON,
                    5,
                );
                if j > 0. {
                    s.collider(
                        roof((u + v) * 0.5, 0.) - Vec3::Y * 0.10,
                        vec3(length / n as f32 / 7., 0.26, 2. * w + 1.11),
                    );
                }
            }
        }
    }
    if drive {
        let x = k * o.start;
        s.cube(x, 3.36, o.z, 0.21, 0.72, 2. * w + 1.14, IRON);
        s.cube(x + sign * 0.115, 3.36, o.z, 0.03, 0.58, 5.8, 0x25556a);
        s.yaw = -sign * PI * 0.5;
        s.origin = vec3(x, 0., o.z);
        s.board("P   地下停车场", vec3(0., 3.36, 0.15), 5.54, 0.56, 0x25556a);
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
        for i in -7..=7 {
            s.cube(
                x + sign * 0.12,
                2.93,
                o.z + i as f32 * 0.48,
                0.094,
                0.13,
                0.48,
                if i % 2 == 0 { PAINT } else { 0x343537 },
            );
        }
    }
}

pub(super) fn build(s: &mut Scene, k: f32) {
    for o in SITES {
        if o.drive() {
            driveway(s, o, k);
        } else {
            stair(s, o, k);
        }
        shelter(s, o, k);
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plaza_has_only_the_eight_planned_openings() {
        let mut area = 0.;
        panels([-73.5, 73.5, -210., -64.], |x, z, w, d| {
            area += w * d;
            for o in SITES {
                for k in [-1., 1.] {
                    let gap = (x - k * o.x(0.5)).abs() - 0.5 * (w + (o.end - o.start).abs());
                    assert!(gap >= -0.001 || (z - o.z).abs() >= d * 0.5 + o.half - 0.001);
                }
            }
        });
        let voids: f32 = SITES
            .iter()
            .map(|o| 4. * o.half * (o.start - o.end).abs())
            .sum();
        assert!((area + voids - 147. * 146.).abs() < 0.01);
    }

    #[test]
    fn stairs_and_ramps_reach_the_lower_gate_and_allow_return() {
        let scene = world();
        for o in SITES {
            for k in [-1., 1.] {
                let toward = (o.end - o.start).signum() * k;
                let mut g = Game {
                    p: pt(k * o.start - toward * 2., o.z),
                    face: toward * PI * 0.5,
                    driving: o.drive(),
                    ..Default::default()
                };
                let travel = |g: &mut Game, speed: f32| {
                    for i in 0..330 {
                        if i % 20 == 0 {
                            g.nearby_solids(&scene);
                        }
                        g.velocity = Vec2::X * toward * speed;
                        if o.drive() {
                            g.vehicle_step(1. / 60.);
                        } else {
                            g.foot_step(1. / 60., false, false);
                        }
                        assert!((g.h - grade(g.p)).abs() < 0.006, "{:?} {}", g.p, g.h);
                    }
                };
                travel(&mut g, if o.drive() { 6. } else { 3. });
                assert!((g.h - o.height(1.)).abs() < 0.15, "{:?} {}", g.p, g.h);
                assert!((g.p.x - k * o.end) * toward < 0.);
                travel(&mut g, if o.drive() { -6. } else { -3. });
                assert_eq!(g.h, 0.);
                assert!((g.p.x - k * o.start) * toward < 0.);
            }
        }
    }
}
