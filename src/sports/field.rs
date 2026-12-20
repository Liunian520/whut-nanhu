//! Track and field share the centres of the two bends with the runners.
use super::*;

const STRAIGHT: f32 = 84.39;
pub(crate) const END: f32 = STRAIGHT / 2.;
pub(crate) const RAIL: f32 = 48.25;
const KERB: f32 = 36.5;
const LANE: f32 = 1.22;
const SURROUND: f32 = KERB + 8. * LANE;
const PAINT: u32 = 0xf4eee4;
const RUBBER: u32 = 0xb25347;
const APRON: u32 = 0x25806b;
const GREEN: u32 = 0x618346;

pub(super) fn lane(phase: f32) -> (Vec2, f32) {
    let r = KERB + LANE * 3.5;
    let half = STRAIGHT + PI * r;
    let d = phase.rem_euclid(TAU) * half / PI;
    let ahead = d % half;
    let t = ((ahead - STRAIGHT) / r).max(0.);
    let p = pt(r * t.cos(), ahead.min(STRAIGHT) - END + r * t.sin());
    if d < half { (p, PI + t) } else { (-p, t) }
}

fn ribbon(s: &mut Scene, p: Vec2, q: Vec2, w: f32, h: f32, col: u32) {
    let u = (q - p).normalize().perp() * w * 0.5;
    s.face(
        [xyz(p - u, h), xyz(q - u, h), xyz(q + u, h), xyz(p + u, h)],
        c(col),
    );
}
fn arc(s: &mut Scene, center: Vec2, r: f32, start: f32, angle: f32) {
    let n = (angle.abs() * r / 0.85).ceil() as usize;
    let p = |i| center + dir(start + angle * i as f32 / n as f32) * r;
    for i in 0..n {
        ribbon(s, p(i), p(i + 1), 0.145, 0.06, PAINT);
    }
}

fn raceway(s: &mut Scene) {
    // Adjacent strips avoid depth fighting between nearly coincident ovals.
    let mut band = |r: f32, b: f32, col: u32| {
        for k in [-1., 1.] {
            s.floor(k * (r + b) * 0.5, 0., b - r, STRAIGHT, 0.026, col);
            let arc = |i, rad| {
                vec3(0., 0.026, END * k) + xyz(dir(PI * (i as f32 / 64. + 0.5)) * rad * k, 0.)
            };
            for i in 0..64 {
                s.face([arc(i, r), arc(i, b), arc(i + 1, b), arc(i + 1, r)], c(col));
            }
        }
    };
    band(0., KERB, APRON);
    for j in 0..=8 {
        let r = KERB + j as f32 * LANE;
        let line = if j == 0 || j == 8 { 0.12 } else { 0.074 };
        band(r, r + line, 0xe6c9af);
        if j != 8 {
            band(r + line, r + LANE, RUBBER);
        }
    }
    band(SURROUND + 0.12, 63.85, APRON);
    for side in [-1., 1.] {
        s.floor(0., side * 39., 69., 30., 0.034, RUBBER);
        s.floor(side * (SURROUND - 4.84), 0., 9.82, 125., 0.032, RUBBER);
        // The straight continues past the tangencies of both bends.
        for j in 0..=8 {
            let x = side * (KERB + j as f32 * LANE);
            s.floor(
                x,
                0.,
                if j == 0 { 0.13 } else { 0.085 },
                125.,
                0.047,
                0xe6c9af,
            );
            if j < 8 {
                let a = -(j as f32 * TAU * LANE) / (KERB + j as f32 * LANE);
                let v = pt(a.cos(), a.sin());
                let p = pt(0., -END) + v * (KERB + j as f32 * LANE);
                ribbon(s, p * side, (p + v * LANE) * side, 0.12, 0.05, PAINT);
                for z in [-38., -12., 15., 42.] {
                    s.floor(x + side * 0.20, z * side, 0.4, 0.13, 0.053, 0xffd162);
                }
            }
        }
        for z in [-61.7, -42.1, 57.9] {
            s.floor(side * (KERB + 4.88), z * side, 9.76, 0.13, 0.052, PAINT);
        }
        // Keep the sand pits in the straight apron, clear of all eight lanes.
        let x = side * 48.75;
        s.floor(x, 0., 1.32, 49., 0.039, RUBBER);
        s.floor(x, side * 28.4, 3.32, 7.45, 0.043, 0xd1bf99);
        s.floor(x, side * 23.2, 1.28, 0.23, 0.047, PAINT);
        s.cube(side * 24., 0.3, side * 59., 3.6, 0.6, 6.22, 0x275b90);
        s.cube(side * 24., 0.64, side * 59., 3.62, 0.09, 6.25, 0x6da5cf);
    }
}

fn goals(s: &mut Scene, k: f32) {
    let z = k * 52.5;
    let back = z + k * 1.92;
    for x in [-3.66, 3.66] {
        s.cube(x, 1.22, z, 0.12, 2.44, 0.12, PAINT);
        s.rod(
            vec3(x, 0.08, back),
            vec3(x, 2.43, z + k * 0.78),
            0.052,
            0.052,
            PAINT,
            5,
        );
        s.rod(
            vec3(x, 2.43, z),
            vec3(x, 2.43, z + k * 0.78),
            0.051,
            0.051,
            PAINT,
            5,
        );
        s.rod(
            vec3(x, 0.08, z),
            vec3(x, 0.08, back),
            0.052,
            0.052,
            PAINT,
            5,
        );
    }
    s.cube(0., 2.44, z, 7.44, 0.12, 0.12, PAINT);
    // A two-sided fine net, also visible through the back of the frame.
    let a = vec3(3.66, 0., 0.);
    let b = vec3(0., 0.1, back);
    let t = vec3(0., 2.4, z + k * 0.78);
    s.quad([b - a, b + a, t + a, t - a], c(PAINT), 27.);
    let top = vec3(0., 2.4, z);
    s.quad([top - a, top + a, t + a, t - a], c(PAINT), 27.);
    for side in [-1., 1.] {
        let v = a * side;
        s.quad(
            [b + v, vec3(v.x, 0.1, z), vec3(v.x, 2.4, z), t + v],
            c(PAINT),
            27.,
        );
    }
    for x in [-34., 34.] {
        s.cube(x, 0.78, z, 0.05, 1.56, 0.05, PAINT);
        s.cube(x + 0.19, 1.42, z, 0.38, 0.28, 0.02, 0xf1bc3b);
    }
}

fn pitch(s: &mut Scene) {
    for i in 0..14 {
        s.floor(
            0.,
            (i as f32 - 6.5) * 7.5,
            68.,
            7.5,
            0.045,
            if i % 2 == 0 { GREEN } else { 0x6b8e4b },
        );
    }
    s.floor(0., 0., 68., 0.15, 0.057, PAINT);
    arc(s, Vec2::ZERO, 9.15, 0., TAU);
    s.oval(0., 0.06, 0., 0.19, 0.19, PAINT);
    for k in [-1., 1.] {
        s.floor(34. * k, 0., 0.15, 105., 0.057, PAINT);
        s.floor(0., 52.5 * k, 68., 0.15, 0.057, PAINT);
        for (w, d) in [(40.32, 16.5), (18.32, 5.5)] {
            s.floor(0., k * (52.5 - d), w, 0.14, 0.057, PAINT);
            for side in [-1., 1.] {
                s.floor(side * w * 0.5, k * (52.5 - d * 0.5), 0.14, d, 0.057, PAINT);
            }
        }
        let spot = pt(0., 41.5 * k);
        s.oval(0., 0.06, spot.y, 0.17, 0.17, PAINT);
        let theta = (5.5_f32 / 9.15).acos();
        arc(
            s,
            spot,
            9.15,
            if k > 0. { -theta } else { PI - theta },
            2. * theta,
        );
        for side in [-1., 1.] {
            let angle = if k > 0. { 0. } else { PI };
            arc(s, pt(side * 34., k * 52.5), 1., angle, -side * k * PI * 0.5);
        }
        goals(s, k);
    }
}

// The panorama shows a continuous low guardrail between the running apron
// and the outside concourse. It is made from short solid bays so a fast
// bicycle cannot cross the rail between two decorative posts. Four openings
// line up with the principal paths at the cardinal ends of the oval.
fn perimeter_fence(s: &mut Scene) {
    const R: f32 = RAIL;
    const GATE: f32 = 3.5;
    fn segment(s: &mut Scene, a: Vec2, b: Vec2) {
        let d = b - a;
        let len = d.length();
        if len < 0.03 {
            return;
        }
        // A narrow concrete toe follows the fence line. It makes the rail sit
        // into the apron instead of floating above the painted surface.
        ribbon(s, a, b, 0.34, 0.045, 0xaaa9a3);
        let mid = (a + b) * 0.5;
        let yaw = d.y.atan2(d.x);
        // Include the rail in the navigation mesh as well as vehicle colliders.
        s.oriented_wall(mid, yaw, len, 0.16);
        s.origin = xyz(mid, 0.);
        s.yaw = yaw;
        s.cube(0., 0.09, 0., len, 0.18, 0.16, 0x87969a);
        s.cube(0., 0.64, 0., len, 0.085, 0.085, 0xb6c3c2);
        s.cube(0., 1.28, 0., len, 0.085, 0.085, 0x73858a);
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
    }
    fn post(s: &mut Scene, p: Vec2) {
        s.origin = xyz(p, 0.);
        s.cube(0., 0.78, 0., 0.16, 1.56, 0.16, 0x718187);
        s.cube(0., 0.08, 0., 0.32, 0.16, 0.32, 0xd5d5ce);
        s.origin = Vec3::ZERO;
    }
    fn line(s: &mut Scene, points: Vec<Vec2>, r: f32, gate: f32) {
        for pair in points.windows(2) {
            let a = pair[0];
            let b = pair[1];
            let mid = a.lerp(b, 0.5);
            if mid.distance_squared(pt(0., -END - r)) < gate * gate
                || mid.distance_squared(pt(0., END + r)) < gate * gate
                || mid.distance_squared(pt(-r, 0.)) < gate * gate
                || mid.distance_squared(pt(r, 0.)) < gate * gate
            {
                continue;
            }
            segment(s, a, b);
            post(s, a);
            post(s, b);
        }
    }
    let mut west = Vec::new();
    let mut east = Vec::new();
    for i in 0..=30 {
        let z = -END + (2. * END) * i as f32 / 30.;
        west.push(pt(-R, z));
        east.push(pt(R, z));
    }
    line(s, west, R, GATE);
    line(s, east, R, GATE);
    let mut north = Vec::new();
    let mut south = Vec::new();
    for i in 0..=36 {
        let a = PI * i as f32 / 36.;
        north.push(pt(R * a.cos(), -END - R * a.sin()));
        south.push(pt(-R * a.cos(), END + R * a.sin()));
    }
    line(s, north, R, GATE);
    line(s, south, R, GATE);

    // Four principal paths cross the oval at the same openings as the
    // panorama. These slabs and dark drain strips are visual ground detail,
    // so they do not create an invisible step for a vehicle.
    for (p, w, d) in [
        (pt(0., -END - R), 4.8, 5.1),
        (pt(0., END + R), 4.8, 5.1),
        (pt(-R, 0.), 5.1, 4.8),
        (pt(R, 0.), 5.1, 4.8),
    ] {
        s.floor(p.x, p.y, w, d, 0.052, 0xb8b5ad);
        if w < d {
            s.floor(p.x, p.y - d * 0.5 + 0.18, w - 0.24, 0.11, 0.056, 0x535b5b);
            s.floor(p.x, p.y + d * 0.5 - 0.18, w - 0.24, 0.11, 0.056, 0x535b5b);
        } else {
            s.floor(p.x - w * 0.5 + 0.18, p.y, 0.11, d - 0.24, 0.056, 0x535b5b);
            s.floor(p.x + w * 0.5 - 0.18, p.y, 0.11, d - 0.24, 0.056, 0x535b5b);
        }
    }
}

fn gallery(s: &mut Scene, k: f32) {
    // Two open access bays through each end of the curved perimeter.
    for i in -17_i32..17 {
        let a = (i as f32 + 0.5) * 0.071;
        let p = pt(a.sin() * 64., k * (END + 64. * a.cos()));
        let yaw = -k * a;
        s.origin = xyz(p, 0.);
        s.yaw = yaw;
        let door = (8..=10).contains(&if i < 0 { -i - 1 } else { i });
        s.cube(0., 4.72, 0., 4.61, 0.57, 3.25, WHITE_WALL);
        s.cube(0., 4.29, k * 1.41, 4.61, 0.31, 0.27, 0xa6b1b0);
        if !door {
            s.cube(0., 2.22, 0., 4.6, 4.44, 0.53, GLASS_DARK);
            s.cube(0., 0.52, 0., 4.6, 1., 0.74, PLINTH);
            s.cube(2.23, 2.22, 0., 0.17, 4.44, 0.85, WHITE_WALL);
            s.wall(
                p.x,
                p.y,
                4.55 * yaw.cos() + yaw.sin().abs(),
                4.55 * yaw.sin().abs() + yaw.cos(),
            );
        } else {
            s.cube(0., 4.37, 0., 4.24, 0.08, 0.57, 0xfff4cb);
        }
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
    // Paving follows the building line. Continue out through the access bays.
    for i in -23..23 {
        let at = |j: i32, r: f32| {
            let a = j as f32 * 0.064;
            vec3(r * a.sin(), 0.019, k * (END + r * a.cos()))
        };
        let r = if k > 0. { 74.5 } else { 69.8 };
        s.face(
            [at(i, 63.7), at(i + 1, 63.7), at(i + 1, r), at(i, r)],
            c(0xbab3a4),
        );
        if k > 0. {
            s.face(
                [at(i, 69.), at(i + 1, 69.), at(i + 1, 74.5), at(i, 74.5)]
                    .map(|v| v + Vec3::Y * 0.01),
                c(0x8c8c84),
            );
        }
    }
}

pub(super) fn build(s: &mut Scene) {
    raceway(s);
    pitch(s);
    perimeter_fence(s);
    for k in [-1., 1.] {
        gallery(s, k);
    }
}

pub(super) fn map(mid: Vec2, k: f32) {
    let screen = |x, z| mid + landmarks::track(pt(x, z)) * k;
    for (r, col) in [(SURROUND, 0xb15342), (KERB, 0x618454)] {
        for side in [-1., 1.] {
            let p = screen(0., END * side);
            draw_circle(p.x, p.y, r * k, c(col));
        }
        let p = screen(0., -END);
        let q = screen(0., END);
        draw_line(p.x, p.y, q.x, q.y, r * 2. * k, c(col));
    }
    let p = screen(-34., 0.);
    let q = screen(34., 0.);
    draw_line(p.x, p.y, q.x, q.y, (k * 0.3).max(0.45), c(PAINT));
}
