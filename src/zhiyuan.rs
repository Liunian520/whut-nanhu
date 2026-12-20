//! Shared campus destinations. The first 14 entries form the Zhiyuan inset.
use super::*;
#[derive(Clone, Copy)]
pub struct Place {
    pub name: &'static str,
    pub center: Vec2,
    pub width: f32,
    pub depth: f32,
    pub angle: f32,
    pub residence: Option<usize>,
}
const fn place(name: &'static str, x: f32, z: f32, w: f32, d: f32, angle: f32) -> Place {
    Place {
        name,
        center: Vec2::new(x, z),
        width: w,
        depth: d,
        angle,
        residence: None,
    }
}
// A1 has a single footprint, with separate destinations on either side.
pub const A1: Place = place("A1", -354., -27., 55., 30., 0.);
pub const CAINIAO: usize = 34;
pub const RESTAURANT: usize = 41;
const fn a1_half(name: &'static str, side: f32) -> Place {
    place(
        name,
        A1.center.x + side * A1.width * 0.25,
        A1.center.y,
        A1.width * 0.5,
        A1.depth,
        A1.angle,
    )
}
pub const LABS: [usize; 3] = [43, 44, 45];
// F1–F5 are survey IDs, never displayed as official building numbers.
pub const EAST: [usize; 5] = [46, 47, 48, 49, 50];
pub const LAB_NAME: &str = "工科实验楼";
// Use the corresponding wing for both the facade and the navigation target.
// The long eastern building faces the road on its east side.
const fn academic(name: &'static str, wing: buildings::Wing, east: bool) -> Place {
    let (w, d, a) = if east {
        (wing.size.y, wing.size.x, -std::f32::consts::FRAC_PI_2)
    } else {
        (wing.size.x, wing.size.y, wing.angle)
    };
    place(name, wing.center.x, wing.center.y, w, d, a)
}
pub const BRIDGE: usize = 51;
pub const PLACES: [Place; 52] = residences([
    place("智园宿舍", -395., 81., 0., 0., 0.),
    // Nanhu 56889, 4470 px R and B. Dimensions refer to the main
    // rectangles, excluding separate stair returns and canopy projections.
    place("智园1舍", -567., -184., 46., 16., -0.19),
    place("智园2舍", -549., -157., 50., 16.5, -0.19),
    place("智园3舍", -531.5, -118., 54.5, 16.3, -0.19),
    place("智园4舍", -513.5, -87., 53., 16.5, -0.19),
    place("智园5舍", -496., -49.5, 54.8, 16.3, -0.19),
    place("智园6舍", -478.5, -18., 55.5, 16.5, -0.19),
    place("智园7舍", -461., 18.5, 54.5, 15.8, -0.19),
    place("智园8舍", -494.5, -205., 48., 16.2, -0.19),
    place("智园9舍", -419., -221., 64.0, 19.0, -0.19),
    place("智园10舍", -442., -176., 51.0, 18.0, -0.19),
    place("智园11舍", -460., -135., 49.0, 17.0, -0.19),
    place("智苑食堂", -353.0, -81.0, 75.0, 45.0, 0.0),
    place("教育超市", -450.0, 50.0, 57.0, 17.0, -0.19),
    place("慧园1舍", -476., 189.9, 63.7, 17., -0.19),
    place("慧园2舍", -484., 229.7, 64.6, 17.7, -0.19),
    place("慧园3舍", -495., 272.5, 61.5, 18.3, -0.19),
    place("慧园4舍", -495., 314., 66.7, 17.8, -0.19),
    place("慧园5舍", -497.5, 357.5, 69.7, 18.2, -0.19),
    place("慧园6舍", -487., 397., 71., 18.9, -0.19),
    // L face, two aligned west gables and staggered eastern parapets.
    place("越园1舍", 315.5, 119.2, 85.6, 18.4, 0.0),
    place("越园2舍", 311.6, 165., 78.6, 18.3, 0.0),
    place("越园3舍", 320., 215., 96.0, 19.0, 0.0),
    place("越园4舍", 308., 259., 72.0, 20.0, 0.0),
    place("越园5舍", 308., 303., 72.0, 20.0, 0.0),
    place("越园6舍", 303., 347., 67.0, 19.0, 0.0),
    place("越园7舍", 302., 391., 65.0, 19.0, 0.0),
    place("卓园1舍", 305., 429., 70.0, 20.0, 0.0),
    place("卓园2舍", 304., 477., 67.0, 20.0, 0.0),
    place("卓园3舍", 302., 525., 65.0, 20.0, 0.0),
    place("卓园4舍", 299., 572., 60.0, 20.0, 0.0),
    place("卓园5舍", 297., 621., 58.0, 20.0, 0.0),
    place("慧苑食堂", -462., 141., 57., 44., 0.0),
    place("越苑食堂", 428.0, 10.0, 49.0, 76.0, 0.0),
    a1_half("菜鸟驿站", 1.),
    // D4 is tentative. Use only the narrow blue roof on the north of the lot.
    place("多多驿站", 158., 308., 52., 16., 0.),
    place("文荟东门", 416., 94., 0., 0., 0.),
    place("东门美食街", 485., 94., 0., 0., 0.),
    place("文荟西门", -504., 94., 0., 0., 0.),
    // South wings. The north wings and returns use the same reference
    // frame as the entrances in residence::zhiyuan_court.
    place("智园12舍", -283.1, -52.8, 46.8, 18.4, 0.0),
    place("智园13舍", -284.1, 29.1, 46.6, 18.6, 0.0),
    a1_half("智园餐厅", -1.),
    place("智园14舍", -354., 27., 51., 18., 0.),
    academic("工科实验楼（土建学院）", buildings::ACADEMIC[18], false),
    academic(LAB_NAME, buildings::ACADEMIC[21], true),
    academic(LAB_NAME, buildings::ACADEMIC[22], false),
    academic("资环学院", buildings::ACADEMIC[4], false),
    academic("化工学院", buildings::ACADEMIC[2], false),
    academic("物力学院", buildings::ACADEMIC[0], false),
    academic("艺设学院", buildings::ACADEMIC[11], false),
    academic("大学生创业园", buildings::ACADEMIC[15], false),
    place(
        "将军桥",
        lake::CENTER.x,
        lake::CENTER.y,
        2. * lake::WIDTH,
        2. * lake::HALF_RUN,
        0.,
    ),
]);

const fn residences(mut p: [Place; 52]) -> [Place; 52] {
    let mut i = 0;
    while i < p.len() {
        if matches!(i,1..=11|14..=31|39|40|42) {
            p[i].residence = Some(i);
        }
        i += 1;
    }
    p
}

impl Place {
    pub fn along(self) -> Vec2 {
        pt(self.angle.cos(), self.angle.sin())
    }
    pub fn arrival_yaw(self) -> f32 {
        self.residence
            .map_or(self.angle, |i| residence::entry(i).yaw)
    }
    pub fn approach(self) -> Vec2 {
        if let Some(i) = self.residence {
            return residence::entry(i).approach();
        }
        if self.depth == 0. {
            return self.center;
        }
        self.center + self.along().perp() * (self.depth * 0.5 + 6.)
    }
    pub fn build(self, s: &mut Scene, levels: i32, color: u32) {
        s.origin = xyz(self.center, 0.);
        s.yaw = self.angle;
        campus::block(s, 0., 0., self.width, self.depth, levels, color);
        s.walls.pop();
        s.oriented_wall(self.center, self.angle, self.width + 0.6, self.depth + 1.5);
        let edge = self.depth * 0.5;
        s.cube(0., 3.48, edge + 1.44, 9., 0.26, 3.25, 0xe1d9cc);
        s.cube(0., 3.64, edge + 2.94, 9.42, 0.16, 0.16, 0x9bbdcd);
        for x in [-3.55, 0., 3.55] {
            s.cube(x, 3.63, edge + 2.1, 0.24, 0.08, 0.24, 0xfff4cb);
        }
        s.cube(0., 1.64, edge + 0.92, 4.68, 3.26, 0.74, 0x45748a);
        for k in [-1., 1.] {
            s.cube(k * 2.48, 1.65, edge + 1.42, 0.38, 3.3, 0.46, 0xc7c0b1);
            s.cube(k * 2.21, 1.64, edge + 1.34, 0.09, 3.26, 0.11, 0x524e46);
        }
        s.cube(0., 1.64, edge + 1.34, 0.09, 3.26, 0.11, 0x605e53);
        s.floor(0., edge + 3., 9., 6., 0.021, 0xe9deca);
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
    }
}
pub fn build(s: &mut Scene) {
    PLACES[13].build(s, 2, 0xb9b3aa);
    // B1 and B2 are survey references only. Both are intentionally unnamed
    // and have no entrance signs or entries in the destination directory.
    place("", -566., -224., 51., 15., -0.19).build(s, 5, 0xb9b3aa);
    place("", -495., -241., 52., 14., -0.19).build(s, 2, 0xc6bfac);
    for (a, b) in [
        ((-534., -249.), (-528., -200.)),
        ((-528., -200.), (-516., -165.)),
        ((-516., -165.), (-493., -119.)),
        ((-493., -119.), (-479., -103.)),
        ((-479., -103.), (-424., 6.)),
        ((-424., 6.), (-395., 76.)),
        ((-395., 76.), (-395., 87.)),
        ((-395., 76.), (-397., -110.)),
        ((-397., -110.), (-377., -224.)),
        ((-377., -224.), (-332., -246.)),
        ((-332., -246.), (-295., -241.)),
        ((-295., -241.), (-250., -217.)),
        ((-397., -110.), (-250., -110.)),
        ((-479., -103.), (-397., -110.)),
        ((-522., -183.), (-380., -208.)),
    ] {
        campus::road(s, a.into(), b.into(), 7.5);
    }
    // East-west walks meet the access lane behind 12 and 13 and the
    // service road along A1. Keep both stoops separated from the traffic.
    for (z, start) in [(52., -395.), (-31., -312.)] {
        campus::road(s, pt(start, z), pt(-250., z), 5.);
    }
    campus::road(s, pt(-396., -3.), pt(-312., -3.), 5.4);
    campus::road(s, pt(-312., -110.), pt(-312., 52.), 5.6);
    campus::road(s, pt(-396., -52.), pt(-312., -52.), 5.6);
    for z in [-90., -68., -44., -24., -4., 18., 44., 62.] {
        for x in [-404., -389.] {
            let p = pt(x, z);
            if clear(&s.walls, p, 2.)
                && !s.roads.iter().any(|r| {
                    let d = r.b - r.a;
                    p.distance(r.a + d * ((p - r.a).dot(d) / d.length_squared()).clamp(0., 1.))
                        < r.width * 0.5 + 1.
                })
            {
                s.tree(x, z, ((z + 102.) * 0.4) as i32);
            }
        }
    }
    for k in [-1., 1.] {
        s.cube(-395. + k * 8., 1.7, 76., 0.38, 3.4, 0.34, 0x536365);
        s.cube(-395. + k * 8., 3.48, 76., 0.61, 0.15, 0.51, 0xc2bda9);
    }
    s.cube(-378., 1.45, 76., 11., 2.9, 0.65, 0x565656);
    s.wall(-378., 76., 11., 0.65);
    s.cube(-378., 0.24, 76., 12., 0.48, 1.28, 0xada99d);
}
// One atlas for all signs. The same UV orientation as the two entrance signs.
pub fn signs(font: &Font) -> (Mesh, RenderTarget) {
    let atlas = render_target(512, 1024);
    set_camera(&Camera2D {
        render_target: Some(atlas.clone()),
        ..Camera2D::from_display_rect(Rect::new(0., 0., 512., 1024.))
    });
    clear_background(c(0x1d3943));
    for (i, p) in PLACES[..14].iter().enumerate() {
        let y = i as f32 * 72.;
        draw_rectangle(14., y + 9., 5., 54., c(0xc3a477));
        draw_rectangle(493., y + 9., 5., 54., c(0xc3a477));
        label(font, p.name, 256., y + 54., 50, c(0xfaefd6), true);
    }
    set_default_camera();
    let mut m = Mesh {
        vertices: vec![],
        indices: vec![],
        texture: Some(atlas.texture.clone()),
    };
    for (i, p) in PLACES[..14].iter().enumerate() {
        if i == 12 {
            continue;
        }
        let (pos, height, w, h) = if let Some(id) = p.residence {
            let e = residence::entry(id);
            (
                e.point(e.label, residence::SIGN_Z),
                residence::SIGN_Y,
                e.sign_width(),
                0.98,
            )
        } else if i == 0 {
            (pt(-378., 76.38), 1.66, 10.5, 1.92)
        } else {
            (
                p.center + p.along().perp() * (p.depth * 0.5 + 1.3),
                4.65,
                9.8,
                1.78,
            )
        };
        let mut panel = |pos: Vec2, yaw: f32, height: f32, w: f32, h: f32| {
            let first = m.vertices.len() as u16;
            for (x, y) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
                let point = xyz(
                    pos + Vec2::from_angle(yaw) * (x - 0.5) * w,
                    height + (y - 0.5) * h,
                );
                m.vertices.push(Vertex::new2(
                    point,
                    pt(
                        if p.residence.is_some() {
                            0.5 + (x - 0.5) * 0.72
                        } else {
                            x
                        },
                        1. - (i as f32 * 72. + (1. - y) * 70. + 1.) / 1024.,
                    ),
                    WHITE,
                ));
            }
            m.indices
                .extend([first, first + 1, first + 2, first, first + 2, first + 3]);
        };
        panel(pos, p.arrival_yaw(), height, w, h);
        if let Some(l) = p.residence.and_then(residence::lobby) {
            panel(
                l.point(0., residence::INNER_Z),
                l.yaw,
                residence::INNER_Y,
                3.21,
                0.59,
            );
        }
    }
    (m, atlas)
}

// The large map and the clickable inset use the same transform.
fn inset() -> Option<(Vec2, f32)> {
    let (mid, k) = map_rect();
    let space = mid.x - 610. * k - 54.;
    let scale = (space / 372.)
        .min((screen_height() - 198.) / 386.)
        .min(1.04);
    if scale < 0.61 {
        return None;
    }
    let center = pt((mid.x - 610. * k) * 0.5, mid.y + 12.);
    Some((center - pt(-427., -70.) * scale, scale))
}
fn entry(mid: Vec2, k: f32) -> Vec2 {
    mid + PLACES[0].center * k
}
pub fn pick(point: Vec2) -> Option<usize> {
    let (mid, k) = map_rect();
    let q = entry(mid, k);
    if Rect::new(q.x - 98., q.y - 14., 110., 28.).contains(point) {
        return Some(0);
    }
    let (origin, k) = inset()?;
    inset_pick((point - origin) / k, k)
}
fn inset_label(i: usize, k: f32) -> Vec2 {
    let mut pos = PLACES[i].center;
    if matches!(i, 39 | 40) {
        pos = residence::court_center(i);
    }
    if matches!(i, CAINIAO | RESTAURANT) {
        // Keep both text labels readable at the smallest inset scale.
        pos.x = A1.center.x + (pos.x - A1.center.x).signum() * 15. / k;
    }
    pos
}
fn inset_pick(local: Vec2, k: f32) -> Option<usize> {
    PLACES
        .iter()
        .enumerate()
        .filter(|(i, _)| *i < 14 || matches!(*i, 34 | 39..=42))
        .filter_map(|(i, _)| {
            let d = local - inset_label(i, k);
            let size = match i {
                0 => pt(61., 14.),
                12 => pt(43., 22.),
                13 => pt(34., 14.),
                CAINIAO | RESTAURANT => pt(15. / k, 14.),
                39 | 40 => pt(24., 29.),
                _ => pt(25., 14.),
            };
            d.abs().cmple(size).all().then_some((d.length_squared(), i))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|pair| pair.1)
}
#[test]
fn zhiyuan_courts_select_both_wings_and_own_gateway() {
    for k in [0.61, 0.78, 1.04] {
        for i in [39, 40] {
            let south = PLACES[i].center;
            for hit in [
                inset_label(i, k),
                south,
                south - pt(0., 39.),
                residence::entry(i).center,
            ] {
                assert_eq!(inset_pick(hit, k), Some(i));
            }
        }
    }
}
#[test]
fn a1_labels_select_their_own_side() {
    for k in [0.61, 0.78, 1.04] {
        for i in [CAINIAO, RESTAURANT] {
            assert_eq!(inset_pick(inset_label(i, k), k), Some(i));
            assert_eq!(inset_pick(PLACES[i].center, k), Some(i));
        }
    }
}
pub fn draw_map(g: &Game, s: &Scene, font: &Font, mid: Vec2, k: f32) {
    let at = entry(mid, k);
    let active = g
        .navigation_place()
        .is_some_and(|i| i < 14 || matches!(i, 34 | 39..=42));
    let accent = if active { GOLD } else { 0xcaf6ec };
    draw_circle(at.x, at.y, if g.map { 8. } else { 4. }, c(INK));
    draw_circle(at.x, at.y, if g.map { 6. } else { 2.6 }, c(accent));
    if !g.map {
        return;
    }
    panel(at.x - 90., at.y - 13., 78., 26., c(INK));
    label(font, "智园宿舍", at.x - 51., at.y + 5., 15, c(accent), true);
    if let Some(i) = g.navigation_place() {
        let p = mid + PLACES[i].approach() * k;
        draw_circle(p.x, p.y, 6., c(GOLD));
    }
    let Some((o, t)) = inset() else { return };
    let top = o + pt(-613., -263.) * t;
    let w = 372. * t;
    let h = 386. * t;
    panel(top.x - 5., top.y - 53., w + 10., h + 58., c(INK));
    label(font, "智园宿舍", top.x + 10., top.y - 22., 20, WHITE, false);
    label(
        font,
        "点击楼号导航",
        top.x + w - 106.,
        top.y - 21.,
        14,
        c(0xffcf80),
        false,
    );
    draw_rectangle(top.x, top.y, w, h, c(0xa2b99a));
    let local = |p: Vec2| p.x >= -610. && p.x <= -245. && p.y >= -258. && p.y <= 112.;
    for road in &s.roads {
        if local(road.a) && local(road.b) {
            let (a, b) = (o + road.a * t, o + road.b * t);
            draw_line(a.x, a.y, b.x, b.y, road.width * t, c(0xefeada));
        }
    }
    let avenue = o + pt(-520., 92.) * t;
    label(
        font,
        "理工大道",
        avenue.x + 4.,
        avenue.y + 5.,
        13,
        c(INK),
        false,
    );
    for b in &s.walls {
        if local(b.p) && b.r.max_element() > 5. && b.p.distance(pt(-250., -217.)) > 17. {
            let p = o + (b.p - b.r) * t;
            draw_rectangle(p.x, p.y, 2. * b.r.x * t, 2. * b.r.y * t, c(0x758788));
        }
    }
    let court = o + pt(-324., -170.) * t;
    draw_rectangle(
        court.x - 36. * t,
        court.y - 48. * t,
        72. * t,
        96. * t,
        c(0x52837c),
    );
    label(font, "球场", court.x, court.y + 5., 14, WHITE, true);
    // East-facing markers distinguish the gate from the number over the court.
    for i in [39, 40] {
        let e = residence::entry(i);
        let a = o + e.center * t;
        let b = o + e.point(0., 8.5) * t;
        draw_line(a.x, a.y, b.x, b.y, 3.5, c(INK));
        draw_circle(a.x, a.y, 2.7, c(GOLD));
    }
    // Clip the navigation line to this inset even when starting across campus.
    if active {
        let mut a = g.p;
        for &b in g.path.iter().skip(1) {
            let d = b - a;
            let (mut enter, mut exit) = (0.0_f32, 1.0_f32);
            for (val, step, lo, hi) in [(a.x, d.x, -610., -245.), (a.y, d.y, -258., 112.)] {
                if step.abs() < 0.00001 {
                    if !(lo..=hi).contains(&val) {
                        exit = -1.;
                    }
                } else {
                    let (x, y) = ((lo - val) / step, (hi - val) / step);
                    enter = enter.max(x.min(y));
                    exit = exit.min(x.max(y));
                }
            }
            if enter < exit {
                let p = o + (a + d * enter) * t;
                let q = o + (a + d * exit) * t;
                draw_line(p.x, p.y, q.x, q.y, 3.5, c(0xb53a59));
            }
            a = b;
        }
        if let Some(end) = g.path.last().filter(|p| local(**p)) {
            let p = o + *end * t;
            draw_circle(p.x, p.y, 5., c(INK));
            draw_circle(p.x, p.y, 3.7, c(GOLD));
        }
    }
    street::draw_symbols(o, t, local);
    for (i, d) in PLACES.iter().enumerate() {
        if i == 38 || !local(d.center) {
            continue;
        }
        let p = o + inset_label(i, t) * t;
        let n = if g.navigation_place() == Some(i) {
            GOLD
        } else {
            0xf9fbf5
        };
        let text = match i {
            0 => "智园入口".to_string(),
            1..=11 => i.to_string(),
            39 | 40 => (i - 27).to_string(),
            42 => "14".into(),
            RESTAURANT => "餐厅".into(),
            CAINIAO => "菜鸟".into(),
            _ => d.name.to_string(),
        };
        let width = if i == 0 {
            74.
        } else if matches!(i, 12 | 13) {
            57.
        } else if matches!(i, CAINIAO | RESTAURANT) {
            29.
        } else {
            32. * t
        };
        let height = (20. * t).max(16.);
        panel(p.x - width * 0.5, p.y - height * 0.5, width, height, c(INK));
        label(
            font,
            &text,
            p.x,
            p.y + 5.,
            if i > 11 { 12 } else { 15 },
            c(n),
            true,
        );
    }
    if local(g.p) {
        let p = o + g.p * t;
        draw_circle(p.x, p.y, 6., WHITE);
        draw_circle(p.x, p.y, 4., c(0xc83835));
    }
}
