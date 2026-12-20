//! Campus signage. All decals share a baked texture, including the woven
//! panels. Mesh positions use the same axes as the supporting structures.
use super::*;
use zhiyuan::PLACES;

const SIZE: f32 = 2048.;
const BLUE: u32 = 0x00489b;
const AMBER: u32 = 0xfbc641;
const DARK: u32 = 0x12314a;
const METAL: u32 = 0x69777b;
const STONE: u32 = 0x9d9a90;
const GATE_NAME: Rect = Rect::new(0., 0., 1536., 176.);
const NORTH: Rect = Rect::new(1536., 0., 256., 176.);
const SOUTH: Rect = Rect::new(1792., 0., 256., 176.);
const SCREEN: Rect = Rect::new(0., 176., 1024., 568.);
const LIB: Rect = Rect::new(1024., 176., 1024., 128.);
const MEAL: Rect = Rect::new(1024., 304., 1024., 96.);
const SPORT: Rect = Rect::new(1024., 400., 1024., 96.);
const SPIRIT: Rect = Rect::new(1024., 496., 1024., 96.);
const FIELD: Rect = Rect::new(1024., 592., 1024., 144.);
const FLAG: [Rect; 2] = [
    Rect::new(0., 760., 192., 768.),
    Rect::new(192., 760., 192., 768.),
];
const GUIDE: [Rect; 2] = [
    Rect::new(768., 760., 384., 768.),
    Rect::new(1152., 760., 384., 768.),
];
const CREST: Rect = Rect::new(1536., 760., 512., 512.);
const DORM: Rect = Rect::new(1536., 1280., 512., 240.);
const SIDE: Rect = Rect::new(0., 1536., 1024., 128.);
const STUDY: Rect = Rect::new(1024., 1536., 1024., 128.);
const CAMPUS: Rect = Rect::new(0., 1664., 1504., 160.);
const POST: Rect = Rect::new(1504., 1664., 544., 160.);
const NOTICE: Rect = Rect::new(0., 1824., 1024., 224.);
const BO: Rect = Rect::new(1024., 1824., 1024., 224.);
fn fill(r: Rect, n: u32) {
    draw_rectangle(r.x, r.y, r.w, r.h, c(n));
}

fn atlas() -> RenderTarget {
    #[cfg(local_marks)]
    let mark = Texture2D::from_file_with_format(
        include_bytes!("../assets/whut-mark.png"),
        Some(ImageFormat::Png),
    );
    #[cfg(local_marks)]
    let name = Texture2D::from_file_with_format(
        include_bytes!("../assets/whut-signature.png"),
        Some(ImageFormat::Png),
    );
    let font = load_ttf_font_from_bytes(include_bytes!("../assets/campus.ttf")).unwrap();
    let rt = render_target(SIZE as u32, SIZE as u32);
    set_camera(&Camera2D {
        render_target: Some(rt.clone()),
        ..Camera2D::from_display_rect(Rect::new(0., 0., SIZE, SIZE))
    });
    clear_background(c(DARK));
    let mut words = vec![];
    let mut print = |s: &str, x: f32, y: f32, size: f32, color: u32| {
        words.push((s.to_string(), x, y, size, color))
    };
    #[cfg(not(local_marks))]
    let emblem = |x: f32, y: f32, w: f32| {
        // An original lake-and-bridge pictogram for public builds.
        let r = w * 0.46;
        draw_circle(x, y, r, c(DARK));
        draw_circle(x, y - r * 0.41, r * 0.19, c(AMBER));
        for i in -12..12 {
            let arch = |j: i32| {
                let u = j as f32 / 12.;
                pt(x + r * u * 0.78, y + r * (0.45 * u * u - 0.07))
            };
            let (a, b) = (arch(i), arch(i + 1));
            draw_line(a.x, a.y, b.x, b.y, r * 0.093, WHITE);
        }
        for i in [0.25, 0.47] {
            let q = r * (0.78 - i);
            draw_line(x - q, y + r * i, x + q, y + r * i, 0.073 * r, c(0x75c6d1));
        }
    };
    #[cfg(local_marks)]
    let emblem = |x: f32, y: f32, w: f32| {
        // Sample only the round mark within the original standard-colour sheet.
        draw_texture_ex(
            &mark,
            x - w * 0.5,
            y - w * 0.5,
            WHITE,
            DrawTextureParams {
                dest_size: Some(pt(w, w)),
                source: Some(Rect::new(42., 61.5, 225., 225.)),
                ..Default::default()
            },
        );
    };
    #[cfg(not(local_marks))]
    let mut titles = Vec::new();
    #[cfg(not(local_marks))]
    let mut signature = |x: f32, y: f32, h: f32| {
        emblem(x - h * 2.02, y, h * 0.91);
        titles.push((
            "武汉理工大学".to_string(),
            x + h * 0.47,
            y + h * 0.24,
            h * 0.65,
            0xfff4de,
        ));
    };
    #[cfg(local_marks)]
    let signature = |x: f32, y: f32, h: f32| {
        let w = h * name.width() / name.height();
        draw_texture_ex(
            &name,
            x - w * 0.5,
            y - h * 0.5,
            WHITE,
            DrawTextureParams {
                dest_size: Some(pt(w, h)),
                ..Default::default()
            },
        );
    };
    let rule = |r: Rect, n: u32| {
        for y in [r.y + 8., r.y + r.h - 11.] {
            draw_rectangle(r.x + 11., y, r.w - 22., 3., c(n));
        }
    };
    fill(GATE_NAME, 0x263e50);
    rule(GATE_NAME, 0xbcab7f);
    for x in [44., 1492.] {
        for y in [34., 142.] {
            draw_circle(x, y, 5., c(0xe0d0ad));
            draw_circle(x + 1., y + 2., 3., c(0x8c8874));
        }
    }
    signature(525., 88., 136.);
    draw_rectangle(920., 36., 3., 104., c(0xbcab7f));
    print("南 湖 校 区", 1198., 101., 65., 0xffedc5);
    print("N A N H U    C A M P U S", 1198., 139., 20., 0xf2e6d0);
    for (r, s) in [(NORTH, "雄楚门"), (SOUTH, "卓越门")] {
        fill(r, 0x384754);
        rule(r, 0xa99c79);
        print(s, r.center().x, 110., 61., 0xf9dca0);
    }
    // LED screen over the open passage of the teaching building.
    for i in 0..71 {
        let t = i as f32 / 70.;
        draw_rectangle(
            0.,
            176. + i as f32 * 8.,
            1024.,
            8.,
            Color::new(0.023, 0.073 + t * 0.06, 0.16 + t * 0.12, 1.),
        );
    }
    for j in 0..13 {
        let mut last = pt(0., 0.);
        for i in 0..=32 {
            let t = i as f32 / 32.;
            let p = pt(
                1024. * t,
                640. + (5.8 * t - 0.94).sin() * 52. + j as f32 * (3.4 + t * 2.),
            );
            if i != 0 {
                draw_line(
                    last.x,
                    last.y,
                    p.x,
                    p.y,
                    if j == 0 { 5. } else { 1.7 },
                    if j == 0 { c(AMBER) } else { c(0x358abc) },
                );
            }
            last = p;
        }
    }
    print("厚德博学  追求卓越", 512., 548., 98., 0xffe6a9);
    for (r, n) in [
        (LIB, 0x203d4c),
        (SIDE, 0x163e56),
        (FIELD, BLUE),
        (CAMPUS, 0x0c437a),
    ] {
        fill(r, n);
        rule(r, 0xdda94a);
    }
    signature(1286., 240., 89.);
    draw_rectangle(1540., 205., 3., 70., c(AMBER));
    print("南湖图书馆", 1772., 249., 60., 0xffe6b8);
    print("N A N H U    L I B R A R Y", 1772., 281., 20., 0xfff4de);
    signature(512., 1600., 100.);
    signature(518., 1744., 120.);
    print("南 湖 校 区", 1126., 1763., 57., 0xffdf9f);
    signature(1316., 664., 104.);
    print("南 湖 体 育 场", 1792., 686., 57., 0xffffff);
    for (r, s) in [
        (MEAL, "珍惜粮食    践行光盘行动"),
        (SPORT, "无 运 动    不 理 工"),
        (SPIRIT, "真材实料    筑基强国"),
        (STUDY, "厚 德 博 学    追 求 卓 越"),
    ] {
        fill(r, 0xb32421);
        rule(r, 0xd85c48);
        for x in [r.x + 25., r.x + r.w - 25.] {
            for y in [r.y + 19., r.y + r.h - 19.] {
                draw_circle(x, y, 5., c(0xe9d4ab));
                draw_circle(x, y, 2.5, c(0x532822));
            }
        }
        print(s, r.center().x, r.center().y + 21., 58., 0xfff3d4);
    }
    for (i, word) in ["厚德博学", "追求卓越"].iter().enumerate() {
        let r = FLAG[i];
        let x = r.center().x;
        fill(r, BLUE);
        for dy in [8., 752.] {
            draw_rectangle(r.x, r.y + dy, r.w, 8., c(AMBER));
        }
        draw_circle(x, 879., 74., WHITE);
        #[cfg(not(local_marks))]
        emblem(x, 879., 140.);
        #[cfg(local_marks)]
        draw_texture_ex(
            &name,
            x - 70.,
            809.,
            WHITE,
            DrawTextureParams {
                source: Some(Rect::new(0., 0., 92., 93.)),
                dest_size: Some(pt(140., 140.)),
                ..Default::default()
            },
        );
        print("W U T", x, 1485., 33., 0xffde93);
        for (j, ch) in word.chars().enumerate() {
            let (y, step, size) = (1063., 117., 91.);
            print(&ch.to_string(), x, y + j as f32 * step, size, 0xfff9e2);
        }
    }
    fill(CREST, 0xffffff);
    emblem(1792., 1016., 486.);
    fill(DORM, 0xefefea);
    draw_rectangle(1536., 1280., 512., 12., c(AMBER));
    draw_rectangle(1536., 1506., 512., 14., c(BLUE));
    emblem(1644., 1400., 158.);
    print("学生公寓", 1858., 1398., 50., BLUE);
    print("STUDENT RESIDENCE", 1858., 1443., 20., DARK);
    fill(POST, BLUE);
    signature(1776., 1744., 95.);
    fill(NOTICE, 0xeeeae0);
    emblem(124., 1936., 181.);
    print("武汉理工大学", 588., 1927., 77., BLUE);
    print("WUHAN UNIVERSITY OF TECHNOLOGY", 588., 2000., 31., DARK);
    fill(BO, 0x283d48);
    rule(BO, 0xb39d77);
    signature(1278., 1936., 91.);
    print("博学主楼", 1775., 1945., 77., 0xffdb92);
    print("BOXUE  BUILDING", 1775., 2003., 31., 0xece8dc);

    for (i, r) in GUIDE.into_iter().enumerate() {
        fill(r, 0xf0efe9);
        draw_rectangle(r.x, r.y, r.w, 125., c(BLUE));
        signature(r.center().x, r.y + 61., 64.);
        draw_rectangle(r.x, r.y + 122., r.w, 9., c(AMBER));
        print("南湖校区", r.x + 113., r.y + 195., 40., DARK);
        print("NANHU", r.x + 300., r.y + 191., 24., BLUE);
        let rows = if i == 0 {
            [
                ("博学主楼", "Boxue Building", 0.),
                ("智园", "Zhiyuan", -1.),
                ("雄楚门", "Xiongchu Gate", 1.),
                ("越园", "Yueyuan", 1.),
            ]
        } else {
            [
                ("南湖图书馆", "Nanhu Library", 0.),
                ("厚德广场", "Houde Square", 0.),
                ("文荟东门", "Wenhui East Gate", -1.),
                ("卓越门", "Zhuoyue Gate", 0.),
            ]
        };
        for (j, (cn, en, arrow)) in rows.into_iter().enumerate() {
            let y = r.y + 223. + j as f32 * 123.;
            draw_rectangle(r.x + 21., y, r.w - 42., 2.5, c(0xa7b4bd));
            let o = pt(r.x + 58., y + 60.);
            draw_circle(o.x, o.y, 31., c(BLUE));
            let forward = if arrow == 0. {
                -Vec2::Y
            } else {
                Vec2::X * arrow
            };
            let tip = o + forward * 16.;
            for end in [
                o - forward * 18.,
                o + forward.perp() * 15.,
                o - forward.perp() * 15.,
            ] {
                draw_line(tip.x, tip.y, end.x, end.y, 7., WHITE);
            }
            print(cn, r.x + 225., y + 60., 41., DARK);
            print(en, r.x + 225., y + 97., 23., 0x355a73);
        }
        draw_rectangle(r.x, r.y + 734., r.w, 34., c(BLUE));
    }
    #[cfg(not(local_marks))]
    {
        signature(512., 315., 131.);
        words.extend(titles);
    }
    // Preload the exact words before any text is batched. The physical atlas
    // can grow while rasterizing, invalidating glyph UVs from pending draws.
    let glyphs: Vec<char> = words.iter().flat_map(|a| a.0.chars()).collect();
    let px = 48;
    font.populate_font_cache(&glyphs, (px as f32 * screen_dpi_scale()).ceil() as u16);
    for (text, x, y, sz, col) in words {
        let scale = sz / px as f32;
        let dx = measure_text(&text, Some(&font), px, scale).width * 0.5;
        draw_text_ex(
            &text,
            x - dx,
            y,
            TextParams {
                font: Some(&font),
                font_size: px,
                font_scale: scale,
                color: c(col),
                ..Default::default()
            },
        );
    }
    // Finish on a managed texture. The temporary font owns its own GL
    // texture and deletes it on drop, so it must no longer be bound.
    #[cfg(local_marks)]
    signature(512., 315., 131.);
    #[cfg(not(local_marks))]
    draw_rectangle(0., 0., 1., 1., c(DARK));
    set_default_camera();
    finish_texture(&rt);
    rt
}

// The signs span a few metres to hundreds of metres of viewing distance.
// All sign targets are power-of-two, single-sampled, and baked only once.
pub fn finish_texture(rt: &RenderTarget) {
    let id = rt.texture.raw_miniquad_id();
    // SAFETY: called on the render thread after the target pass has ended.
    // No other macroquad calls or retained references while the backend is borrowed.
    let gl = unsafe { macroquad::window::get_internal_gl() };
    gl.quad_context.texture_generate_mipmaps(id);
    gl.quad_context.texture_set_filter(
        id,
        FilterMode::Linear,
        macroquad::miniquad::MipmapFilterMode::Linear,
    );
}

const PYLONS: [(f32, f32); 3] = [(-16.8, -123.), (26.2, -169.), (-25., -191.)];

const FLAG_HEIGHT: f32 = 4.76;
const POLE_REACH: f32 = 0.52;
const DROP: f32 = 2.85;
const SIDEWAYS: f32 = std::f32::consts::FRAC_PI_2;
const GATES: [(Vec2, f32, Rect); 2] = [(landmarks::SOUTH, 0., SOUTH), (GATE, PI * 0.25, NORTH)];

pub fn fixtures(s: &mut Scene) {
    debug_assert_eq!(s.origin, Vec3::ZERO);
    debug_assert_eq!(s.yaw, 0.);
    // Mount the hall banners between the two projecting masonry fins.
    for i in life::DINING_HALLS {
        let b = PLACES[i];
        let front = b.center.y + b.depth * 0.5;
        for side in [-1., 1.] {
            for dy in [-0.65, 0.65] {
                let x = b.center.x + side * 9.83;
                let y = 8.74 + dy;
                s.cube(x, y, front + 1.71, 0.125, 0.125, 0.48, METAL);
                s.rod(
                    vec3(x, y, front + 1.935),
                    vec3(b.center.x + side * 8.18, y, front + 1.92),
                    0.017,
                    0.018,
                    0xe9dec5,
                    5,
                );
            }
        }
    }
    // Hang banners on the building fabric above the fourth floor.
    {
        let b = PLACES[27];
        s.origin = xyz(b.center, 0.);
        s.yaw = b.angle;
        for k in [-1., 1.] {
            s.cube(
                6.75 * k,
                14.52,
                b.depth * 0.5 + 0.76,
                0.069,
                1.5,
                1.62,
                METAL,
            );
        }
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
    }
    for (x, z) in PYLONS {
        s.wall(x, z, 1.85, 0.72);
        s.cube(x, 0.12, z, 1.89, 0.24, 0.75, STONE);
        s.cube(x, 1.86, z, 1.63, 3.28, 0.28, DARK);
        for side in [-1., 1.] {
            s.cube(x + side * 0.816, 1.87, z, 0.057, 3.35, 0.39, METAL);
            for dz in [-0.27, 0.27] {
                let p = vec3(x + side * 0.76, 0.24, z + dz);
                s.rod(p, p + Vec3::Y * 0.05, 0.038, 0.035, METAL, 6);
            }
        }
        s.cube(x, 3.53, z, 1.74, 0.085, 0.45, METAL);
    }
    for k in [-1., 1.] {
        for z in boxue::MAST_Z {
            let x = boxue::MAST_X * k;
            for y in [
                FLAG_HEIGHT - DROP * 0.5 - 0.02,
                FLAG_HEIGHT + DROP * 0.5 + 0.02,
            ] {
                s.cube(x - k * POLE_REACH, y, z, 1.19, 0.039, 0.052, METAL);
                s.cube(x, y, z, 0.268, 0.103, 0.273, 0x48525a);
            }
        }
        // Keep the header beneath the bronze beams, over the sliding doors.
        s.origin = xyz(library::CENTER, 0.);
        s.cube(
            0.,
            library::SIGN_HEIGHT,
            k * library::SIGN_Z,
            8.95,
            1.19,
            0.23,
            0x2f424b,
        );
        s.origin = Vec3::ZERO;
        // The sign on the rear of the guard shelter sits above the window.
        for (p, angle, _) in GATES {
            s.origin = xyz(p, 0.);
            s.yaw = angle;
            for x in [-21., 21.] {
                s.cube(x, 4.63, 2.54 * k, 3.29, 2.01, 0.165, METAL);
            }
            s.yaw = 0.;
            s.origin = Vec3::ZERO;
        }
        // Rails along the front of each stadium stand.
        s.origin = xyz(STADIUM, 0.);
        s.yaw = landmarks::TRACK_ANGLE;
        let x = sports::FENCE * k;
        for i in -16..=16 {
            s.cube(x, 1.31, i as f32 * 3.96, 0.095, 2.62, 0.092, METAL);
        }
        for y in [0.46, 2.18, 2.62] {
            s.cube(x, y, 0., 0.1, 0.11, 126.8, METAL);
        }
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
    }
}

struct FabricPoint {
    index: usize,
    z: f32,
    phase: f32,
    front: f32,
    back: f32,
}
pub struct Signs {
    mesh: Mesh,
    flags: Vec<FabricPoint>,
    _atlas: Option<RenderTarget>,
}
fn uv(rect: Rect, u: f32, v: f32) -> Vec2 {
    pt(
        (rect.x + 1.5 + (rect.w - 3.) * u) / SIZE,
        1. - (rect.y + 1.5 + (rect.h - 3.) * v) / SIZE,
    )
}
fn axis(yaw: f32) -> Vec3 {
    xyz(dir(yaw).perp(), 0.)
}
impl Signs {
    pub fn bake() -> Self {
        let rt = atlas();
        let mut signs = Self::build();
        signs.mesh.texture = Some(rt.texture.clone());
        signs._atlas = Some(rt);
        signs
    }
    fn panel(&mut self, src: Rect, pos: Vec3, yaw: f32, w: f32, h: f32) {
        self.strip(src, pos, yaw, pt(w, h), false);
    }
    fn cloth(&mut self, src: Rect, pos: Vec3, yaw: f32, w: f32, h: f32) {
        self.strip(src, pos, yaw, pt(w, h), true);
    }
    fn strip(&mut self, src: Rect, pos: Vec3, yaw: f32, size: Vec2, cloth: bool) {
        let along = axis(yaw);
        let normal = along.cross(Vec3::Y);
        let n = if cloth { 20 } else { 1 };
        let first = self.mesh.vertices.len() as u16;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let sag = (t * PI).sin();
            let ripple = (t * 36. + pos.x).sin();
            let shift = if cloth {
                normal * (0.025 + 0.076 * ripple) * sag - Vec3::Y * sag * 0.097
            } else {
                Vec3::ZERO
            };
            for v in [0., 1.] {
                let p = pos + shift + along * (size.x * (t - 0.5)) + Vec3::Y * size.y * (0.5 - v);
                let shade = if cloth {
                    0.92 + 0.07 * ripple - 0.035 * v
                } else {
                    1. - 0.064 * v
                };
                self.mesh.vertices.push(Vertex::new2(
                    p,
                    uv(src, t, v),
                    Color::new(shade, shade, shade, 1.),
                ));
            }
            if i > 0 {
                let a = first + (i - 1) * 2;
                self.mesh
                    .indices
                    .extend([a, a + 1, a + 2, a + 1, a + 3, a + 2]);
            }
        }
    }
    fn flag(&mut self, src: Rect, x: f32, z: f32) {
        let a = self.mesh.vertices.len() as u16;
        let n = 9;
        for j in 0..=n {
            let t = j as f32 / n as f32;
            for u in [0., 1.] {
                let p = vec3(
                    x + (u - 0.5) * (DROP * 0.25),
                    FLAG_HEIGHT + (0.5 - t) * DROP,
                    z,
                );
                let phase = x * 0.39 + z * 1.43 + u * 0.37 + 5. * t;
                self.flags.push(FabricPoint {
                    index: self.mesh.vertices.len(),
                    z,
                    phase,
                    front: uv(src, u, t).x,
                    back: uv(src, 1. - u, t).x,
                });
                self.mesh
                    .vertices
                    .push(Vertex::new2(p, uv(src, u, t), WHITE));
            }
            if j > 0 {
                let i = a + (j - 1) * 2;
                self.mesh
                    .indices
                    .extend([i, i + 2, i + 1, i + 1, i + 2, i + 3]);
            }
        }
    }
    fn wind(&mut self, time: f32, camera_z: f32) {
        for &FabricPoint {
            index,
            z,
            phase,
            front,
            back,
        } in &self.flags
        {
            let v = &mut self.mesh.vertices[index];
            // Reverse the print on the other side, keeping the physical fabric continuous.
            v.uv.x = if camera_z < z { back } else { front };
            let t = (v.position.y - FLAG_HEIGHT) / DROP;
            let wave = (phase + time * 2.49).sin();
            v.position.z = z + (0.5 - t.abs()) * (wave * 0.14 + 0.065 * (time * 1.77 + z).sin());
            let k = (235. + 15. * wave) as u8;
            v.color = [k, k, k, 255];
        }
    }
    pub fn draw(&mut self, time: f32, camera_z: f32) {
        self.wind(time, camera_z);
        draw_mesh(&self.mesh);
    }

    fn medallion(&mut self, p: Vec3, yaw: f32, diameter: f32) {
        let a = self.mesh.vertices.len() as u16;
        self.mesh
            .vertices
            .push(Vertex::new2(p, uv(CREST, 0.5, 0.5), WHITE));
        for i in 0..=32 {
            let (s, c) = (i as f32 * TAU / 32.).sin_cos();
            let q = p + (axis(yaw) * c + Vec3::Y * s) * diameter * 0.5;
            self.mesh.vertices.push(Vertex::new2(
                q,
                uv(CREST, 0.5 + 0.5 * c, 0.5 - 0.5 * s),
                WHITE,
            ));
            if i > 0 {
                self.mesh.indices.extend([a, a + i, a + i + 1]);
            }
        }
    }
    fn build() -> Self {
        let mut out = Self {
            mesh: Mesh {
                vertices: vec![],
                indices: vec![],
                texture: None,
            },
            flags: vec![],
            _atlas: None,
        };
        for (location, yaw, panel) in GATES {
            let base = xyz(location, 0.);
            for front in [yaw, yaw + PI] {
                let normal = axis(front).cross(Vec3::Y);
                out.panel(
                    GATE_NAME,
                    base + normal * 1.91 + Vec3::Y * 7.,
                    front,
                    18.74,
                    2.12,
                );
                for side in [-1., 1.] {
                    let q = base + axis(front) * (21. * side) + normal * 2.66 + Vec3::Y * 4.63;
                    out.panel(panel, q, front, 3.23, 1.94);
                }
            }
        }
        // Outer faces of Wenhui's two gates, only the inner faces have the gate name.
        for (idx, yaw) in [(36, -SIDEWAYS), (38, SIDEWAYS)] {
            let pos = xyz(PLACES[idx].center, 5.26) + axis(yaw).cross(Vec3::Y) * 1.055;
            out.panel(SIDE, pos, yaw, 7.94, 0.97);
        }
        for (x, z) in PYLONS {
            out.panel(GUIDE[0], vec3(x, 1.86, z + 0.17), 0., 1.57, 3.21);
            out.panel(GUIDE[1], vec3(x, 1.86, z - 0.17), PI, 1.57, 3.21);
        }
        out.panel(
            SCREEN,
            vec3(0., boxue::SCREEN_Y, boxue::SCREEN_Z + 0.025),
            0.,
            12.92,
            8.75,
        );
        out.panel(
            BO,
            vec3(0., boxue::LINTEL_Y + 1.04, boxue::SCREEN_Z - 0.29),
            0.,
            10.12,
            1.82,
        );
        for (n, k) in [-1., 1.].into_iter().enumerate() {
            for (i, z) in boxue::MAST_Z.into_iter().enumerate() {
                out.flag(FLAG[(i + n) % 2], k * (boxue::MAST_X - POLE_REACH), z);
            }
            let yaw = if k > 0. { 0. } else { PI };
            out.panel(
                LIB,
                xyz(library::CENTER, library::SIGN_HEIGHT)
                    + Vec3::Z * (library::SIGN_Z + 0.133) * k,
                yaw,
                8.83,
                1.1,
            );
            // Grandstand ribbons attach to the rail and the canopy truss.
            let yaw = SIDEWAYS * k + landmarks::TRACK_ANGLE;
            let rail = xyz(landmarks::track(pt(k * (sports::FENCE - 0.09), 0.)), 1.32);
            out.panel(FIELD, rail, yaw, 15.87, 1.72);
            for side in [-1., 1.] {
                out.cloth(
                    if side * k > 0. { SPORT } else { SPIRIT },
                    rail + axis(landmarks::TRACK_ANGLE).cross(Vec3::Y) * side * 29.,
                    yaw,
                    23.,
                    1.73,
                );
            }
            let lip = sports::fascia(k);
            let beam = xyz(landmarks::track(pt(k * (lip.x - 0.11), 0.)), lip.y - 0.65);
            out.panel(CAMPUS, beam, yaw, 12.2, 1.14);
        }
        for i in life::DINING_HALLS {
            let b = PLACES[i];
            let front = b.center.y + b.depth * 0.5;
            out.cloth(MEAL, vec3(b.center.x, 8.74, front + 1.92), 0., 16.45, 1.39);
            out.medallion(vec3(b.center.x - 6.72, 6.43, front + 1.87), 0., 1.47);
        }
        for i in buildings::dorm_ids() {
            let b = PLACES[i];
            let u = axis(b.angle);
            let n = u.cross(Vec3::Y);
            let e = residence::entry(i);
            if e.label <= 0. {
                out.panel(DORM, xyz(e.point(-4.34, 0.52), 1.87), e.yaw, 1.19, 0.56);
            }
            if i == 27 {
                let center = xyz(b.center, 14.52) + n * (b.depth * 0.5 + 1.57);
                out.cloth(STUDY, center, b.angle, 13.52, 1.37);
            }
        }
        for &p in &street::POSTS {
            out.panel(POST, xyz(p, 1.68) - Vec3::Z * 1.35, PI, 2.27, 0.66);
            out.panel(NOTICE, xyz(p, 0.61) + Vec3::X * 1.65, -SIDEWAYS, 2.1, 0.46);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_batch_has_valid_sign_surfaces() {
        let signs = Signs::build();
        let m = signs.mesh;
        assert!(m.indices.len() < 5000);
        assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
        assert!(m.vertices.iter().all(|v| v.position.is_finite()
            && v.uv.cmpge(Vec2::ZERO).all()
            && v.uv.cmple(Vec2::ONE).all()));
        for face in m.indices.as_chunks::<3>().0 {
            let p = |i: usize| m.vertices[face[i] as usize].position;
            assert!((p(1) - p(0)).cross(p(2) - p(0)).length() > 1e-6);
        }
    }
    #[test]
    fn both_sides_read_correctly_and_poles_anchor_the_cloth() {
        let mut signs = Signs::build();
        signs.wind(1., 0.);
        let pos = |s: &Signs, i: usize| s.mesh.vertices[s.flags[i].index].position;
        let uv = |s: &Signs, i: usize| s.mesh.vertices[s.flags[i].index].uv;
        let top = pos(&signs, 0);
        let middle = pos(&signs, 10);
        assert!(uv(&signs, 0).x < uv(&signs, 1).x);
        signs.wind(1.8, -300.);
        assert!(uv(&signs, 0).x > uv(&signs, 1).x);
        assert!(pos(&signs, 0).distance(top) < 0.0001);
        assert!(pos(&signs, 10).distance(middle) > 0.001);
    }
    #[test]
    fn guide_bases_are_solid_and_stay_clear_of_doorways() {
        let scene = world();
        for (x, z) in PYLONS {
            assert!(!clear(&scene.walls, pt(x, z), 0.1));
            assert!(clear(&scene.walls, pt(x, z + 2.), 0.4));
        }
        for p in PLACES {
            assert!(clear(&scene.walls, p.approach(), 0.38), "{}", p.name);
        }
    }
}
