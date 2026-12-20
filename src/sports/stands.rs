//! Unequal covered stands, with a broad west grandstand and a lower east roof.
use super::*;

const FRAME: u32 = 0x42545a;
const STEEL: u32 = 0x707e80;
const BRONZE: u32 = 0xb9a28a;
const SEAT_COLORS: [u32; 7] = [
    0xeeb339, 0x178884, 0x2478b5, 0xc33654, 0x2478b5, 0x178884, 0xeeb339,
];
const FRONT: f32 = 52.8;
const BAY: f32 = 18.2;
pub(crate) const FENCE: f32 = 51.35;

// Top edge of the canopy at the centre, used by the sign mesh too.
pub(crate) fn fascia(k: f32) -> Vec2 {
    if k > 0. { pt(60., 17.8) } else { pt(54., 29.) }
}

// u runs from the north end to the south end. t follows the transverse
// section from the pitch to the access road. The ends flare out in plan.
fn roof(k: f32, u: f32, t: f32) -> Vec3 {
    let e = u.powi(4);
    let lip = fascia(k);
    let (face, back) = if k > 0. {
        (
            vec3(60. - 9. * e, lip.y, 66. * u),
            vec3(89.4 - 9.8 * e, 12., (76.5 - 1.4 * u) * u),
        )
    } else {
        (
            vec3(54. - 7. * e, lip.y - 2.6 * e, 67.8 * u),
            vec3(96. - 7. * e, 23.8 - 0.4 * e, (76. + 4. * u) * u),
        )
    };
    let mut p = face.lerp(back, t);
    p.x *= k;
    p.y += if k > 0. { 1.64 } else { 1.19 } * (t * PI).sin();
    p
}
fn ribs(s: &mut Scene, k: f32) {
    let east = k > 0.;
    // Three dark folds, each behind a projecting light lip on the east.
    let section: &[(f32, f32, u32)] = if east {
        &[
            (0., 0., WHITE_WALL),
            (0.037, 0., BRONZE),
            (0.36, 0., SILVER_LOUVER),
            (0.61, 0., WHITE_WALL),
            (0.64, 0., 0x213941),
            (0.644, -1.59, 0x324852),
            (0.725, -0.18, WHITE_WALL),
            (0.75, -0.12, 0x213941),
            (0.753, -1.49, 0x344e59),
            (0.838, -0.11, WHITE_WALL),
            (0.867, -0.13, 0x1b3641),
            (0.87, -1.42, 0x355361),
            (0.971, 0., WHITE_WALL),
            (1., 0., WHITE_WALL),
        ]
    } else {
        &[
            (0., 0., WHITE_WALL),
            (0.04, 0., BRONZE),
            (0.48, 0., 0xcbbaa2),
            (0.67, 0., SILVER_LOUVER),
            (0.967, 0., WHITE_WALL),
            (1., 0., WHITE_WALL),
        ]
    };
    for i in -36..36 {
        let a = i as f32 / 36.;
        let b = (i + 1) as f32 / 36.;
        let f = |u, t, h| roof(k, u, t) + Vec3::Y * h;
        for span in section.windows(2) {
            let (t, h, col) = span[0];
            let (v, y, _) = span[1];
            let strip = [f(a, t, h), f(b, t, h), f(b, v, y), f(a, v, y)];
            let rim = i == -36 || i == 35;
            let col = if rim { WHITE_WALL } else { col };
            s.face(strip, shade(col, if i % 3 == 0 { 0.971 } else { 1. }));
            if !rim && t < 0.62 {
                s.face(
                    [
                        f(a, t, h + 0.045),
                        f(a + 0.00058, t, h + 0.045),
                        f(a + 0.00058, v, y + 0.045),
                        f(a, v, y + 0.045),
                    ],
                    c(0x9ca6a8),
                );
            }
        }
        for (t, width) in [(0., 1.34), (1., 1.12)] {
            s.face(
                [f(a, t, 0.), f(b, t, 0.), f(b, t, -width), f(a, t, -width)],
                c(WHITE_WALL),
            );
        }
        for (t, v) in [(0., 0.47), (0.47, 1.)] {
            s.face(
                [
                    f(a, t, -1.34),
                    f(b, t, -1.34),
                    f(b, v, -1.34),
                    f(a, v, -1.34),
                ],
                c(0x899294),
            );
        }
    }
    for end in [-1., 1.] {
        for j in 0..12 {
            let t = j as f32 / 12.;
            let v = (j + 1) as f32 / 12.;
            let a = roof(k, end, t);
            let b = roof(k, end, v);
            let d = Vec3::Y * 1.85;
            s.face([a, b, b - d, a - d], c(SILVER_LOUVER));
            let a1 = roof(k, end * 0.974, t) + Vec3::Y * 0.06;
            let b1 = roof(k, end * 0.974, v) + Vec3::Y * 0.06;
            s.face(
                [a + Vec3::Y * 0.06, b + Vec3::Y * 0.06, b1, a1],
                c(WHITE_WALL),
            );
        }
    }
    // Exposed diagonal trusses and a line of lamps in the soffit.
    for j in -8..=8 {
        let u = j as f32 / 8.5;
        let foot = roof(k, u, 0.66);
        let post = vec3(foot.x, 0., foot.z);
        s.rod(post, foot - Vec3::Y * 1.14, 0.56, 0.44, STEEL, 8);
        let p = |i: usize| roof(k, u, i as f32 / 12.) - Vec3::Y * 1.31;
        let q = |i: usize| p(i) - Vec3::Y * (0.3 + 1.72 * (i as f32 * PI / 12.).sin());
        for i in 0..12 {
            s.rod(q(i), q(i + 1), 0.11, 0.11, SILVER_LOUVER, 5);
            s.rod(
                if i % 2 == 0 { p(i) } else { q(i) },
                if i % 2 == 0 { q(i + 1) } else { p(i + 1) },
                0.075,
                0.075,
                STEEL,
                4,
            );
        }
        let light = q(1);
        s.cube(light.x, light.y - 0.16, light.z, 0.72, 0.27, 1.59, 0x344a53);
        for dz in [-0.49, 0., 0.49] {
            s.cube(
                light.x - k * 0.22,
                light.y - 0.31,
                light.z + dz,
                0.51,
                0.055,
                0.41,
                0xfff4cb,
            );
        }
    }
}

fn chairs(s: &mut Scene, k: f32, x: f32, y: f32, z: f32, col: u32) {
    // Seat shells have separate fronts and backs, but no thousands of
    // individual collision boxes on the terraced concrete underneath.
    let back = vec3(k * (x + 0.22), y + 0.33, z);
    let d = Vec3::Z * 0.247;
    let top = back + vec3(k * 0.073, 0.39, 0.);
    let front = back - Vec3::X * k * 0.47;
    s.face(
        [back - d, back + d, top + d * 0.92, top - d * 0.92],
        shade(col, 0.94),
    );
    s.face([front - d, front + d, back + d, back - d], c(col));
    let low = front + vec3(k * 0.065, -0.33, 0.);
    s.face(
        [front - d, front + d, low + d * 0.68, low - d * 0.68],
        shade(col, 0.61),
    );
}

fn terraces(s: &mut Scene, k: f32) {
    let west = k < 0.;
    let rows = if west { 22 } else { 15 };
    let start = 1.78;
    let rise = if west { 0.56 } else { 0.51 };
    let depth = if west { 0.97 } else { 0.94 };
    let half = 3.5 * BAY;
    // A front cross aisle and continuous coloured seating blocks.
    s.cube(k * 52.08, start * 0.5, 0., 1.49, start, half * 2., 0x859095);
    for j in 0..rows {
        let y = start + (j + 1) as f32 * rise;
        let x = FRONT + (j as f32 + 0.5) * depth;
        s.cube(k * x, y * 0.5, 0., depth + 0.002, y, 2. * half, 0x929899);
        for (i, col) in SEAT_COLORS.iter().enumerate() {
            let z = (i as f32 - 3.) * BAY;
            let centre = west && i == 3;
            if centre && j >= 4 {
                continue;
            }
            let gap = j == 6 || j == 7;
            if gap && !centre {
                continue;
            }
            for n in -14_i32..=14 {
                let a = n as f32 * 0.54;
                if (j < 6 && n.abs() <= 2 && i % 2 == 1) || (centre && n.abs() < 3) {
                    continue;
                }
                chairs(s, k, x, y, z + a, *col);
            }
        }
        for i in 0..=7 {
            let z = (i as f32 * BAY - half).clamp(-half + 0.63, half - 0.63);
            // Thirds keep the step height below the walking threshold.
            for step in 0..2 {
                let t = (step + 1) as f32 / 3.;
                let top = y - rise * (1. - t);
                s.cube(
                    k * (x - depth * (1.33 - t)),
                    top - 0.103,
                    z,
                    depth / 3.,
                    0.206,
                    1.3,
                    0xc7c9c1,
                );
            }
        }
    }
    // Access from the curved running-track concourse at either end.
    for end in [-1., 1.] {
        for j in 0..10 {
            let h = (j + 1) as f32 * start / 10.;
            s.cube(
                k * 52.11,
                h * 0.5,
                end * (half + 3.23 - j as f32 * 0.34),
                1.48,
                h,
                0.34,
                0xc1c3c0,
            );
        }
    }
    let back = FRONT + rows as f32 * depth;
    let y = start + rows as f32 * rise;
    s.cube(k * (back + 1.), y * 0.5, 0., 2., y, half * 2., PLINTH);
    for z in [-2.5, -1.5, -0.5, 0.5, 1.5, 2.5] {
        let z = z * BAY;
        for j in [2, 10, rows - 2] {
            let h = start + (j + 1) as f32 * rise;
            let x = FRONT + j as f32 * depth;
            s.cube(k * x, h + 0.48, z + 0.84, 0.068, 0.95, 0.068, STEEL);
        }
        s.rod(
            vec3(k * (FRONT + 2. * depth), start + 3. * rise + 0.95, z + 0.84),
            vec3(k * (back - 2. * depth), y - rise + 0.95, z + 0.84),
            0.046,
            0.046,
            STEEL,
            5,
        );
    }
    // End cheeks and access tunnels visible from the bends.
    for side in [-1., 1.] {
        let z = side * (half + 0.17);
        s.cube(
            (back + FRONT) * k * 0.5,
            start * 0.5,
            z,
            back - FRONT + 3.8,
            start,
            0.41,
            WHITE_WALL,
        );
        s.face(
            [
                vec3(k * FRONT, start, z),
                vec3(k * back, start, z),
                vec3(k * back, y + 1., z),
                vec3(k * FRONT, start + 1., z),
            ],
            c(0xb9c3c5),
        );
        s.rod(
            vec3(k * FRONT, start + 1., z),
            vec3(k * back, y + 1., z),
            0.11,
            0.11,
            SILVER_LOUVER,
            5,
        );
        for n in [1., 2.] {
            let u = side * n * BAY;
            s.cube(
                k * (FRONT + 0.74),
                start + 0.9,
                u,
                1.57,
                2.28,
                2.36,
                0x193240,
            );
            s.cube(
                k * (FRONT + 0.69),
                start + 2.06,
                u,
                1.74,
                0.19,
                2.61,
                0xcbcfcc,
            );
        }
    }
    if west {
        for (x, h, w, d) in [
            (60., 6., 6.8, 20.),
            (65.2, 9.8, 5.6, 20.),
            (71., 13.6, 6.4, 17.6),
        ] {
            s.cube(-x, h - 1.37, 0., w, 2.74, d, 0x26414d);
            s.cube(-x, h + 0.08, 0., w + 0.24, 0.19, d + 0.38, 0xbdc6c6);
            for j in -4..=4 {
                s.cube(
                    -x + w * 0.5 + 0.055,
                    h - 1.34,
                    j as f32 * 2.,
                    0.14,
                    2.74,
                    0.093,
                    FRAME,
                );
            }
            for dz in [-0.51, 0.51] {
                s.cube(-x, h - 0.96, d * dz, w + 0.04, 0.16, 0.095, STEEL);
            }
        }
    }
}

// Exterior glazing and the stepped silver fascia on its cantilever.
fn back_wall(s: &mut Scene, k: f32) {
    for i in -16..16 {
        let u = i as f32 / 16.;
        let v = (i + 1) as f32 / 16.;
        let p = roof(k, u, 0.86);
        let q = roof(k, v, 0.86);
        let (a, b) = (p.xz(), q.xz());
        let mid = (a + b) * 0.5;
        let size = (b - a).length();
        s.origin = xyz(mid, 0.);
        s.yaw = -(b.x - a.x).atan2(b.y - a.y);
        let h = (p.y + q.y) * 0.5 - 1.17;
        s.cube(0., h * 0.5, 0., 0.54, h, size + 0.12, GLASS_DARK);
        s.cube(k * 0.49, 0.54, 0., 0.57, 1.08, size + 0.12, PLINTH);
        s.cube(k * 0.45, h * 0.5, size * 0.5, 0.4, h, 0.29, SILVER_LOUVER);
        for y in [5.28, 9.48] {
            s.cube(0., y, 0., 7.9, 0.41, size + 0.12, 0x999f9f);
            s.cube(k * 3.9, y, 0., 0.18, 0.59, size + 0.15, WHITE_WALL);
        }
        if matches!(i, -12 | -11 | -1 | 0 | 10 | 11) {
            // The paired stair landings share a glazed lobby at both levels.
            for y in [1.75, 7.15] {
                s.cube(k * 0.43, y, 0., 0.38, 3.5, 4.35, GLASS_TEAL);
                for dz in [-2.1, 0., 2.1] {
                    s.cube(k * 0.69, y, dz, 0.12, 3.5, 0.11, FRAME);
                }
                s.cube(k * 0.86, y + 1.87, 0., 1.29, 0.12, 4.48, SILVER_LOUVER);
                s.cube(k * 1.18, y + 1.79, 0., 0.25, 0.04, 3.88, 0xfff4cb);
            }
        }
        if k < 0. {
            for y in [13.8, 17.6, 21.4] {
                s.cube(0., y, 0., 5.7, 0.56, size + 0.15, WHITE_WALL);
            }
        }
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
        // Follow the bowed back wall for vehicle routes as well as pedestrians.
        let inner = if mid.y.abs() <= 65. {
            FENCE
        } else {
            mid.x.abs() - 0.95
        };
        let outer = mid.x.abs() + 0.95;
        s.wall(
            k * (inner + outer) * 0.5,
            mid.y,
            outer - inner,
            (b.y - a.y).abs() + 0.26,
        );
    }
    // A long paved strip under each stair and the apron behind the seats.
    s.floor(
        k * 78.,
        0.,
        if k > 0. { 41. } else { 45. },
        155.,
        0.023,
        0xaca79c,
    );
    for z in [-49., 0., 49.] {
        let edge = roof(k, z / 76., 0.86);
        let x = edge.x + k * 6.4;
        let z = edge.z;
        let land = if z == 0. { 5.5 } else { 3.4 };
        s.cube(x - k * 1.48, 5.21, z, 6.75, 0.53, land * 2., WHITE_WALL);
        s.cube(x + k * 1.74, 6.04, z, 0.11, 1.24, land * 2., 0x7c939c);
        for end in [-1., 1.] {
            for i in 0..31 {
                let h = 5.475 * (1. - i as f32 / 31.);
                let u = z + end * (land + 0.17 + 0.34 * i as f32);
                s.cube(x, h - 0.2, u, 3.52, 0.4, 0.34, 0xb4babb);
            }
            for side in [-1., 1.] {
                let ax = x + side * 1.72;
                let top = vec3(ax, 5.45, z + end * land);
                let toe = vec3(ax, 0.12, z + end * (land + 10.51));
                let rail = Vec3::Y * 1.11;
                s.face([top, toe, toe + rail, top + rail], c(0x879fa6));
                s.rod(top + rail, toe + rail, 0.07, 0.07, WHITE_WALL, 5);
                s.rod(
                    top - Vec3::Y * 0.39,
                    toe - Vec3::Y * 0.28,
                    0.19,
                    0.19,
                    STEEL,
                    5,
                );
                s.cube(ax, 2.52, z + end * (land - 0.65), 0.36, 5.04, 0.44, STEEL);
            }
        }
        s.wall(x, z, 3.9, land * 2. + 20.9);
    }
}

pub(super) fn build(s: &mut Scene, k: f32) {
    ribs(s, k);
    terraces(s, k);
    back_wall(s, k);
}

pub(super) fn south_hall(s: &mut Scene) {
    // The lower eastern wing terminates in a roof terrace below the
    // open lattice. The rear arc follows the boundary along the avenue.
    const N: i32 = 24;
    for i in 0..N {
        let angle = -0.39 + (i as f32 + 0.5) * (0.8 / N as f32);
        let axis = pt(angle.sin(), angle.cos());
        let center = pt(-366., 515.) + axis * 158.;
        s.origin = xyz(center, 0.);
        s.yaw = -angle;
        s.oriented_wall(center, -angle, 5.35, 18.3);
        let lower = i >= 16;
        let floors = if lower { 5 } else { 7 };
        let h = 5. * floors as f32;
        s.cube(0., h * 0.5, 0., 5.62, h, 18.43, GLASS_DARK);
        s.cube(0., 0.42, 0., 5.67, 0.84, 18.81, PLINTH);
        for side in [-1., 1.] {
            let w = 5.34 + side * 0.31;
            for j in 1..=floors {
                let y = 5. * j as f32;
                s.cube(0., y - 1.32, side * 9.48, w, 2.68, 0.78, 0xc2c5c1);
                s.cube(0., y - 0.22, side * 9.85, w + 0.04, 0.33, 0.37, WHITE_WALL);
                s.cube(0., y - 2.6, side * 9.98, w, 0.113, 0.24, 0x9b9f9a);
                for x in [-1.95, 0., 1.95] {
                    s.cube(x, y - 3.83, side * 9.27, 0.14, 2.37, 0.28, STEEL);
                }
            }
        }
        s.floor(0., 0., 5.68, 19.4, h + 0.033, ROOF);
        if lower {
            for j in [-1., 1.] {
                s.cube(j * 1.29, h + 0.36, 1., 1.79, 0.76, 3.6, 0xa8a7a2);
                s.cube(j * 1.29, h + 0.79, 1., 1.91, 0.14, 3.76, SILVER_LOUVER);
            }
            if i % 2 == 0 || i == N - 1 {
                for z in [-7.8, 7.8] {
                    s.cube(0., 30.5, z, 0.48, 11., 0.48, 0x6c736b);
                }
            }
            for j in -6_i32..=6 {
                s.cube(
                    0.,
                    36.,
                    j as f32 * 1.68,
                    5.72,
                    0.36,
                    if j.abs() == 6 { 0.52 } else { 0.18 },
                    WHITE_WALL,
                );
            }
            for x in [-1.65, 1.65] {
                s.cube(x, 35.8, 0., 0.23, 0.52, 20.36, WHITE_WALL);
            }
        } else if matches!(i, 0 | 1 | 10 | 11 | 12 | 13 | 14 | 15) {
            s.cube(0., 36.62, -4.6, 5.39, 3.3, 5.3, 0x44545b);
            s.floor(0., -4.6, 5.4, 5.32, 38.29, 0xc0bfb6);
        }
        if i == 0 || i == N - 1 {
            let x = if i == 0 { -2.69 } else { 2.69 };
            for j in 0..floors {
                s.cube(x, j as f32 * 5. + 3., 0., 0.51, 4.05, 19.7, STAND_SHELL);
            }
            if lower {
                s.cube(x, 35.88, 0., 0.42, 0.69, 20.5, WHITE_WALL);
            }
        }
        if i % 6 == 0 {
            s.cube(0., 2.53, -10., 4.85, 5., 0.22, GLASS);
            s.cube(0., 5.12, -11.7, 5.16, 0.27, 4., WHITE_WALL);
        }
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}
