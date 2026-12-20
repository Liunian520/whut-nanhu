//! Circular sports hall. The rings have a common centre in plan. Their apparent
//! elongation towards the pool comes from the oblique view in 56889/r.
use super::*;

pub(super) const CENTER: Vec2 = Vec2::new(-175.5, 489.25);
pub(super) const DECK: f32 = 6.63;
pub(super) const NORTH: f32 = 437.;
const RIM: f32 = 39.65;
const STONE_TOP: u32 = 0xe9d9bf;
pub(super) const BRIDGES: [f32; 2] = [-219., -131.];
const FRAME: u32 = 0x44616a;
const PANELS: usize = 144;

fn point(i: usize, r: f32, y: f32) -> Vec3 {
    xyz(CENTER + dir(TAU * i as f32 / PANELS as f32) * r, y)
}

// A meridian section, swept in order. Each panel has its own sashes instead
// of screen-space stripes sliding across the curvature as the camera moves.
fn shell(s: &mut Scene, profile: &[(f32, f32)], color: u32, kind: f32) {
    for pair in profile.windows(2) {
        let [(r, y), (r2, y2)] = [pair[0], pair[1]];
        for i in 0..PANELS {
            let p = point(i, r, y);
            let q = point(i + 1, r, y);
            let a = point(i, r2, y2);
            let b = point(i + 1, r2, y2);
            let normal = (a - p).cross(q - p).normalize_or_zero();
            let light = 0.85 + 0.15 * normal.dot(vec3(-0.61, 0.75, 0.24));
            let tint = if color == CHAMPAGNE_ALT {
                1. + 0.009 * ((i * 23 % 9) as f32 - 4.)
            } else {
                1.
            };
            s.quad([p, q, b, a], shade(color, light * tint), kind);
        }
    }
}

fn drum(s: &mut Scene) {
    shell(s, &[(39.8, DECK), (39.8, 10.48)], 0x104557, 26.);
    for i in 0..PANELS {
        let a = TAU * (i as f32 + 0.5) / PANELS as f32;
        s.origin = point(i, 39.8, 0.);
        s.yaw = a;
        s.collider(vec3(0.84, 12.95, 0.61), vec3(1.84, 12.64, 1.6));
        if i % 3 == 0 {
            s.cube(0., 8.53, 0., 0.19, 3.8, 0.27, FRAME);
        }
        if (i + 3) % 12 == 0 || i == 0 {
            s.cube(0., 8.05, -0.104, 3.45, 2.84, 0.18, GLASS_DARK);
            s.cube(0., 9.58, -0.35, 3.64, 0.18, 0.8, 0x9eaaab);
            for u in [-1.68, 0., 1.68] {
                s.cube(u, 8.05, -0.24, 0.088, 2.84, 0.11, SILVER_LOUVER);
            }
            for k in [-1., 1.] {
                s.cube(0.18 * k, 7.97, -0.32, 0.045, 0.66, 0.046, SILVER_LOUVER);
                s.cube(0.83 * k, 7.9, -0.27, 1.58, 0.16, 0.044, 0x3f8593);
            }
        } else if i % 3 == 1 {
            s.cube(
                0.,
                8.41,
                -0.16,
                0.58,
                0.86,
                0.09,
                [0x448c92, 0xd49740, 0x98bab4, 0x34719c][i % 4],
            );
        }
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
    shell(
        s,
        &[(39.7, 10.), (41.7, 10.43), (42.85, 11.31)],
        0x6f8386,
        0.,
    );
    let profile = [
        (42.85, 11.31),
        (43.54, 12.48),
        (43.94, 13.83),
        (44., 15.24),
        (43.65, 16.57),
        (42.88, 17.74),
        (41.94, 18.65),
        (40.87, 19.10),
    ];
    shell(s, &profile, 0x11607a, 26.);
    for (i, &(r, y)) in profile.iter().enumerate() {
        let lip = if i < 2 { 0.32 } else { 0.44 };
        shell(
            s,
            &[
                (r - 0.15, y - 0.15),
                (r + lip, y - 0.085),
                (r + lip, y + 0.095),
                (r - 0.13, y + 0.145),
            ],
            SILVER_LOUVER,
            0.,
        );
    }
    // Narrow, continuous inspection gallery around the lower glazing.
    shell(
        s,
        &[(40., 10.14), (41.17, 10.14), (41.17, 10.34), (40., 10.34)],
        0xb9c4bd,
        0.,
    );
    shell(
        s,
        &[
            (40.87, 19.1),
            (40.4, 19.5),
            (39.92, 19.5),
            (39.92, 19.11),
            (RIM, 19.11),
        ],
        WHITE_WALL,
        0.,
    );
    shell(s, &[(RIM, 19.11), (RIM, 19.26)], DARK_STEEL, 0.);
}

fn dome(s: &mut Scene) {
    let y = |r: f32| 23.52 - 4.26 * (r / RIM).powi(2);
    let section: Vec<_> = (0..=10)
        .map(|j| {
            let r = RIM - (RIM - 5.7) * j as f32 / 10.;
            (r, y(r))
        })
        .collect();
    shell(s, &section, CHAMPAGNE_ALT, 28.);
    for (r, bottom, top, crown) in [(5.7, y(5.7), 24.18, 4.3), (4.3, 24.18, 25.12, 0.)] {
        shell(s, &[(r, bottom), (r, top - 0.21)], 0x4f4740, 0.);
        shell(
            s,
            &[
                (r, top - 0.21),
                (r + 0.18, top - 0.21),
                (r + 0.18, top),
                (crown, top),
            ],
            0xd4b68a,
            0.,
        );
    }
    for j in [11, 40, 83, 123] {
        let p = point(j, 30., y(30.));
        s.oval(p.x, p.y + 0.1, p.z, 0.61, 0.61, 0x967c5b);
        s.oval(p.x, p.y + 0.16, p.z, 0.36, 0.36, 0xe4d0a1);
    }
}

fn deck(s: &mut Scene) {
    // The taller storey is recessed behind a colonnade. The upper apron
    // narrows at its south edge to meet the two bridges above the street.
    s.wall(CENTER.x, 491.5, 112., 135.);
    s.cube(CENTER.x, 2.91, 495.5, 100., 5.82, 116.8, GLASS_DARK);
    s.cube(CENTER.x, 4.14, 495.5, 100.4, 0.49, 117.4, 0x919c98);
    s.cube(CENTER.x, 6.20, 495.5, 111.5, 0.86, 117., WHITE_WALL);
    s.cube(-178., 6.20, 558.5, 100., 0.86, 9., WHITE_WALL);
    for (x, z, w, d) in [(CENTER.x, 495.5, 111.5, 117.), (-178., 558.5, 100., 9.)] {
        let p = vec3(x, DECK + 0.016, z);
        let dx = Vec3::X * w * 0.5;
        let dz = Vec3::Z * d * 0.5;
        s.quad(
            [p - dx - dz, p + dx - dz, p + dx + dz, p - dx + dz],
            c(STONE_TOP),
            24.,
        );
    }
    for side in [-1., 1.] {
        for j in 0..=16 {
            let z = 440. + 7. * j as f32;
            let x = CENTER.x + side * 52.35;
            s.cube(x, 2.94, z, 0.67, 5.88, 0.67, WHITE_WALL);
            s.cube(x, 0.39, z, 0.76, 0.78, 0.76, PLINTH);
            s.cube(x, 5.68, z, 5.4, 0.33, 0.38, SILVER_LOUVER);
            s.cube(x, 2.29, z + 1.2, 0.13, 0.78, 0.4, 0x356886);
        }
        let x = CENTER.x + 55.52 * side;
        s.cube(x, DECK + 0.1, 495.5, 0.37, 0.2, 117., WHITE_WALL);
        for j in 0..=7 {
            let z = 444. + 15. * j as f32;
            s.floor(
                CENTER.x + side * 50.2,
                z,
                10.22,
                0.13,
                DECK + 0.034,
                0xbcae96,
            );
        }
        for j in 0..=39 {
            s.cube(
                x,
                DECK + 0.55,
                437. + 3. * j as f32,
                0.069,
                1.1,
                0.069,
                FRAME,
            );
        }
        for y in [0.53, 1.1] {
            s.cube(x, DECK + y, 495.5, 0.082, 0.079, 117., FRAME);
        }
        for z in [448., 517.] {
            let x = CENTER.x + side * 50.18;
            s.cube(x, 2.14, z, 0.52, 4.28, 8.2, 0x17343a);
            s.cube(x + side * 2., 4.35, z, 5.35, 0.32, 8.79, WHITE_WALL);
            for a in [-3.9, -1.3, 1.3, 3.9] {
                s.cube(x + side * 0.27, 2., z + a, 0.15, 4., 0.17, FRAME);
            }
            s.floor(x + side * 5.2, z, 9.78, 8.4, 0.036, 0x788698);
        }
    }
    for j in -6..=6 {
        s.cube(
            -178. + 7.9 * j as f32,
            2.96,
            555.,
            0.74,
            5.92,
            0.74,
            WHITE_WALL,
        );
    }
    s.cube(-178., 6.07, 562.98, 100., 0.23, 0.19, 0xa0a69c);
    for i in 0..=20 {
        let x = -228. + 5. * i as f32;
        if BRIDGES.iter().all(|b| (x - b).abs() > 2.45) {
            s.cube(x, 7.13, 562.74, 0.096, 1., 0.096, FRAME);
        }
    }
    for y in [7.13, 7.64] {
        for (l, r) in [
            (-228., BRIDGES[0] - 2.24),
            (BRIDGES[0] + 2.24, BRIDGES[1] - 2.24),
            (BRIDGES[1] + 2.24, -128.),
        ] {
            s.cube((l + r) * 0.5, y, 562.74, r - l, 0.078, 0.083, FRAME);
        }
    }
}

pub(super) const FOOT: f32 = 424.;
const WELLS: [f32; 4] = [-205., -189., -156.75, -139.];
fn steps(s: &mut Scene) {
    // Three flights. Four openings interrupt the upper flight so the sky
    // is visible down to the dark glass below, without blocking the centre.
    let run = (NORTH - FOOT - 2.) / 39.;
    for i in 0..39 {
        let gap = if i % 13 == 12 && i < 38 { 1. } else { 0. };
        let z = FOOT + run * i as f32 + (i / 13) as f32;
        let h = DECK * (i + 1) as f32 / 39.;
        let mut span = |l: f32, r: f32| {
            let x = (l + r) * 0.5;
            s.cube(
                x,
                h * 0.5,
                z + (run + gap) * 0.5,
                r - l,
                h,
                run + gap,
                STONE_TOP,
            );
            s.floor(x, z + 0.04, r - l, 0.079, h + 0.008, 0xb4a694);
        };
        let mut left = CENTER.x - 55.75;
        if i >= 26 {
            for x in WELLS {
                span(left, x - 2.13);
                left = x + 2.13;
            }
        }
        span(left, CENTER.x + 55.75);
        for side in [-1., 1.] {
            // Contrasting tread inserts at the two ends of the stair.
            for j in 0..5 {
                s.floor(
                    CENTER.x + side * (46. + j as f32 * 1.83),
                    z + run * 0.5,
                    0.83,
                    run,
                    h + 0.014,
                    0x424e52,
                );
            }
        }
    }
    for x in WELLS {
        let d = 13. * run;
        let z = NORTH - d * 0.5;
        s.cube(x, 1.96, z, 4.26, 3.92, d, GLASS_DARK);
        for j in -2..=2 {
            s.cube(x + j as f32 * 0.87, 3.95, z, 0.084, 0.078, d, FRAME);
        }
        for side in [-1., 1.] {
            // Rake the side reveals down with the top flight. The rim
            // projects only 25 cm above the adjoining treads at both ends.
            let hi = DECK + 0.25;
            let lo = DECK * 2. / 3. + 0.25;
            let a = vec3(x + side * 2.08, lo, NORTH - d);
            let b = vec3(x + side * 2.08, hi, NORTH);
            s.face(
                [a, b, vec3(b.x, 3.89, b.z), vec3(a.x, 3.89, a.z)],
                c(0x456470),
            );
            s.rod(a, b, 0.087, 0.087, SILVER_LOUVER, 5);
            s.collider((a + b) * 0.5 - Vec3::Y * 0.86, vec3(0.15, 2.09, d));
            let top = if side > 0. { hi } else { lo };
            s.cube(
                x,
                (top + 3.9) * 0.5,
                z + side * d * 0.5,
                4.26,
                top - 3.9,
                0.12,
                0x334f58,
            );
            s.cube(x, top, z + side * d * 0.5, 4.26, 0.105, 0.16, WHITE_WALL);
        }
    }
    for side in [-1., 1.] {
        let x = CENTER.x + side * 55.66;
        s.rod(
            vec3(x, 0.92, FOOT),
            vec3(x, DECK + 0.92, NORTH),
            0.082,
            0.082,
            FRAME,
            6,
        );
        for i in 0..=8 {
            let t = i as f32 / 8.;
            s.cube(x, t * DECK + 0.43, FOOT + 13. * t, 0.13, 1.13, 0.13, FRAME);
        }
    }
}

pub fn gymnasium(s: &mut Scene) {
    deck(s);
    steps(s);
    drum(s);
    dome(s);
    for j in 0..14 {
        let x = CENTER.x + (j as f32 - 6.5) * 8.38;
        s.origin.y = campus::grade(pt(x, 422.86));
        s.scaled_tree(x, 422.86, [0, 4, 1, 6][j % 4], 0.72);
        s.origin.y = 0.;
    }
}

pub(super) fn map(mid: Vec2, k: f32) {
    let p = mid + CENTER * k;
    let start = mid + pt(CENTER.x - 55.75, FOOT) * k;
    draw_rectangle(start.x, start.y, 111.5 * k, (554. - FOOT) * k, c(0xdecfb9));
    for (r, col) in [(44.2, 0x4d777f), (RIM, 0xc9ad87), (5.7, 0x977556)] {
        draw_circle(p.x, p.y, r * k, c(col));
    }
}
