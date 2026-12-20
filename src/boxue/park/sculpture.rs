//! Unidentified figures. Treat poses and plinths as replaceable studies.
use super::*;

const LIMESTONE: u32 = 0xe2dece;
const FOLD: u32 = 0xb9b5aa;

// A stack of elliptical sections, in local coordinates with +Z facing
// the path. Each ring gives elevation, half-width, half-depth and offset.
fn carve(s: &mut Scene, at: Vec3, scale: f32, rings: &[[f32; 4]], stone: u32) {
    let vertex =
        |[y, w, d, z]: [f32; 4], t: f32| at + scale * vec3(t.sin() * w, y, t.cos() * d + z);
    for pair in rings.windows(2) {
        for j in 0..14 {
            let a = j as f32 * TAU / 14.;
            let b = (j + 1) as f32 * TAU / 14.;
            let quad = [
                vertex(pair[0], a),
                vertex(pair[0], b),
                vertex(pair[1], b),
                vertex(pair[1], a),
            ];
            let n = (quad[1] - quad[0])
                .cross(quad[2] - quad[0])
                .normalize_or_zero();
            let k = 0.88 + n.dot(vec3(-0.63, 0.73, 0.28)) * 0.17;
            s.face(quad, shade(stone, k));
        }
    }
}

fn head(s: &mut Scene, base: Vec3, k: f32, elder: bool) {
    let p = |x, y, z| base + vec3(x, y, z) * k;
    carve(
        s,
        base,
        k,
        &[
            [-0.11, 0.11, 0.095, -0.03],
            [0.08, 0.084, 0.09, -0.02],
            [0.15, 0.07, 0.078, 0.],
        ],
        FOLD,
    );
    carve(
        s,
        base,
        k,
        &[
            [0.02, 0.036, 0.051, 0.103],
            [0.066, 0.102, 0.122, 0.043],
            [0.162, 0.143, 0.162, 0.009],
            [0.202, 0.144, 0.153, 0.002],
            [0.237, 0.147, 0.166, 0.004],
            [0.323, 0.137, 0.151, -0.009],
            [0.379, 0.087, 0.107, -0.016],
            [0.395, 0., 0., -0.025],
        ],
        LIMESTONE,
    );
    for side in [-1., 1.] {
        s.ball(
            p(side * 0.144, 0.164, -0.018),
            vec3(0.024, 0.053, 0.032) * k,
            0xcac6b8,
        );
        s.rod(
            p(side * 0.018, 0.231, 0.164),
            p(side * 0.108, 0.221, 0.112),
            0.017 * k,
            0.01 * k,
            LIMESTONE,
            6,
        );
        s.rod(
            p(side * 0.025, 0.203, 0.154),
            p(side * 0.092, 0.208, 0.126),
            0.008 * k,
            0.004 * k,
            0x827f75,
            5,
        );
    }
    s.rod(
        p(0., 0.218, 0.149),
        p(0., 0.148, 0.192),
        0.012 * k,
        0.025 * k,
        LIMESTONE,
        5,
    );
    s.ball(p(0., 0.14, 0.176), vec3(0.031, 0.015, 0.024) * k, 0xcdc8b9);
    s.rod(
        p(-0.046, 0.097, 0.157),
        p(0.046, 0.097, 0.157),
        0.007 * k,
        0.007 * k,
        0xa39c8e,
        5,
    );
    let hair = if elder { 0xd3cdbe } else { 0xb6b1a3 };
    s.ball(p(0., 0.266, -0.076), vec3(0.162, 0.144, 0.14) * k, hair);
    for i in -4..=4 {
        let t = i as f32 * 0.25;
        let a = p(t * 0.132, 0.333 - 0.043 * t * t, 0.111 - 0.088 * t * t);
        let b = p(t * 0.134 - 0.02, 0.396 - 0.077 * t * t, -0.014);
        s.rod(a, b, 0.031 * k, 0.047 * k, hair, 7);
        s.ball(b, Vec3::splat(0.048 * k), hair);
    }
    if elder {
        carve(
            s,
            p(0., 0., 0.014),
            k,
            &[
                [-0.108, 0.009, 0.009, 0.146],
                [0.025, 0.081, 0.064, 0.103],
                [0.088, 0.111, 0.059, 0.094],
                [0.126, 0.067, 0.025, 0.132],
            ],
            0xc4beb0,
        );
    }
}

fn reader(s: &mut Scene) {
    for side in [-1., 1.] {
        s.ball(
            vec3(side * 0.177, 0.081, 0.106 * side + 0.067),
            vec3(0.142, 0.107, 0.261),
            FOLD,
        );
    }
    carve(
        s,
        Vec3::ZERO,
        1.,
        &[
            [0.095, 0.389, 0.303, 0.014],
            [0.36, 0.368, 0.264, 0.014],
            [0.91, 0.297, 0.222, 0.],
            [1.24, 0.279, 0.213, 0.],
            [1.53, 0.331, 0.239, 0.02],
            [1.65, 0.359, 0.217, 0.017],
            [1.747, 0.155, 0.147, 0.],
            [1.78, 0.084, 0.11, 0.],
        ],
        LIMESTONE,
    );
    // Robe pleats and the two cuffs beneath the open book.
    for i in -3..=3 {
        let t = i as f32 * 0.23;
        let z = (1. - t * t).sqrt();
        s.rod(
            vec3(t * 0.39, 0.124, z * 0.302),
            vec3(t * 0.226, 1.24, z * 0.188),
            0.029,
            0.018,
            0xd4cebe,
            5,
        );
    }
    for side in [-1., 1.] {
        let shoulder = vec3(side * 0.295, 1.587, 0.);
        let elbow = vec3(side * 0.387, 1.12, 0.077);
        let wrist = vec3(side * 0.238, 1.283, 0.363);
        s.ball(shoulder, vec3(0.145, 0.119, 0.153), LIMESTONE);
        s.rod(shoulder, elbow, 0.14, 0.157, LIMESTONE, 9);
        s.ball(elbow, Vec3::splat(0.158), LIMESTONE);
        s.rod(elbow, wrist, 0.154, 0.102, LIMESTONE, 9);
        s.rod(
            wrist,
            wrist + vec3(0., 0.023, 0.024),
            0.108,
            0.107,
            FOLD,
            10,
        );
        s.ball(
            wrist + vec3(0., 0.049, 0.058),
            vec3(0.071, 0.074, 0.118),
            LIMESTONE,
        );
        s.rod(
            vec3(side * 0.15, 1.72, 0.091),
            vec3(0., 1.48, 0.254),
            0.042,
            0.019,
            FOLD,
            6,
        );
        let cover = [
            vec3(0., 1.455, 0.26),
            vec3(0.329 * side, 1.546, 0.219),
            vec3(0.329 * side, 1.389, 0.532),
            vec3(0., 1.29, 0.553),
        ];
        let page = cover.map(|a| a + vec3(0., 0.035, 0.014));
        s.face(cover, c(0x8e887c));
        s.face(page, c(0xf4f0df));
        for j in 0..4 {
            let k = (j + 1) % 4;
            s.face([cover[j], cover[k], page[k], page[j]], c(0xb6ae98));
        }
    }
    head(s, vec3(0., 1.735, 0.065), 1.12, false);
}

fn portrait(s: &mut Scene) {
    carve(
        s,
        Vec3::ZERO,
        1.,
        &[
            [0., 0.33, 0.21, 0.],
            [0.2, 0.37, 0.265, 0.],
            [0.42, 0.6, 0.361, 0.],
            [0.57, 0.614, 0.337, -0.001],
            [0.721, 0.313, 0.231, 0.],
            [0.79, 0.195, 0.19, 0.],
        ],
        0xd5cfc0,
    );
    for k in [-1., 1.] {
        s.face(
            [
                vec3(k * 0.18, 0.755, 0.111),
                vec3(k * 0.314, 0.63, 0.235),
                vec3(0., 0.239, 0.295),
                vec3(k * 0.034, 0.5, 0.37),
            ],
            c(0xb3ab99),
        );
        s.rod(
            vec3(k * 0.21, 0.731, 0.156),
            vec3(k * 0.044, 0.5, 0.368),
            0.054,
            0.021,
            LIMESTONE,
            6,
        );
    }
    head(s, vec3(0., 0.796, 0.059), 1.94, true);
}

pub(super) fn court(s: &mut Scene, p: Vec2, index: usize) {
    s.origin = xyz(p, height(p));
    s.yaw = if index == 0 { -0.8 } else { 0.61 };
    for (r, y, col) in [
        (3.22, 0.012, 0x726d60),
        (3.03, 0.017, 0xd4c7ac),
        (2.01, 0.023, 0xaca28e),
        (1.92, 0.029, 0xdad1bc),
    ] {
        s.oval(0., y, 0., r, r, col);
    }
    for j in 0..20 {
        let u = dir(j as f32 * TAU / 20.);
        let v = xyz(u.perp() * 0.013, 0.);
        let (a, b) = (xyz(u * 2.02, 0.025), xyz(u * 3.02, 0.025));
        s.face([a - v, a + v, b + v, b - v], c(0x948b7c));
    }
    let h = if index == 0 { 0.63 } else { 1.09 };
    for (w, d, y, t, color) in [
        (2.23, 1.97, 0., 0.15, 0x7e7d74),
        (1.89, 1.63, 0.15, 0.14, 0xbcb4a4),
        (1.41, 1.22, 0.29, 0.113, 0x746e67),
        (1.22, 1.04, 0.402, h, 0x928978),
        (1.34, 1.18, 0.402 + h, 0.096, 0x726e67),
        (1.42, 1.24, 0.498 + h, 0.123, 0xd8cebc),
        (1.13, 0.96, 0.621 + h, 0.077, 0xaaa395),
    ] {
        s.cube(0., y + t * 0.5, 0., w, t, d, color);
    }
    s.cube(0., 0.402 + h * 0.5, 0.527, 0.76, 0.353, 0.024, 0x513f30);
    s.cube(0., 0.402 + h * 0.5, 0.542, 0.72, 0.316, 0.01, 0xb59862);
    // A small relief of turning pages. No invented names or inscriptions.
    for k in [-1., 1.] {
        for j in 0..3 {
            let y = 0.34 + h * 0.5 + j as f32 * 0.042;
            s.rod(
                vec3(0., y, 0.554),
                vec3(k * 0.193, y + 0.057, 0.554),
                0.01,
                0.012,
                0x635038,
                5,
            );
        }
    }
    s.oriented_wall(p, s.yaw, 1.89, 1.63);
    s.origin.y += 0.698 + h;
    if index == 0 {
        reader(s);
    } else {
        portrait(s);
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}
