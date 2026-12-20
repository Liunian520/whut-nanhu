//! South campus residences, open dining halls, parcel services and street.
use super::*;
use zhiyuan::{A1, CAINIAO, PLACES, Place, RESTAURANT};
pub const DINING_HALLS: [usize; 3] = [12, 32, 33];
pub const HALLS: [usize; 4] = [
    DINING_HALLS[0],
    DINING_HALLS[1],
    DINING_HALLS[2],
    RESTAURANT,
];
pub const PARCELS: [usize; 2] = [CAINIAO, 35];
const CREAM: u32 = 0xece5d6;
const IRON: u32 = 0x37424a;
const GLASS: u32 = 0x45748a;
const LAMP: u32 = 0xfff4cb;
const JADE: u32 = 0x23605d;
const RED: u32 = 0x983c2e;
const BLUE: u32 = 0x27547a;
const WOOD: u32 = 0xbb8150;
const PAVING: u32 = 0xe9deca;

pub struct Board {
    text: String,
    center: Vec3,
    half: Vec3,
    h: f32,
    color: u32,
}
impl Scene {
    pub(crate) fn board(&mut self, text: impl Into<String>, pos: Vec3, w: f32, h: f32, color: u32) {
        let right = xyz(dir(self.yaw).perp(), 0.);
        self.boards.push(Board {
            text: text.into(),
            center: self.origin + right * pos.x + Vec3::Y * pos.y - xyz(dir(self.yaw), 0.) * pos.z,
            half: right * w * 0.5,
            h,
            color,
        });
    }
    // All room and shop footprints are aligned to the campus grid.
    fn solid(&mut self, x: f32, z: f32, w: f32, d: f32, h: f32, color: u32) {
        self.cube(x, h * 0.5, z, w, h, d, color);
        self.wall(self.origin.x + x, self.origin.z + z, w, d);
    }
}
// All copies of a sign with the same lettering and background can use
// one tile, even on different buildings or the opposite sides of a road.
fn board_tiles(boards: &[Board]) -> impl Iterator<Item = (usize, bool)> + '_ {
    let mut tiles = std::collections::HashMap::new();
    boards.iter().map(move |b| {
        let next = tiles.len();
        let index = *tiles.entry((b.text.as_str(), b.color)).or_insert(next);
        (index, index == next)
    })
}
pub fn signs(font: &Font, boards: &[Board]) -> (Mesh, RenderTarget) {
    // Reserve the glyphs before issuing any draw calls. Atlas growth while
    // rendering the signs would invalidate the UVs already in the batch.
    let glyphs: Vec<_> = boards.iter().flat_map(|b| b.text.chars()).collect();
    const SIZE: u16 = 44;
    let physical = |px: u16| (px as f32 * screen_dpi_scale()).ceil() as u16;
    font.populate_font_cache(&glyphs, physical(SIZE));
    // Reuse the same characters for counter prompts and navigation toasts.
    // Reserve them now, before the first HUD or map batch holds the texture.
    for size in [18, 19] {
        font.populate_font_cache(&glyphs, physical(size));
    }
    let names: Vec<_> = PLACES.iter().flat_map(|p| p.name.chars()).collect();
    font.populate_font_cache(&names, physical(16));
    let atlas = render_target(2048, 2048);
    set_camera(&Camera2D {
        render_target: Some(atlas.clone()),
        ..Camera2D::from_display_rect(Rect::new(0., 0., 2048., 2048.))
    });
    clear_background(c(IRON));
    let mut mesh = Mesh {
        vertices: vec![],
        indices: vec![],
        texture: Some(atlas.texture.clone()),
    };
    for (b, (i, new)) in boards.iter().zip(board_tiles(boards)) {
        assert!(i < 128);
        let x = (i % 4) as f32 * 512.;
        let y = (i / 4) as f32 * 64.;
        if new {
            draw_rectangle(x, y, 512., 64., c(b.color));
            draw_rectangle(x + 6., y + 4., 500., 1.8, shade(CREAM, 0.7));
            draw_rectangle(x + 6., y + 58., 500., 1.8, shade(CREAM, 0.7));
            let dx = measure_text(&b.text, Some(font), SIZE, 1.0).width * 0.5;
            draw_text_ex(
                &b.text,
                x + 256. - dx,
                y + 48.,
                TextParams {
                    font: Some(font),
                    font_size: SIZE,
                    color: c(0xfff4d7),
                    ..Default::default()
                },
            );
        }
        let a = mesh.vertices.len() as u16;
        // Limit padding around the short name on the stone bridge tablets.
        let sample_width = match b.text.as_str() {
            name if name.ends_with('舍') => 284.,
            "将军桥" => 192.,
            "博学北楼" => 264.,
            "P   地下停车场" => 348.,
            _ => 508.,
        };
        for (u, v) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
            let p = b.center + b.half * (2. * u - 1.) + Vec3::Y * ((v - 0.5) * b.h);
            mesh.vertices.push(Vertex::new2(
                p,
                pt(
                    (x + 256. + sample_width * (u - 0.5)) / 2048.,
                    1. - (y + 1. + 62. * (1. - v)) / 2048.,
                ),
                WHITE,
            ));
        }
        mesh.indices.extend([a, a + 1, a + 2, a, a + 2, a + 3]);
    }
    set_default_camera();
    (mesh, atlas)
}
pub const FIELD: Vec2 = Vec2::new(-321., 209.);
pub const FIELD_ANGLE: f32 = -0.19;
fn exercise(s: &mut Scene) {
    // The west dormitories face an oval and ball courts, not another dorm row.
    s.origin = xyz(FIELD, 0.);
    s.yaw = FIELD_ANGLE;
    let p = Vec2::ZERO;
    s.floor(p.x, p.y, 105., 189., 0.009, 0x52795f);
    for j in 0..=10 {
        let w = 45. - (j / 2) as f32 * 1.2 - (j % 2) as f32 * 0.077;
        let y = 0.015 + j as f32 * 0.004;
        let color = if j == 10 {
            0x558060
        } else if j % 2 == 1 {
            0xb06148
        } else {
            CREAM
        };
        s.floor(p.x, p.y, 2. * w, 83., y, color);
        for sign in [-1., 1.] {
            s.oval(p.x, y, p.y + sign * 41.5, w, w, color);
        }
    }
    s.floor(p.x, p.y, 58., 113., 0.061, CREAM);
    s.floor(p.x, p.y, 57.6, 112.6, 0.066, 0x477c5d);
    s.floor(p.x, p.y, 58., 0.15, 0.071, CREAM);
    s.oval(p.x, 0.073, p.y, 9., 9., CREAM);
    s.oval(p.x, 0.076, p.y, 8.8, 8.8, 0x477c5d);
    // 2-story white sports pavilion & equipment clubhouse on north-east corner of track (nh_courts_hui_1to1.png).
    let pav = pt(56., -38.);
    let pav_world = FIELD + Vec2::from_angle(FIELD_ANGLE).rotate(pav);
    s.oriented_wall(pav_world, FIELD_ANGLE, 11.5, 24.);
    s.cube(pav.x, 3.8, pav.y, 11.5, 7.6, 24., 0x244860);
    for y in [0.4, 3.9, 7.6] {
        s.cube(pav.x, y, pav.y, 12.2, 0.56, 24.8, CREAM);
    }
    s.floor(pav.x, pav.y, 11.4, 23.8, 7.89, 0x7b756c);
    for bz in [-11.5, -4., 4., 11.5] {
        s.cube(pav.x - 5.75, 3.8, pav.y + bz, 0.55, 7.6, 0.65, CREAM);
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
    for x in [-360., -331., -302., -273.] {
        let z = 364.;
        s.floor(x, z, 24., 42., 0.013, 0xb36146);
        s.floor(x, z, 15., 28., 0.017, CREAM);
        s.floor(x, z, 14.7, 27.7, 0.021, 0x548296);
        s.floor(x, z, 15., 0.13, 0.025, CREAM);
        for side in [-1., 1.] {
            s.floor(x, z + side * 11., 5., 5.8, 0.025, 0xc36d4e);
            s.cube(x, 1.6, z + side * 13., 0.13, 3.2, 0.13, CREAM);
            s.cube(x, 3.35, z + side * 12.8, 1.85, 1.2, 0.13, CREAM);
        }
    }
    for (x, z, q, w) in [
        (-405., 109., -252., 109.),
        (-451., 322., -255., 322.),
        (-432., 396., -255., 396.),
    ] {
        campus::road(s, pt(x, z), pt(q, w), 5.);
    }
}

// Street-facing opening. Local +Z points towards the pavement, and the
// counter is set back far enough for the follow camera to come inside.
fn room(s: &mut Scene, i: usize, tint: u32) {
    let p = PLACES[i];
    let is_hall = DINING_HALLS.contains(&i);
    let (w, d) = (p.width, p.depth);
    let f = d * 0.5;
    let door = if HALLS.contains(&i) { 5.4 } else { 3.5 };
    let wing = w * 0.5 - door;
    s.origin = xyz(p.center, 0.);
    // Build the shared roof, envelope and dividing wall just once, in A1 coordinates.
    if i != CAINIAO {
        let shell = if i == RESTAURANT { A1 } else { p };
        s.origin = xyz(shell.center, 0.);
        let w = shell.width;
        s.floor(0., 1.6, w + 0.5, d + 4., 0.041, PAVING);
        s.solid(0., -f, w, 0.4, 4.92, 0xc9c1b1);
        for side in [-1., 1.] {
            s.solid(side * (w * 0.5 - 0.15), 0., 0.33, d, 4.9, 0xb9b7ae);
        }
        if i == RESTAURANT {
            s.solid(0., 0., 0.38, d, 4.92, 0xd6cfc2);
            s.cube(0., 2.44, f + 0.27, 0.85, 4.88, 0.88, CREAM);
        }
        s.cube(0., 4.99, 0., w + 0.4, 0.28, d + 0.52, 0xd8d1bd);
        let upper = if is_hall { 7.2 } else { 1.08 };
        s.cube(
            0.,
            5.12 + upper * 0.5,
            0.,
            w,
            upper,
            d,
            if is_hall { 0xc6bfac } else { IRON },
        );
        s.cube(0., 5.15 + upper, 0., w + 0.9, 0.38, d + 1., 0xe1d9cc);
    }
    s.origin = xyz(p.center, 0.);
    for side in [-1., 1.] {
        let x = side * (door + wing * 0.5);
        s.solid(x, f, wing, 0.29, 4.91, GLASS);
        s.cube(x, 0.47, f, wing, 0.94, 0.45, 0x8b867d);
        for j in 0..=(wing / 1.86) as i32 {
            s.cube(
                side * (door + 1.86 * j as f32),
                2.34,
                f,
                0.12,
                4.68,
                0.45,
                IRON,
            );
        }
        s.cube(side * door, 2.47, f, 0.41, 4.91, 0.81, 0x9c9388);
        s.cube(
            side * (door - 0.38),
            2.24,
            f - 0.54,
            0.08,
            4.42,
            1.16,
            0x58849a,
        );
        s.cube(
            side * (door - 0.52),
            1.18,
            f - 0.84,
            0.12,
            0.73,
            0.07,
            0x9b958c,
        );
    }
    let sign_w = (w * 0.52).clamp(12., 17.);
    if is_hall {
        for j in 0..2 {
            let y = 6.65 + j as f32 * 3.55;
            s.cube(0., y, f + 0.09, w - 0.52, 2.38, 0.36, GLASS);
            s.cube(0., y - 1.31, f + 0.38, w + 0.34, 0.24, 1.36, CREAM);
        }
        let n = (w / 2.4) as i32;
        for j in 0..=n {
            let x = w * (j as f32 / n as f32 - 0.5);
            s.cube(x, 8.64, f + 0.37, 0.24, 7.23, 0.75, 0xd3ccbc);
        }
        for side in [-1., 1.] {
            for j in 0..4 {
                let x = side * (sign_w * 0.5 + 1.37 + j as f32 * 1.66);
                s.cube(x, 6.2, f + 0.92, 0.63, 12.27, 1.42, tint);
            }
        }
    }
    let y = if is_hall { 6.43 } else { 5.86 };
    s.cube(0., y, f + 1.26, sign_w + 0.48, 2.04, 0.96, tint);
    s.board(p.name, vec3(0., y, f + 1.78), sign_w, 1.92, tint);
    s.cube(0., 4.31, f + 1.36, sign_w + 4., 0.24, 3.73, IRON);
    s.cube(0., 4.26, f + 3.26, sign_w + 4., 0.17, 0.12, 0xceaa74);
    for side in [-1., 1.] {
        s.cube(side * (door + 1.56), 2.08, f + 2.24, 0.34, 4.16, 0.34, IRON);
        s.cube(
            side * (door + 1.56),
            0.42,
            f + 2.24,
            1.7,
            0.8,
            1.21,
            0x958b76,
        );
        s.cube(
            side * (door + 1.56),
            1.,
            f + 2.24,
            1.56,
            0.55,
            1.12,
            0x4b652f,
        );
    }
    // Coffers, suspended lamps and downlights on the soffit.
    for i in 0..((d / 4.) as i32) {
        let z = f - 1. - i as f32 * 4.;
        s.cube(0., 4.68, z, w, 0.31, 0.31, 0xa09a8c);
        for k in -2..=2 {
            let x = w * k as f32 * 0.18;
            s.cube(x, 4.49, z, 3.56, 0.115, 0.51, IRON);
            s.cube(x, 4.40, z, 3.42, 0.11, 0.45, LAMP);
        }
    }
}
fn table(s: &mut Scene, x: f32, z: f32, tint: u32) {
    s.wall(s.origin.x + x, s.origin.z + z, 2.2, 2.46);
    s.cube(x, 0.79, z, 2.1, 0.085, 0.87, 0xc39667);
    for a in [-1., 1.] {
        s.cube(x + a * 0.76, 0.394, z, 0.073, 0.78, 0.68, IRON);
        for b in [-1., 1.] {
            let x = x + a * 0.56;
            let z = z + b * 0.83;
            s.cube(x, 0.226, z, 0.13, 0.45, 0.13, IRON);
            s.cube(x, 0.48, z, 0.47, 0.078, 0.48, tint);
            s.cube(x, 0.727, z + b * 0.21, 0.47, 0.5, 0.072, tint);
        }
    }
    s.cube(x, 0.906, z, 0.24, 0.15, 0.15, CREAM);
    s.cube(x, 0.987, z, 0.14, 0.055, 0.035, LAMP);
}
pub(crate) fn counter_width(p: Place) -> f32 {
    ((p.width - 1.5) / 5.).min(5.9)
}
fn counter(s: &mut Scene, x: f32, z: f32, w: f32, name: &str, tint: u32) {
    s.solid(x, z, w, 0.94, 1.02, tint);
    s.cube(x, 1.04, z, w + 0.1, 0.09, 1.16, 0xc3bfb0);
    s.cube(x, 1.18, z - 0.36, w, 0.25, 0.11, 0x443b35);
    s.cube(x, 1.93, z - 0.03, w + 0.05, 0.13, 0.95, 0xaaa99c);
    s.cube(x, 1.85, z + 0.19, w - 0.2, 0.06, 0.13, LAMP);
    for a in [-1., 1.] {
        s.cube(
            x + a * (w * 0.5 - 0.13),
            2.32,
            z,
            0.19,
            4.62,
            0.92,
            0xbbac91,
        );
        s.cube(x + a * 1.51, 1.49, z + 0.28, 0.04, 0.87, 0.04, 0xcfc6ad);
    }
    for j in 0..7 {
        let u = x + (j as f32 - 3.) * 0.64;
        s.cube(u, 1.12, z + 0.07, 0.58, 0.13, 0.58, 0xc0b9a7);
        s.cube(
            u,
            1.21,
            z + 0.07,
            0.5,
            0.09,
            0.48,
            [
                0xbc6e32, 0x65853b, 0xcf9d38, 0x995439, 0x6c953c, 0xab3f1e, 0xe4b86f,
            ][j],
        );
    }
    s.cube(x, 3., z, w - 0.22, 1.3, 0.49, IRON);
    s.board(name, vec3(x, 3., z + 0.26), w - 0.32, 1.14, tint);
    let terminal = x + w * 0.5 - 0.58;
    s.cube(terminal, 1.34, z + 0.42, 0.38, 0.46, 0.09, IRON);
    s.cube(terminal, 1.39, z + 0.48, 0.31, 0.25, 0.037, 0x62b697);
}
pub(crate) fn menu(i: usize) -> (u32, [&'static str; 5]) {
    match i {
        41 => (
            0x875735,
            ["铁板饭", "番茄鱼", "米酒汤圆", "鲜肉馄饨", "清汤面"],
        ),
        12 => (JADE, ["三鲜豆皮", "牛肉粉", "热干面", "鲜鱼汤", "小碗菜"]),
        32 => (RED, ["油饼包烧麦", "鲜肉包", "瓦罐汤", "小炒饭", "家常菜"]),
        _ => (BLUE, ["手工水饺", "烤肉饭", "湖北小炒", "烧腊饭", "鲜果茶"]),
    }
}
fn hall(s: &mut Scene, i: usize) {
    let p = PLACES[i];
    let (theme, windows) = menu(i);
    room(s, i, theme);
    let f = p.depth * 0.5;
    let bar = f - 17.;
    for (j, name) in windows.into_iter().enumerate() {
        let step = counter_width(p);
        counter(s, (j as f32 - 2.) * step, bar, step, name, theme);
    }
    s.solid(
        0.,
        (bar - 2.8 - f) * 0.5,
        p.width - 0.5,
        bar + f - 2.8,
        4.7,
        0x8a7a62,
    );
    for side in [-1., 1.] {
        for j in 0..((p.width * 0.5 - 3.) / 4.6) as i32 {
            let x = side * (5. + j as f32 * 4.6);
            for k in 0..3 {
                table(
                    s,
                    x,
                    f - 3. - k as f32 * 3.82,
                    if (k + j) % 3 == 2 { WOOD } else { theme },
                );
            }
            if j % 2 == 1 {
                s.solid(x, f - 12.71, 0.56, 0.56, 4.83, 0xbfb49d);
            }
        }
        s.cube(side * 3.32, 1.51, f - 4., 0.75, 1.23, 0.064, theme);
        s.cube(side * 3.32, 0.5, f - 4., 0.18, 1., 0.33, IRON);
    }
    s.origin = Vec3::ZERO;
    let end = match i {
        32 => 171.,
        33 => 94.,
        41 => -3.,
        _ => -52.,
    };
    let door_z = p.center.y + f;
    s.floor(
        p.center.x,
        (door_z + end) * 0.5,
        10.,
        end - door_z,
        0.017,
        PAVING,
    );
    campus::road(s, pt(p.center.x, door_z), pt(p.center.x, end), 5.8);
    if i == 32 {
        campus::road(s, pt(-531., end + 12.), pt(-417., end - 7.), 6.);
    }
    if i == 33 {
        campus::road(s, pt(382., 69.), pt(427., 69.), 5.);
        s.floor(415., 78., 35., 18., 0.004, PAVING);
        for x in [404., 433.] {
            for z in [65., 76.] {
                if clear(&s.walls, pt(x, z), 1.6) {
                    s.tree(x, z, 7);
                }
            }
        }
    }
}
fn parcel(s: &mut Scene, i: usize) {
    let p = PLACES[i];
    let color = if i == CAINIAO { BLUE } else { 0xa84e27 };
    room(s, i, color);
    let f = p.depth * 0.5;
    if i == 35 {
        // The D4 roof is visible in the image; its use remains tentative.
        s.cube(0., 6.44, 0., p.width + 0.7, 0.12, p.depth + 0.8, 0x465e98);
    }
    let mut seed = light::Seed(i as u32 + 437);
    for side in [-1., 1.] {
        let count = (((p.width * 0.5 - 5.65) / 3.43) as i32 + 1).min(5);
        for j in 0..count {
            let x = side * (4.65 + j as f32 * 3.43);
            s.solid(x, -0.45, 1.29, 9.3, 0.11, IRON);
            for dz in [-4.64, 0., 4.64] {
                for a in [-0.59, 0.59] {
                    s.cube(x + a, 1.39, dz - 0.45, 0.088, 2.78, 0.084, color);
                }
            }
            for k in 0..5 {
                let y = 0.16 + 0.535 * k as f32;
                s.cube(x, y, -0.45, 1.36, 0.071, 9.45, 0x899799);
                for l in 0..10 {
                    if seed.unit() < 0.2 {
                        continue;
                    }
                    let h = 0.16 + seed.unit() * 0.285;
                    let z = -4.5 + l as f32 * 0.90;
                    let w = 0.7 + 0.5 * seed.unit();
                    let x = x + side * (w - 1.2) * 0.5;
                    s.cube(
                        x,
                        y + 0.04 + h * 0.5,
                        z,
                        w,
                        h,
                        0.7,
                        [0xc08e59, 0xbfa37e, 0x906344, 0xd4b18b][(k + l) % 4],
                    );
                    s.cube(
                        x - side * (w * 0.5 + 0.01),
                        y + 0.05 + h * 0.52,
                        z,
                        0.025,
                        h * 0.54,
                        0.278,
                        CREAM,
                    );
                    s.cube(x, y + 0.05 + h * 0.5, z + 0.36, 0.082, h, 0.031, 0x816047);
                }
            }
            let letter = if side < 0. { 'A' } else { 'B' };
            s.board(
                format!("{}-0{}  区", letter, j + 1),
                vec3(x, 2.73, 4.31),
                1.87,
                0.47,
                color,
            );
        }
    }
    s.solid(0., -4., 5.62, 1., 1.07, 0xc0ae92);
    s.cube(0., 1.12, -4., 5.87, 0.13, 1.12, IRON);
    s.cube(0., 2.38, -f + 0.32, 7., 1.24, 0.34, IRON);
    s.board(
        "自助取件   寄件",
        vec3(0., 2.38, -f + 0.51),
        6.77,
        1.14,
        color,
    );
    for a in [-1., 1.] {
        s.cube(a * 1.23, 1.47, -3.92, 0.66, 0.49, 0.19, IRON);
        s.cube(a * 1.23, 1.47, -3.81, 0.56, 0.4, 0.03, 0x569a97);
        for j in 0..4 {
            let x = a * (3.97 + j as f32 * 0.57);
            s.cube(x, 1., -f + 0.56, 0.55, 2., 0.63, 0x557d97);
            for k in 0..5 {
                s.cube(x, 0.23 + 0.39 * k as f32, -f + 0.9, 0.5, 0.35, 0.05, CREAM);
            }
        }
    }
    s.origin = Vec3::ZERO;
    if i == CAINIAO {
        let start = p.center + Vec2::Y * f;
        campus::road(s, start, pt(start.x, -3.), 5.8);
    } else {
        let z = p.approach().y;
        campus::road(s, pt(p.center.x - 17., z), pt(p.center.x + 17., z), 5.);
    }
}

pub(crate) const SHOPS: [(&str, u32); 24] = [
    ("老汉口热干面", RED),
    ("巷口书店", JADE),
    ("三鲜豆皮", 0x914926),
    ("湖畔咖啡", 0x344453),
    ("鲜切水果", 0x427442),
    ("豆浆油条", 0x9b4e24),
    ("楚味小炒", RED),
    ("眼镜工坊", BLUE),
    ("茶饮研究所", JADE),
    ("南湖面包房", 0x713b25),
    ("砂锅米线", RED),
    ("自习室", BLUE),
    ("图文打印", BLUE),
    ("小碗藕汤", RED),
    ("鲜花小铺", 0x436d50),
    ("襄阳牛肉面", 0x813b26),
    ("手作饭团", 0x364755),
    ("校园便利店", JADE),
    ("武汉烧麦", RED),
    ("柠檬茶", 0x758334),
    ("煲仔饭", 0x963620),
    ("修车铺", BLUE),
    ("文具店", JADE),
    ("豆花甜品", 0x9a5b54),
];
const SHOP_STEP: f32 = 13.5;
pub(crate) fn shop_x(i: usize) -> f32 {
    442. + (i % 12) as f32 * SHOP_STEP
}
fn shop(s: &mut Scene, i: usize) {
    let (name, tint) = SHOPS[i];
    let side = if i < 12 { 1. } else { -1. };
    let x = shop_x(i);
    let z = 94. - side * 12.3;
    let w = SHOP_STEP;
    s.origin = vec3(x, 0., z);
    s.yaw = if side > 0. { 0. } else { PI };
    let floors = 2 + ((i / 3 + i / 5) % 4) as i32;
    let h = floors as f32 * 3.6;
    // Street elevation stacks residences over an open-front shop.
    s.cube(
        0.,
        4.52 + h * 0.5,
        -5.,
        w,
        h,
        10.,
        [0xb9b3aa, 0xb39580, 0xaba69e, 0xc6bfac][i / 3 % 4],
    );
    s.cube(0., h + 4.63, -5., w + 0.17, 0.41, 10.55, 0x9f9a8d);
    s.cube(0., 4.44, -5., w, 0.32, 10., PAPER);
    s.cube(0., 2.18, -9.8, w, 4.4, 0.34, 0x87705c);
    s.floor(0., -4.89, w, 10., 0.05, 0xe6d7be);
    for a in [-1., 1.] {
        s.cube(a * (w * 0.5 - 0.15), 2.18, -5., 0.28, 4.4, 10., 0xa69d8b);
        s.cube(a * 4.75, 1.79, -0.18, 3.74, 3.58, 0.22, GLASS);
        s.cube(a * 4.76, 0.45, -0.03, 3.8, 0.9, 0.22, IRON);
        s.cube(a * 2.8, 1.82, -0.1, 0.18, 3.64, 0.36, IRON);
        s.cube(a * 5., 1.82, -0.04, 0.074, 3.64, 0.31, IRON);
        s.cube(a * 5.98, h * 0.5 + 4.3, 0.22, 0.11, h + 0.4, 0.12, IRON);
        s.cube(a * 5.95, 2.67, 0.31, 0.28, 0.69, 0.3, LAMP);
        s.cube(a * 2.6, 4.12, -4., 3.4, 0.1, 0.42, LAMP);
        for j in 0..floors {
            let y = 5. + j as f32 * 3.6;
            s.cube(a * 4.47, y + 0.56, 0.22, 0.95, 0.65, 0.46, 0xc2c0b4);
            s.cube(a * 4.47, y + 0.55, 0.46, 0.74, 0.48, 0.046, 0x737977);
            if i.is_multiple_of(4) {
                s.cube(a * 2.82, y, 0.56, 4.22, 0.15, 1.3, 0x958c81);
                s.cube(a * 2.82, y + 0.56, 1.14, 4.21, 0.84, 0.083, 0x636c69);
            }
        }
        s.wall(x + a * (w * 0.5 - 0.15), z - side * 5., 0.28, 10.);
        s.wall(x + a * 4.75, z, 3.78, 0.38);
    }
    s.wall(x, z - side * 9.8, w, 0.4);
    s.wall(x, z - side * 6.6, 11.25, 1.);
    s.cube(0., 0.57, -6.6, 11.25, 1.14, 1., tint);
    s.cube(0., 1.15, -6.6, 11.36, 0.09, 1.13, 0xd2c6b0);
    for a in [-3.9, 0., 3.9] {
        for j in 0..3 {
            let y = 1.07 + j as f32 * 0.71;
            s.cube(a, y, -9., 3.87, 0.07, 0.9, IRON);
            for l in 0..6 {
                s.cube(
                    a - 1.5 + l as f32 * 0.57,
                    y + 0.26,
                    -9.,
                    0.51,
                    0.45,
                    0.44,
                    [WOOD, CREAM, tint, 0xaa6746][(i + l + j) % 4],
                );
            }
        }
        s.cube(a, 1.39, -6.52, 0.42, 0.45, 0.31, 0xb88d58);
    }
    display(s, i, tint);
    s.cube(0., 4.09, 0.19, w - 0.21, 1.48, 0.55, tint);
    s.board(name, vec3(0., 4.13, 0.5), w - 0.33, 1.39, tint);
    for j in 0..16 {
        let left = -6.4 + 0.8 * j as f32;
        let col = if (i % 3 == 1 && j % 2 == 0) || j == 0 || j == 15 {
            CREAM
        } else {
            tint
        };
        s.face(
            [
                vec3(left, 3.44, 0.31),
                vec3(left + 0.8, 3.44, 0.31),
                vec3(left + 0.8, 2.87, 2.45),
                vec3(left, 2.87, 2.45),
            ],
            c(col),
        );
        s.cube(left + 0.4, 2.77, 2.45, 0.798, 0.2, 0.06, col);
    }
    s.yaw = 0.;
    s.origin = Vec3::ZERO;
    if matches!(i, 1 | 4 | 7 | 11 | 14 | 15 | 22) {
        s.wall(x - 4.5, z - side * 3.1, 1.46, 4.41);
        s.wall(x + 4.5, z - side * 3.1, 1.46, 4.41);
    } else {
        for a in [-1., 1.] {
            table(s, x + a * 4.25, z - side * 3.43, tint);
        }
    }
    if i % 3 != 1 {
        table(
            s,
            x + 3.65,
            z + side * 2.34,
            if i % 3 == 2 { tint } else { WOOD },
        );
        s.solid(x - 4.75, z + side * 1.77, 2.3, 0.84, 0.62, 0x83766a);
        s.cube(x - 4.75, 0.81, z + side * 1.77, 2.16, 0.53, 0.79, 0x4b652f);
    } else {
        s.cube(x - 3.7, 0.39, z + side * 2., 1.76, 0.78, 0.68, IRON);
        s.cube(x - 3.7, 0.45, z + side * 2., 1.81, 0.10, 0.73, 0xd2a36b);
    }
}
fn gate(s: &mut Scene, idx: usize) {
    let p = PLACES[idx];
    s.yaw = if idx == 36 { PI * 0.5 } else { -PI * 0.5 };
    s.origin = xyz(p.center, 0.);
    for side in [-1., 1.] {
        s.cube(8.6 * side, 2.5, 0., 1.48, 5., 2.25, 0x8a827b);
        s.cube(8.6 * side, 4.84, 0., 1.66, 0.24, 2.53, CREAM);
        s.cube(8.6 * side, 2.61, 1.17, 0.15, 3.58, 0.13, LAMP);
        s.wall(p.center.x, p.center.y + side * 8.6, 2.25, 1.48);
    }
    s.cube(0., 5.25, 0., 20.5, 1., 2., 0x565e5b);
    s.cube(0., 5.86, 0., 21.5, 0.21, 2.36, 0xb0a391);
    s.board(p.name, vec3(0., 5.26, 1.03), 7.4, 0.96, JADE);
    s.yaw = 0.;
    s.origin = Vec3::ZERO;
}
fn avenue(s: &mut Scene) {
    for (a, b, w) in [(380., 419., 16.), (419., 610., 11.), (-607., -529., 10.)] {
        campus::road(s, pt(a, 94.), pt(b, 94.), w);
    }
    for side in [-1., 1.] {
        let z = 94. - side * 9.;
        s.floor(515., z, 168., 7., 0.033, PAVING);
        s.cube(515., 0.072, 94. - side * 5.62, 168., 0.11, 0.24, 0x92948f);
        for i in 0..7 {
            let x = 436. + i as f32 * 27.;
            if i % 2 == 1 {
                campus::lamp(s, x, 94. - side * 6.39);
            } else {
                s.tree(x, 94. - side * 6.88, 2 + i);
            }
        }
    }
    for x in [427., 518., 588.] {
        for j in -6..=6 {
            s.floor(x, 94. + j as f32 * 0.8, 3.73, 0.42, 0.043, 0xece4d2);
        }
    }
    for i in 0..SHOPS.len() {
        shop(s, i);
    }
    gate(s, 36);
    gate(s, 38);
}
pub fn build(s: &mut Scene) {
    residence::build(s);
    exercise(s);
    for i in HALLS {
        hall(s, i);
    }
    for i in PARCELS {
        parcel(s, i);
    }
    avenue(s);
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Service {
    Race,
    Leaf(usize),
    Parcel(usize),
    Recipient(usize),
    Food(&'static str),
    Shop(usize),
}
impl Game {
    pub fn nearby(&self) -> Option<Service> {
        if self.bird
            || self.event_active()
            || self.wildlife.watching
            || self.motion.climbing()
            || self.vy != 0.
            || (self.h - traversal::surface_height(self.p, 99.)).abs() > 0.42
        {
            return None;
        }
        if let Some(activity) = self.activity_service() {
            return Some(activity);
        }
        if let Some(j) = self.recipient_nearby() {
            return Some(Service::Recipient(j));
        }
        for (j, i) in PARCELS.into_iter().enumerate() {
            let d = self.p - PLACES[i].center;
            if d.x.abs() < 3.2 && (-4.0..=-0.3).contains(&d.y) {
                return Some(Service::Parcel(j));
            }
        }
        for i in HALLS {
            let p = PLACES[i];
            let d = self.p - p.center;
            let front = d.y - p.depth * 0.5 + 17.;
            let step = counter_width(p);
            if d.x.abs() < step * 2.5 && (0.0..3.45).contains(&front) {
                let window = ((d.x / step).round() as i32 + 2).clamp(0, 4) as usize;
                return Some(Service::Food(menu(i).1[window]));
            }
        }
        for i in 0..SHOPS.len() {
            let side = if i < 12 { 1. } else { -1. };
            let x = shop_x(i);
            if (self.p.x - x).abs() < 5.85 && (15.3..=18.9).contains(&((94. - self.p.y) * side)) {
                return Some(Service::Shop(i));
            }
        }
        None
    }
    fn unavailable(&self, svc: Service) -> Option<String> {
        match svc {
            _ if self.pursuit.is_some() => Some("请先摆脱追捕".into()),
            Service::Parcel(j) if self.parcels & 1 << j != 0 => Some("本站包裹已取完".into()),
            Service::Food(name) if self.health < 100. && self.time < self.next_meal => {
                let wait = (self.next_meal - self.time).ceil() as u32;
                match self.signature(name) {
                    Some(i) if self.journal.dishes & (1 << i) == 0 => None,
                    Some(_) => Some(format!(
                        "食堂寻味   {} / 4   ·   {wait} 秒后可恢复",
                        self.journal.dishes.count_ones()
                    )),
                    None => Some(format!("{wait} 秒后可再次恢复生命")),
                }
            }
            Service::Shop(i) if self.stamps & (1 << i) != 0 => {
                Some(format!("{}   /   已集章", SHOPS[i].0))
            }
            _ => None,
        }
    }
    pub fn request_interaction(&mut self) {
        if self.wildlife.watching {
            self.shutter();
            return;
        }
        if self.vehicle_action_active()
            || self.event_active()
            || self.attack_timer > 0.
            || self.dodge_timer > 0.
            || self.library_action()
        {
            return;
        }
        let Some(service) = self.nearby() else {
            if self.pursuit.is_none()
                && !self.bird
                && self.delivery_place().is_some_and(|i| PARCELS.contains(&i))
                && let Some(kind) = self.current_vehicle()
                && self
                    .delivery_goal()
                    .is_some_and(|goal| goal.distance(self.p) < 4.)
            {
                self.begin_vehicle_action(kind, false);
                self.say("已到驿站   /   下车后到柜台按 G".into());
            } else if self.pursuit.is_none() && !self.bird {
                self.say("请靠近柜台或收件同学再按 G".into());
            }
            return;
        };
        if let Some(message) = self.unavailable(service) {
            self.say(message);
            return;
        }
        if let Some(kind) = self.current_vehicle() {
            self.begin_vehicle_action(kind, false);
            if let Some(action) = &mut self.vehicle_action {
                action.service = Some(service);
            }
            self.say("下车办理中".into());
            return;
        }
        self.interact();
    }
    pub fn interact(&mut self) {
        let Some(svc) = self.nearby() else {
            return;
        };
        if let Some(message) = self.unavailable(svc) {
            self.say(message);
            return;
        }
        if self.bike || self.driving {
            self.say("请下车后再办理".into());
            return;
        }
        match svc {
            Service::Parcel(j) => self.collect_parcel(j),
            Service::Recipient(j) => self.hand_over(j),
            Service::Race => self.start_lap(),
            Service::Leaf(i) => self.observe_leaf(i),
            Service::Food(name) => {
                let gain = if self.health < 100. && self.time >= self.next_meal {
                    let gain = (100. - self.health).min(35.);
                    self.health += gain;
                    self.next_meal = self.time + 20.;
                    gain
                } else {
                    0.
                };
                self.taste(name, gain);
            }
            Service::Shop(i) => {
                self.stamps |= 1 << i;
                self.say(if self.stamps.count_ones() as usize == SHOPS.len() {
                    "东门探店达人   /   全部印章已集齐".into()
                } else {
                    format!(
                        "{}   /   集章成功   {} / {}",
                        SHOPS[i].0,
                        self.stamps.count_ones(),
                        SHOPS.len()
                    )
                });
            }
        }
    }
    // The rows run west to east just as they do on the full campus map.
    pub fn shop_book(&self, font: &Font) {
        let cols = SHOPS.len() / 2;
        if self.trial
            || self.bird
            || self.pursuit.is_some()
            || !(429. ..=603.).contains(&self.p.x)
            || (self.p.y - 94.).abs() > 23.
            || screen_width() < 820.
            || screen_height() < 535.
        {
            return;
        }
        let x = screen_width() * 0.5 - 139.;
        let current = self.nearby();
        panel(x, 24., 278., 82., Color::new(0.034, 0.075, 0.115, 0.9));
        label(font, "东门探店", x + 14., 48., 17, WHITE, false);
        label(
            font,
            &format!("已集章  {} / {}", self.stamps.count_ones(), SHOPS.len()),
            x + 205.,
            47.,
            14,
            c(0xffcf80),
            true,
        );
        for j in 0..2 {
            let y = 65. + j as f32 * 20.;
            label(
                font,
                ["北", "南"][j],
                x + 14.,
                y + 5.,
                13,
                c(0xc5dde6),
                false,
            );
            for k in 0..cols {
                let i = j * cols + k;
                let cx = x + 45. + k as f32 * 19.;
                let done = self.stamps & (1 << i) != 0;
                draw_circle(cx, y, 5.4, if done { c(GOLD) } else { c(0x456077) });
                if done {
                    draw_line(cx - 3., y, cx - 0.7, y + 2.5, 1.5, c(INK));
                    draw_line(cx - 0.7, y + 2.5, cx + 3., y - 2.5, 1.5, c(INK));
                }
                if current == Some(Service::Shop(i)) {
                    draw_circle_lines(cx, y, 8., 1.5, c(delivery::MINT));
                }
            }
        }
    }
    pub fn prompt(&self, font: &Font) -> bool {
        if self.map
            || self.vehicle_action_active()
            || self.attack_timer > 0.
            || self.dodge_timer > 0.
        {
            return false;
        }
        let Some(svc) = self.nearby() else {
            return false;
        };
        let text = if let Some(message) = self.unavailable(svc) {
            if self.ttl > 0. {
                return true;
            }
            message
        } else {
            let msg = match svc {
                Service::Parcel(j) => format!("取件    /    {}", PLACES[PARCELS[j]].name),
                Service::Recipient(_) => "交给收件同学".into(),
                Service::Race => "起跑   /   操场一圈".into(),
                Service::Leaf(_) if self.library.checked_out => "对照图鉴观察植物".into(),
                Service::Leaf(_) => "查看植物观察任务".into(),
                Service::Food(name) if self.health < 100. && self.time >= self.next_meal => {
                    format!("取餐恢复生命   /   {name}")
                }
                Service::Food(n) => format!("取餐    /    {n}"),
                Service::Shop(i) => format!("集章    /    {}", SHOPS[i].0),
            };
            let key = if self.current_vehicle().is_some() {
                "G   下车并"
            } else {
                "G   "
            };
            format!("{key}{msg}")
        };
        let x = screen_width() * 0.5;
        let size = fitted_size(font, &text, 18, (screen_width() - 56.).min(320.));
        let width = text_width(font, &text, size) + 36.;
        let y = screen_height() * 0.68;
        let color = if matches!(svc, Service::Recipient(_) | Service::Parcel(_)) {
            c(delivery::MINT)
        } else {
            c(0xffdb98)
        };
        panel(x - width / 2., y, width, 42., c(INK));
        panel(x - width / 2., y, 3., 42., color);
        label(font, &text, x, y + 28., size, color, true);
        true
    }
}
// Short pedestrian routes in alleys, dining areas and on the two sidewalks.
pub const LOCALS: usize = 62;
pub fn walker(i: usize, time: f32) -> (Vec2, f32) {
    let (a, b) = match i {
        0..16 => {
            let side = if i.is_multiple_of(2) { 1. } else { -1. };
            let z = 94. + side * (7.63 + ((i / 2) % 3) as f32 * 0.27);
            (pt(436., z), pt(593., z))
        }
        16..20 => {
            let x = [427., 518., 588., 428.][i - 16];
            (pt(x, 85.8), pt(x, 102.2))
        }
        20..38 => residence::walk(14 + i - 20),
        38..54 => {
            let p = PLACES[HALLS[(i - 38) / 4]];
            let z = p.center.y + p.depth * 0.5;
            let x = p.center.x;
            match (i - 38) % 4 {
                0 => (pt(x - 1.38, z + 4.), pt(x - 1.38, z - 14.)),
                1 => (pt(x + 1.23, z - 14.), pt(x + 1.23, z + 3.)),
                2 => (pt(x - 13., z - 14.41), pt(x - 3.1, z - 14.41)),
                _ => (pt(x + 2.95, z - 15.31), pt(x + 12.7, z - 15.31)),
            }
        }
        54..58 => {
            let p = PLACES[PARCELS[(i - 54) / 2]];
            let x = p.center.x + if i.is_multiple_of(2) { -1.88 } else { 1.88 };
            (
                pt(x, p.center.y - 2.),
                pt(x, p.center.y + p.depth * 0.5 + 2.5),
            )
        }
        _ => {
            let z = 94. + if i.is_multiple_of(2) { 3.6 } else { -3.6 };
            (pt(335., z), pt(430., z))
        }
    };
    let len = a.distance(b);
    let t = (time * (1.06 + (i % 3) as f32 * 0.13) + i as f32 * 39.67) % (2. * len);
    let d = if t < len { b - a } else { a - b };
    (a.lerp(b, 1. - (1. - t / len).abs()), d.x.atan2(-d.y))
}

fn display(s: &mut Scene, i: usize, tint: u32) {
    let mut rng = light::Seed((i + 1) as u32 * 167);
    let books = [0x495e75, 0xab5b38, 0x314b3f, 0xcdbf91, 0x9c424a];
    if matches!(i, 1 | 4 | 7 | 11 | 14 | 15 | 22) {
        for side in [-1., 1.] {
            let x = 4.5 * side;
            s.cube(x, 0.48, -3.1, 1.46, 0.96, 4.41, WOOD);
            if i == 4 || i == 14 {
                for j in 0..5 {
                    let z = -4.8 + j as f32 * 0.86;
                    s.cube(x, 1., z, 1.37, 0.15, 0.81, 0x805736);
                    let fruit = [0xdf9622, 0x9d3734, 0x617d36, 0xc4ab41, 0xb96228][j];
                    for n in 0..3 {
                        for m in 0..2 {
                            let p = vec3(
                                x + (n as f32 - 1.) * 0.41,
                                1.07,
                                z + (m as f32 - 0.5) * 0.33,
                            );
                            if i == 14 {
                                s.rod(p, p + Vec3::Y * 0.38, 0.105, 0.164, 0x4b652f, 6);
                                s.rod(p + Vec3::Y * 0.37, p + Vec3::Y * 0.55, 0.17, 0.14, fruit, 6);
                            } else {
                                s.rod(p, p + Vec3::Y * 0.24, 0.17, 0.125, fruit, 8);
                            }
                        }
                    }
                }
            } else {
                for j in 0..4 {
                    let y = 1. + j as f32 * 0.38;
                    s.cube(x, y, -3.1, 1.5, 0.05, 4.38, 0x8e633e);
                    for l in 0..22 {
                        let z = -5.1 + l as f32 * 0.19;
                        let h = 0.19 + rng.unit() * 0.15;
                        s.cube(
                            x - side * 0.52,
                            y + h * 0.5,
                            z,
                            0.4,
                            h,
                            0.168,
                            books[(rng.unit() * 4.99) as usize],
                        );
                        s.cube(x - side * 0.731, y + h * 0.6, z, 0.017, 0.067, 0.099, CREAM);
                    }
                }
            }
        }
    } else {
        for a in [-1., 1.] {
            let x = a * 2.58;
            s.cube(x, 1.36, -6.5, 1.73, 0.29, 0.57, IRON);
            for j in 0..5 {
                let p = vec3(x + 0.31 * (j as f32 - 2.), 1.5, -6.44);
                s.rod(p, p + Vec3::Y * 0.28, 0.08, 0.11, CREAM, 7);
                s.rod(
                    p + Vec3::Y * 0.28,
                    p + Vec3::Y * 0.32,
                    0.116,
                    0.116,
                    tint,
                    7,
                );
            }
            s.rod(
                vec3(a * 1.4, 2.86, -4.),
                vec3(a * 1.4, 4.33, -4.),
                0.014,
                0.014,
                IRON,
                5,
            );
            s.rod(
                vec3(a * 1.4, 2.81, -4.),
                vec3(a * 1.4, 3.12, -4.),
                0.32,
                0.09,
                0x99512b,
                10,
            );
            s.rod(
                vec3(a * 1.4, 2.77, -4.),
                vec3(a * 1.4, 2.82, -4.),
                0.27,
                0.28,
                LAMP,
                10,
            );
        }
    }
    s.cube(0., 3.52, -8.89, 7.4, 0.91, 0.31, IRON);
    s.board(SHOPS[i].0, vec3(0., 3.52, -8.69), 7.28, 0.89, tint);
    s.cube(1., 1.42, -6.23, 0.53, 0.44, 0.14, IRON);
    s.cube(1., 1.44, -6.15, 0.45, 0.31, 0.018, 0x5b9492);
}
pub fn ceiling(at: Vec2) -> bool {
    HALLS.into_iter().chain(PARCELS).any(|i| {
        let p = PLACES[i];
        let d = (at - p.center).abs();
        d.x < p.width * 0.5 && d.y < p.depth * 0.5 + 3.4
    }) || ((433.4..598.).contains(&at.x) && (9.5..23.).contains(&(94. - at.y).abs()))
}
pub fn staff(s: &mut Scene, cam: &Camera3D) {
    let mut attendant = |p: Vec2, angle: f32, shirt: u32| {
        if p.distance_squared(cam.target.xz()) < 24. * 24.
            && p.distance_squared(cam.position.xz()) > 2.
        {
            person(s, p, 0.011, angle, (0., 0.), Ride::Walk, shirt);
        }
    };
    for i in HALLS {
        let p = PLACES[i];
        for k in -2..=2 {
            attendant(
                p.center + pt(counter_width(p) * k as f32 + 0.71, p.depth * 0.5 - 18.1),
                PI,
                0xe6dfcf,
            );
        }
    }
    for i in PARCELS {
        attendant(PLACES[i].center + pt(0.35, -5.07), PI, 0x427494);
    }
    for (i, (_, tint)) in SHOPS.iter().enumerate() {
        let x = shop_x(i);
        attendant(
            pt(x, 94. + if i < 12 { -20. } else { 20. }),
            if i < 12 { PI } else { 0. },
            *tint,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dining_halls_heal_between_chases_with_a_shared_cooldown() {
        let mut g = Game {
            health: 44.,
            ..Default::default()
        };
        let counter = |i: usize| PLACES[i].center + pt(0., PLACES[i].depth * 0.5 - 15.);
        g.p = counter(HALLS[0]);
        g.bike = true;
        g.interact();
        assert_eq!(g.health, 44.);
        g.bike = false;
        g.pursuit = Some(incident::Pursuit::new(g.p, &[]));
        g.interact();
        assert_eq!(g.health, 44.);
        g.pursuit = None;
        g.interact();
        assert_eq!(g.health, 79.);
        g.p = counter(HALLS[1]);
        g.time = 19.99;
        g.interact();
        assert_eq!(g.health, 79.);
        g.time = 20.;
        g.interact();
        assert_eq!(g.health, 100.);
    }
    #[test]
    fn doorways_lead_to_each_counter_and_pickups_are_independent() {
        let s = world();
        let mut g = Game::default();
        for i in HALLS.into_iter().chain(PARCELS) {
            g.visit(i, true);
            let entrance = g.p;
            let p = PLACES[i];
            let goal = if HALLS.contains(&i) {
                p.center + pt(0., p.depth * 0.5 - 15.)
            } else {
                p.center - Vec2::Y * 2.
            };
            assert!(ceiling(goal));
            g.p = slide(&s.walls, g.p, goal - g.p, 0.38);
            assert!(g.p.distance(goal) < 0.01, "{} blocked {:?}", p.name, g.p);
            if HALLS.contains(&i) {
                for j in 0..5 {
                    let w = goal + Vec2::X * (j as f32 - 2.) * counter_width(p);
                    g.p = slide(&s.walls, g.p, w - g.p, 0.38);
                    assert_eq!(g.nearby(), Some(Service::Food(menu(i).1[j])));
                }
                g.p = slide(&s.walls, g.p, goal - g.p, 0.38);
            } else {
                let j = PARCELS.iter().position(|k| *k == i).unwrap();
                assert_eq!(g.nearby(), Some(Service::Parcel(j)));
                g.interact();
                g.interact();
                assert_eq!(g.parcels.count_ones(), j as u32 + 1);
            }
            assert!(slide(&s.walls, g.p, entrance - g.p, 0.38).distance(entrance) < 0.01);
        }
        assert_eq!(g.parcels, 3);
    }
    #[test]
    fn shop_stamps_are_unique_across_both_sides_of_the_street() {
        let mut g = Game::default();
        for i in 0..SHOPS.len() {
            g.p = pt(shop_x(i), 94. + if i < 12 { -17.3 } else { 17.3 });
            g.request_interaction();
            assert_eq!(g.stamps.count_ones(), i as u32 + 1);
            if i + 1 == SHOPS.len() {
                assert!(g.toast.contains("全部印章"));
            }
            g.bike = true;
            g.request_interaction();
            assert_eq!(g.stamps.count_ones(), i as u32 + 1);
            assert!(g.bike && !g.vehicle_action_active());
            g.bike = false;
        }
        g.reset_round(false);
        assert_eq!(g.stamps, 0);
    }

    #[test]
    fn all_shopfronts_open_onto_the_east_gate_street() {
        let s = world();
        let from = pt(380., 94.);
        assert!(slide(&s.walls, from, pt(220., 0.), 2.2).distance(pt(600., 94.)) < 0.01);
        for (i, (name, _)) in SHOPS.iter().enumerate() {
            let begin = pt(shop_x(i), 94.);
            let d = Vec2::Y * if i < 12 { -17.3 } else { 17.3 };
            let g = Game {
                p: slide(&s.walls, begin, d, 0.38),
                ..Game::default()
            };
            assert_eq!(g.nearby(), Some(Service::Shop(i)), "{name} {:?}", g.p);
            assert!(slide(&s.walls, g.p, -d, 0.38).distance(begin) < 0.01);
        }
        assert!(board_tiles(&s.boards).all(|(i, _)| i < 128));
    }
    #[test]
    fn local_landmarks_follow_player_corrections() {
        let c = PLACES[CAINIAO].center;
        assert!(PLACES[12].center.y < c.y && c.y < PLACES[42].center.y);
        let d = PLACES[35].center;
        let south_lab = PLACES[zhiyuan::LABS[2]];
        assert!(
            d.x > 84.
                && d.x < PLACES[26].center.x
                && d.y > south_lab.approach().y
                && d.y < PLACES[25].center.y
        );
        assert!(PLACES[37].center.x > PLACES[36].center.x);
        // September 2026 arrival plan: 12 above 13, 14 to their southwest.
        let [north, south, west] = [39, 40, 42].map(|i| PLACES[i].center);
        assert!(north.y < south.y && (north.x - south.x).abs() < 5.);
        assert!(west.x < c.x && south.x > c.x && west.y > north.y);
    }
    #[test]
    fn a1_has_two_separate_services_and_no_northern_pickup() {
        let scene = world();
        let [west, east] = [RESTAURANT, CAINIAO].map(|i| PLACES[i]);
        assert_eq!(west.center.x + west.width * 0.5, A1.center.x);
        assert_eq!(east.center.x - east.width * 0.5, A1.center.x);
        assert_eq!(west.approach().y, east.approach().y);
        assert_eq!(west.depth, east.depth);
        assert_eq!(west.width + east.width, A1.width);
        assert!(!clear(&scene.walls, A1.center, 0.35));
        for unit in [west, east] {
            assert!(clear(&scene.walls, unit.approach(), 2.2));
            let sign = scene.boards.iter().find(|b| b.text == unit.name).unwrap();
            assert_eq!(sign.center.x, unit.center.x);
        }
        let old = pt(-323., -127.);
        assert!(!ceiling(old));
        assert!(clear(&scene.walls, old, 0.4));
        assert_eq!(
            Game {
                p: old,
                ..Game::default()
            }
            .nearby(),
            None
        );
    }
}
