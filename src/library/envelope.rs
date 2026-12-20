//! Library envelope. Bay numbers are read left-to-right from outside each face.
use super::*;
mod roof;

const WHITE_STONE: u32 = 0xf6f3eb;
const COPPER: u32 = 0xaa6039;
const DARK: u32 = 0x603722;
const SILL: f32 = 5.1;
const PITCH: f32 = 4.9;
const BACK: f32 = 32.46;
const GRID: f32 = 1.5;
const SOUTH: [&[(usize, usize)]; 10] = [
    &[],
    &[(8, 13), (44, 50)],
    &[],
    &[(0, 10), (38, 46)],
    &[(20, 31)],
    &[(46, 57)],
    &[(34, 43)],
    &[(17, 25)],
    &[(0, 8), (32, 40)],
    &[],
];
const NORTH: [&[(usize, usize)]; 10] = [
    &[],
    &[],
    &[],
    &[(13, 25)],
    &[(40, 49)],
    &[(7, 16)],
    &[(46, 57)],
    &[(0, 13)],
    &[(34, 43)],
    &[],
];

// The slab edge disappears between some rows, leaving two-storey openings.
fn joint(south: bool, row: usize) -> &'static [(usize, usize)] {
    match (south, row) {
        (true, 2) => &[(0, 5), (53, 57)],
        (true, 3) => &[(47, 57)],
        (true, 7) => &[(0, 8)],
        (true, 8) => &[(50, 57)],
        (true, 9) => &[(13, 19)],
        (false, 1) => &[(3, 13), (46, 57)],
        (false, 4) => &[(7, 12), (27, 31)],
        (false, 6) => &[(0, 4), (29, 36)],
        (false, 7) => &[(21, 29)],
        (false, 8) => &[(46, 57)],
        (false, 9) => &[(10, 18)],
        _ => &[],
    }
}

fn grid(i: usize) -> f32 {
    match i {
        0 => -HALF_WIDTH,
        57 => HALF_WIDTH,
        _ => (i as f32 - 28.5) * GRID,
    }
}

// Each uninterrupted run has a full-depth slab and reveal on both sides.
fn bands(s: &mut Scene, k: f32, row: usize, recess: f32) {
    let omitted = joint(k > 0., row);
    let y = SILL + PITCH * row as f32;
    let mut start = None;
    for i in 0..=57 {
        let cut = i == 57
            || (grid(i) + 0.75).abs() < recess
            || omitted.iter().any(|&(a, b)| (a..b).contains(&i));
        if !cut {
            start.get_or_insert(i);
        } else if let Some(left) = start.take() {
            let (a, b) = (grid(left), grid(i));
            s.cube(
                k * (a + b) * 0.5,
                y + 0.67,
                k * (BACK + HALF_DEPTH) * 0.5,
                b - a,
                1.34,
                HALF_DEPTH - BACK,
                WHITE_STONE,
            );
        }
    }
}

// Projecting bottom-hung lights along the dark curtain-wall strips.
fn vent(s: &mut Scene, k: f32, x: f32, y: f32) {
    let top = vec3(x, y + 0.97, k * (BACK + 0.06));
    let bottom = vec3(x, y, k * (BACK + 0.59));
    for (half, offset, col) in [(0.6, 0., 0x344144), (0.515, 0.04, 0xddebed)] {
        let dx = Vec3::X * half;
        let dz = Vec3::Z * k * offset;
        let a = bottom + dz + Vec3::Y * (offset * 3.);
        let b = top + dz - Vec3::Y * (offset * 3.);
        s.quad(
            [a - dx, a + dx, b + dx, b - dx],
            c(col),
            if offset > 0. { 11. } else { 0. },
        );
    }
}

fn facade(s: &mut Scene, k: f32) {
    let south = k > 0.;
    let slots = if south { SOUTH } else { NORTH };
    for (row, openings) in slots.iter().enumerate() {
        let y = SILL + row as f32 * PITCH;
        let recess = if south && row < 3 {
            13.5
        } else if !south && row < 2 {
            22.5
        } else {
            0.
        };
        bands(s, k, row, recess);
        for j in 0..=57 {
            let x = (j as f32 - 28.5) * GRID;
            if x.abs() < recess {
                continue;
            }
            let mut distance = 8;
            for &(a, b) in *openings {
                if (a..=b).contains(&j) {
                    if j < b && (x + 0.75).abs() < 39.8 && (j + row) % 3 != 0 {
                        vent(s, k, k * (x + 0.75), y + 1.53);
                    }
                    distance = 0;
                    break;
                }
                distance = distance.min(j.abs_diff(a).min(j.abs_diff(b)));
            }
            if distance == 0 {
                continue;
            }
            // Where the sill is absent, both rows share one continuous fin.
            // A single depth avoids an exposed step at the missing joint.
            let linked = |r| joint(south, r).iter().any(|&(a, b)| (a..=b).contains(&j));
            let mut lower = row;
            let mut upper = row;
            while lower > 0 && linked(lower) {
                lower -= 1;
            }
            while upper + 1 < slots.len() && linked(upper + 1) {
                upper += 1;
            }
            for level in &slots[lower..=upper] {
                for &(a, b) in *level {
                    if !(a..=b).contains(&j) {
                        distance = distance.min(j.abs_diff(a).min(j.abs_diff(b)));
                    }
                }
            }
            // A shallow S-curve in plan, from the flush outer fins to the glass.
            let t = distance as f32 / 8.;
            let depth = 0.45 + (HALF_DEPTH - BACK - 0.45) * t * t * (3. - 2. * t);
            let width = if j == 0 || j == 57 { 1. } else { 0.84 };
            let x = k * x;
            let front = k * (BACK + depth - 0.035);
            // Leave the last slots of the perpendicular facade visible.
            let back = if j == 0 || j == 57 {
                k * (BACK + (depth - 0.76).max(0.))
            } else {
                k * BACK
            };
            let y0 = if lower < row { y } else { y + 1.34 };
            let y1 = y + PITCH;
            let edge = Vec3::X * width * 0.5;
            let a = vec3(x, y0, front);
            let b = vec3(x, y1, front);
            // Recessed return faces stay in shade, even outside the shadow map.
            for side in [-1., 1.] {
                let offset = edge * side;
                let dz = Vec3::Z * (back - front);
                s.face(
                    [a + offset + dz, a + offset, b + offset, b + offset + dz],
                    shade(0xbbb7ab, if k * side > 0. { 0.53 } else { 0.77 }),
                );
            }
            s.face([a - edge, a + edge, b + edge, b - edge], c(WHITE_STONE));
        }
    }
}

// Paired uprights, a deep double rack of beam ends and a glazed vestibule.
fn portico(s: &mut Scene, k: f32) {
    let south = k > 0.;
    let half = if south { 13.5 } else { 22.5 };
    let ceiling = if south { 19.8 } else { 14.9 };
    // Keep the short landing over the west climbing sequence.
    if south {
        s.cube(-10., 5.22, 35.55, 5.45, 0.48, 5.9, 0xa49f93);
        s.cube(-10., 5.38, 38.47, 5.55, 0.16, 0.13, IVORY);
    }
    s.cube(0., 4.93, k * 34.53, 6.44, 0.28, 3.84, 0xb4aca0);
    s.cube(
        0.,
        (ceiling + 5.) * 0.5,
        k * 32.48,
        half * 2.,
        ceiling - 5.,
        0.12,
        GLASS,
    );
    for side in [-1., 1.] {
        for axis in [4.5, 13.5, 22.5, 31.5, 40.5] {
            let tall = axis < half;
            let high = if tall {
                if south { 10.2 } else { 9.1 }
            } else {
                SILL
            };
            let z = if tall { 35.4 } else { 35. };
            for dx in [-0.7, 0.7] {
                let x = side * axis + dx;
                s.cube(x, high * 0.5, k * z, 0.83, high, 1.52, COPPER);
                s.cube(x, high * 0.5, k * (z + 0.78), 0.42, high, 0.06, 0xc38550);
                s.cube(x, 0.24, k * z, 0.96, 0.48, 1.65, GREY);
            }
            if !tall && axis > half {
                let x = side * (axis - 4.5);
                s.cube(x, 1.78, k * 33., 8.78, 0.87, 0.53, COPPER);
                for j in -2..=2 {
                    vent(s, k, x + j as f32 * 1.5, 2.43);
                }
            }
        }
        for j in 0..=5 {
            let x = side * (0.75 + j as f32 * 1.5);
            s.cube(x, 7.68, k * 32.65, 0.09, 4.44, 0.16, FRAME);
        }
    }
    for j in -8..=8 {
        let x = j as f32 * 1.5;
        let bottom = if south { 9.5 } else { 8.4 };
        let front = if south { 36.3 } else { 35.5 };
        s.cube(
            x,
            (ceiling + bottom) * 0.5,
            k * (front + 32.5) * 0.5,
            0.66,
            ceiling - bottom,
            front - 32.5,
            0x80432c,
        );
        s.cube(
            x,
            (ceiling + bottom) * 0.5,
            k * (front + 0.025),
            0.54,
            ceiling - bottom,
            0.055,
            COPPER,
        );
        for level in 0..if south { 2 } else { 1 } {
            let y = bottom + 0.81 + level as f32 * 4.9;
            s.cube(x, y, k * (front - 0.6), 0.81, 1.07, 5.24, DARK);
            s.cube(x, y + 0.46, k * (front + 0.25), 0.88, 0.16, 3.68, 0xd89b60);
            s.cube(x, y, k * (front + 2.05), 0.7, 0.91, 0.07, 0xbc7d4a);
            s.cube(x, y, k * (front + 2.10), 0.44, 0.65, 0.04, DARK);
            s.cube(x, y, k * (front + 2.13), 0.18, 0.32, 0.03, BRASS);
        }
    }
}

fn flank(s: &mut Scene, k: f32) {
    for end in [-1., 1.] {
        // The white end bays wrap around the corner. The exposed glass
        // at the ends of two south slots continues onto the side wall.
        for row in 0..10 {
            let y = SILL + row as f32 * PITCH;
            let is_right = k == end;
            let (lo, hi) = match (end > 0., is_right, row) {
                (true, true, 5) | (true, false, 3) => (9, 13),
                (true, false, 8) | (false, false, 7) => (10, 13),
                (false, true, 6) => (9, 13),
                (_, _, 2) => (0, 5),
                _ => (14, 14),
            };
            for i in 0..=13 {
                let z = end * (14.65 + i as f32 * 1.6);
                if !(lo..=hi).contains(&i) {
                    s.cube(
                        k * 41.805,
                        y + PITCH * 0.5,
                        z,
                        2.69,
                        PITCH,
                        0.78,
                        WHITE_STONE,
                    );
                }
            }
            let (a, b) = match row {
                1 | 4 => (14.3, 30.25),
                3 | 8 => (19.6, 36.),
                7 => (14.3, 26.),
                _ => (14.3, 36.),
            };
            s.cube(
                k * 41.83,
                y + 0.67,
                end * (a + b) * 0.5,
                2.74,
                1.34,
                b - a,
                WHITE_STONE,
            );
        }
    }
    for z in [-31.5, -22.5, -13.5, -4.5, 4.5, 13.5, 22.5, 31.5] {
        s.cube(k * 40.5, 2.55, z, 1.22, 5.1, 1.32, COPPER);
        s.cube(k * 40.5, 0.21, z, 1.4, 0.42, 1.51, GREY);
    }
    // Screen modules follow the ten-by-thirteen frame in the side photo.
    let (bottom, top) = (10.3, 50.15);
    for j in -4..=4 {
        s.cube(k * 41.15, 30.2, j as f32 * 3., 1.42, 0.29, 0.28, DARK);
    }
    s.cube(
        k * 41.81,
        (top + bottom) * 0.5,
        0.,
        0.28,
        top - bottom,
        27.5,
        0xb46f45,
    );
    for j in -5..=5 {
        s.cube(
            k * 42.03,
            (top + bottom) * 0.5,
            j as f32 * 2.75,
            0.23,
            top - bottom,
            0.105,
            DARK,
        );
    }
    for j in 0..=13 {
        let y = bottom + (top - bottom) * j as f32 / 13.;
        s.cube(k * 42.03, y, 0., 0.24, 0.11, 27.58, DARK);
    }
    for z in [-13.9, 13.9] {
        s.cube(k * 41.68, 30.2, z, 1.98, 40.35, 0.24, COPPER);
    }
}

pub(super) fn build(s: &mut Scene) {
    // Four separate wings keep the light well open to the glazing below.
    s.cube(0., 12.6, 0., 81., 15.2, 64.8, GLASS);
    for k in [-1., 1.] {
        s.cube(0., 26., k * 27.48, 81., 42., 10., GLASS);
        s.cube(k * 36., 27.6, 0., 9., 45.2, 45., GLASS);
        facade(s, k);
        flank(s, k);
        portico(s, k);
    }
    roof::build(s);
}
