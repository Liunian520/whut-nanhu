use super::*;
use macroquad::prelude::KeyCode::*;
use zhiyuan::PLACES;

// These destinations are separate from the seven timed landmarks.
const ROWS: [(KeyCode, usize); 10] = [
    (Key1, 14),
    (Key2, 20),
    (Key0, 27),
    (Key3, 12),
    (Key4, 32),
    (Key5, 33),
    (Key9, 41),
    (Key6, 34),
    (Key7, 35),
    (Key8, 37),
];
const DIGITS: [u8; 10] = [1, 2, 0, 3, 4, 5, 9, 6, 7, 8];
const STARTS: [usize; 3] = [14, 20, 27];
const COUNTS: [usize; 3] = [6, 7, 5];
const AREAS: [&str; 3] = ["慧园", "越园", "卓园"];
const WHITE_TEXT: u32 = 0xe9eff2;
const HONEY: u32 = 0xffcc78;
const AUX: u32 = 0xabc4cc;
const Y: [f32; 10] = [64., 99., 134., 197., 230., 263., 296., 356., 389., 450.];
const W: f32 = 296.;
const H: f32 = 642.;
// Name and direct-travel hit areas are expressed in the guide's local units.
fn east_rows() -> impl Iterator<Item = (usize, Rect, Rect)> {
    zhiyuan::EAST
        .into_iter()
        .chain([zhiyuan::BRIDGE])
        .enumerate()
        .map(|(j, id)| {
            let x = 15. + (j % 2) as f32 * 138.;
            let y = 495. + (j / 2) as f32 * 34.;
            let width = 128.;
            (
                id,
                Rect::new(x, y, width - 43., 28.),
                Rect::new(x + width - 43., y, 43., 28.),
            )
        })
}
struct Guide {
    o: Vec2,
    k: f32,
}
impl Guide {
    fn new(g: &Game) -> Option<Self> {
        let (mid, k) = map_rect();
        let width = screen_width();
        let height = screen_height();
        let space = width * 0.5 - 610. * k - 30.;
        let mut scale = ((height - 122.) / H).min(1.);
        if space < 250. || scale < 0.73 {
            if !g.directory {
                return None;
            }
            scale = ((height - 12.) / H).min((width - 12.) / W).min(1.);
            return Some(Guide {
                o: mid - pt(W, H) * scale * 0.5,
                k: scale,
            });
        }
        scale = scale.min(space / W);
        Some(Guide {
            o: pt(
                width - (W * scale + space) * 0.5 - 8.,
                mid.y - H * scale * 0.5,
            ),
            k: scale,
        })
    }
    fn hit(&self, point: Vec2) -> Option<(usize, bool)> {
        let p = (point - self.o) / self.k;
        if p.x < 8. || p.x > W - 8. {
            return None;
        }
        for (id, name, direct) in east_rows() {
            if direct.contains(p) {
                return Some((id, true));
            }
            if name.contains(p) {
                return Some((id, false));
            }
        }
        for (i, &y) in Y.iter().enumerate() {
            if (p.y - y).abs() > 15. {
                continue;
            }
            if p.x >= 235. {
                return Some((ROWS[i].1, true));
            }
            if i < 3 && p.x >= 70. {
                let n = ((p.x - 70.) / 23.) as usize;
                return (n < COUNTS[i]).then(|| (STARTS[i] + n, false));
            }
            return Some((ROWS[i].1, false));
        }
        None
    }
    fn draw(&self, g: &Game, font: &Font) {
        let k = self.k;
        let text = |t: &str, x: f32, y: f32, size: f32, color: u32, center: bool| {
            label(
                font,
                t,
                self.o.x + x * k,
                self.o.y + y * k,
                (size * k).round().max(9.) as u16,
                c(color),
                center,
            );
        };
        let rect = |x: f32, y: f32, w: f32, h: f32, color: u32| {
            draw_rectangle(self.o.x + x * k, self.o.y + y * k, w * k, h * k, c(color));
        };
        let hover = self.hit(mouse_position().into());
        rect(0., 0., W, H, 0x152b3d);
        rect(0., 0., 4., H, 0xe0aa50);
        text("校园生活", 16., 30., 20., WHITE_TEXT, false);
        text(
            if g.trial {
                "计时中仅导航"
            } else {
                "点名称或楼号导航"
            },
            W - 82.,
            28.,
            13.,
            AUX,
            true,
        );
        for (name, y) in [
            ("食堂与餐厅", 173.),
            ("快递站", 333.),
            ("校外街区", 426.),
            ("东门北侧与湖区", 483.),
        ] {
            text(name, 17., y, 13., HONEY, false);
            rect(118., y - 5., W - 136., 1., 0x335064);
        }
        for (i, &(_, index)) in ROWS.iter().enumerate() {
            let y = Y[i];
            let selected = g.navigation_place() == Some(index) || hover == Some((index, false));
            if selected && i >= 3 {
                rect(12., y - 14., 215., 28., 0x305167);
            }
            text(&DIGITS[i].to_string(), 24., y + 5., 14., HONEY, true);
            if i < 3 {
                text(AREAS[i], 38., y + 5., 14., WHITE_TEXT, false);
                for j in 0..COUNTS[i] {
                    let x = 70. + j as f32 * 23.;
                    let on = g.navigation_place() == Some(index + j)
                        || hover == Some((index + j, false));
                    rect(x, y - 12., 21., 24., if on { 0x437567 } else { 0x294156 });
                    text(
                        &(j + 1).to_string(),
                        x + 10.,
                        y + 5.,
                        14.,
                        if on { HONEY } else { WHITE_TEXT },
                        true,
                    );
                }
            } else {
                text(PLACES[index].name, 40., y + 5., 16., WHITE_TEXT, false);
                let note = match index {
                    34 if g.deliveries.delivered & 1 != 0 => "已送达",
                    35 if g.deliveries.delivered & 2 != 0 => "已送达",
                    34 if g.parcels & 1 != 0 => "已取件",
                    35 if g.parcels & 2 != 0 => "已取件",
                    34 => "餐厅右侧",
                    41 => "菜鸟左侧",
                    35 => "位置待核",
                    37 => "逛店集章",
                    _ => "",
                };
                text(note, 150., y + 5., 13., AUX, false);
            }
            let on = hover == Some((index, true));
            rect(
                235.,
                y - 12.,
                48.,
                24.,
                if on { 0x418781 } else { 0x25514f },
            );
            text(
                if g.trial { "导航" } else { "直达" },
                259.,
                y + 5.,
                14.,
                0xc1f5dd,
                true,
            );
        }
        let (mid, scale) = map_rect();
        let map_hover = academic_at((Vec2::from(mouse_position()) - mid) / scale);
        for (id, name, direct) in east_rows() {
            let active = g.navigation_place() == Some(id)
                || hover == Some((id, false))
                || map_hover == Some(id);
            rect(
                name.x,
                name.y,
                name.w - 2.,
                name.h,
                if active { 0x305167 } else { 0x20394c },
            );
            text(
                PLACES[id].name,
                name.x + 4.,
                name.y + 19.,
                if PLACES[id].name.chars().count() > 5 {
                    12.
                } else {
                    15.
                },
                if active { HONEY } else { WHITE_TEXT },
                false,
            );
            rect(
                direct.x,
                direct.y,
                direct.w,
                direct.h,
                if hover == Some((id, true)) {
                    0x418781
                } else {
                    0x25514f
                },
            );
            text(
                if g.trial { "导航" } else { "直达" },
                direct.center().x,
                direct.y + 19.,
                14.,
                0xc1f5dd,
                true,
            );
        }
        rect(198., 613., 10., 10., 0xb67945);
        rect(16., 601., W - 32., 1., 0x335064);
        text(
            "黄黑线 减速带   蓝点 保安亭         施工中",
            W * 0.5,
            623.,
            13.,
            AUX,
            true,
        );
    }
}
pub fn pick(g: &Game, p: Vec2) -> Option<(usize, bool)> {
    Guide::new(g)?.hit(p)
}
pub fn shortcut() -> Option<usize> {
    if is_key_pressed(U) {
        return Some(zhiyuan::BRIDGE);
    }
    ROWS.iter()
        .find(|(k, _)| is_key_pressed(*k))
        .map(|(_, i)| *i)
}
pub fn overlay(g: &Game, font: &Font) {
    if let Some(guide) = Guide::new(g) {
        guide.draw(g, font);
    }
}
// Draw and hit-test the same label rectangles. Keep the street label inside
// the map when the guide is tight against its eastern edge.
fn tags(mid: Vec2, k: f32) -> impl Iterator<Item = (usize, &'static str, Rect)> {
    let compact = k < 0.32;
    let street_x = (125. * k - 16.).clamp(10., 44.);
    [
        (zhiyuan::BRIDGE, "将军桥", pt(0., -23.)),
        (16, "慧园", pt(if compact { -28. } else { -40. }, 0.)),
        (23, "越园", pt(41., 0.)),
        (29, "卓园", pt(41., 0.)),
        (zhiyuan::LABS[0], zhiyuan::LAB_NAME, pt(-51., -1.)),
        (
            37,
            "东门美食街",
            pt(street_x, if compact { 0. } else { 22. }),
        ),
        (
            34,
            if compact { "菜鸟" } else { PLACES[34].name },
            pt(41., -18.),
        ),
        (
            35,
            if compact { "多多" } else { PLACES[35].name },
            pt(-38., 21.),
        ),
    ]
    .into_iter()
    .map(move |(i, name, offset)| {
        let center = mid + PLACES[i].center * k + offset;
        let w = name.chars().count() as f32 * 14. + 14.;
        (
            i,
            name,
            Rect::new(center.x - w * 0.5, center.y - 11., w, 22.),
        )
    })
}
pub fn markers(mid: Vec2, k: f32, g: &Game, font: &Font) {
    let p = mid + life::FIELD * k;
    draw_ellipse(
        p.x,
        p.y,
        46. * k,
        86. * k,
        life::FIELD_ANGLE.to_degrees(),
        c(0xb86854),
    );
    draw_ellipse(
        p.x,
        p.y,
        39. * k,
        78. * k,
        life::FIELD_ANGLE.to_degrees(),
        c(0x5b8a67),
    );
    if !g.map {
        return;
    }
    for (i, name, rect) in tags(mid, k) {
        let p = mid + PLACES[i].center * k;
        let q = rect.center();
        let color = if zhiyuan::LABS.contains(&i) {
            0xb7dffb
        } else if life::PARCELS.contains(&i) {
            0xbaf7f2
        } else {
            0xffde98
        };
        draw_line(p.x, p.y, q.x, q.y, 1.75, c(INK));
        draw_circle(p.x, p.y, 4., c(INK));
        panel(rect.x, rect.y, rect.w, rect.h, c(INK));
        label(font, name, q.x, q.y + 5., 14, c(color), true);
    }
    for i in [12, 32, 33, 34, 35, 41] {
        let p = mid + PLACES[i].center * k;
        draw_circle(p.x, p.y, 5.1, c(INK));
        draw_circle(
            p.x,
            p.y,
            3.65,
            c(if life::PARCELS.contains(&i) {
                0xbaf7f2
            } else {
                HONEY
            }),
        );
    }
    if let Some(i) = g.navigation_place() {
        let p = mid + PLACES[i].approach() * k;
        draw_circle_lines(p.x, p.y, 10., 2.7, c(0xb53a59));
        draw_circle(p.x, p.y, 5., c(GOLD));
    }
}
pub fn draw_academic(mid: Vec2, k: f32, g: &Game) {
    let hover = if g.map {
        let mouse = Vec2::from(mouse_position());
        pick(g, mouse)
            .map(|(id, _)| id)
            .or_else(|| academic_at((mouse - mid) / k))
    } else {
        None
    };
    for (i, wing) in buildings::academic_wings() {
        let center = mid + wing.center * k;
        let color = if g.navigation_place() == Some(i) {
            GOLD
        } else if hover == Some(i) {
            0x72c9bd
        } else if zhiyuan::EAST.contains(&i) {
            0x246566
        } else {
            0x295b81
        };
        let u = dir(wing.angle).perp();
        let x = u * (wing.size.x * 0.5 * k);
        let y = u.perp() * (wing.size.y * 0.5 * k);
        draw_triangle(center - x - y, center + x - y, center + x + y, c(color));
        draw_triangle(center - x - y, center + x + y, center - x + y, c(color));
    }
}
fn academic_at(point: Vec2) -> Option<usize> {
    buildings::academic_wings().find_map(|(i, wing)| {
        let d = point - wing.center;
        let u = dir(wing.angle).perp();
        pt(d.dot(u), d.dot(u.perp()))
            .abs()
            .cmple(wing.size * 0.5)
            .all()
            .then_some(i)
    })
}
pub fn map_place(point: Vec2) -> Option<usize> {
    let (mid, k) = map_rect();
    for (i, _, rect) in tags(mid, k) {
        if rect.contains(point) {
            return Some(i);
        }
    }
    let pos = (point - mid) / k;
    academic_at(pos).or_else(|| nearest_service(pos, k))
}
fn nearest_service(point: Vec2, k: f32) -> Option<usize> {
    [12, 32, 33, 34, 35, 41]
        .into_iter()
        .map(|i| (i, PLACES[i].center.distance_squared(point)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .filter(|(_, dist)| dist * k * k < 49.)
        .map(|(i, _)| i)
}
impl Game {
    pub fn visit(&mut self, i: usize, fast: bool) {
        if !self.can_travel() {
            return;
        }
        let place = PLACES[i];
        self.clear_activity();
        self.track_service(i);
        self.path.clear();
        if self.trial || !fast {
            self.dorm = self.deliveries.tracking.is_none().then_some(i);
            self.say(format!("正在导航   /   {}", place.name));
            return;
        }
        self.wildlife.watching = false;
        self.p = place.approach();
        self.reset_motion();
        self.dorm = None;
        self.yaw = if i == 37 || i == 36 {
            PI * 0.5
        } else {
            place.arrival_yaw()
        };
        self.face = self.yaw;
        // Keep both names on the canopy below the HUD, including the
        // projecting porch on the west side of Yue.
        (self.pitch, self.zoom) = match i {
            zhiyuan::BRIDGE => (0.07, 4.9),
            _ if self.deliveries.tracking.is_some() => (0.12, 4.2),
            20..=26 => (-0.16, 9.1),
            _ if place.residence.is_some() => (-0.16, 7.6),
            _ => (-0.13, 4.9),
        };
        self.bird = false;
        self.velocity = Vec2::ZERO;
        self.suspension = Default::default();
        self.h = boxue::grade(self.p) + campus::grade(self.p) + residence::courtyard_height(self.p);
        self.vy = 0.;
        self.say(
            if self.deliveries.tracking.is_some()
                && life::PARCELS.contains(&i)
                && self.current_vehicle().is_some()
            {
                format!("{}   /   按 G 下车进站", place.name)
            } else if self.deliveries.tracking.is_some() && life::PARCELS.contains(&i) {
                format!("{}   /   进门到柜台按 G 取件", place.name)
            } else {
                format!("已到达   /   {}", place.name)
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn east_wings_guide_and_facades_share_destinations() {
        let [resources, chemistry, physics, design, park] = zhiyuan::EAST;
        for (id, expected) in [
            (resources, "资环学院"),
            (chemistry, "化工学院"),
            (physics, "物力学院"),
            (design, "艺设学院"),
            (park, "大学生创业园"),
        ] {
            assert_eq!(PLACES[id].name, expected);
            assert_eq!(academic_at(PLACES[id].approach()), None);
        }
        let expected = [
            physics, chemistry, chemistry, chemistry, resources, resources, resources, resources,
            design, design, design, design, park, park, park, park,
        ];
        for (wing, id) in buildings::ACADEMIC.iter().zip(expected) {
            assert_eq!(academic_at(wing.center), Some(id));
        }
        let oblique = buildings::ACADEMIC[12];
        let u = dir(oblique.angle).perp();
        assert_eq!(
            academic_at(oblique.center + u * 24. + u.perp() * 7.),
            Some(park)
        );
        for k in [1., 0.93, 0.74] {
            let menu = Guide { o: pt(21., 38.), k };
            for (id, name, direct) in east_rows() {
                assert_eq!(menu.hit(menu.o + name.center() * k), Some((id, false)));
                assert_eq!(menu.hit(menu.o + direct.center() * k), Some((id, true)));
                let mut g = Game::default();
                g.visit(id, true);
                assert_eq!(g.p, PLACES[id].approach());
                assert_eq!(g.yaw, PLACES[id].angle);
            }
        }
    }
    #[test]
    fn bridge_travel_preserves_trial_and_exits_observation() {
        let mut g = Game {
            trial: true,
            ..Default::default()
        };
        g.visit(zhiyuan::BRIDGE, true);
        assert_eq!(g.dorm, Some(zhiyuan::BRIDGE));
        assert_eq!(g.p, START);
        g.trial = false;
        g.watch_next();
        g.visit(zhiyuan::BRIDGE, true);
        assert!(!g.wildlife.watching && g.motion.can_ride());
        assert_eq!(g.p, lake::CENTER + pt(0., 30.));
        for (id, wing) in buildings::academic_wings() {
            assert_eq!(academic_at(wing.center), Some(id));
        }
    }
    #[test]
    fn engineering_halls_have_three_targets_and_only_one_department_label() {
        let [civil, long, short] = zhiyuan::LABS;
        for z in [135., 181., 226.] {
            assert_eq!(academic_at(pt(142., z)), Some(civil));
        }
        assert_eq!(academic_at(pt(216., 173.)), Some(long));
        assert_eq!(academic_at(pt(216., 263.)), Some(short));
        assert_eq!(academic_at(PLACES[35].center), None);
        assert_eq!(PLACES[civil].name, "工科实验楼（土建学院）");
        assert_eq!(PLACES[long].name, "工科实验楼");
        assert_eq!(PLACES[short].name, "工科实验楼");
        for i in [civil, long, short] {
            let p = PLACES[i];
            assert_eq!(academic_at(p.approach()), None);
        }
    }
    #[test]
    fn station_labels_are_distinct_and_clickable() {
        for scale in [0.2, 0.3, 0.375, 0.6] {
            for i in [34, 41] {
                assert_eq!(nearest_service(PLACES[i].center, scale), Some(i));
            }
            let mid = pt(640., 360.);
            for (i, _, area) in tags(mid, scale) {
                assert!(tags(mid, scale).all(|(j, _, r)| i == j || !r.overlaps(&area)));
                if life::PARCELS.contains(&i) {
                    assert!(area.center().distance(mid + PLACES[i].center * scale) < 50.);
                }
            }
        }
    }
    #[test]
    fn dorm_buttons_match_numbers_and_time_trial_disables_travel() {
        for k in [1., 0.83, 0.65] {
            let menu = Guide { o: pt(20., 35.), k };
            for (r, &(_, index)) in ROWS.iter().enumerate() {
                assert_eq!(menu.hit(menu.o + pt(261., Y[r]) * k), Some((index, true)));
                if r < 3 {
                    for n in 0..COUNTS[r] {
                        assert_eq!(
                            menu.hit(menu.o + pt(80. + n as f32 * 23., Y[r]) * k),
                            Some((index + n, false))
                        );
                    }
                }
                let mut g = Game {
                    trial: true,
                    ..Game::default()
                };
                g.visit(index, true);
                assert_eq!(g.p, START);
                assert_eq!(g.dorm, Some(index));
                g.trial = false;
                g.visit(index, true);
                assert_eq!(g.p, PLACES[index].approach());
                assert_eq!(g.dorm, None);
            }
        }
    }
}
