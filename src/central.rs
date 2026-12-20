//! 1:1 architectural models for School of Management (管理学院) and the
//! East-of-Library 4-bar academic complex (图书馆东侧教学楼群),
//! calibrated against the 720yun aerial panoramas (56889_南湖 & 56888_鉴湖).
use super::*;

const WHITE_WALL: u32 = 0xedeae1;
const CREAM_OCHRE: u32 = 0xe3d1a8;
const SANDSTONE: u32 = 0xd9c3aa;
const PLINTH: u32 = 0x8f8a82;
const ROOF: u32 = 0x7b756c;
const GLASS: u32 = 0x36637a;
const GLASS_DARK: u32 = 0x244860;
const GLASS_TEAL: u32 = 0x45748a;
const STONE: u32 = 0xe9deca;
const STONE_DARK: u32 = 0x9c978e;
const GRASS: u32 = 0x94c876;
const HEDGE: u32 = 0x4b652f;

/// Wing masonry shell whose `s.wall` covers `(w, d)` while recessing specified
/// faces by `inset = [west (-X), east (+X), north (-Z), south (+Z)]`.
fn wing_shell_inset(
    s: &mut Scene,
    center: Vec2,
    size: Vec2,
    h: f32,
    wall_col: u32,
    inset: [f32; 4],
) {
    let (cx, cz) = (center.x, center.y);
    let (w, d) = (size.x, size.y);
    s.wall(cx, cz, w, d);

    let x0 = cx - w * 0.5 + inset[0];
    let x1 = cx + w * 0.5 - inset[1];
    let z0 = cz - d * 0.5 + inset[2];
    let z1 = cz + d * 0.5 - inset[3];
    let mc_x = (x0 + x1) * 0.5;
    let mc_z = (z0 + z1) * 0.5;
    let mw = (x1 - x0).max(1.);
    let md = (z1 - z0).max(1.);

    s.cube(mc_x, h * 0.5, mc_z, mw, h, md, wall_col);
    s.cube(mc_x, 0.42, mc_z, mw + 0.12, 0.84, md + 0.12, PLINTH);
    s.cube(cx, h + 0.38, cz, w + 0.36, 0.76, d + 0.36, WHITE_WALL);
    s.floor(cx, cz, (w - 0.7).max(1.), (d - 0.7).max(1.), h + 0.77, ROOF);
}

/// 5-story architectural facade along `Z = z_face` (`normal_z = +1` south, `-1` north)
/// assuming the wing's masonry core stops `0.75m` behind `z_face`.
#[allow(clippy::too_many_arguments)]
fn wing_facade_z(
    s: &mut Scene,
    x0: f32,
    x1: f32,
    z_face: f32,
    normal_z: f32,
    levels: i32,
    floor_h: f32,
    bays: i32,
    progressive_slits: bool,
    glass_col: u32,
) {
    let w = x1 - x0;
    let cx = (x0 + x1) * 0.5;
    let h = levels as f32 * floor_h;
    let bay_w = w / bays as f32;

    s.cube(
        cx,
        h * 0.5,
        z_face - normal_z * 0.58,
        w - 0.2,
        h - 0.25,
        0.24,
        glass_col,
    );
    s.cube(cx, 0.35, z_face - normal_z * 0.34, w, 0.7, 0.74, PLINTH);

    for f in 1..=levels {
        let y = if f == levels {
            h - 0.25
        } else {
            f as f32 * floor_h
        };
        let apron = if f == levels { 0.52 } else { 0.72 };
        let depth = if f == 3 || f == levels { 0.94 } else { 0.82 };
        s.cube(
            cx,
            y,
            z_face - normal_z * (0.30 + (0.88 - depth) * 0.2),
            w,
            apron,
            depth,
            WHITE_WALL,
        );
    }
    for b in 0..=bays {
        let px = x0 + b as f32 * bay_w;
        s.cube(
            px,
            h * 0.5,
            z_face - normal_z * 0.28,
            0.62,
            h,
            0.88,
            WHITE_WALL,
        );
        if b < bays {
            let bcx = px + bay_w * 0.5;
            if progressive_slits {
                // 1F dense vertical slits, 2F-3F paired vertical mullions, 4F-5F open ribbon bays.
                for k in 1..=2 {
                    let mx = px + bay_w * k as f32 / 3.;
                    s.cube(
                        mx,
                        floor_h * 0.5,
                        z_face - normal_z * 0.35,
                        0.32,
                        floor_h - 0.2,
                        0.62,
                        WHITE_WALL,
                    );
                }
                for f in 1..=2 {
                    s.cube(
                        bcx,
                        (f as f32 + 0.5) * floor_h,
                        z_face - normal_z * 0.35,
                        0.34,
                        floor_h - 0.45,
                        0.6,
                        WHITE_WALL,
                    );
                }
                for f in 3..levels {
                    s.cube(
                        bcx,
                        (f as f32 + 0.5) * floor_h,
                        z_face - normal_z * 0.44,
                        0.16,
                        floor_h - 0.5,
                        0.22,
                        0x3b4449,
                    );
                }
            } else {
                s.cube(
                    bcx,
                    h * 0.5,
                    z_face - normal_z * 0.35,
                    0.32,
                    h - 0.35,
                    0.6,
                    WHITE_WALL,
                );
            }
        }
    }
}

/// Full-height crisp white portal frame projecting along X at `x` spanning `z_span = (z0, z1)`.
fn end_portal_frame(
    s: &mut Scene,
    x: f32,
    z_span: Vec2,
    h: f32,
    thickness: f32,
    levels: i32,
    floor_h: f32,
) {
    let (z0, z1) = (z_span.x, z_span.y);
    let d = z1 - z0;
    let cz = (z0 + z1) * 0.5;
    s.wall(x, cz, thickness, d);
    s.cube(x, h * 0.5, z1 - 0.9, thickness, h, 1.8, WHITE_WALL);
    s.cube(x, h * 0.5, z0 + 0.9, thickness, h, 1.8, WHITE_WALL);
    s.cube(x, h + 0.38, cz, thickness + 0.2, 0.76, d + 0.2, WHITE_WALL);
    s.cube(x, 0.42, cz, thickness + 0.14, 0.84, d + 0.14, PLINTH);
    for f in 1..levels {
        s.cube(
            x,
            f as f32 * floor_h,
            cz,
            thickness * 0.85,
            0.48,
            d - 1.6,
            WHITE_WALL,
        );
    }
}

/// Helper: solid 3D clipped hedge segment.
fn hedge_box(s: &mut Scene, cx: f32, cz: f32, w: f32, d: f32, h: f32) {
    s.floor(cx, cz, w, d, h, HEDGE);
    let ax = vec3(w * 0.5, 0., 0.);
    let az = vec3(0., 0., d * 0.5);
    let up = vec3(0., h, 0.);
    for k in [-1., 1.] {
        let pz = vec3(cx, 0., cz + k * d * 0.5);
        s.quad(
            [pz - ax, pz + ax, pz + ax + up, pz - ax + up],
            shade(HEDGE, if k > 0. { 1. } else { 0.84 }),
            13.,
        );
        let px = vec3(cx + k * w * 0.5, 0., cz);
        s.quad(
            [px - az, px + az, px + az + up, px - az + up],
            shade(HEDGE, if k > 0. { 0.92 } else { 0.8 }),
            13.,
        );
    }
}

/// 管理学院 (School of Management, West of Nanhu Library):
/// Symmetrical 5-story U-courtyard complex with far-east & far-west white portal frames,
/// central recessed curved glass atrium + 6th-story punch-window crown, cantilevered
/// 2-story pilotis entrance pavilion, and warm sandstone east stair tower.
pub fn management_school(s: &mut Scene) {
    let h = 19.5;
    let fh = 3.9;

    // 1. Two symmetrical 5-story south wings flanking the recessed central atrium.
    wing_shell_inset(
        s,
        pt(-205.75, 45.),
        pt(39.5, 14.),
        h,
        WHITE_WALL,
        [0., 0., 0., 0.75],
    );
    wing_shell_inset(
        s,
        pt(-138.25, 45.),
        pt(39.5, 14.),
        h,
        WHITE_WALL,
        [0., 0., 0., 0.75],
    );
    wing_facade_z(s, -225.5, -186.0, 52.0, 1., 5, fh, 7, true, GLASS_TEAL);
    wing_facade_z(s, -158.0, -118.5, 52.0, 1., 5, fh, 7, true, GLASS_TEAL);

    // Bold far-west & far-east full-height projecting portal frames (Z = 50.0..56.2).
    end_portal_frame(s, -226.2, pt(50.0, 56.2), h, 1.5, 5, fh);
    end_portal_frame(s, -117.8, pt(50.0, 56.2), h, 1.5, 5, fh);
    for (x, z0) in [(-225.5, 52.0), (-118.5, 52.0)] {
        let dir_x = if x < -170. { 1. } else { -1. };
        s.cube(
            x + dir_x * 1.4,
            h + 0.38,
            z0 + 2.1,
            4.2,
            0.76,
            4.2,
            WHITE_WALL,
        );
    }

    // 2. North rear wing + side connectors + central courtyard.
    wing_shell_inset(
        s,
        pt(-172.0, 16.0),
        pt(107., 12.),
        h,
        WHITE_WALL,
        [0., 0., 0.75, 0.],
    );
    wing_facade_z(s, -224.0, -120.0, 10.0, -1., 5, fh, 12, false, GLASS);
    wing_shell_inset(
        s,
        pt(-219.5, 30.),
        pt(12., 16.),
        h,
        WHITE_WALL,
        [0.75, 0., 0., 0.],
    );
    wing_shell_inset(s, pt(-172.0, 34.), pt(20., 24.), h, WHITE_WALL, [0.; 4]);
    // Recessed windows on West side face (X = -225.5) and interior U-courtyard faces.
    s.cube(-225.3, h * 0.5, 30., 0.3, h - 0.5, 13.5, GLASS);
    for f in 1..5 {
        s.cube(-225.18, f as f32 * fh, 30., 0.7, 0.44, 15.8, WHITE_WALL);
    }
    for cx in [-197.5, -146.5] {
        // Interior courtyard facades (north wall Z=22, south wall Z=38, inner cheek walls).
        s.cube(cx, h * 0.5, 22.08, 29., h - 0.8, 0.22, GLASS);
        s.cube(cx, h * 0.5, 37.92, 29., h - 0.8, 0.22, GLASS);
        for f in 1..5 {
            s.cube(cx, f as f32 * fh, 22.14, 30., 0.4, 0.36, WHITE_WALL);
            s.cube(cx, f as f32 * fh, 37.86, 30., 0.4, 0.36, WHITE_WALL);
        }
    }
    // Interior east side of management courtyard (facing -X along X = -123) + central connector sides.
    for x in [-213.42, -182.08, -161.92, -123.08] {
        s.cube(x, h * 0.5, 30., 0.18, h - 0.8, 15., GLASS);
        for f in 1..5 {
            s.cube(x, f as f32 * fh, 30., 0.34, 0.4, 15.6, WHITE_WALL);
        }
    }
    // Circular/octagonal glazed roof lightwell over the central wing.
    s.oval(-172.0, h + 0.85, 34., 6.2, 6.2, WHITE_WALL);
    s.oval(-172.0, h + 1.05, 34., 5.2, 5.2, GLASS_TEAL);

    // 3. Central recessed curved glass atrium + 6-story crown with 5 punch windows (X = -186..-158).
    s.wall(-172.0, 44.0, 28.0, 8.0);
    s.cube(-172.0, 11.4, 42.8, 28., 22.8, 5.6, WHITE_WALL);
    for k in [-1., 1.] {
        s.cube(-172. + k * 13.0, 11.5, 47.4, 2.0, 23.0, 4.2, WHITE_WALL);
        s.cube(-172. + k * 11.1, 11.5, 47.8, 1.4, 23.0, 2.4, GLASS_TEAL);
    }
    s.cube(-172.0, 21.3, 47.6, 26., 3.4, 3.8, WHITE_WALL);
    s.cube(-172.0, 23.15, 47.6, 28.4, 0.55, 4.2, WHITE_WALL);
    s.floor(-172.0, 47.6, 27.2, 3.4, 23.43, ROOF);
    for i in -2..=2 {
        s.cube(
            -172.0 + i as f32 * 4.1,
            21.3,
            49.54,
            2.1,
            1.8,
            0.16,
            GLASS_DARK,
        );
    }
    // Recessed cylindrical faceted glass atrium bay curving outward to Z = 49.5.
    s.cube(-172.0, 9.8, 45.8, 21.5, 19.6, 0.4, GLASS_DARK);
    for seg in -2..=2 {
        let a = seg as f32 * 0.28;
        let ax = -172.0 + a.sin() * 9.8;
        let az = 45.5 + a.cos() * 3.8;
        s.origin = vec3(ax, 0., az);
        s.yaw = a;
        s.cube(0., 9.8, 0., 3.4, 19.2, 0.55, GLASS_TEAL);
        for f in 1..=4 {
            s.cube(0., f as f32 * fh, 0.26, 3.48, 0.34, 0.26, WHITE_WALL);
        }
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;

    // 4. Projecting 2-story cantilevered entrance pavilion (Z = 48.0..60.0).
    s.wall(-172.0, 52.0, 22., 6.5);
    s.cube(-172.0, 2.1, 52.0, 21.6, 4.2, 6.2, GLASS_DARK);
    for px in [-180.5, -177.5, -166.5, -163.5] {
        s.wall(px, 58.6, 0.8, 0.8);
        s.cube(px, 2.1, 58.6, 0.78, 4.2, 0.78, WHITE_WALL);
    }
    s.cube(-172.0, 6.2, 54.0, 23.6, 3.9, 11.4, GLASS_TEAL);
    s.cube(-172.0, 4.35, 54.0, 24.4, 0.42, 12.2, WHITE_WALL);
    s.cube(-172.0, 8.65, 54.0, 24.6, 1.1, 12.4, WHITE_WALL);
    s.floor(-172.0, 54.0, 23.8, 11.6, 9.21, ROOF);
    s.oval(-172.0, 9.26, 49.0, 7.2, 3.0, GLASS_TEAL);

    // 5. Warm sandstone east elevator/stair tower + recessed floor balconies on east face (X = -117..-113).
    s.wall(-118.2, 22.0, 9.5, 20.0);
    s.cube(-118.2, 10.7, 22.0, 9.5, 21.4, 20.0, SANDSTONE);
    s.cube(-118.2, 21.65, 22.0, 9.7, 0.5, 20.2, WHITE_WALL);
    s.floor(-118.2, 22.0, 8.9, 19.4, 21.91, ROOF);
    s.cube(-113.42, 10.7, 17.5, 0.24, 20.2, 7.2, GLASS_DARK);
    for f in 1..6 {
        s.cube(-113.38, f as f32 * 3.7, 17.5, 0.34, 0.32, 7.4, SANDSTONE);
    }
    // East wing open cantilevered balcony strips facing east (X = -118.5, Z = 32..50).
    s.cube(-118.4, h * 0.5, 41., 0.35, h - 0.5, 16., GLASS_DARK);
    for f in 1..=5 {
        let y = if f == 5 { h - 0.25 } else { f as f32 * fh };
        s.cube(-117.7, y, 41., 1.8, 0.45, 18., WHITE_WALL);
    }
    for (px, pz, pw, pd) in [(-220., 14., 8.5, 6.2), (-151., 13., 9.0, 5.8)] {
        s.cube(px, h + 2.0, pz, pw, 2.5, pd, SANDSTONE);
        s.cube(px, h + 3.35, pz, pw + 0.3, 0.24, pd + 0.3, WHITE_WALL);
    }

    // 6. Gridded stone forecourt, wider chamfered planters matching nh_mgmt_1to1 & perimeter trees.
    s.floor(-172.0, 62.0, 122., 22., 0.015, STONE);
    for i in -4..=4 {
        s.floor(-172.0 + i as f32 * 13., 62.0, 0.35, 21., 0.02, STONE_DARK);
    }
    for k in [-1., 1.] {
        let px = -172.0 + k * 21.5;
        s.floor(px, 60.5, 15.6, 5.2, 0.022, GRASS);
        hedge_box(s, px, 60.5, 15.6, 5.2, 0.48);
    }
}

/// Shared helper to render one 5-story teaching bar with inset north/south walls,
/// optional recessed stairwell bay, and clean white structural grid + teal glazing.
fn teaching_section(
    s: &mut Scene,
    x_span: Vec2,
    z_span: Vec2,
    h: f32,
    bays: i32,
    progressive: bool,
) {
    let (x0, x1) = (x_span.x, x_span.y);
    let (z0, z1) = (z_span.x, z_span.y);
    let cx = (x0 + x1) * 0.5;
    let cz = (z0 + z1) * 0.5;
    let w = x1 - x0;
    let d = z1 - z0;
    wing_shell_inset(s, pt(cx, cz), pt(w, d), h, WHITE_WALL, [0., 0., 0.75, 0.75]);
    wing_facade_z(
        s,
        x0 + 0.3,
        x1 - 0.3,
        z1,
        1.,
        5,
        3.9,
        bays,
        progressive,
        GLASS_TEAL,
    );
    wing_facade_z(s, x0 + 0.3, x1 - 0.3, z0, -1., 5, 3.9, bays, false, GLASS);
}

/// Elevated 1-story glazed connector bridge between two East-of-Library teaching bars.
fn bar_bridge(s: &mut Scene, x: f32, z0: f32, z1: f32) {
    let cz = (z0 + z1) * 0.5;
    let d = z1 - z0;
    s.cube(x, 4.5, cz, 6.2, 0.48, d, WHITE_WALL);
    s.cube(x, 8.2, cz, 6.4, 0.42, d, WHITE_WALL);
    s.floor(x, cz, 5.8, d - 0.2, 8.42, ROOF);
    for k in [-1., 1.] {
        s.cube(x + k * 2.95, 6.35, cz, 0.18, 3.3, d, GLASS_TEAL);
        for j in -2..=2 {
            s.cube(
                x + k * 3.02,
                6.35,
                cz + j as f32 * (d * 0.22),
                0.24,
                3.55,
                0.28,
                WHITE_WALL,
            );
        }
    }
}

/// 图书馆东侧四排教学楼群 (East-of-Library 4-bar academic complex):
/// Bar 1 & Bar 2 long stepped bars with recessed vertical glass stair bays,
/// recessed central entrance links, projecting far-east white portal frames,
/// warm cream-ochre NE stair cores, East-shifted Bars 3 & 4, and hedged pergola island.
pub fn east_library_complex(s: &mut Scene) {
    let h = 19.5;
    let fh = 3.9;

    // 1. Bar 1 (Southernmost long stepped bar: X = 105..211, Z = 33..56).
    teaching_section(s, pt(105., 169.), pt(33., 52.), h, 9, true);
    // West end facade (X = 105) recessed balcony glazing + floor slabs.
    s.cube(105.2, h * 0.5, 42.5, 0.3, h - 0.5, 16.5, GLASS_DARK);
    for f in 1..5 {
        s.cube(105.05, f as f32 * fh, 42.5, 0.65, 0.44, 18.6, WHITE_WALL);
    }
    // Vertical recessed full-height glass stair bay near west end of Bar 1.
    s.cube(117., h * 0.5, 51.56, 7.6, h - 0.4, 0.34, GLASS_DARK);
    for f in 1..5 {
        s.cube(117., f as f32 * fh, 51.72, 7.8, 0.4, 0.65, WHITE_WALL);
    }
    // Central recessed open-corridor link (X = 169..178, Z = 35..50).
    wing_shell_inset(
        s,
        pt(173.5, 42.5),
        pt(9., 15.),
        h,
        WHITE_WALL,
        [0., 0., 0.6, 0.6],
    );
    s.cube(173.5, h * 0.5, 49.65, 8.2, h - 0.5, 0.3, GLASS_DARK);
    for f in 1..5 {
        s.cube(173.5, f as f32 * fh, 49.85, 8.8, 0.42, 0.7, WHITE_WALL);
    }
    s.cube(173.5, 3.6, 51.6, 8.4, 0.36, 3.4, WHITE_WALL);
    // Stepped-forward East 1/3 wing (X = 178..210, Z = 37..56).
    teaching_section(s, pt(178., 210.), pt(37., 56.), h, 5, true);
    end_portal_frame(s, 210.4, pt(37., 56.), h, 1.4, 5, fh);
    // NE warm cream-ochre annex core (X = 199..211, Z = 29..37) + dark stairwell slits + penthouse.
    s.wall(205., 33., 12., 8.);
    s.cube(205., 10.6, 33., 12., 21.2, 8., CREAM_OCHRE);
    s.cube(205., 21.45, 33., 12.2, 0.5, 8.2, WHITE_WALL);
    s.floor(205., 33., 11.4, 7.4, 21.71, ROOF);
    for f in 1..5 {
        s.cube(211.02, f as f32 * fh + 1.5, 33., 0.16, 1.1, 4.6, GLASS_DARK);
    }
    s.cube(192., h + 1.4, 41., 6., 1.8, 5., CREAM_OCHRE);

    // 2. Bar 2 (Middle-south long stepped bar: X = 105..199, Z = -5..16).
    teaching_section(s, pt(105., 161.), pt(-5., 13.), h, 8, true);
    s.cube(105.2, h * 0.5, 4., 0.3, h - 0.5, 15.5, GLASS_DARK);
    for f in 1..5 {
        s.cube(105.05, f as f32 * fh, 4., 0.65, 0.44, 17.6, WHITE_WALL);
    }
    s.cube(116., h * 0.5, 12.56, 7.2, h - 0.4, 0.34, GLASS_DARK);
    for f in 1..5 {
        s.cube(116., f as f32 * fh, 12.72, 7.4, 0.4, 0.65, WHITE_WALL);
    }
    // Central recessed corridor link (X = 161..169, Z = -3..11).
    wing_shell_inset(
        s,
        pt(165., 4.),
        pt(8., 14.),
        h,
        WHITE_WALL,
        [0., 0., 0.6, 0.6],
    );
    s.cube(165., h * 0.5, 10.65, 7.4, h - 0.5, 0.3, GLASS_DARK);
    for f in 1..5 {
        s.cube(165., f as f32 * fh, 10.85, 7.8, 0.42, 0.7, WHITE_WALL);
    }
    // Stepped-forward East 1/3 wing (X = 169..198, Z = -1.5..16).
    teaching_section(s, pt(169., 198.), pt(-1.5, 16.), h, 4, true);
    end_portal_frame(s, 198.6, pt(-1.5, 16.), h, 1.4, 5, fh);
    // NE warm cream-ochre annex core (X = 188..199, Z = -9..-1.5).
    s.wall(193.5, -5.25, 11., 7.5);
    s.cube(193.5, 10.5, -5.25, 11., 21.0, 7.5, CREAM_OCHRE);
    s.cube(193.5, 21.25, -5.25, 11.2, 0.5, 7.7, WHITE_WALL);
    s.floor(193.5, -5.25, 10.4, 6.9, 21.51, ROOF);
    for f in 1..5 {
        s.cube(
            199.02,
            f as f32 * fh + 1.5,
            -5.25,
            0.16,
            1.1,
            4.2,
            GLASS_DARK,
        );
    }
    s.cube(182., h + 1.4, 3., 5.6, 1.8, 4.6, CREAM_OCHRE);

    // 3. Bar 3 (Middle-north east-shifted bar: X = 148..206, Z = -37..-19).
    teaching_section(s, pt(148., 204.5), pt(-37., -19.), h, 7, false);
    s.wall(205.5, -28., 2.2, 18.);
    s.cube(205.5, h * 0.5, -28., 2.2, h, 18., CREAM_OCHRE);
    s.cube(205.5, h + 0.38, -28., 2.4, 0.76, 18.2, WHITE_WALL);
    end_portal_frame(s, 147.2, pt(-37., -19.), h, 1.3, 5, fh);

    // 4. Bar 4 (Northernmost east-shifted bar: X = 162..222, Z = -62..-45).
    teaching_section(s, pt(162., 220.), pt(-62., -45.), h, 7, false);
    s.wall(221., -53.5, 2.2, 17.);
    s.cube(221., h * 0.5, -53.5, 2.2, h, 17., CREAM_OCHRE);
    s.cube(221., h + 0.38, -53.5, 2.4, 0.76, 17.2, WHITE_WALL);
    end_portal_frame(s, 222.5, pt(-62., -45.), h, 1.4, 5, fh);

    // Elevated glass skybridges connecting Bars 1-2-3-4.
    bar_bridge(s, 112., 13., 33.);
    bar_bridge(s, 167., -19., -5.);
    bar_bridge(s, 183., -45., -37.);

    // 5. East courtyard plaza, hedged rectangular pergola island & landscaped buffers.
    s.floor(222., 8., 34., 96., 0.014, STONE);
    for z in [-28., -12., 4., 20., 36., 52.] {
        s.floor(222., z, 32., 0.35, 0.019, STONE_DARK);
    }
    // Hedged pergola island on the eastern parking courtyard (nh_eastlib_1to1.png right).
    s.floor(223., 16., 15., 23., 0.021, STONE_DARK);
    s.floor(223., 16., 14.4, 22.4, 0.026, GRASS);
    for k in [-1., 1.] {
        hedge_box(s, 223., 16. + k * 11., 15., 0.9, 0.52);
        hedge_box(s, 223. + k * 7., 16., 0.9, 23., 0.52);
    }
    // Overhead louvered shade pergola inside the island.
    for x in [218.8, 227.2] {
        for z in [11.5, 20.5] {
            s.wall(x, z, 0.5, 0.5);
            s.cube(x, 1.6, z, 0.38, 3.2, 0.38, WHITE_WALL);
        }
    }
    for i in -4..=4 {
        s.cube(223., 3.28, 16. + i as f32 * 1.12, 9.6, 0.14, 0.36, 0x9aa0a2);
    }
    s.tree(223., 6.5, 2);
    s.tree(223., 25.5, 5);

    // Neat landscape shade trees along south buffer, west walkway & inner court.
    for (i, x) in (108..=208).step_by(12).enumerate() {
        s.tree(x as f32, 62.5, i as i32 + 1);
    }
    for (i, z) in (-4..=48).step_by(13).enumerate() {
        s.tree(101.2, z as f32, i as i32 + 3);
    }
    for (i, x) in [124., 140., 156., 184.].iter().enumerate() {
        s.tree(*x, 23.5, i as i32 + 4);
    }
}
