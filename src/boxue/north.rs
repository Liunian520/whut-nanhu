//! Jianhu 56888/l resolves the stepped east end and the recessed middle
//! of the lake elevation. The upper south openings come from 56889/b.
use super::*;

const BACK: f32 = -344.5;
const MID: f32 = (BACK + NORTH_FRONT) * 0.5;
const H: f32 = 22.45;
const SPAN: f32 = 32.8;
const BAND: u32 = 0xe3dac7;
const STAIR: u32 = 0x304752;

// Twin blank returns flank a stack of landings, well behind the end plane.
fn end(s: &mut Scene, k: f32) {
    let x = k * SPAN;
    for side in [-1., 1.] {
        let z = MID + side * 5.94;
        let width = if side < 0. { 8.42 } else { 8.38 };
        block(
            s,
            [
                x.min(k * 29.3),
                x.max(k * 29.3),
                z - width * 0.5,
                z + width * 0.5,
            ],
            H,
        );

        s.cube(
            x - k * 0.095,
            H * 0.5,
            z - side * (width * 0.5 - 0.16),
            0.31,
            H,
            0.31,
            TRIM,
        );
    }
    s.cube(k * 29.85, H * 0.5, MID, 1.0, H, 3.63, STAIR);
    for j in 0..5 {
        let y = j as f32 * H / 5.;
        let point = |z, dy| vec3(k * 30.4, y + dy, MID + z);
        glass(
            s,
            [
                point(-1.84, 0.),
                point(1.84, 0.),
                point(1.84, 4.48),
                point(-1.84, 4.48),
            ],
            STAIR,
            3.,
        );
        s.cube(x - k * 1.8, y + 0.19, MID, 3.21, 0.38, 3.68, TRIM);
        s.cube(x - k * 0.62, y + 0.68, MID, 0.17, 0.85, 3.67, BAND);
        for h in [1.12, 1.28] {
            s.cube(x - k * 0.62, y + h, MID, 0.086, 0.057, 3.69, FRAME);
        }
        for z in [-1.5, 0., 1.5] {
            s.cube(x - k * 0.62, y + 1.17, MID + z, 0.047, 0.26, 0.057, FRAME);
        }
    }
    // The two small lift overruns sit at diagonally opposite corners.
    let z = MID + k * 4.77;
    s.cube(k * 26.55, H + 1.89, z, 5.85, 3.22, 5.38, TRIM);
    s.cube(k * 26.55, H + 3.59, z, 6.18, 0.25, 5.69, WHITE);
    for i in 0..6 {
        s.cube(
            k * 26.55,
            H + 1.56 + i as f32 * 0.16,
            z - k * 2.72,
            3.94,
            0.093,
            0.095,
            FRAME,
        );
    }
}

// The north side reads as long pale spandrels below two rows of deep bays.
// Stop them at the central shadow joint. South galleries have open fronts
// with a recessed line of doors, slab edges and handrails.
fn galleries(s: &mut Scene, k: f32, side: f32) {
    let face = MID + side * 8.18;
    let outer = MID + side * 10.17;
    let pitch = 8.12;
    let lake = side < 0.;
    for bay in 0..3 {
        let x = k * (4.87 + pitch * (bay as f32 + 0.5));
        for floor in 0..5 {
            let rise = H / 5.;
            let y = rise * floor as f32;
            let v = |u, h| vec3(x + u, y + h, face + side * 0.04);
            glass(
                s,
                [v(-4.06, 0.), v(4.06, 0.), v(4.06, rise), v(-4.06, rise)],
                if lake { GLASS } else { TEAL },
                5.,
            );
            let sill = if lake && floor < 3 { 1.81 } else { 0.91 };
            let depth = if floor == 0 { 0.18 } else { sill };
            let rail = outer - side * 0.34;
            s.cube(
                x,
                y + rise - 0.21,
                face + side * 0.91,
                pitch,
                0.42,
                2.02,
                WHITE,
            );
            s.cube(
                x,
                y + depth * 0.5,
                rail,
                pitch,
                depth,
                0.21,
                if floor == 0 { BASE } else { BAND },
            );
            s.cube(x, y + depth, rail, pitch, 0.08, 0.33, WHITE);
            if floor > 0 {
                for h in [0.12, 0.28] {
                    s.cube(x, y + depth + h, rail, pitch, 0.052, 0.077, FRAME);
                }
                for j in -2..=2 {
                    s.cube(
                        x + j as f32 * 1.52,
                        y + depth + 0.15,
                        rail,
                        0.054,
                        0.30,
                        0.058,
                        FRAME,
                    );
                }
            }
            if lake {
                let z = rail - side * 0.23;
                let panel = |u, h| vec3(x + u, y + h, z);
                glass(
                    s,
                    [
                        panel(-4.06, depth),
                        panel(4.06, depth),
                        panel(4.06, rise - 0.20),
                        panel(-4.06, rise - 0.20),
                    ],
                    if floor >= 3 { 0x205156 } else { 0x3d5b5c },
                    6.,
                );
                for u in [-2.03, 0., 2.03] {
                    s.cube(
                        x + u,
                        y + (depth + rise) * 0.5,
                        z - 0.07,
                        if floor < 3 { 0.17 } else { 0.085 },
                        rise - depth,
                        0.16,
                        TRIM,
                    );
                }
            } else {
                s.cube(
                    x + k * 1.23,
                    y + rise * 0.5,
                    face + side * 0.17,
                    0.56,
                    rise,
                    0.42,
                    WHITE,
                );
                s.cube(
                    x - k * 2.62,
                    y + 1.38,
                    face + side * 0.12,
                    0.11,
                    2.76,
                    0.21,
                    FRAME,
                );
            }
        }
    }
    for i in 0..=3 {
        let x = k * (4.87 + pitch * i as f32);
        let start = if lake && i > 0 && i < 3 {
            3. * H / 5.
        } else {
            0.
        };
        s.cube(
            x,
            (H + start) * 0.5,
            outer - side * 0.89,
            0.63,
            H - start,
            2.01,
            WHITE,
        );
        if start > 0. {
            s.cube(x, start * 0.5, face + side * 0.63, 0.48, start, 1.45, WHITE);
        }
        if i == 0 || i == 3 {
            s.wall(x, outer - side * 0.89, 0.63, 2.01);
        }
    }
}

fn entrance(s: &mut Scene, side: f32) {
    let face = MID + side * 6.55;
    let trim = MID + side * 10.23;
    for k in [-1., 1.] {
        let x = 4.51 * k;
        s.wall(x, MID + side * 8.21, 0.78, 4.16);
        s.cube(x, H * 0.5, MID + side * 8.21, 0.78, H, 4.16, WHITE);
        s.cube(3.89 * k, 13.58, trim - side * 0.26, 0.44, 17.62, 0.63, BAND);
    }
    for n in 0..5 {
        let y = H * n as f32 / 5.;
        let z = if n == 0 {
            face + side * 0.06
        } else {
            trim - side * 1.69
        };
        let pane = |x, h| vec3(x, y + h, z);
        glass(
            s,
            [
                pane(-4.3, 0.),
                pane(4.3, 0.),
                pane(4.3, 4.49),
                pane(-4.3, 4.49),
            ],
            STAIR,
            6.,
        );
        for i in -2..=2 {
            s.cube(
                i as f32 * 1.36,
                y + 2.21,
                z + side * 0.075,
                0.081,
                4.42,
                0.17,
                FRAME,
            );
        }
        if n == 0 {
            s.cube(0., 2.93, z + side * 0.09, 8.42, 0.17, 0.23, FRAME);
            for k in [-1., 1.] {
                for x in [1.22, 1.5] {
                    s.cube(x * k, 1.36, z + side * 0.19, 0.045, 1., 0.08, TRIM);
                }
            }
        } else {
            s.cube(0., y + 0.28, z + side * 0.17, 8.4, 0.58, 0.37, FRAME);
        }
    }
    // A deep recessed entry on the bridge axis. The return walls support
    // the overhang and give the glass real depth in oblique views.
    s.cube(0., 4.59, trim + side * 0.26, 10.77, 0.51, 8.14, TRIM);
    s.cube(0., 4.86, trim + side * 4.25, 10.93, 0.24, 0.31, WHITE);
    for x in [-3.5, 0., 3.5] {
        s.cube(x, 4.315, trim, 0.18, 0.043, 5.26, 0xfff4cb);
    }
    if side < 0. {
        s.yaw = PI;
        s.origin = vec3(0., 0., trim);
        s.cube(0., 3.96, 3.82, 5.82, 0.77, 0.19, 0x364d54);
        s.board("博学北楼", vec3(0., 3.96, 3.93), 5.76, 0.73, 0x364d54);
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
    }
}

fn crown(s: &mut Scene) {
    roof(s, [-SPAN, SPAN, BACK, NORTH_FRONT], H);
    coping(s, [-SPAN, SPAN, BACK, NORTH_FRONT], H);
    s.floor(0., MID, 64.9, 19.9, H + 0.351, 0x574f50);
    for side in [-1., 1.] {
        let z = MID + side * 9.87;
        let top = if side < 0. { 26.07 } else { 26.76 };
        let h = top - H;
        s.cube(0., top - 0.34, z, 65.68, 0.68, 0.82, WHITE);
        s.cube(0., H + h * 0.5, z, 8.38, h, 0.78, WHITE);
        for k in [-1., 1.] {
            for i in 0..=3 {
                let x = k * (4.19 + i as f32 * 8.96);
                s.cube(x, H + h * 0.5, z, 0.57, h, 0.71, WHITE);
            }
            s.cube(
                k * 31.94,
                H + h * 0.5,
                z - side * 0.51,
                1.61,
                h,
                1.79,
                WHITE,
            );
        }
    }
    for k in [-1., 1.] {
        // Thin returns frame the open roof without raising the whole
        // end elevation. Each end keeps its full-height stair slot.
        for side in [-1., 1.] {
            let top = if side < 0. { 26.07 } else { 26.76 };
            s.cube(
                k * 32.19,
                H + (top - H) * 0.5,
                MID + side * 9.1,
                1.16,
                top - H,
                2.09,
                WHITE,
            );
        }
        s.cube(k * 16., H + 0.42, MID, 21., 0.13, 0.78, 0x6d6260);
    }
}

pub fn north_building(s: &mut Scene) {
    block(s, [-4.2, 4.2, MID - 6.55, MID + 6.55], H);
    for k in [-1_f32, 1.] {
        block(
            s,
            [
                (k * 4.2).min(k * 29.4),
                (k * 4.2).max(k * 29.4),
                MID - 8.18,
                MID + 8.18,
            ],
            H,
        );
        end(s, k);
        for side in [-1., 1.] {
            galleries(s, k, side);
        }
        entrance(s, k);
    }
    crown(s);
    s.floor(0., MID, 72., 26., 0.016, STONE);
    s.floor(0., BACK - 6.4, 13.9, 13.2, 0.019, STONE);
    for x in [-5.2, 5.2] {
        s.floor(x, BACK - 4., 0.17, 17., 0.034, BASE);
    }
    link(s);
}

fn link(s: &mut Scene) {
    let front = NORTH_FRONT;
    // Covered connection above the courtyard walk.
    let mid = (REAR + front) * 0.5;
    let depth = REAR - front;
    s.cube(0., 5.1, mid, 13.8, 0.68, depth, TRIM);
    s.cube(0., 5.1, REAR + 0.19, 13.9, 0.69, 0.92, WHITE);
    s.cube(0., 9., REAR + 0.19, 13.9, 0.42, 0.92, WHITE);
    s.cube(0., 9., mid, 14., 0.42, depth, WHITE);
    s.floor(0., mid, 13.45, depth - 0.3, 9.23, 0xa19989);
    let door = |x, y| vec3(x, y, REAR + 0.19);
    glass(
        s,
        [
            door(-6.2, 5.34),
            door(6.2, 5.34),
            door(6.2, 8.92),
            door(-6.2, 8.92),
        ],
        GLASS,
        8.,
    );
    for i in -4..=4 {
        s.cube(i as f32 * 1.53, 7.1, REAR + 0.23, 0.25, 3.52, 0.24, WHITE);
    }
    for k in [-1., 1.] {
        let x = k * 6.46;
        // The bridge lands inside the two portal jambs, clear of the street.
        s.cube(x, 4.5, REAR + 0.12, 0.82, 9., 0.94, TRIM);
        s.wall(x, REAR + 0.12, 0.82, 0.94);
        s.cube(x, 9.02, REAR + 0.16, 0.46, 0.6, 1.26, WHITE);
        let v = |y, z| vec3(x, y, z);
        glass(
            s,
            [v(5.35, front), v(5.35, REAR), v(8.86, REAR), v(8.86, front)],
            TEAL,
            12.,
        );
        s.collider(vec3(x, 7.1, mid), vec3(0.12, 3.6, depth));
        for j in 0..=6 {
            s.cube(
                x,
                7.,
                front + j as f32 * depth / 6.,
                0.32,
                3.66,
                0.26,
                WHITE,
            );
        }
        s.cube(x, 6.14, mid, 0.33, 0.64, depth, WHITE);
        s.cube(x, 9.42, mid, 0.37, 0.45, depth, WHITE);
    }
    s.floor(0., mid, 15., depth + 0.4, 0.016, STONE);
}
