//! Southwest campus, fitted to the west face of panorama 56889 and the site plan.
use super::*;
pub(crate) mod field;
mod gym;
mod stands;
pub use gym::gymnasium;
pub(crate) use stands::{FENCE, fascia};

const WHITE_WALL: u32 = 0xedeae1;
const SILVER_LOUVER: u32 = 0xe6e8ea;
const CHAMPAGNE_ALT: u32 = 0xc4aa86;
const PLINTH: u32 = 0x8f8a82;
const ROOF: u32 = 0x7b756c;
const GLASS: u32 = 0x36637a;
const GLASS_DARK: u32 = 0x244860;
const GLASS_TEAL: u32 = 0x45748a;
const STONE: u32 = 0xe9deca;
const DARK_STEEL: u32 = 0x2a2f33;
const STAND_SHELL: u32 = 0xd4d2cb;

// All stadium geometry, including colliders, is authored directly in metres.
pub fn stadium_and_culture_hall(world: &mut Scene) {
    let mut s = Scene::stage();
    field::build(&mut s);
    for k in [-1., 1.] {
        stands::build(&mut s, k);
    }
    landmarks::transform(world, s, STADIUM, Vec3::ONE, landmarks::TRACK_ANGLE);
    stands::south_hall(world);
    apron(world);
}

// Service lanes, parking strips and the trees between the two venues.
fn apron(s: &mut Scene) {
    let pavement = |s: &mut Scene, a: Vec2, b: Vec2, w: f32, h: f32, n: u32| {
        let d = (b - a).normalize().perp() * w * 0.5;
        s.face(
            [xyz(a - d, h), xyz(b - d, h), xyz(b + d, h), xyz(a + d, h)],
            c(n),
        );
    };
    let spine = |t: f32| pt(-307. + 36. * t, 442. + 162. * t);
    pavement(s, spine(0.), spine(1.), 6.5, 0.029, 0x888785);
    pavement(s, spine(0.), pt(-285., 423.), 5.2, 0.024, 0x9e9c94);
    pavement(s, spine(1.), pt(-311., 643.), 6.5, 0.028, 0xa8a59e);
    pavement(s, pt(-427., 638.), pt(-308., 639.), 7., 0.013, 0xb0afa7);
    for j in 0..37 {
        // Keep painted stalls between the three stairways.
        if (13..=24).contains(&j) {
            continue;
        }
        let p = spine(0.12 + j as f32 * 0.018);
        let d = pt(0.976, -0.217);
        pavement(s, p + 3.3 * d, p + 8.8 * d, 0.118, 0.036, WHITE_WALL);
        let t = spine(0.12 + (j as f32 + 0.5) * 0.018);
        pavement(s, t + 3.3 * d, t + 8.8 * d, 2.83, 0.026, 0xb6afa0);
    }
    for j in 0..11 {
        let p = spine(0.04 + j as f32 * 0.069) + pt(12., -2.);
        s.scaled_tree(p.x, p.y, [0, 4, 1, 6][j % 4], 0.63);
    }
    for i in 0..15 {
        let a = (i as f32 - 7.) * 0.067;
        let p = pt(-374., 541.) + pt(a.sin(), a.cos()) * 115.5;
        if (p.x + 365.).abs() > 11. && (p.x + 316.).abs() > 6. && (p.x + 412.).abs() > 6. {
            s.scaled_tree(p.x, p.y, i % 7, 0.61);
        }
    }
    for z in [458., 505., 546.] {
        let p = pt(-259., z);
        s.rod(xyz(p, 0.), xyz(p, 5.8), 0.085, 0.071, 0x707576, 6);
        s.cube(p.x, 5.9, z, 1.42, 0.12, 0.31, SILVER_LOUVER);
    }
}

pub fn runner(phase: f32) -> (Vec2, f32) {
    let (p, angle) = field::lane(phase);
    (landmarks::track(p), angle + landmarks::TRACK_ANGLE)
}

pub fn map(mid: Vec2, k: f32) {
    field::map(mid, k);
    gym::map(mid, k);
}

/// 游泳馆 (`(-168., 628.)`) + 跨路双人行天桥 + 东侧钢架塔亭
pub fn natatorium(s: &mut Scene) {
    let (cx, cz) = (-168., 628.);

    // 1. Main Natatorium glazed hall + perimeter columns + intermediate concourse deck.
    s.wall(cx, cz, 96., 74.);
    s.cube(cx, 6.25, cz - 0.5, 94., 12.5, 73., GLASS_DARK);
    for x in (-214..=-122).step_by(8) {
        for z in [590.5, 665.5] {
            s.cube(x as f32, 6.4, z, 0.72, 12.8, 0.72, WHITE_WALL);
        }
    }
    for z in (598..=658).step_by(10) {
        for x in [-216.5, -119.5] {
            s.cube(x, 6.4, z as f32, 0.72, 12.8, 0.72, WHITE_WALL);
        }
    }
    // Intermediate exterior concourse deck along north (Z = 589) & east (X = -118).
    s.cube(cx, 6.85, 589.2, 98., 0.52, 4.4, WHITE_WALL);
    s.cube(-118.0, 6.85, cz, 4.2, 0.52, 76., WHITE_WALL);

    // 2. Sweeping tapered champagne-tan cantilevered roof (rising north -> south).
    let slices = 14;
    let z_start = 586.;
    let z_end = 670.;
    let dz = (z_end - z_start) / slices as f32;
    for i in 0..slices {
        let t = (i as f32 + 0.5) / slices as f32;
        let z = z_start + (i as f32 + 0.5) * dz;
        let h_top = 12.2 + t * 4.6;
        let camber = 0.65 * (1. - (t - 0.5).powi(2) * 3.0).max(0.);
        s.cube(cx, h_top + camber, z, 106., 0.85, dz + 0.12, WHITE_WALL);
        s.floor(
            cx,
            z,
            103.5,
            dz + 0.08,
            h_top + camber + 0.44,
            CHAMPAGNE_ALT,
        );
    }

    // 3. Two elevated white pedestrian skybridges spanning over Z = 564 road (clear Y = 0..6.49m).
    for bx in gym::BRIDGES {
        for i in 0..2 {
            s.cube(
                bx,
                6.51 + i as f32 * 0.13,
                563.24 + 0.48 * i as f32,
                4.6,
                0.56,
                0.48,
                WHITE_WALL,
            );
        }
        s.cube(bx, 6.77, 576.48, 4.6, 0.56, 25.04, WHITE_WALL);
        s.cube(bx, 10.1, 575.5, 4.8, 0.32, 27., WHITE_WALL);
        for side in [-1., 1.] {
            let x = bx + side * 2.18;
            if side > 0. {
                for (z, d) in [(567.5, 9.), (581.5, 15.)] {
                    s.cube(x, 7.6, z, 0.12, 1.12, d, GLASS_TEAL);
                    s.cube(x, 8.21, z, 0.16, 0.12, d, SILVER_LOUVER);
                }
            } else {
                s.cube(x, 7.6, 576., 0.12, 1.12, 26., GLASS_TEAL);
                s.cube(x, 8.21, 576., 0.16, 0.12, 26., SILVER_LOUVER);
            }
            for i in 0..=5 {
                s.cube(x, 8.52, 563. + i as f32 * 5., 0.16, 3., 0.18, WHITE_WALL);
            }
            for bz in [558., 574.5] {
                s.wall(bx + side * 2.1, bz, 0.65, 0.65);
                let h = if bz < 563. { 6.15 } else { 6.68 };
                s.cube(bx + side * 2.1, h * 0.5, bz, 0.55, h, 0.55, WHITE_WALL);
            }
        }
        s.cube(bx + 3.08, 6.77, 573., 2.34, 0.56, 2., WHITE_WALL);
        for dx in [2.35, 4.2] {
            let top = vec3(bx + dx, 8.03, 574.);
            let toe = vec3(bx + dx, 1.12, 586.85);
            s.rod(top, toe, 0.052, 0.052, 0x5c727b, 5);
            for j in 0..=10 {
                let p = top.lerp(toe, j as f32 / 10.);
                s.cube(p.x, p.y - 0.55, p.z, 0.062, 1.1, 0.062, 0x5c727b);
            }
        }
        // Exterior descending stair flight from Z = 574..587 alongside bridge.
        for step in 0..39 {
            let sz = 574. + (step as f32 + 0.5) * 0.33;
            let sy = 7.05 * (1. - step as f32 / 39.);
            s.cube(bx + 3.27, sy * 0.5, sz, 1.94, sy, 0.33, STONE);
        }
    }

    // 4. East-side utility pavilion & bold black steel open lattice landmark tower (-100., 540.).
    let (tx, tz) = (-100., 540.);
    s.wall(tx, tz, 18., 12.);
    s.cube(tx, 2.6, tz, 18., 5.2, 12., WHITE_WALL);
    s.cube(tx, 2.4, tz, 18.1, 2.8, 8.2, GLASS_DARK);
    s.cube(tx, 5.35, tz, 18.6, 0.42, 12.6, WHITE_WALL);
    s.floor(tx, tz, 17.6, 11.6, 5.57, ROOF);

    let (tw, td) = (2.1, 2.1);
    for kx in [-1., 1.] {
        for kz in [-1., 1.] {
            s.cube(
                tx + kx * tw,
                11.8,
                tz + kz * td,
                0.34,
                13.2,
                0.34,
                DARK_STEEL,
            );
        }
    }
    for y in [8.5, 11.8, 15.1, 18.3] {
        for kz in [-1., 1.] {
            s.cube(tx, y, tz + kz * td, tw * 2. + 0.3, 0.3, 0.3, DARK_STEEL);
        }
        for kx in [-1., 1.] {
            s.cube(tx + kx * tw, y, tz, 0.3, 0.3, td * 2. + 0.3, DARK_STEEL);
        }
    }
    for level in 0..3 {
        let y0 = 5.6 + level as f32 * 4.2;
        let y1 = y0 + 4.2;
        for kz in [-1., 1.] {
            let z = tz + kz * td;
            s.rod(
                vec3(tx - tw, y0, z),
                vec3(tx + tw, y1, z),
                0.1,
                0.1,
                DARK_STEEL,
                4,
            );
            s.rod(
                vec3(tx + tw, y0, z),
                vec3(tx - tw, y1, z),
                0.1,
                0.1,
                DARK_STEEL,
                4,
            );
        }
        for kx in [-1., 1.] {
            let x = tx + kx * tw;
            s.rod(
                vec3(x, y0, tz - td),
                vec3(x, y1, tz + td),
                0.1,
                0.1,
                DARK_STEEL,
                4,
            );
            s.rod(
                vec3(x, y0, tz + td),
                vec3(x, y1, tz - td),
                0.1,
                0.1,
                DARK_STEEL,
                4,
            );
        }
    }
}
