//! The two high linear roofs turn the corners. Lower service decks separate
//! them on each side of the library, above the copper screens.
use super::*;

fn louvres(s: &mut Scene, x: f32, z: f32, w: f32, d: f32) {
    s.floor(x, z, w, d, HEIGHT + 0.015, 0xa39480);
    let count = (w / 0.54).round() as i32;
    for i in 0..count {
        let u = x + w * ((i as f32 + 0.5) / count as f32 - 0.5);
        s.cube(u, HEIGHT + 0.055, z, 0.145, 0.11, d, 0xdcd3bd);
    }
    for sign in [-1., 1.] {
        s.cube(
            x,
            HEIGHT + 0.11,
            z + sign * d * 0.5,
            w + 0.3,
            0.22,
            0.32,
            IVORY,
        );
        s.cube(x + sign * w * 0.5, HEIGHT + 0.11, z, 0.26, 0.22, d, IVORY);
    }
}

fn tower(s: &mut Scene, k: f32, north: bool) {
    let x = 27. * k;
    let z = if north { -18.15 } else { 18.15 };
    let high = if north { HEIGHT - 0.34 } else { HEIGHT - 0.67 };
    s.cube(
        x,
        (high + 5.) * 0.5,
        z,
        9.2,
        high - 5.,
        9.5,
        if north { COPPER } else { WHITE_STONE },
    );
    s.floor(x, z, 9.1, 9.39, high + 0.023, 0xc4baa6);
    for side in [-1., 1.] {
        s.cube(x + side * 4.52, high + 0.16, z, 0.15, 0.35, 9.5, IVORY);
        s.cube(x, high + 0.16, z + side * 4.68, 9.2, 0.35, 0.15, IVORY);
        let u = x + side * 2.4;
        s.cube(u, high + 0.39, z - 0.6, 2.2, 0.78, 2.5, 0x989386);
        s.cube(u, high + 0.84, z - 0.6, 2.3, 0.15, 2.59, IVORY);
        s.oval(u, high + 0.93, z - 0.6, 0.83, 0.83, 0x526066);
    }
    if north {
        for row in 0..6 {
            let y = high - 2.38 - 2.48 * row as f32;
            s.cube(x - 2.7 * k, y, z + 4.8, 0.91, 1.08, 0.18, DARK);
            s.cube(x - 2.7 * k, y, z + 4.93, 0.62, 0.78, 0.12, 0x9bbdcd);
        }
    }
}

fn plant(s: &mut Scene) {
    // The four paired racks sit on the lower shelf, below the north gallery.
    s.cube(0., 45.32, -21.75, 45., 0.52, 9.5, IVORY);
    s.floor(0., -21.75, 44.6, 9., 45.6, 0x978f80);
    for j in 0..4 {
        let x = (j as f32 - 1.5) * 6.1 - 4.35;
        for dx in [-1.28, 1.28] {
            let x = x + dx;
            s.cube(x, 46.73, -20.8, 2.36, 2.26, 3.52, 0x3a5158);
            for off in [-1., 1.] {
                s.cube(x + off, 46.76, -19., 0.09, 2.25, 0.08, 0x9eaaa5);
                s.oval(x, 47.89, -20.8 + off * 0.83, 0.78, 0.75, 0x1f393f);
            }
            for dy in [45.86, 46.69, 47.52] {
                s.cube(x, dy, -19., 2.22, 0.082, 0.07, 0x8a9691);
            }
        }
    }
    for z in [-22.9, -23.41] {
        s.rod(
            vec3(-19., 46., z),
            vec3(20., 46., z),
            0.15,
            0.15,
            0xb1b4a8,
            6,
        );
    }
    for i in 0..9 {
        s.cube(
            14.5 + 0.94 * i as f32,
            46.09,
            -20.,
            0.47,
            0.98,
            1.55,
            0x95724c,
        );
    }
}

fn atrium(s: &mut Scene) {
    s.cube(0., 20.65, 0., 45., 0.9, 27., 0x58849a);
    for i in -12..=12 {
        s.cube(i as f32 * 1.875, 21.19, 0., 0.12, 0.18, 27., 0xaab6b3);
    }
    for i in -9..=9 {
        s.cube(
            0.,
            21.19,
            i as f32 * 1.5,
            45.,
            0.2,
            if i % 3 == 0 { 0.19 } else { 0.085 },
            0xaab6b3,
        );
    }
    for k in [-1., 1.] {
        s.cube(k * 27., 20.86, 0., 9., 1.32, 27., IVORY);
        s.cube(0., 20.98, k * 18., 45., 1.56, 9., IVORY);
        s.cube(0., 21.84, k * 18., 43., 0.28, 6.8, 0x4b652f);
        for j in -3..=3 {
            let x = j as f32 * 6.1;
            let z = k * (18. + 0.65 * (j % 2) as f32);
            s.rod(vec3(x, 22., z), vec3(x, 24.8, z), 0.14, 0.075, OAK, 6);
            for off in [-1., 1.] {
                s.ball(
                    vec3(x + off * 0.72, 25. + off * 0.35, z),
                    vec3(1.57, 1.63, 1.84),
                    if j % 2 == 0 { 0x71834a } else { 0x536a3e },
                );
            }
        }
        for j in 0..=6 {
            let y = 21.9 + 4.65 * j as f32;
            if j <= 5 {
                s.cube(0., y, k * 22.45, 45., 0.61, 0.89, WHITE_STONE);
            }
            s.cube(k * 31.3, y, 0., 0.73, 0.65, 27., IVORY);
        }
        // Deep fins around the inner court, stopping at the service terrace.
        for i in -14..=14 {
            s.cube(
                i as f32 * 1.53,
                33.6,
                k * 22.25,
                0.57,
                23.2,
                0.77,
                WHITE_STONE,
            );
        }
        for i in -7..=7 {
            s.cube(k * 31.3, 36., i as f32 * 1.8, 0.73, 28., 0.42, IVORY);
        }
    }
}

pub(super) fn build(s: &mut Scene) {
    atrium(s);
    plant(s);
    for k in [-1., 1.] {
        s.cube(0., 50.68, k * 29.6, 81., 7.42, 5.76, GLASS);
        s.cube(
            0.,
            HEIGHT - 0.75,
            k * 30.98,
            2. * HALF_WIDTH,
            1.5,
            10.04,
            WHITE_STONE,
        );
        for j in -4..=4 {
            louvres(s, j as f32 * 9.42, k * 31., 9.09, 8.49);
        }
        // Gallery overlooking the light well, below the top edge of the roof.
        s.cube(0., 49.6, k * 25.14, 45., 0.66, 4.25, IVORY);
        for j in -18..=18 {
            s.cube(
                j as f32 * 1.2,
                48.27,
                k * 23.2,
                0.46,
                3.06,
                0.72,
                WHITE_STONE,
            );
        }
        for j in -3..=3 {
            s.cube(
                j as f32 * 7.46,
                52.,
                k * 23.2,
                0.71,
                4.17,
                0.83,
                WHITE_STONE,
            );
        }
        s.cube(0., HEIGHT - 0.75, k * 24.25, 45., 1.5, 3.52, WHITE_STONE);
        s.cube(0., 50.82, k * 23.12, 45., 0.1, 0.11, FRAME);
        tower(s, k, true);
        tower(s, k, false);
        // Caps return further on the south side than on the north side.
        for end in [-1., 1.] {
            let start = if end > 0. { 10. } else { 15.8 };
            let len = 26. - start;
            let z = end * (26. + start) * 0.5;
            s.cube(k * 37.36, HEIGHT - 0.75, z, 11.78, 1.5, len, WHITE_STONE);
            s.cube(k * 36., 52.14, z, 9., 3.96, len, WHITE_STONE);
            // The white short faces close the roof returns over the low deck.
            s.cube(k * 37.22, 52.1, end * start, 11.44, 4.04, 0.21, WHITE_STONE);
            s.cube(k * 27., 53.14, end * 24.46, 9.2, 4.92, 3.08, IVORY);
            let n = if end > 0. { 2 } else { 1 };
            let d = len / n as f32;
            for i in 0..n {
                louvres(
                    s,
                    k * 37.13,
                    end * (start + d * (0.5 + i as f32)),
                    9.61,
                    d - 0.61,
                );
            }
        }
        // Recessed roof over the side passage, below the corner crowns.
        s.cube(k * 36.45, 50.19, -2.9, 10., 0.38, 25.8, 0x9a6552);
        for side in [-1., 1.] {
            s.cube(
                k * 36.45 + side * 4.86,
                50.61,
                -2.9,
                0.25,
                0.61,
                25.8,
                COPPER,
            );
        }
        for j in -2..=2 {
            s.cube(
                k * 36.45,
                50.41,
                -2.9 + 5. * j as f32,
                9.7,
                0.065,
                0.11,
                IVORY,
            );
        }
    }
}
