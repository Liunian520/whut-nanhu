//! Meiling, between the north entrance loop and Longyun Lake.
//! The fieldstone and the two blossom colours follow the university's
//! spring photographs. The precise stone station and path widths are inferred.
use super::*;

const ROCK: Vec2 = Vec2::new(312., -326.);
const BARK: u32 = 0x584033;

fn plum(s: &mut Scene, p: Vec2, seed: &mut Seed, hue: u32) {
    let k = 0.82 + seed.unit() * 0.5;
    let base = xyz(p, height(p) - 0.065);
    let lean = dir(seed.unit() * TAU);
    let knee = base + xyz(lean * 0.2, 0.65) * k;
    let fork = knee + xyz(-lean * 0.34, 0.83) * k;
    s.wall(p.x, p.y, 0.4, 0.4);
    s.collider(base + Vec3::Y * 0.92, vec3(0.34, 1.97, 0.34));
    s.rod(base, knee, 0.165, 0.125, 0xd4d1bb, 6);
    s.rod(knee, fork, 0.13, 0.098, BARK, 6);
    for i in 0..6 {
        let t = i as f32 / 5.;
        let d = dir(i as f32 * 2.4 + lean.x * 2.);
        let end = fork
            + xyz(
                d * (1.83 - 0.85 * t),
                1.32 + 1.31 * t + seed.signed() * 0.38,
            ) * k;
        let elbow =
            fork.lerp(end, 0.45) + xyz(d.perp() * (0.26 + lean.y * 0.21), -0.27 + lean.x * 0.24);
        s.rod(fork, elbow, 0.078, 0.05, BARK, 5);
        s.rod(elbow, end, 0.054, 0.014, BARK, 4);
        for j in [-1., 1.] {
            let twig = end.lerp(elbow, 0.42 + lean.x * j * 0.21);
            let tip = end + xyz(d.perp() * j * 0.74, 0.38 + seed.signed() * 0.43) * k;
            s.rod(twig, tip, 0.036, 0.009, BARK, 4);
            let center = tip.lerp(twig, 0.27);
            let spur = center + xyz(d * j * 0.58, 0.38 + lean.y * 0.32) * k;
            s.rod(twig, spur, 0.021, 0.007, BARK, 3);
            for side in 0..3 {
                let a = dir(i as f32 * 2.4 + side as f32 * 1.14 + j);
                let u = xyz(a, seed.signed() * 0.28) * k * 0.98;
                let v = if side == 2 {
                    xyz(a.perp(), 0.4)
                } else {
                    xyz(a.perp() * j * 0.36, 1.1)
                };
                let v = v * k;
                let q = center + xyz(a * 0.29, seed.signed() * 0.31);
                s.quad(
                    [q - u - v, q + u - v, q + u + v, q - u + v],
                    shade(hue, 0.85 + seed.unit() * 0.32),
                    6.3,
                );
            }
        }
    }
    // Scattered petals collect under the canopy and along the path.
    for _ in 0..45 {
        let q = p + dir(seed.unit() * TAU) * seed.unit().sqrt() * 3.12;
        let a = dir(seed.unit() * TAU) * (0.016 + seed.unit() * 0.023);
        let b = a.perp() * 0.79;
        s.face(
            [q - a, q - b, q + a, q + b].map(|r| xyz(r, height(r) + 0.038)),
            shade(hue, 1.07),
        );
    }
}

// Tapered brush strokes on the stone face, written in a 10×10 grid.
fn lettering(s: &mut Scene) {
    let mut stroke = |x: f32, points: &[(f32, f32)]| {
        let to = |p: (f32, f32)| pt(x + 0.089 * p.0, 1.91 - 0.084 * p.1);
        for (i, pair) in points.windows(2).enumerate() {
            let a = to(pair[0]);
            let b = to(pair[1]);
            let d = (b - a).normalize();
            let u = d.perp() * if i == 0 { 0.041 } else { 0.033 };
            let v = d.perp() * if i + 2 == points.len() { 0.021 } else { 0.038 };
            let plane = |q: Vec2| vec3(q.x, q.y, 0.846 - 0.16 * q.y);
            s.face(
                [
                    a - u - d * 0.012,
                    a + u - d * 0.012,
                    b + v + d * 0.012,
                    b - v + d * 0.012,
                ]
                .map(plane),
                c(0xbb3021),
            );
        }
    };
    let x = -1.09;
    // 梅
    stroke(x, &[(0., 3.4), (3.4, 2.9)]);
    stroke(x, &[(1.9, 0.3), (1.84, 6.1), (1.7, 9.6)]);
    stroke(x, &[(1.7, 3.6), (0.85, 5.62), (-0.13, 7.21)]);
    stroke(x, &[(2., 4.1), (3.12, 5.67)]);
    stroke(x, &[(5.1, 0.16), (4.3, 2.11), (3.25, 3.32)]);
    stroke(x, &[(4.54, 1.89), (9.53, 1.44)]);
    stroke(x, &[(4.78, 3.31), (4.24, 5.88), (3.71, 8.24), (9.65, 7.82)]);
    stroke(
        x,
        &[
            (4.74, 3.45),
            (8.83, 3.03),
            (8.32, 7.54),
            (7.99, 9.46),
            (6.86, 8.94),
        ],
    );
    stroke(x, &[(3.25, 5.93), (9.98, 5.41)]);
    stroke(x, &[(5.76, 4.02), (6.88, 5.04)]);
    stroke(x, &[(5.44, 6.43), (6.64, 7.34)]);
    let x = 0.12;
    // 岭
    stroke(x, &[(1.9, 1.1), (1.83, 7.12)]);
    stroke(x, &[(0.36, 3.16), (0.27, 7.57), (3.32, 6.92)]);
    stroke(x, &[(3.42, 2.94), (3.31, 7.76)]);
    stroke(x, &[(6.53, 0.25), (5.36, 2.52), (3.73, 4.76)]);
    stroke(x, &[(6.51, 0.83), (8.42, 3.17), (10.16, 4.06)]);
    stroke(x, &[(5.98, 3.25), (7.17, 4.63)]);
    stroke(x, &[(4.25, 5.88), (8.91, 5.34), (6.8, 8.07)]);
    stroke(x, &[(5.32, 7.39), (7.04, 8.54), (7.85, 9.79)]);
}

fn stone(s: &mut Scene) {
    s.origin = xyz(ROCK, height(ROCK));
    s.yaw = -1.17;
    s.oriented_wall(ROCK, s.yaw, 4.38, 1.86);
    s.collider(vec3(0., 1.12, 0.), vec3(4.21, 2.32, 1.52));
    // Broken upper ridge, planar cut face, chamfered rim and a darker seam.
    let outline = [
        (-2.08, 0.58),
        (-2.24, 1.02),
        (-1.96, 1.86),
        (-1.19, 2.17),
        (-0.7, 2.48),
        (0.26, 2.31),
        (1.36, 2.08),
        (1.91, 1.55),
        (2.08, 0.79),
        (1.49, 0.57),
        (0.26, 0.46),
        (-1.47, 0.49),
    ];
    let face = |x, y| vec3(x, y, 0.835 - 0.16 * y);
    for j in 0..outline.len() {
        let edge = |i: usize| {
            let (x, y) = outline[i % outline.len()];
            [
                face(x, y),
                vec3(x * 1.096, y * 1.053, 0.08),
                vec3(x * 0.92, y * 0.88, -0.95),
            ]
        };
        let [a, b, c1] = edge(j);
        let [d, e, f] = edge(j + 1);
        let tone = 0.76 + 0.153 * (j as f32 * 2.5).sin();
        s.quad([a, d, face(0., 1.34), face(0., 1.34)], c(0xb09b80), 29.);
        s.quad([a, b, e, d], shade(0xc7b89c, tone), 29.);
        s.quad([b, c1, f, e], shade(0x9b8875, tone), 29.);
        s.face(
            [c1, f, vec3(0., 1., -0.95), vec3(0., 1., -0.95)],
            c(0x86755c),
        );
    }
    for (x, z, w, h) in [
        (-0.69, 0., 2.13, 0.85),
        (1.57, -0.11, 1.26, 0.94),
        (-2.4, 0.21, 0.72, 0.66),
    ] {
        s.ball(vec3(x, 0.07, z), vec3(w, h, 1.12), 0x928068);
    }
    lettering(s);
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}

pub(super) fn build(s: &mut Scene) {
    land(s, pt(192., -380.), 102, 121);
    let start = s.roads.len();
    walk(
        s,
        2.9,
        &[
            (325., -329.),
            (312., -330.),
            (299., -335.),
            (284., -346.),
            (269., -349.),
            (249., -343.),
            (237., -331.),
            (224., -330.),
            (216., -349.),
            (217., -378.),
        ],
    );
    walk(
        s,
        2.4,
        &[(269., -349.), (257., -357.), (249., -370.), (252., -381.)],
    );
    walk(
        s,
        2.45,
        &[
            (286., -374.),
            (284., -346.),
            (273., -329.),
            (250., -315.),
            (240., -298.),
        ],
    );
    walk(
        s,
        2.25,
        &[
            (240., -290.),
            (237., -276.),
            (231., -265.),
            (233., -247.),
            (241., -236.),
        ],
    );
    for p in [pt(269., -349.), pt(284., -346.)] {
        junction(s, p, 2.12);
    }
    stone(s);
    let mut seed = Seed(10337);
    let mut n = 0;
    for (x, z, rx, rz, count) in [
        (263., -342., 39., 28., 160),
        (303., -332., 12., 15., 40),
        (234., -263., 20., 24., 47),
        (222., -332., 5., 23., 10),
    ] {
        for _ in 0..count {
            let p = pt(x + rx * seed.signed(), z + rz * seed.signed());
            if !margin(&s.roads[start..], p, 1.58)
                || !clear(&s.walls, p, 3.94)
                || p.distance(ROCK) < 4.4
                || !margin(&s.roads[..start], p, 2.1)
                || lake::reserved(p)
            {
                continue;
            }
            let color = [
                0xed859b, 0xffb7c3, 0xffe6da, 0xd65c7e, 0xfffbee, 0xf29eaf, 0xda658c,
            ][n % 7];
            plum(s, p, &mut seed, color);
            n += 1;
        }
    }
    // Frame the approach from both sides, keeping a gap over the walk.
    let road_edges: Vec<_> = s.roads[start..].iter().copied().take(23).collect();
    for (j, r) in road_edges.into_iter().enumerate() {
        let n = (r.b - r.a).normalize().perp();
        for k in [-1., 1.] {
            let q = r.a.lerp(r.b, seed.unit()) + n * k * (3.3 + seed.unit() * 0.72);
            if !clear(&s.walls, q, 2.85)
                || !margin(&s.roads, q, 1.36)
                || q.distance(ROCK) < 5.
                || q.x > 314.
            {
                continue;
            }
            let hue = [0xfac7cb, 0xf095b3, 0xf191a8, 0xf7ede7][j % 4];
            plum(s, q, &mut seed, hue);
        }
    }
    for (x, z) in [
        (308., -323.),
        (312., -322.),
        (315., -324.),
        (309., -328.),
        (299., -342.),
        (264., -356.),
        (233., -256.),
    ] {
        thicket(s, pt(x, z), 1.29, 0x7a993e, &mut seed);
    }
}
