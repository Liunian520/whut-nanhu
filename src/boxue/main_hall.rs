use super::*;

const R: f32 = 37.2;
const BACK: f32 = 49.5;
const HEIGHT: f32 = 28.1;
const DECK: f32 = 24.75;
const PORTAL: f32 = 6.25;
const EDGE: u32 = 0xd7b997;

// Three wider bays nearest the opening, then narrower bays around the
// return. Boundaries are shared by the soffits, roof, windows and fins.
const ANGLES: [f32; 10] = [10.35, 21.3, 32.3, 43.3, 51., 58.7, 66.4, 74.1, 81.8, 89.5];

fn arc_point(angle: f32, r: f32, y: f32) -> Vec3 {
    xyz(pt(0., COURT) + dir(angle) * r, y)
}

// Extrude a continuous stepped section along the arc. Neighbouring wedges
// use the same end points, including at the seam of a wide bay.
fn band(s: &mut Scene, a: f32, b: f32, ri: f32, ro: f32, levels: [f32; 2], material: u32) {
    let [bottom, top] = levels;
    let face = |r, y| [arc_point(a, r, y), arc_point(b, r, y)];
    let [p, q] = face(ri, bottom);
    let [u, v] = face(ri, top);
    let [m, n] = face(ro, bottom);
    let [j, k] = face(ro, top);
    let kind = geometry::surface(material);
    s.quad([p, q, v, u], shade(material, 0.96), kind);
    s.quad([m, n, k, j], shade(material, 0.81), kind);
    s.quad([u, v, k, j], c(material), kind);
    s.quad([p, q, n, m], shade(material, 0.65), kind);
}

fn arcade(s: &mut Scene, k: f32) {
    for (i, pair) in ANGLES.windows(2).enumerate() {
        let a = k * pair[0].to_radians();
        let b = k * pair[1].to_radians();
        let mid = (a + b) * 0.5;
        let p = pt(0., COURT) + dir(mid) * ((R + BACK) * 0.5);
        let width = 2. * ((b - a).abs() * 0.5).sin();
        s.oriented_wall(p, mid, width * (R + BACK) * 0.5, BACK - R);
        s.origin = xyz(p, 0.);
        s.yaw = mid;
        s.collider(
            vec3(0., HEIGHT * 0.5, -0.67),
            vec3(width * 43.5, HEIGHT, BACK - R - 1.34),
        );
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
        // The glass line is behind the fins. Return the slabs to it so
        // the ring has real overhangs both above and below eye level.
        for (f, [lo, hi]) in [
            [0.28, 3.91],
            [6.08, 8.74],
            [9.66, 13.75],
            [14.58, 18.12],
            [19.08, 22.5],
            [24.38, 27.19],
        ]
        .into_iter()
        .enumerate()
        {
            for r in [R + 1.48, BACK - 0.48] {
                let v = |u, y| arc_point(u, r, y);
                glass(
                    s,
                    [v(a, lo), v(b, lo), v(b, hi), v(a, hi)],
                    if f == 2 { TEAL } else { 0x1e3644 },
                    if i < 3 { 5. } else { 3. },
                );
            }
            // Deep horizontal brise-soleil on the two upper middle rows.
            if f == 3 || f == 4 {
                for y in [lo + 1.12, lo + 2.24] {
                    band(s, a, b, R + 0.35, R + 1.6, [y, y + 0.124], 0x8b9c99);
                }
            }
            if f == 0 {
                for t in [0.33, 0.67] {
                    let angle = a + (b - a) * t;
                    s.origin = arc_point(angle, R + 1.29, 0.);
                    s.yaw = angle;
                    s.cube(0., 2.04, 0., 0.114, 3.78, 0.24, FRAME);
                }
                s.origin = Vec3::ZERO;
                s.yaw = 0.;
            }
        }
        for (lo, hi, col) in [
            (0., 0.28, BASE),
            (3.91, 6.08, WHITE),
            (8.74, 9.66, EDGE),
            (13.75, 14.58, TRIM),
            (18.12, 19.08, TRIM),
            (22.5, 24.38, SAND),
            (27.19, HEIGHT, SAND),
        ] {
            band(s, a, b, R + 0.52, BACK, [lo, hi], col);
        }
        for y in [4., 8.8, 13.8, 18.2, 22.6] {
            band(s, a, b, R + 0.25, R + 0.64, [y, y + 0.15], WHITE);
        }
        band(
            s,
            a,
            b,
            R - 0.12,
            BACK + 0.08,
            [HEIGHT, HEIGHT + 0.19],
            SAND,
        );
        band(
            s,
            a,
            b,
            R + 0.31,
            BACK - 0.37,
            [HEIGHT + 0.2, HEIGHT + 0.22],
            0xb19a83,
        );
        for r in [R + 0.09, BACK - 0.1] {
            band(
                s,
                a,
                b,
                r - 0.16,
                r + 0.16,
                [HEIGHT + 0.19, HEIGHT + 0.63],
                EDGE,
            );
        }
    }
    // Stone fins at the actual meeting angles (no overlapping rectangular roofs).
    for (i, angle) in ANGLES.into_iter().enumerate() {
        let angle = angle.to_radians() * k;
        s.origin = arc_point(angle, R + 0.94, 0.);
        s.yaw = angle;
        let w = if i < 4 { 0.96 } else { 0.78 };
        s.cube(0., 13.66, 0., w, 27.32, 2.48, SAND);
        let foot = if i == 0 { 0.79 } else { w + 0.08 };
        s.cube(0., 0.34, 0., foot, 0.68, 2.59, BASE);
        s.cube(0., 27.76, 0., w, 0.95, 2.13, SAND);
        s.cube(0., 14., -11.13, 0.66, 28., 1.14, TRIM);
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}

// Low gabled roof lights. Use the same pitch for the glass, ridge and ribs.
pub(super) fn skylight(s: &mut Scene, x: f32, z: f32, h: f32, w: f32, d: f32) {
    let y = h + 0.76;
    s.cube(x, h + 0.5, z, w + 0.4, 0.52, d + 0.4, 0xd7d5cb);
    let n = (w / 1.38).round() as i32;
    for k in [-1., 1.] {
        let p = |dx: f32, t: f32| vec3(x + dx, y + 0.94 * t, z + k * (1. - t) * d * 0.5);
        let half = w * 0.5;
        s.quad(
            [p(-half, 0.), p(half, 0.), p(half, 1.), p(-half, 1.)],
            c(0x94afb0),
            12.,
        );
        for j in 0..=n {
            let dx = w * j as f32 / n as f32 - half;
            s.rod(p(dx, 0.), p(dx, 1.), 0.095, 0.095, WHITE, 4);
        }
        let end = |t| p(k * half, t);
        s.face(
            [
                end(0.),
                end(1.),
                vec3(x + k * half, y, z - k * d * 0.5),
                vec3(x + k * half, y, z),
            ],
            c(TRIM),
        );
    }
    s.cube(x, y + 0.95, z, w + 0.18, 0.16, 0.21, WHITE);
}

fn pier(s: &mut Scene, k: f32) {
    let x = k * 43.25;
    let z = COURT - 1.5;
    let front = z + 7.5;
    s.wall(x, z, 12., 15.);
    s.cube(x, 14., z - 0.4, 12., 28., 14.2, SAND);
    // The narrow stair slot is centred in the end wall. A separate square
    // window sits above a full-width stone panel, as on the aerial image.
    for side in [-1., 1.] {
        s.cube(x + side * 3.49, 14., front - 0.4, 5.02, 28., 0.8, SAND);
        s.cube(x + side * 3.49, 0.31, front - 0.38, 5.04, 0.62, 0.88, BASE);
    }
    let slot = |u, y| vec3(x + u, y, front - 0.52);
    glass(
        s,
        [slot(-1., 0.), slot(1., 0.), slot(1., 27.), slot(-1., 27.)],
        GLASS,
        2.,
    );
    for (y, h) in [
        (4.3, 0.26),
        (8.5, 0.22),
        (12.8, 0.22),
        (18.6, 3.38),
        (25.1, 5.8),
    ] {
        s.cube(x, y, front - 0.37, 2., h, 0.74, SAND);
    }
    for y in [4.21, 16.96, 20.44] {
        s.cube(x, y, front - 0.19, 2.07, 0.115, 0.68, EDGE);
    }
    s.cube(x, 28.09, z, 12.2, 0.22, 15.2, SAND);
    s.floor(x, z, 11.65, 14.5, 28.23, 0xb69b80);
    coping(s, [x - 6., x + 6., z - 7.5, z + 7.5], 27.85);
    skylight(s, x, z, 27.93, 4.8, 8.1);
}

fn shoulders(s: &mut Scene, k: f32) {
    let x = 16.65 * k;
    let bounds = [x - 8.45, x + 8.45, REAR, -284.5];
    block(s, bounds, 27.22);
    roof(s, bounds, 27.22);
    coping(s, bounds, 27.22);
    skylight(s, x, -296., 27.22, 13.4, 11.2);
    facade(
        s,
        pt(x + 7.75, REAR),
        pt(x - 7.75, REAR),
        6,
        27.22,
        3,
        Bays::Regular,
    );
    facade(
        s,
        pt(k * 25.1, -292.),
        pt(k * 25.1, -303.5),
        6,
        27.22,
        2,
        Bays::Stair,
    );
}

fn portal(s: &mut Scene) {
    let front = SCREEN_Z - 0.48;
    let d = front - REAR;
    let mid = (REAR + front) * 0.5;
    for k in [-1., 1.] {
        let x = k * (PORTAL + 1.1);
        s.wall(x, mid, 2.2, d);
        s.cube(x, LINTEL_Y * 0.5, mid, 2.2, LINTEL_Y, d, SAND);
        s.cube(x, 0.36, mid - 0.025, 2.28, 0.72, d - 0.05, BASE);
        for z in [-283.3, -290.2, -297.1, -303.] {
            s.cube(k * (PORTAL - 0.1), 7.5, z, 0.28, 15., 0.58, EDGE);
        }
    }
    s.cube(
        0.,
        (HEIGHT + LINTEL_Y) * 0.5,
        mid,
        16.9,
        HEIGHT - LINTEL_Y,
        d,
        SAND,
    );
    s.cube(0., LINTEL_Y + 0.12, mid, 12.38, 0.29, d - 0.12, 0xb5a898);
    for x in [-4.2, 0., 4.2] {
        s.cube(x, LINTEL_Y - 0.036, mid, 0.18, 0.08, d - 1., 0xfff4cb);
    }
    s.cube(0., SCREEN_Y, SCREEN_Z - 0.28, 13.35, 9.38, 0.55, 0x222630);
    s.cube(
        0.,
        LINTEL_Y + 1.04,
        front + 0.06,
        10.35,
        1.94,
        0.18,
        0x30383c,
    );
    s.cube(0., HEIGHT + 0.1, mid, 16.94, 0.22, d + 0.24, EDGE);
    s.floor(0., mid, 16.2, d - 0.4, HEIGHT + 0.24, ROOF);
    for z in [-287., -297.] {
        s.floor(0., z, 14.5, 8.3, HEIGHT + 0.26, 0x655e59);
    }
    let p = |x, y| vec3(x, y, REAR - 0.06);
    glass(
        s,
        [p(-6., 16.), p(6., 16.), p(6., 26.6), p(-6., 26.6)],
        GLASS,
        8.,
    );
    for y in [20., 24.] {
        s.cube(0., y, REAR - 0.17, 12.6, 0.63, 0.43, TRIM);
    }
}

fn wing(s: &mut Scene, k: f32) {
    let span = |a: f32, b: f32| if k > 0. { (a, b) } else { (-b, -a) };
    let rect = |w, e, n, z| {
        let (a, b) = span(w, e);
        [a, b, n, z]
    };
    block(s, rect(49.25, 74.5, -257., -241.5), DECK);
    block(s, rect(65., 71., -272., -257.), DECK);
    block(s, rect(29., 74.5, -291., -272.), DECK);
    block(s, rect(24., 29., -291., -278.), DECK);
    // Return the front and rear sections to the arc, enclosing a real void.
    block(s, rect(46.8, 49.25, -257., -252.), DECK);
    let (a, b) = span(49.6, 69.2);
    facade(s, pt(a, -241.5), pt(b, -241.5), 5, DECK, 6, Bays::Narrow);
    stair_slits(s, 71.4 * k, -241.5, 3.18, DECK, 9);
    let (a, b) = span(26., 71.5);
    facade(s, pt(b, -291.), pt(a, -291.), 5, DECK, 7, Bays::Regular);
    facade(
        s,
        pt(k * 71., -264.5 + 7. * k),
        pt(k * 71., -264.5 - 7. * k),
        5,
        DECK,
        3,
        Bays::Gallery,
    );
    facade(
        s,
        pt(k * 65., -264.5 - 7. * k),
        pt(k * 65., -264.5 + 7. * k),
        5,
        DECK,
        3,
        Bays::Gallery,
    );
    let (a, b) = span(49.65, 64.65);
    facade(s, pt(b, -257.), pt(a, -257.), 5, DECK, 3, Bays::Gallery);
    let (a, b) = span(42., 64.65);
    facade(s, pt(a, -272.), pt(b, -272.), 5, DECK, 4, Bays::Gallery);
    for r in [
        rect(49., 74.6, -257., -240.6),
        rect(65., 71., -272., -257.),
        rect(29., 74.6, -291.8, -272.),
        rect(24., 29., -291.8, -278.),
    ] {
        roof(s, r, DECK);
        coping(s, r, DECK);
    }
    // Rear rooftop frames and mechanical boxes break the skyline.
    for x in [36., 57.] {
        s.cube(k * x, DECK + 2.12, -288., 19., 0.38, 4.2, WHITE);
        for j in -2..=2 {
            s.cube(
                k * x + j as f32 * 4.55,
                DECK + 1.14,
                -286.2,
                0.34,
                1.62,
                0.34,
                WHITE,
            );
            s.cube(
                k * x + j as f32 * 4.55,
                DECK + 1.14,
                -289.8,
                0.34,
                1.62,
                0.34,
                WHITE,
            );
        }
    }
    racks(s, k * 68., -245., DECK, 4);
    racks(s, k * 69., -282., DECK, 4);
    utility_room(s, k * 68., -273.8, DECK);
    s.floor(53. * k, -264., 27., 16., 0.026, STONE);
    s.floor(54. * k, -264., 10., 5.2, 0.037, GRASS);
}

pub fn main_building(s: &mut Scene) {
    for k in [-1., 1.] {
        arcade(s, k);
        pier(s, k);
        shoulders(s, k);
        wing(s, k);
    }
    portal(s);
    s.floor(0., -292., 50., 24., 0.017, STONE);
    s.floor(0., -292., 11.7, 24., 0.039, 0xb5a796);
    for x in [-4.9, 4.9] {
        s.floor(x, -292., 0.24, 24., 0.046, BASE);
    }
    for z in [-283., -290.2, -297.1, -303.] {
        s.floor(0., z, 11.7, 0.14, 0.048, BASE);
    }
}
