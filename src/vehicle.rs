use super::*;

pub fn car(s: &mut Scene, p: Vec2, yaw: f32, body: u32, brake: bool, spin: f32) {
    s.origin = xyz(p, -0.015);
    s.yaw = yaw;
    // A continuous shell through the bonnet, pillars, glazed cabin and tail.
    // z, half width, shoulder height, roof height, half roof width
    let sections = [
        (-2.03, 0.71, 0.59, 0.68, 0.58),
        (-1.94, 0.87, 0.67, 0.78, 0.67),
        (-1.67, 0.95, 0.79, 0.88, 0.73),
        (-1.22, 0.966, 0.89, 0.932, 0.73),
        (-1.04, 0.961, 0.90, 0.975, 0.735),
        (-0.47, 0.948, 0.932, 1.422, 0.696),
        (-0.37, 0.944, 0.944, 1.46, 0.687),
        (-0.12, 0.945, 0.948, 1.49, 0.68),
        (0.28, 0.945, 0.957, 1.497, 0.67),
        (0.37, 0.948, 0.961, 1.49, 0.67),
        (0.76, 0.957, 0.978, 1.456, 0.66),
        (0.862, 0.964, 0.981, 1.433, 0.666),
        (1.22, 0.974, 0.992, 1.224, 0.686),
        (1.54, 0.959, 1.008, 1.04, 0.702),
        (1.82, 0.917, 0.993, 1.041, 0.719),
        (1.927, 0.864, 0.918, 0.979, 0.721),
        (2.008, 0.801, 0.676, 0.761, 0.683),
    ];
    let slice = |(z, w, h, r, t): (f32, f32, f32, f32, f32), a: f32| {
        [
            vec3(0., 0.24, z),
            vec3(w * a * 0.89, 0.24, z),
            vec3(w * a * 0.97, 0.33, z),
            vec3(w * a * 0.969, 0.48, z),
            vec3(w * a, 0.81 * h, z),
            vec3(w * a, h - 0.043, z),
            vec3(w * a * 0.936, h, z),
            vec3(t * a * 1.017, r - 0.059, z),
            vec3(t * a, r - 0.016, z),
            vec3(t * a * 0.84, r, z),
            vec3(0., r + 0.028, z),
        ]
    };
    for a in [-1., 1.] {
        for (i, pair) in sections.windows(2).enumerate() {
            let l = slice(pair[0], a);
            let r = slice(pair[1], a);
            for j in 0..10 {
                let glass =
                    (j == 6 && matches!(i, 5..=7 | 9 | 10)) || (j >= 8 && matches!(i, 4 | 11 | 12));
                let trim = j < 2 || (j == 6 && i == 8);
                let kind = if glass {
                    12.
                } else if trim {
                    0.
                } else {
                    11.
                };
                let col = if glass || trim { 0x17242b } else { body };
                let k = [0.48, 0.66, 0.65, 0.73, 0.85, 1.02, 0.88, 0.91, 0.99, 1.0][j];
                s.quad([l[j], r[j], r[j + 1], l[j + 1]], shade(col, k), kind);
            }
        }
        for i in [0, sections.len() - 1] {
            let points = slice(sections[i], a);
            for j in 1..10 {
                s.quad(
                    [
                        vec3(0., 0.25, points[j].z),
                        points[j],
                        points[j + 1],
                        vec3(0., 0.25, points[j].z),
                    ],
                    shade(body, 0.73),
                    11.,
                );
            }
        }
        for z in [-1.26, 1.257] {
            let hub = vec3(a * 0.934, 0.392, z);
            let v = |i: i32, r: f32, off: f32| {
                let f = i as f32 * TAU / 32. - spin;
                hub + vec3(a * off, r * f.cos(), r * f.sin())
            };
            for i in 0..32 {
                for (r, off, r2, off2, col) in [
                    (0.355, -0.102, 0.355, 0.055, 0x17181a),
                    (0.355, 0.055, 0.332, 0.093, 0x242527),
                    (0.332, 0.093, 0.246, 0.097, 0x1c1d20),
                    (0.246, 0.097, 0.227, 0.101, 0xcacbcc),
                    (0.227, 0.101, 0., 0.098, 0x252e34),
                ] {
                    s.face(
                        [
                            v(i, r, off),
                            v(i + 1, r, off),
                            v(i + 1, r2, off2),
                            v(i, r2, off2),
                        ],
                        c(col),
                    );
                }
                if i % 4 == 0 {
                    s.face(
                        [
                            v(i, 0.228, 0.104),
                            v(i + 1, 0.228, 0.104),
                            v(i + 2, 0.042, 0.105),
                            v(i, 0.042, 0.105),
                        ],
                        c(0xd4d4d0),
                    );
                }
            }
        }
        s.rod(
            vec3(a * 0.855, 0.988, -0.676),
            vec3(a * 1.021, 1.012, -0.636),
            0.033,
            0.048,
            0x161f24,
            7,
        );
        s.ball(
            vec3(a * 1.041, 1.046, -0.65),
            vec3(0.129, 0.066, 0.079),
            body,
        );
        s.cube(a * 1.049, 1.045, -0.594, 0.16, 0.068, 0.019, 0x536875);
        for z in [-0.084, 0.833] {
            s.cube(a * 0.949, 0.845, z, 0.038, 0.036, 0.154, 0xbbbec1);
        }
        for j in 0..3 {
            let x = (0.51 + j as f32 * 0.126) * a;
            s.cube(
                x,
                0.72,
                2.004,
                0.118,
                0.087,
                0.041,
                if brake { 0xff5729 } else { 0xad0e18 },
            );
            s.cube(x, 0.631, -2.019, 0.127, 0.072, 0.037, 0xf5f5dc);
        }
        s.cube(a * 0.728, 0.385, 2.01, 0.161, 0.025, 0.028, 0xc12821);
    }
    s.cube(0., 0.33, 2.005, 1.451, 0.141, 0.034, 0x141a1f);
    s.cube(0., 0.651, 2.018, 1.48, 0.026, 0.047, 0x902633);
    s.cube(0., 0.519, 2.019, 0.464, 0.153, 0.028, 0x2d587b);
    for i in -3..=3 {
        s.cube(i as f32 * 0.058, 0.517, 2.035, 0.03, 0.087, 0.007, 0xe5ecf2);
    }
    s.cube(
        0.,
        1.444,
        0.883,
        0.544,
        0.025,
        0.031,
        if brake { 0xff4031 } else { 0x712427 },
    );
    s.cube(0., 0.461, -2.035, 0.94, 0.174, 0.026, 0x1f2628);
}
