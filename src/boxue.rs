//! Boxue group. World axes are shared with the library and road network.
//! Footprints from the survey basemap, elevations from 56889/b and 56888/l.
//! See docs/SURVEY.md for scale and limits of the oblique views.
use super::*;
mod access;
mod main_hall;
mod north;
mod park;
pub(crate) use park::east_garden;

/// All three sites are disjoint. Never clamp the underground ramp to street level.
pub fn grade(p: Vec2) -> f32 {
    if p.x >= 98. {
        park::height(p)
    } else if p.y <= -223. {
        plaza::court_height(p)
    } else {
        access::grade(p)
    }
}
pub use north::north_building;
mod plaza;
pub use main_hall::main_building;
pub(crate) use plaza::beds;
pub use plaza::plaza_and_forecourt;

pub const MAST_X: f32 = 37.5;
pub const MAST_Z: [f32; 3] = [-157., -125., -93.];
pub const COURT: f32 = -244.;
pub const SCREEN_Z: f32 = COURT - 36.1;
pub const SCREEN_Y: f32 = 21.8;
pub const LINTEL_Y: f32 = 15.;
const NORTH_FRONT: f32 = -324.;
const REAR: f32 = -304.;
const WHITE: u32 = 0xf5f3ea;
const TRIM: u32 = 0xddd7c7;
const BASE: u32 = 0x948c80;
const SAND: u32 = 0xf2d4b5;
const FRAME: u32 = 0x49565a;
const GLASS: u32 = 0x244353;
const TEAL: u32 = 0x296467;
const STONE: u32 = 0xe9deca;
const GRASS: u32 = 0x8cb451;
const HEDGE: u32 = 0x4b652f;
const ROOF: u32 = 0x95897a;

// Rectangles are [west, east, north, south] in metres. Model the walls and
// roof separately so the upper floor can span an open passage or colonnade.
fn block(s: &mut Scene, [w, e, n, b]: [f32; 4], h: f32) {
    let (x, z) = ((e + w) * 0.5, (n + b) * 0.5);
    s.wall(x, z, e - w, b - n);
    s.cube(x, h * 0.5, z, e - w, h, b - n, WHITE);
    s.cube(x, 0.33, z, e - w + 0.06, 0.66, b - n + 0.06, BASE);
}

fn roof(s: &mut Scene, [w, e, n, b]: [f32; 4], h: f32) {
    let (x, z) = ((e + w) * 0.5, (n + b) * 0.5);
    s.cube(x, h + 0.16, z, e - w, 0.32, b - n, WHITE);
    s.floor(x, z, e - w - 0.32, b - n - 0.32, h + 0.34, ROOF);
    // Expansion joints across the membrane, inset from the coping.
    let count = ((e - w) / 6.).round() as i32;
    for i in 1..count {
        s.floor(
            w + (e - w) * i as f32 / count as f32,
            z,
            0.064,
            b - n - 0.52,
            h + 0.357,
            0x726b62,
        );
    }
}
fn coping(s: &mut Scene, [w, e, n, b]: [f32; 4], h: f32) {
    for z in [n + 0.12, b - 0.12] {
        s.cube((w + e) * 0.5, h + 0.54, z, e - w, 0.46, 0.24, WHITE);
    }
    for x in [w + 0.12, e - 0.12] {
        s.cube(x, h + 0.54, (n + b) * 0.5, 0.24, 0.46, b - n - 0.48, WHITE);
    }
}

// Material 23 uses bay-local coordinates. Mullions follow the curve even
// when a radial pane crosses a world-axis texture projection boundary.
fn glass(s: &mut Scene, verts: [Vec3; 4], color: u32, panes: f32) {
    s.quad(verts, c(color), 23.);
    for v in s
        .parts
        .last_mut()
        .unwrap()
        .vertices
        .iter_mut()
        .rev()
        .take(4)
    {
        v.uv.x *= panes;
    }
}
#[derive(Clone, Copy)]
enum Bays {
    Regular,
    // Number of ground-floor double doors and first teal upper gallery.
    Stepped(i32, i32),
    Narrow,
    WestCourt,
    Gallery,
    UpperGallery(f32),
    Stair,
}

// Face runs from a to b, looking out along the perpendicular. Depth is
// measured outwards from the masonry. The same frames serve inner courts.
fn facade(s: &mut Scene, a: Vec2, b: Vec2, levels: i32, h: f32, bays: i32, style: Bays) {
    let len = a.distance(b);
    let pitch = len / bays as f32;
    let (base, style) = match style {
        Bays::UpperGallery(y) => (y, Bays::Gallery),
        _ => (0., style),
    };
    let h = h - base;
    let rise = h / levels as f32;
    s.origin = xyz(a, base);
    s.yaw = (b.y - a.y).atan2(b.x - a.x);
    let pier = match style {
        Bays::Gallery => 0.33,
        Bays::Stair => 0.44,
        _ => 0.57,
    };
    for j in 0..=bays {
        let x = j as f32 * pitch;
        if matches!(style, Bays::Narrow) && j % 2 == 1 {
            // Three paired upper windows over the denser vertical fins.
            s.cube(x, (h - rise) * 0.5, 0.36, pier, h - rise, 0.74, WHITE);
            s.cube(x, h - rise * 0.5, 0.16, 0.15, rise, 0.22, FRAME);
        } else {
            s.cube(x, h * 0.5, 0.36, pier, h, 0.74, WHITE);
        }
        s.cube(x, 0.31, 0.38, pier + 0.03, 0.62, 0.76, BASE);
    }
    for f in 0..levels {
        let y = f as f32 * rise;
        let band = match style {
            Bays::Stepped(..) if f == 1 => 1.22,
            Bays::Stepped(..) if f == 2 => 1.06,
            Bays::Gallery => 0.62,
            Bays::Stair => 0.39,
            _ => 0.84,
        };
        s.cube(
            len * 0.5,
            y + rise - band * 0.5,
            0.29,
            len,
            band,
            0.64,
            WHITE,
        );
        s.cube(len * 0.5, y + rise - band, 0.19, len, 0.15, 0.40, 0x858173);
        let sill = if f == 0 { 0.16 } else { 0.44 };
        s.cube(
            len * 0.5,
            y + sill * 0.5,
            0.2,
            len,
            sill,
            0.45,
            if f == 0 { BASE } else { TRIM },
        );
        for j in 0..bays {
            let left = j as f32 * pitch;
            let wide = matches!(style, Bays::Stepped(n, _) if f == 0 && j < n);
            let divisions = match style {
                Bays::Stepped(..) if !wide => (4 - f).max(1),
                Bays::Narrow if (1..levels - 1).contains(&f) => 2,
                Bays::WestCourt if f == 1 && j < 2 || f == 3 && j >= 4 => 1,
                Bays::WestCourt if j == 2 || j == 3 => 3,
                Bays::WestCourt => 2,
                Bays::Regular => 2,
                _ => 1,
            };
            let tint = match style {
                Bays::Stepped(_, start) if j >= start && f >= 3 => TEAL,
                Bays::Stair => 0x364b4c,
                Bays::Gallery => 0x233944,
                _ => GLASS,
            };
            let panes = if divisions > 1 {
                if pitch / divisions as f32 > 2.1 {
                    divisions * 2
                } else {
                    divisions
                }
            } else {
                (pitch / 1.65).round() as i32
            };
            let v = |x, y| vec3(x, y, 0.072);
            glass(
                s,
                [
                    v(left, y),
                    v(left + pitch, y),
                    v(left + pitch, y + rise),
                    v(left, y + rise),
                ],
                tint,
                panes as f32,
            );
            for k in 1..divisions {
                let x = left + pitch * k as f32 / divisions as f32;
                let width = if matches!(style, Bays::Narrow) {
                    0.59
                } else {
                    0.4
                };
                s.cube(x, y + rise * 0.5, 0.32, width, rise, 0.66, WHITE);
            }
            if wide || matches!(style, Bays::Stair) && f == 0 {
                let cx = left + pitch * 0.5;
                s.cube(cx, y + 1.34, 0.14, 0.1, 2.68, 0.16, FRAME);
                s.cube(cx, y + 2.68, 0.15, pitch - 0.45, 0.1, 0.15, FRAME);
                for k in [-1., 1.] {
                    s.cube(cx + k * 0.17, 1.3, 0.24, 0.048, 0.8, 0.11, 0xc6b993);
                }
            }
        }
        if matches!(style, Bays::Stepped(..)) && f >= 3 {
            s.cube(len * 0.5, y + 0.75, 0.43, len, 0.61, 0.19, 0xd4bca4);
            s.cube(len * 0.5, y + 1.11, 0.47, len, 0.07, 0.24, FRAME);
        }
        if matches!(style, Bays::Gallery) && f > 0 {
            s.cube(len * 0.5, y + 0.78, 0.43, len, 0.67, 0.16, TRIM);
            s.cube(len * 0.5, y + 1.19, 0.46, len, 0.075, 0.16, FRAME);
        }
    }
    s.cube(len * 0.5, h + 0.15, 0.4, len + pier, 0.3, 0.86, WHITE);
    s.yaw = 0.;
    s.origin = Vec3::ZERO;
}

fn stair_slits(s: &mut Scene, x: f32, z: f32, w: f32, h: f32, n: i32) {
    s.cube(x, h * 0.5, z + 0.12, w, h, 0.25, TRIM);
    for j in 0..n {
        let y = h - (j as f32 + 0.85) * (h - 2.5) / n as f32;
        s.cube(x, y, z + 0.26, w - 0.45, 0.68, 0.09, 0x263d43);
        s.cube(x, y - 0.41, z + 0.4, w - 0.12, 0.18, 0.46, WHITE);
    }
    for k in [-1., 1.] {
        s.cube(x + k * w * 0.5, h * 0.5, z + 0.35, 0.54, h, 0.71, WHITE);
    }
}

// Slope each bank of collectors on a continuous dark support frame.
fn racks(s: &mut Scene, x: f32, z: f32, h: f32, n: i32) {
    let width = n as f32 * 1.59;
    for k in [-1., 1.] {
        s.cube(
            x,
            h + 0.57,
            z + k * 0.8,
            width,
            if k < 0. { 1.05 } else { 0.45 },
            0.18,
            FRAME,
        );
    }
    for i in 0..n {
        let a = x - width * 0.5 + i as f32 * 1.59;
        s.quad(
            [
                vec3(a, h + 1.16, z - 1.),
                vec3(a + 1.5, h + 1.16, z - 1.),
                vec3(a + 1.5, h + 0.72, z + 1.),
                vec3(a, h + 0.72, z + 1.),
            ],
            c(0xb2c4c2),
            12.,
        );
    }
}

fn utility_room(s: &mut Scene, x: f32, z: f32, h: f32) {
    s.cube(x, h + 1.45, z, 5.6, 2.22, 4.8, TRIM);
    s.cube(x, h + 2.66, z, 6., 0.2, 5.2, WHITE);
    s.cube(x - 1.3, h + 1.37, z + 2.42, 1.15, 2.06, 0.09, FRAME);
    for i in 0..4 {
        s.cube(
            x + 1.,
            h + 1.32 + 0.17 * i as f32,
            z + 2.42,
            1.64,
            0.1,
            0.12,
            0x6a7472,
        );
    }
}

fn street_tree(s: &mut Scene, x: f32, z: f32, i: usize) {
    s.origin.y = campus::grade(pt(x, z));
    if s.origin.y < 0.001 {
        s.floor(x, z, 2.55, 2.55, 0.029, BASE);
        s.floor(x, z, 2.16, 2.16, 0.033, GRASS);
    }
    let scale = if x > 90. {
        0.55
    } else if x < -90. {
        0.86
    } else {
        0.71
    };
    s.scaled_tree(x, z, [1, 5, 0, 4, 7][i % 5], scale);
    s.origin.y = 0.;
}

fn entry_walk(s: &mut Scene, x: f32, front: f32, w: f32) {
    let len = -223. - front;
    let z = front + len * 0.5;
    s.floor(x, z, w, len, 0.03, 0xd8cbb6);
    for k in [-1., 1.] {
        s.floor(x + k * (w * 0.5 - 0.24), z, 0.21, len, 0.038, BASE);
        s.cube(
            x + k * (w * 0.5 - 0.7),
            0.44,
            front + 1.4,
            0.25,
            0.88,
            0.25,
            BASE,
        );
    }
    for i in 0..3 {
        s.floor(
            x,
            front + 0.56 + i as f32 * 0.48,
            w - 0.82,
            0.09,
            0.041,
            BASE,
        );
    }
}

// 56889: six bays, a glazed stair, two bays, a narrow landing and the
// horizontal slots of the SE corner. The NE roof steps back at the stair.
pub fn east_building(s: &mut Scene) {
    let h = 20.4;
    let front = -244.7;
    let back = -292.3;
    block(s, [100., 180.5, -251.65, front], h);
    block(s, [163., 180.5, -269., -251.65], h);
    block(s, [158., 177.5, -276., -269.], h);
    block(s, [102., 177.5, back, -276.], h);
    block(s, [100., 117., -276., -259.], h);
    block(s, [100., 102., -286., -276.], h);
    // Recess the ground storey along the south edge of the court; the west
    // opening and the covered walk form one passage at Z -255.25.
    s.cube(
        131.5,
        (h + 4.25) * 0.5,
        -254.825,
        63.,
        h - 4.25,
        6.35,
        WHITE,
    );
    s.cube(108.5, (h + 4.25) * 0.5, -258.5, 17., h - 4.25, 1., WHITE);
    s.cube(131.5, 4.24, -254.85, 63., 0.23, 6.4, TRIM);
    for x in [117., 124.6, 132.2, 139.8, 147.4, 155., 162.6] {
        s.wall(x, -257.94, 0.51, 0.51);
        s.cube(x, 2.1, -257.94, 0.51, 4.2, 0.51, WHITE);
    }
    facade(s, pt(100.55, front), pt(104.6, front), 5, h, 1, Bays::Stair);
    facade(
        s,
        pt(104.6, front),
        pt(144., front),
        5,
        h,
        6,
        Bays::Stepped(2, 6),
    );
    facade(s, pt(144., front), pt(150.4, front), 5, h, 1, Bays::Stair);
    s.cube(147.2, h * 0.8, front + 0.43, 6.4, 1.2, 0.55, WHITE);
    for k in [-1., 1.] {
        s.cube(147.2 + k * 2.49, 1.67, front + 0.36, 1.04, 3.34, 0.54, TRIM);
    }
    facade(
        s,
        pt(150.4, front),
        pt(163.6, front),
        5,
        h,
        2,
        Bays::Stepped(0, 2),
    );
    facade(s, pt(163.6, front), pt(167., front), 5, h, 1, Bays::Gallery);
    stair_slits(s, 172., front, 9.7, h, 4);
    facade(s, pt(176.9, front), pt(179.9, front), 5, h, 1, Bays::Stair);
    facade(s, pt(174., back), pt(105., back), 5, h, 11, Bays::Regular);
    // End elevations seen from Jianhu. White gables separated by deep
    // vertical recesses, with an inset landing inside each half.
    facade(
        s,
        pt(177.5, -269.4),
        pt(177.5, -278.),
        5,
        h,
        2,
        Bays::Gallery,
    );
    facade(s, pt(180.5, -255.), pt(180.5, -259.), 5, h, 1, Bays::Stair);
    facade(s, pt(100., -278.), pt(100., -259.4), 5, h, 3, Bays::Gallery);
    facade(s, pt(100., -251.3), pt(100., -246.), 5, h, 1, Bays::Stair);
    facade(
        s,
        pt(117.4, -276.),
        pt(157.9, -276.),
        5,
        h,
        6,
        Bays::Gallery,
    );
    facade(
        s,
        pt(162.6, -251.65),
        pt(117.3, -251.65),
        1,
        4.08,
        7,
        Bays::Stair,
    );
    facade(
        s,
        pt(117., -259.4),
        pt(117., -275.6),
        5,
        h,
        3,
        Bays::Gallery,
    );
    facade(
        s,
        pt(163., -268.65),
        pt(163., -258.4),
        5,
        h,
        2,
        Bays::Gallery,
    );
    // Gallery above the passage starts one storey higher, without a
    // ground-floor wall or a collider across the pedestrian route.
    let upper = Bays::UpperGallery(4.25);
    facade(s, pt(162.6, -258.), pt(117.4, -258.), 4, h, 7, upper);
    facade(s, pt(100., -258.6), pt(100., -252.), 4, h, 1, upper);
    facade(s, pt(117., -252.), pt(117., -258.6), 4, h, 1, upper);
    roof(s, [100., 180.5, -258., -244.], h);
    roof(s, [102., 177.5, -293., -276.], h);
    roof(s, [100., 117., -276., -258.], h);
    roof(s, [100., 102., -286., -276.], h);
    roof(s, [163., 180.5, -269., -258.], h);
    roof(s, [158., 177.5, -276., -269.], h);
    coping(s, [117., 163., -276., -258.], h);
    s.cube(140.25, h + 0.56, -244.13, 80.5, 0.48, 0.26, WHITE);
    s.cube(139.75, h + 0.56, -292.87, 75.5, 0.48, 0.26, WHITE);
    for (x, n) in [(111., 5), (123., 6), (142., 6), (155., 6), (167., 5)] {
        racks(s, x, -287., h, n);
    }
    for (x, n) in [(111., 4), (124., 6), (137., 6), (155., 6), (163., 3)] {
        racks(s, x, -249.2, h, n);
    }
    utility_room(s, 105.5, -268., h);
    utility_room(s, 172.5, -264., h);
    main_hall::skylight(s, 170., -278., h, 10., 7.);
    s.floor(140., -266., 94., 66., 0.016, STONE);
    s.floor(138., -267., 28., 9., 0.033, BASE);
    s.floor(138., -267., 27.3, 8.3, 0.042, GRASS);
    s.floor(113., -255.25, 40., 5., 0.029, 0xcac1ac);
    entry_walk(s, 147.2, -244., 6.4);
    entry_walk(s, 111.2, -244., 8.);
    plaza::border(s, 117.9, 143.7, -241.8);
    plaza::border(s, 150.8, 163.2, -241.8);
    plaza::border(s, 167.2, 176.7, -241.8);
    for (i, x) in [103., 117., 126., 137., 157., 168., 179.]
        .into_iter()
        .enumerate()
    {
        street_tree(s, x, -229., i);
    }
}

// The shorter four-storey section is set back behind a deep portico.
// Two narrow open shafts, rather than a pair of large lawns, break the roof.
pub fn west_building(s: &mut Scene) {
    let low = 17.8;
    let h = 20.3;
    let z = -246.8;
    let outer = [-164., -102., -282., -246.];
    block(s, [-164., -102., -257., z], h);
    block(s, [-164., -102., -281.3, -265.5], h);
    block(s, [-164., -155., -265.5, -257.], h);
    block(s, [-110., -102., -265.5, -257.], h);
    stair_slits(s, -159.3, z, 7.6, h, 8);
    facade(s, pt(-155., z), pt(-102.4, z), 5, h, 8, Bays::Stepped(1, 4));
    facade(
        s,
        pt(-102., -256.5),
        pt(-102., -273.5),
        5,
        h,
        3,
        Bays::Gallery,
    );
    facade(
        s,
        pt(-103., -281.3),
        pt(-160., -281.3),
        5,
        h,
        8,
        Bays::Regular,
    );
    facade(
        s,
        pt(-154.6, -265.5),
        pt(-110.4, -265.5),
        5,
        h,
        7,
        Bays::Gallery,
    );
    facade(
        s,
        pt(-110.4, -257.),
        pt(-154.6, -257.),
        5,
        h,
        7,
        Bays::Regular,
    );
    roof(s, [-164., -102., -257., -246.], h);
    roof(s, [-164., -102., -282., -265.5], h);
    roof(s, [-164., -155., -265.5, -257.], h);
    roof(s, [-110., -102., -265.5, -257.], h);
    coping(s, outer, h);
    coping(s, [-155., -110., -265.5, -257.], h);
    // The dark collector field turns the corner at the east end.
    for x in [-147., -136., -125., -114.] {
        for row in 0..3 {
            let z = -249. + row as f32 * (-2.52);
            let panel = |u, v| vec3(x + u, h + 0.85 - 0.17 * v, z + v);
            s.quad(
                [
                    panel(-5.3, -1.),
                    panel(5.3, -1.),
                    panel(5.3, 1.),
                    panel(-5.3, 1.),
                ],
                c(0x334959),
                11.,
            );
            for j in -3..=3 {
                s.cube(x + j as f32 * 1.5, h + 0.61, z, 0.085, 0.55, 2.26, 0x899a9a);
            }
            s.cube(x, h + 0.91, z - 1., 10.6, 0.28, 0.09, FRAME);
        }
    }
    for i in 0..5 {
        racks(s, -106., -250. - i as f32 * 2.8, h, 3);
    }
    utility_room(s, -159., -274., h);
    for x in [-148., -129., -112.] {
        racks(s, x, -278., h, 5);
    }

    block(s, [-233.5, -194., -277.5, -255.7], low);
    block(s, [-233.5, -232., -255.7, -246.], low);
    block(s, [-194., -164., -257., -246.7], low);
    block(s, [-194., -164., -280., -265.], low);
    block(s, [-194., -191., -265., -257.], low);
    block(s, [-169., -164., -265., -257.], low);
    facade(
        s,
        pt(-231.6, -255.7),
        pt(-223., -255.7),
        4,
        low,
        2,
        Bays::Stair,
    );
    facade(
        s,
        pt(-223., -255.7),
        pt(-194.3, -255.7),
        4,
        low,
        5,
        Bays::Regular,
    );
    for j in 0..=3 {
        let x = -225. + j as f32 * 10.2;
        s.wall(x, -246.65, 0.94, 0.94);
        s.cube(x, low * 0.5, -246.65, 0.94, low, 0.94, WHITE);
        s.cube(x, 0.42, -246.65, 1.06, 0.84, 1.06, BASE);
    }
    s.cube(-213.75, low - 0.42, -246.5, 39.5, 0.84, 1., WHITE);
    s.cube(-213., low - 0.17, -250.8, 38., 0.34, 9.8, TRIM);
    // Slatted screen over the west entry, between the end wall and first column.
    for j in 0..21 {
        s.cube(
            -228.6,
            6.1 + j as f32 * 0.53,
            -254.8,
            5.4,
            0.17,
            0.52,
            0xb39771,
        );
    }
    facade(
        s,
        pt(-193.6, -246.7),
        pt(-164.4, -246.7),
        4,
        low,
        6,
        Bays::WestCourt,
    );
    facade(
        s,
        pt(-195., -277.5),
        pt(-232., -277.5),
        4,
        low,
        6,
        Bays::Gallery,
    );
    facade(
        s,
        pt(-166., -280.),
        pt(-193., -280.),
        4,
        low,
        5,
        Bays::Regular,
    );
    facade(
        s,
        pt(-233.5, -272.),
        pt(-233.5, -260.),
        4,
        low,
        2,
        Bays::Stair,
    );
    facade(
        s,
        pt(-190.6, -265.),
        pt(-169.4, -265.),
        4,
        low,
        4,
        Bays::Gallery,
    );
    facade(
        s,
        pt(-169.4, -257.),
        pt(-190.6, -257.),
        4,
        low,
        4,
        Bays::Regular,
    );
    roof(s, [-233.5, -194., -277.5, -246.], low);
    roof(s, [-194., -164., -257., -246.], low);
    roof(s, [-194., -164., -280., -265.], low);
    roof(s, [-194., -191., -265., -257.], low);
    roof(s, [-169., -164., -265., -257.], low);
    coping(s, [-233.5, -194., -277.5, -246.], low);
    coping(s, [-191., -169., -265., -257.], low);
    utility_room(s, -224., -272., low);
    s.floor(-166., -261., 152., 72., 0.016, STONE);
    entry_walk(s, -227., -255., 8.);
    entry_walk(s, -151.7, -246., 5.);
    plaza::border(s, -193.3, -164.9, -243.6);
    plaza::border(s, -148., -103., -243.6);
    for (i, x) in [
        -224., -217., -206., -194., -181., -169., -146., -137., -125., -113.,
    ]
    .into_iter()
    .enumerate()
    {
        street_tree(s, x, -229., i);
    }
}
