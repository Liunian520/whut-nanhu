use super::*;

const PALE: u32 = 0xd4c7b4;
const STONE_JOINT: u32 = 0x968577;
const INLAY: u32 = 0xbba490;
const WALK: u32 = 0xc7bcae;

fn pave(s: &mut Scene, x: f32, z: f32, w: f32, d: f32, y: f32, col: u32) {
    let p = vec3(x, y, z);
    let dx = Vec3::X * w * 0.5;
    let dz = Vec3::Z * d * 0.5;
    s.quad(
        [p - dx - dz, p + dx - dz, p + dx + dz, p - dx + dz],
        c(col),
        24.,
    );
}

fn shrub(s: &mut Scene, p: Vec2, r: f32, seed: i32) {
    // Multiple small dense crowns give the four clipped groups a solid
    // silhouette without turning the open forecourt into a tree avenue.
    let mut rng = light::Seed(p.x.to_bits() ^ p.y.to_bits() ^ seed as u32);
    let base = s.origin.y;
    s.origin.y += campus::grade(p);
    s.oval(p.x, 0.047, p.y, r * 1.08, r, 0x4c632d);
    for i in 0..7 {
        let pos = p + dir(i as f32 * 2.4) * r * 0.56;
        let h = if i == 0 {
            1.45
        } else {
            0.66 + rng.unit() * 0.42
        };
        let q = xyz(if i == 0 { p } else { pos }, h * r * 0.5);
        s.ball(q, vec3(0.5, h * 0.44, 0.5) * r, 0x2c4825);
        for j in 0..9 {
            let angle = j as f32 * 1.27 + rng.unit() * 0.7;
            let u = xyz(dir(angle), 0.) * r * 0.79;
            let v = xyz(dir(angle).perp() * 0.36, h * 0.69) * r;
            let q = q + xyz(dir(angle).perp(), 0.18) * r * 0.19;
            s.quad(
                [q - u - v, q + u - v, q + u + v, q - u + v],
                shade(0x3c612a, 0.86 + rng.unit() * 0.3),
                6.,
            );
        }
    }
    s.origin.y = base;
}

// The bands are visible on 56889/b. The riser heights and slope through
// the arch are inferred. Use the same breakpoints for treads and contact.
const STEPS: [f32; 5] = [17.90, 18.43, 25.80, 26.33, 26.86];
const RISE: f32 = 0.145;
const TOE: f32 = 0.035;
const CENTER: Vec2 = Vec2::new(0., COURT);
fn terrace(r: f32, angle: f32) -> f32 {
    let edge = ((90. - angle.abs().to_degrees()) / 12.5).clamp(0., 1.);
    let ramp = ((12.5 - angle.abs().to_degrees()) / 5.).clamp(0., 1.);
    let steps = STEPS
        .iter()
        .map(|t| ((r - t) / TOE).clamp(0., 1.))
        .sum::<f32>();
    let run = ((r - 10.85) / (34.28 - 10.85)).clamp(0., 1.) * STEPS.len() as f32;
    let exit = ((52. - r) / (52. - 37.2)).clamp(0., 1.);
    (steps + (run - steps) * ramp) * RISE * edge * exit
}

fn turf(r: f32) -> f32 {
    // Two courses of granite and a gently crowned lawn.
    if r > 10.5 {
        0.13 * ((10.85 - r) / 0.04).clamp(0., 1.)
    } else {
        0.13 + 0.135 * ((10.5 - r) / 0.04).clamp(0., 1.) + 0.42 * (1. - (r / 10.11).powi(2)).max(0.)
    }
}
pub(super) fn court_height(p: Vec2) -> f32 {
    let d = p - CENTER;
    if d.x.abs() > 52. || !(-52. ..=10.85).contains(&d.y) {
        return 0.;
    }
    let r = d.length();
    if r <= 10.85 {
        turf(r)
    } else if d.y < 0. && r < 52. {
        terrace(r, d.x.atan2(-d.y))
    } else {
        0.
    }
}

fn round_lawn(s: &mut Scene) {
    let radii = [
        0., 2., 4., 6., 8., 9., 10.11, 10.39, 10.46, 10.5, 10.76, 10.81, 10.85,
    ];
    for pair in radii.windows(2) {
        let (lo, hi) = (pair[0], pair[1]);
        let (color, kind) = if hi <= 10.11 {
            (GRASS, 25.)
        } else if hi == 10.5 || hi == 10.85 {
            (0x76695b, 0.)
        } else if lo == 10.11 || lo == 10.5 {
            (0xd2c3aa, 24.)
        } else {
            (0xf1e4cf, 24.)
        };
        for i in 0..144 {
            let p = |k: i32, r| xyz(CENTER + dir(k as f32 * PI / 72.) * r, turf(r) + 0.027);
            s.quad(
                [p(i, lo), p(i, hi), p(i + 1, hi), p(i + 1, lo)],
                c(color),
                kind,
            );
            if i % 3 == 0 && lo >= 10.11 {
                let u = xyz(dir(i as f32 * PI / 72.).perp() * 0.012, 0.);
                let a = p(i, lo) + Vec3::Y * 0.004;
                let b = p(i, hi) + Vec3::Y * 0.004;
                s.face([a - u, b - u, b + u, a + u], c(STONE_JOINT));
            }
        }
    }
}

// Stone courses follow the circular facade. The middle bay is a continuous
// ramp, the outer returns run out flush with the two tower approaches.
fn terraces(s: &mut Scene) {
    let mut radii = vec![
        10.85, 11.14, 17.62, 17.79, 19.1, 25.52, 25.69, 27.47, 33.8, 34.28, 37.2, 39.1, 52.,
    ];
    for r in STEPS {
        radii.extend([r, r + TOE, r + 0.125]);
    }
    radii.sort_by(f32::total_cmp);
    for i in -72i32..72 {
        let a = i as f32 * PI / 144.;
        let b = (i + 1) as f32 * PI / 144.;
        let polar = |theta: f32, r| xyz(CENTER + dir(theta) * r, terrace(r, theta) + 0.027);
        for pair in radii.windows(2) {
            let (lo, hi) = (pair[0], pair[1]);
            if lo >= 39.1 && !(-9..9).contains(&i) {
                continue;
            }
            let drain = lo == 17.62 || lo == 25.52;
            let riser = STEPS.contains(&lo);
            let nose = STEPS.iter().any(|t| lo == t + TOE);
            let color = if drain {
                0x655e56
            } else if riser && !(-6..6).contains(&i) {
                0x8d7965
            } else if nose {
                0xf5e7cf
            } else if lo == 10.85 || lo == 33.8 {
                STONE_JOINT
            } else if lo >= 34.28 || (-6..6).contains(&i) {
                0xb7a494
            } else if (18.43..25.8).contains(&lo) {
                0xd6c6b0
            } else {
                PALE
            };
            s.quad(
                [polar(a, lo), polar(a, hi), polar(b, hi), polar(b, lo)],
                c(color),
                if drain || riser { 0. } else { 24. },
            );
            if drain {
                for j in 0..5 {
                    let t = a + (b - a) * ((j as f32 + 0.5) / 5.);
                    let u = xyz(dir(t).perp() * 0.016, 0.);
                    let p = polar(t, lo) + Vec3::Y * 0.006;
                    let q = polar(t, hi) + Vec3::Y * 0.006;
                    s.face([p - u, q - u, q + u, p + u], c(0xb1a48e));
                }
            }
            // Darker edge joints on both sides of the step-free approach.
            if !drain && !riser && (i % 6 == 0 || i.abs() == 10) {
                let u = xyz(dir(a).perp(), 0.)
                    * if i.abs() == 6 || i.abs() == 10 {
                        0.09
                    } else {
                        0.029
                    };
                let p = polar(a, lo) + Vec3::Y * 0.009;
                let q = polar(a, hi) + Vec3::Y * 0.009;
                s.quad([p - u, q - u, q + u, p + u], c(STONE_JOINT), 24.);
            }
        }
    }
}

fn forecourt(s: &mut Scene) {
    pave(s, 0., -258., 150., 69., 0.019, PALE);
    round_lawn(s);
    terraces(s);
    for k in [-1., 1.] {
        for (x, z) in [(19.6, -267.5), (29.7, -250.5)] {
            s.origin.y = court_height(pt(k * x, z));
            shrub(s, pt(k * x, z), 3.28, x as i32);
            s.origin = Vec3::ZERO;
        }
        pave(s, k * 23., -236.5, 15.4, 8.1, 0.034, INLAY);
        pave(s, k * 23., -236.5, 14.8, 7.5, 0.038, PALE);
        for dz in [-2.4, 0., 2.4] {
            pave(s, k * 23., -236.5 + dz, 14., 0.17, 0.042, INLAY);
        }
        for (j, x) in [36., 51., 60., 69.].into_iter().enumerate() {
            street_tree(s, k * x, -227., j);
        }
        for x in [41., 54., 67.] {
            pave(s, k * x, -233., 9., 1.1, 0.033, INLAY);
        }
    }
}

// The short clipped edging is permeable. Raised street furniture has its
// own solid base so players can climb it.
fn hedge(s: &mut Scene, x: f32, z: f32, w: f32, d: f32, h: f32) {
    let a = Vec3::X * w * 0.5;
    let b = Vec3::Z * d * 0.5;
    let h = h + campus::grade(pt(x, z));
    let top = Vec3::Y * h;
    s.floor(x, z, w, d, h, HEDGE);
    for k in [-1., 1.] {
        for (q, u) in [(vec3(x, 0., z) + k * a, b), (vec3(x, 0., z) + k * b, a)] {
            s.quad(
                [q - u, q + u, q + u + top, q - u + top],
                shade(HEDGE, 0.9 + 0.1 * k),
                13.,
            );
        }
    }
}

// Low planted beds sit below the first row of windows. Leave gaps in the
// edging for the entrance walks and the recessed stairways.
pub(super) fn border(s: &mut Scene, from: f32, to: f32, z: f32) {
    let (x, w) = ((from + to) * 0.5, to - from);
    pave(s, x, z, w, 2.64, 0.043, INLAY);
    s.floor(x, z, w - 0.38, 2.25, 0.048, GRASS);
    hedge(s, x, z + 0.76, w - 0.42, 0.68, 0.61);
    let n = (w / 5.4).round() as i32;
    for i in 0..n {
        let u = from + w * (i as f32 + 0.5) / n as f32;
        let r = [1.28, 0.98, 1.14][i as usize % 3];
        shrub(s, pt(u, z - 0.22), r, i);
    }
}

const TREE_ROWS: [f32; 10] = [
    -203., -195.5, -188., -142., -134., -126., -118., -106., -98., -90.,
];
const RECTANGLES: [(f32, f32); 3] = [(-195.75, 24.5), (-139.7, 11.6), (-97., 21.5)];
fn extent(z: f32, side: f32) -> f32 {
    if z < -100. {
        13.5
    } else if side > 0. {
        7.
    } else {
        7.9
    }
}

pub(crate) fn beds(out: &mut Vec<campus::Bed>) {
    for k in [-1., 1.] {
        let mut add = |x: f32, z, w, d| out.push(campus::Bed::new(x * k, z, w, d));
        // Split the two planted borders at the stair shelters; the notch
        // continues through the entire bed to leave a clear landing.
        for (x, lo, hi, z, w) in [
            (34., -208., -183.5, -202., 13.8),
            (51.5, -129.5, -111.5, -122., 13.),
        ] {
            for (a, b) in [(lo, z - 2.96), (z + 2.96, hi)] {
                add(x, (a + b) * 0.5, w, b - a);
            }
        }
        for (z, d) in RECTANGLES {
            add(51.5, z, 13., d);
        }
        for x in [62., 69.] {
            for z in TREE_ROWS {
                add(x, z, 4.8, 5.4);
            }
        }
        for z in access::DRIVES {
            for sign in [-1., 1.] {
                let w = extent(z, sign);
                add(58.6, z + sign * (4.28 + w) * 0.5, 27.6, w - 4.28);
            }
            add(45.76, z, 1.95, 8.5);
        }
        for z in [-203.5, -188.] {
            add(13.6, z, 13.1, 7.8);
        }
    }
}

fn lawn(s: &mut Scene, x: f32, z: f32, w: f32, d: f32) {
    let t = if w > 9. { 0.86 } else { 0.54 };
    for k in [-1., 1.] {
        hedge(s, x, z + k * (d - t - 0.36) * 0.5, w - 0.36, t, 0.53);
        hedge(
            s,
            x + k * (w - t - 0.36) * 0.5,
            z,
            t,
            d - 0.36 - t * 2.,
            0.53,
        );
    }
}

// The planting strip on each side of a ramp ends before its flared mouth.
// Keep the walk between the small stair cover and the two files of trees.
fn planting(s: &mut Scene, k: f32) {
    for (x, z, w, d) in [(34., -189.65, 13.8, 12.3), (51.5, -114.8, 13., 6.6)] {
        hedge(s, k * x, z + d * 0.5 - 0.6, w - 0.36, 0.86, 0.53);
        for side in [-1., 1.] {
            hedge(s, k * x + side * (w * 0.5 - 0.6), z, 0.86, d - 1.8, 0.55);
        }
        for j in 0..4 {
            shrub(
                s,
                pt(k * x + (j as f32 - 1.5) * 2.94, z - d * 0.5 + 1.3),
                0.87,
                j,
            );
        }
    }
    hedge(s, k * 40.4, -201.8, 0.64, 10.8, 0.61);
    hedge(s, k * 57.5, -122., 0.62, 10., 0.62);
    hedge(s, k * 34., -207.2, 13., 0.83, 0.55);
    hedge(s, k * 51.5, -128.7, 12.2, 0.83, 0.55);
    for (z, d) in RECTANGLES {
        lawn(s, k * 51.5, z, 13., d);
    }
    // Adjacent double rows are small clipped trees. The taller and denser
    // row at the road has real breaks for the four vehicle approaches.
    for x in [62., 69.] {
        for (j, z) in TREE_ROWS.into_iter().enumerate() {
            lawn(s, k * x, z, 4.8, 5.4);
            s.origin.y = campus::grade(pt(k * x, z));
            s.scaled_tree(k * x, z, [1, 4, 7, 5, 4][(j + x as usize) % 5], 0.63);
            s.origin.y = 0.;
        }
    }
    for (j, z) in [
        -206., -197., -188., -177., -151., -141., -131., -121., -111., -101., -91., -84.,
    ]
    .into_iter()
    .enumerate()
    {
        let x = if k > 0. { 75.1 } else { -72.3 };
        if clear(&s.walls, pt(x, z), 1.15) {
            street_tree_strip(s, x, z, j);
        }
    }
    for z in access::DRIVES {
        for side in [-1., 1.] {
            let width = extent(z, side);
            let center = z + side * (4.28 + width) * 0.5;
            hedge(s, k * 58.6, z + side * (width - 0.59), 27.15, 0.84, 0.62);
            hedge(s, k * 58.6, z + side * 4.89, 27.1, 0.74, 0.71);
            for x in [45.42, 71.78] {
                hedge(s, k * x, center, 0.77, width - 5.1, 0.66);
            }
            if width > 10. {
                for i in 0..6 {
                    let x = k * (47.8 + 4.22 * i as f32);
                    shrub(
                        s,
                        pt(x, z + side * (if i % 2 == 0 { 7.4 } else { 9.7 })),
                        1.23,
                        i,
                    );
                }
                hedge(s, k * 57.8, z + side * 11., 22., 0.97, 0.64);
            }
        }
        hedge(s, k * 45.69, z, 1.07, 8.56, 0.81);
    }
    // The north road is tree lined even at the top of the open square.
    for (j, x) in [8.8, 17.3, 25.4, 43.6, 52.1, 60.7, 69.5]
        .into_iter()
        .enumerate()
    {
        street_tree(s, k * x, -209.26, j);
    }
    hedge(s, k * 29.5, -67.9, 16.4, 2.85, 0.82);
    access::build(s, k);
}

fn street_tree_strip(s: &mut Scene, x: f32, z: f32, j: usize) {
    s.floor(x, z, 2.45, 6.8, 0.037, GRASS);
    s.scaled_tree(x, z, [4, 1, 7, 0, 4][j % 5], 1.24);
}

fn promenade(s: &mut Scene, k: f32) {
    let x = MAST_X * k;
    pave(s, k * 31.8, -125., 0.27, 102., 0.02, INLAY);
    pave(s, x, -125., 1.35, 102., 0.022, INLAY);
    pave(s, k * 42.7, -125., 0.27, 102., 0.02, INLAY);
    for z in MAST_Z {
        s.wall(x, z, 0.84, 0.84);
        s.cube(x, 0.23, z, 0.84, 0.46, 0.84, BASE);
        s.rod(vec3(x, 0.4, z), vec3(x, 15.45, z), 0.17, 0.064, 0xf2f1e6, 8);
        s.cube(x, 15.51, z, 0.26, 0.21, 0.26, FRAME);
        s.cube(x, 15.27, z, 0.34, 0.15, 0.34, 0xfff4cb);
        for t in [-12., -4., 4., 12.] {
            s.cube(x, 0.17, z + t, 1.12, 0.34, 4.9, 0xdad3c4);
            hedge(s, x, z + t, 1., 4.7, 0.57);
        }
        pave(s, k * 40.6, z, 6.65, 0.76, 0.027, PALE);
    }
}

pub fn plaza_and_forecourt(s: &mut Scene) {
    forecourt(s);
    access::panels([-73.5, 73.5, -210., -64.], |x, z, w, d| {
        pave(s, x, z, w, d, 0.015, WALK)
    });
    access::panels([-31.5, 31.5, -210., -64.], |x, z, w, d| {
        pave(s, x, z, w, d, 0.017, 0xc2b8ab)
    });
    for k in [-1., 1.] {
        for x in [5.8, 15.8, 24., 30.8] {
            pave(s, k * x, -123., 0.19, 113., 0.02, INLAY);
        }
        promenade(s, k);
        planting(s, k);
    }
    for z in [-181., -148.8, -109.5, -84.] {
        pave(s, 0., z, 86., 0.58, 0.026, PALE);
        pave(s, 0., z + 0.62, 86., 0.15, 0.029, INLAY);
    }
}
