//! Optional campus activities. All timers advance with the simulation.
use super::*;
use zhiyuan::PLACES;
mod board;
mod records;
#[derive(Default, Clone, Copy)]
pub struct Records {
    pub badges: u8,
    pub lap: Option<f32>,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum Topic {
    #[default]
    Run,
    Plants,
    Taste,
    Photos,
    Courier,
    Shops,
}
use Topic::*;
const TOPICS: [Topic; 6] = [Run, Plants, Taste, Photos, Courier, Shops];
const SITES: [Vec2; 2] = [Vec2::new(319., -329.), Vec2::new(154., -162.6)];
const LEAVES: [&str; 2] = ["梅岭公园", "东楼坡地"];
const WINDOWS: [usize; 4] = [2, 0, 0, 2];
const GATES: usize = 16;
const AQUA: u32 = 0x66e5cb;

#[derive(Default)]
pub struct Journal {
    pub selected: Topic,
    pub active: Option<Topic>,
    pub dishes: u8,
    leaves: u8,
    returned: bool,
    lap: Option<Lap>,
    finished: Option<f32>,
    pub records: Records,
    pub photos: [Option<Texture2D>; 3],
    pub pending_photo: Option<usize>,
    pub focus: f32,
    pub flash: f32,
    page: usize,
}
struct Lap {
    start: f32,
    next: usize,
    previous: Vec2,
}
fn plate(i: usize) -> (&'static str, Vec2) {
    let hall = life::HALLS[i];
    let place = PLACES[hall];
    (
        life::menu(hall).1[WINDOWS[i]],
        place.center
            + pt(
                (WINDOWS[i] as f32 - 2.) * life::counter_width(place),
                place.depth * 0.5 - 15.,
            ),
    )
}
fn gate(i: usize) -> Vec2 {
    sports::runner(TAU * i as f32 / GATES as f32).0
}
fn on_lane(p: Vec2) -> bool {
    let q = Vec2::from_angle(-landmarks::TRACK_ANGLE).rotate(p - STADIUM);
    let end = sports::field::END;
    let radius = pt(q.x, (q.y.abs() - end).max(0.)).length();
    (36.1..=46.7).contains(&radius)
}
fn near_gate(p: Vec2, i: usize) -> bool {
    let (at, yaw) = sports::runner(TAU * i as f32 / GATES as f32);
    let d = p - at;
    d.dot(dir(yaw)).abs() < 1.3 && d.dot(dir(yaw).perp()).abs() < 6.3
}
impl Game {
    fn progress(&self, topic: Topic) -> (u32, u32) {
        let j = &self.journal;
        match topic {
            Run => (
                j.lap.as_ref().map_or(
                    if j.finished.is_some() {
                        GATES as u32
                    } else {
                        0
                    },
                    |l| l.next as u32 - 1,
                ),
                GATES as u32,
            ),
            Plants => (
                (self.library.checked_out || j.returned) as u32
                    + j.leaves.count_ones()
                    + j.returned as u32,
                4,
            ),
            Taste => (j.dishes.count_ones(), 4),
            Photos => (j.photos.iter().flatten().count() as u32, 3),
            Courier => (self.deliveries.delivered.count_ones(), 2),
            Shops => (self.stamps.count_ones(), 24),
        }
    }
    pub fn capture_photo(&mut self) {
        let Some(i) = self.journal.pending_photo.take() else {
            return;
        };
        // Read just this game frame before the HUD. Keep only three small prints in memory.
        let image = get_screen_data();
        let (w, h) = (image.width as usize, image.height as usize);
        if w == 0 || h == 0 {
            return;
        }
        // Framebuffer rows are bottom-up, unlike uploaded photo textures.
        let mut pixels = Vec::with_capacity(480 * 270 * 4);
        let scale = (w as f32 / 480.).min(h as f32 / 270.);
        for y in 0..270 {
            for x in 0..480 {
                let u = (w as f32 * 0.5 + (x as f32 - 239.5) * scale) as usize;
                let v = (h as f32 * 0.5 + (y as f32 - 134.5) * scale) as usize;
                let at = ((h - 1 - v.min(h - 1)) * w + u.min(w - 1)) * 4;
                pixels.extend_from_slice(&image.bytes[at..at + 4]);
            }
        }
        if let Some(photo) = &self.journal.photos[i] {
            photo.update_from_bytes(480, 270, &pixels);
        } else {
            self.journal.photos[i] = Some(Texture2D::from_rgba8(480, 270, &pixels));
        }
        self.journal.page = i;
    }
    pub fn update_awards(&mut self) {
        if !self.trial {
            for t in TOPICS {
                let (n, total) = self.progress(t);
                if n == total {
                    self.journal.records.badges |= 1 << t as u8;
                }
            }
        }
    }
    pub fn clear_activity(&mut self) {
        self.revisit = None;
        self.journal.lap = None;
        self.journal.active = None;
    }
    pub fn running(&self) -> bool {
        self.journal.lap.is_some()
    }
    pub fn lap_step(&mut self) {
        if !self.running() {
            return;
        }
        if self.bike || self.driving || self.pursuit.is_some() || self.bird || self.event_active() {
            self.clear_activity();
            return;
        }
        let lap = self.journal.lap.as_mut().unwrap();
        if !on_lane(self.p) || self.p.distance_squared(lap.previous) > 4. {
            self.clear_activity();
            self.say("已离开跑道   /   F2 回到起点重试".into());
            return;
        }
        lap.previous = self.p;
        if !near_gate(self.p, lap.next) {
            return;
        }
        if lap.next < GATES {
            lap.next += 1;
            return;
        }
        let seconds = self.time - lap.start;
        self.clear_activity();
        self.journal.finished = Some(seconds);
        let pb = &mut self.journal.records.lap;
        let record = pb.is_none_or(|best| seconds < best);
        if record {
            *pb = Some(seconds);
        }
        self.say(format!(
            "完赛   /   {}   {}",
            trial_clock(seconds),
            if record {
                "个人最佳"
            } else {
                "南湖跑者"
            }
        ));
    }
    pub fn lap_route(&mut self) -> bool {
        let Some(lap) = &self.journal.lap else {
            return false;
        };
        self.path.clear();
        self.path.push(self.p);
        // Use the track geometry between gates instead of routing across the pitch.
        let end = lap.next as f32 * TAU / GATES as f32;
        for k in (1..=4).rev() {
            let (p, yaw) = sports::runner(end - k as f32 * TAU / (GATES * 5) as f32);
            if (p - self.p).dot(dir(yaw)) > 1. {
                self.path.push(p);
            }
        }
        self.path.push(gate(lap.next));
        true
    }
    pub fn activity_service(&self) -> Option<life::Service> {
        if self.trial {
            return None;
        }
        if !self.running() && near_gate(self.p, 0) && on_lane(self.p) {
            return Some(life::Service::Race);
        }
        SITES
            .iter()
            .position(|&p| p.distance(self.p) < 3.25)
            .map(life::Service::Leaf)
    }
    pub fn start_lap(&mut self) {
        self.deliveries.tracking = None;
        self.dorm = None;
        self.clear_activity();
        self.journal.selected = Run;
        self.journal.active = Some(Run);
        self.journal.lap = Some(Lap {
            start: self.time,
            next: 1,
            previous: self.p,
        });
        self.say("起跑   /   沿箭头跑过 16 道标线".into());
    }
    pub fn observe_leaf(&mut self, i: usize) {
        if !self.library.checked_out {
            self.say("先去图书馆借阅植物图鉴   /   F2 校园手册".into());
            return;
        }
        self.journal.leaves |= 1 << i;
        if self.deliveries.tracking.is_none() && !self.journal.returned {
            self.journal.active = Some(Plants);
        }
        let line = [
            "梅岭公园   /   沿坡道观察林下的光斑",
            "东楼坡地   /   比较坡顶和坡脚的草色",
        ][i];
        self.say(format!(
            "{}   {} / 2",
            line,
            self.journal.leaves.count_ones()
        ));
    }
    pub fn field_book(&mut self) {
        let borrowed = self.library.checked_out;
        if !self.trial && !self.journal.returned {
            if borrowed {
                if self.deliveries.tracking.is_none() {
                    self.journal.selected = Plants;
                    self.revisit = None;
                    self.journal.active = Some(Plants);
                }
            } else if self.journal.leaves == 3 {
                self.journal.returned = true;
                if self.journal.active == Some(Plants) {
                    self.clear_activity();
                }
                self.say("图鉴已归还   /   获得植物观察员徽章".into());
                return;
            } else if self.journal.active == Some(Plants) {
                self.clear_activity();
            }
        }
        self.say(
            if borrowed {
                "已借阅   /   校园植物图鉴"
            } else {
                "已归还   /   校园植物图鉴"
            }
            .into(),
        );
    }
    pub fn signature(&self, name: &str) -> Option<usize> {
        if self.trial {
            return None;
        }
        (0..4).find(|&i| plate(i).0 == name)
    }
    pub fn taste(&mut self, name: &str, gain: f32) {
        let bonus = if gain > 0. {
            format!("   生命 +{gain:.0}")
        } else {
            String::new()
        };
        let Some(i) = self.signature(name) else {
            self.say(format!("取餐成功   /   {name}{bonus}"));
            return;
        };
        self.journal.dishes |= 1 << i;
        let n = self.journal.dishes.count_ones();
        let title = if n == 4 {
            "南湖食客"
        } else {
            "食堂寻味"
        };
        if n == 4 && self.journal.active == Some(Taste) {
            self.clear_activity();
        }
        self.say(format!("{title}   {n} / 4   {name}{bonus}"));
    }
    fn next_dish(&self) -> Option<usize> {
        (0..4).find(|&i| self.journal.dishes & (1 << i) == 0)
    }
    fn next_site(&self) -> Option<usize> {
        (0..2).find(|&i| self.journal.leaves & (1 << i) == 0)
    }
    fn next_photo(&self) -> usize {
        self.journal
            .photos
            .iter()
            .position(Option::is_none)
            .unwrap_or(self.journal.page)
    }
    fn next_shop(&self) -> Option<usize> {
        (0..24).find(|&i| self.stamps & (1 << i) == 0)
    }
    fn objective(&self, t: Topic) -> String {
        match t {
            Run => {
                if let Some(lap) = &self.journal.lap {
                    format!("下一道标线   {} / {GATES}", lap.next)
                } else {
                    "南湖体育场   /   G 起跑".into()
                }
            }
            Plants if self.journal.returned => "图鉴已归还".into(),
            Plants if !self.library.checked_out => "图书馆   /   G 借阅图鉴".into(),
            Plants => self.next_site().map_or_else(
                || "图书馆   /   G 归还图鉴".into(),
                |i| format!("{}   /   G 观察", LEAVES[i]),
            ),
            Taste => self.next_dish().map_or_else(
                || "四道招牌菜已尝遍".into(),
                |i| format!("{}   /   {}", PLACES[life::HALLS[i]].name, plate(i).0),
            ),
            Photos => {
                ["博学广场的猫", "龙韵湖的绿头鸭", "厚德广场的树麻雀"][self.next_photo()].into()
            }
            Courier => self.next_delivery().map_or_else(
                || "两件包裹已签收".into(),
                |i| {
                    if self.carrying(i) {
                        format!("{}   /   交件", PLACES[delivery::GATES[i]].name)
                    } else {
                        format!("{}   /   取件", PLACES[life::PARCELS[i]].name)
                    }
                },
            ),
            Shops => self.next_shop().map_or_else(
                || "东门印章已集齐".into(),
                |i| {
                    format!(
                        "{}侧   /   {}",
                        if i < 12 { "北" } else { "南" },
                        life::SHOPS[i].0
                    )
                },
            ),
        }
    }
    pub(crate) fn begin_activity(&mut self, t: Topic) {
        if !self.can_travel() || self.trial {
            return;
        }
        let (n, total) = self.progress(t);
        if n == total && !matches!(t, Run | Photos) {
            return;
        }
        self.clear_activity();
        self.wildlife.watching = false;
        self.deliveries.tracking = None;
        self.dorm = None;
        self.path.clear();
        if t == Courier && self.next_delivery().is_some_and(|i| self.carrying(i)) {
            self.deliveries.tracking = self.next_delivery();
            self.say(self.objective(t));
            return;
        }
        self.reset_motion();
        self.bird = false;
        self.driving = false;
        self.scooter = false;
        self.bike = false;
        self.suspension = Default::default();
        match t {
            Run => {
                (self.p, self.yaw) = sports::runner(0.);
                self.h = traversal::vehicle_ground(self.p);
                self.face = self.yaw;
                self.pitch = 0.19;
                self.zoom = 4.5;
                self.say("南湖体育场   /   按 G 起跑，留在红色跑道上".into());
            }
            Plants => {
                if let Some(i) = self.next_site().filter(|_| self.library.checked_out) {
                    self.garden_stop = [0, 2][i];
                    self.visit_garden();
                } else {
                    self.practice_spot = 2;
                    self.practice();
                    self.say(
                        if self.library.open {
                            "沿大厅直走到借阅台按 G"
                        } else {
                            "按 G 打开玻璃门，进门到借阅台按 G"
                        }
                        .into(),
                    );
                }
            }
            Taste => {
                let i = self.next_dish().unwrap();
                self.visit(life::HALLS[i], true);
                self.say(format!(
                    "{}   /   进门到第 {} 窗口按 G",
                    plate(i).0,
                    WINDOWS[i] + 1
                ));
            }
            Photos => {
                self.wildlife.next_spot = self.next_photo();
                self.watch_next();
            }
            Courier => self.visit(life::PARCELS[self.next_delivery().unwrap()], true),
            Shops => {
                let i = self.next_shop().unwrap();
                let side = if i < 12 { 1. } else { -1. };
                self.p = pt(life::shop_x(i), 94. - side * 8.5);
                self.h = traversal::vehicle_ground(self.p);
                self.yaw = if i < 12 { 0. } else { PI };
                self.face = self.yaw;
                self.pitch = 0.075;
                self.zoom = 4.;
                self.say(format!("{}   /   进店按 G 集章", life::SHOPS[i].0));
            }
        }
        if matches!(t, Run | Plants | Taste) {
            self.journal.active = Some(t);
        }
    }
}

impl Game {
    pub fn activity_hud(&self, font: &Font, x: f32, y: f32) {
        let Some(t) = self.journal.active else { return };
        let (n, total) = self.progress(t);
        let accent = c(if t == Run { 0xffc55e } else { AQUA });
        let title = match t {
            Run => self
                .journal
                .lap
                .as_ref()
                .map_or("操场约跑".into(), |l| trial_clock(self.time - l.start)),
            Plants => format!("植物图鉴    {n} / {total}"),
            _ => format!("食堂寻味    {n} / {total}"),
        };
        label(font, &title, x, y + 26., 18, WHITE, false);
        draw_rectangle(x, y + 36., 194., 4., c(0x426077));
        draw_rectangle(x, y + 36., 194. * n as f32 / total as f32, 4., accent);
        let hint = self.objective(t);
        label(
            font,
            &hint,
            x,
            y + 69.,
            fitted_size(font, &hint, 16, 170.),
            accent,
            false,
        );
        if let Some(p) = self.path.get(1) {
            direction_arrow(*p - self.p, self.yaw, pt(x + 185., y + 60.), accent);
        }
    }
    pub fn activity_props(&self, s: &mut Scene) {
        if self.trial {
            return;
        }
        let near = |p: Vec2| p.distance_squared(self.p) < 48. * 48.;
        let (origin, yaw) = (s.origin, s.yaw);
        let next = self.journal.lap.as_ref().map_or(0, |l| l.next);
        let (line, angle) = sports::runner(TAU * next as f32 / GATES as f32);
        if near(line) {
            s.origin = xyz(line, 0.09);
            s.yaw = angle;
            let target = if next > 0 && next < GATES {
                0xffc155
            } else {
                AQUA
            };
            for i in 0..20 {
                for k in 0..2 {
                    let col = if (i + k) % 2 == 0 { target } else { 0x203344 };
                    s.cube(
                        (i as f32 - 8.5) * 0.49,
                        0.,
                        (k as f32 - 0.5) * 0.24,
                        0.485,
                        0.014,
                        0.23,
                        col,
                    );
                }
            }
            for x in [-4.55, 5.76] {
                s.cube(x, 0., 0., 0.39, 0.07, 0.39, 0x203344);
                for i in 0..5 {
                    let r = 0.25 - i as f32 * 0.042;
                    s.cube(
                        x,
                        i as f32 * 0.096 + 0.06,
                        0.,
                        r,
                        0.10,
                        r,
                        if i == 2 { 0xfff6da } else { 0xe97034 },
                    );
                }
                if next != 0 {
                    s.cube(x, 1.06, 0., 0.044, 1.8, 0.044, 0xf1f0dc);
                    s.cube(x + 0.24 * x.signum(), 1.75, 0., 0.49, 0.36, 0.05, target);
                }
            }
        }
        for (i, site) in SITES
            .into_iter()
            .enumerate()
            .filter(|(_, site)| near(*site))
        {
            let at = site
                + if i == 0 {
                    pt(-1.7, -0.94)
                } else {
                    pt(-1.95, -0.08)
                };
            s.origin = xyz(at, traversal::vehicle_ground(at) + street::ground(at));
            s.yaw = if i == 0 { -1.45 } else { -0.7 };
            let color = if self.journal.leaves & (1 << i) != 0 {
                AQUA
            } else {
                0xffd377
            };
            s.cube(0., 0.49, 0., 0.075, 0.98, 0.075, 0x71543b);
            s.cube(0., 1.08, 0., 0.68, 0.47, 0.074, 0x21443e);
            for side in [-1., 1.] {
                let z = side * 0.046;
                s.cube(-0.15, 1.05, z, 0.016, 0.27, 0.01, color);
                for n in 0..3 {
                    s.ball(
                        vec3(
                            -0.15 + 0.057 * (if n == 1 { -1. } else { 1. }),
                            1. + 0.077 * n as f32,
                            z,
                        ),
                        vec3(0.063, 0.035, 0.012),
                        color,
                    );
                    s.cube(
                        0.122,
                        1.165 - 0.066 * n as f32,
                        z,
                        0.234,
                        0.018,
                        0.01,
                        0xebe8c6,
                    );
                }
            }
        }
        for i in 0..4 {
            let (_, at) = plate(i);
            if !near(at) {
                continue;
            }
            let focus = self.journal.active == Some(Taste) && self.next_dish() == Some(i);
            s.origin = xyz(at + pt(-0.76, -1.65), 1.104);
            s.yaw = 0.;
            s.cube(0., 0.015, 0., 0.49, 0.025, 0.29, 0x77483b);
            s.cube(0.156, 0.046, 0., 0.014, 0.012, 0.24, 0xf0c587);
            s.cube(0.185, 0.046, 0., 0.014, 0.012, 0.24, 0xf0c587);
            s.ball(vec3(-0.038, 0.087, 0.), vec3(0.132, 0.066, 0.132), 0xe9ecde);
            s.oval(-0.038, 0.147, 0., 0.126, 0.126, 0xf1ede1);
            s.oval(
                -0.038,
                0.149,
                0.,
                0.105,
                0.105,
                [0xc88536, 0xddb669, 0xeece90, 0xfff3dc][i],
            );
            for j in 0..3 {
                let a = (self.time * 0.8 + j as f32 / 3.).fract();
                s.ball(
                    vec3(
                        -0.04 + 0.062 * (self.time * 2. + j as f32).sin(),
                        0.195 + a * 0.26,
                        0.,
                    ),
                    vec3(0.012, 0.034, 0.012) * (1. - a),
                    0xeee6cc,
                );
            }
            if focus {
                s.origin = xyz(at, 0.09);
                for k in 0..20 {
                    let a = TAU * k as f32 / 20.;
                    s.cube(0.78 * a.cos(), 0., 0.78 * a.sin(), 0.12, 0.02, 0.12, AQUA);
                }
                for sign in [-1., 1.] {
                    for k in 0..5 {
                        s.cube(
                            sign * 0.045 * k as f32,
                            1.7 + 0.046 * k as f32 + 0.065 * (self.time * 3.).sin(),
                            -0.64,
                            0.062,
                            0.058,
                            0.058,
                            AQUA,
                        );
                    }
                }
            }
        }
        s.origin = origin;
        s.yaw = yaw;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quiet_activities_do_not_carry_a_stick() {
        let mut g = Game::default();
        g.begin_activity(Run);
        g.request_interaction();
        assert!(matches!(g.body_pose(), Ride::Walk));
    }
    #[test]
    fn no_skip_via_transport_or_racing_back_across_line() {
        let mut g = Game::default();
        g.begin_activity(Run);
        g.request_interaction();
        for _ in 0..20 {
            g.check_in();
        }
        assert_eq!(g.progress(Run), (0, 16));
        g.visit(34, true);
        assert!(!g.running());
        g.trial = true;
        let start = g.p;
        for topic in TOPICS {
            g.begin_activity(topic);
            assert_eq!(g.p, start);
        }
    }
    #[test]
    fn journal_routes_are_playable_from_the_spawn_points() {
        let mut g = Game::default();
        let scene = world();
        g.begin_activity(Plants);
        g.request_interaction();
        assert!(g.library.open);
        g.library.step(1.);
        for _ in 0..70 {
            g.nearby_solids(&scene);
            g.velocity = -Vec2::Y * 4.;
            g.foot_step(0.05, false, false);
            if g.library_hint() == Some("G   借阅图书") {
                break;
            }
        }
        g.request_interaction();
        assert!(g.library.checked_out, "{:?} {} {}", g.p, g.h, g.toast);
        for _ in 0..2 {
            g.begin_activity(Plants);
            g.request_interaction();
        }
        assert_eq!(g.progress(Plants), (3, 4));
        for i in 0..4 {
            g.begin_activity(Taste);
            let p = plate(i).1;
            for dest in [pt(g.p.x, p.y), p] {
                for _ in 0..200 {
                    g.nearby_solids(&scene);
                    let d = dest - g.p;
                    if d.length() < 0.21 {
                        break;
                    }
                    g.velocity = d.normalize() * 4.;
                    g.foot_step(0.05, false, false);
                }
            }
            assert_eq!(
                g.nearby(),
                Some(life::Service::Food(plate(i).0)),
                "{i} {:?} {p:?}",
                g.p
            );
            g.request_interaction();
        }
        for i in 0..24 {
            g.begin_activity(Shops);
            for _ in 0..55 {
                g.nearby_solids(&scene);
                g.velocity = dir(g.face) * 4.;
                g.foot_step(0.05, false, false);
                if g.nearby().is_some() {
                    break;
                }
            }
            assert_eq!(g.nearby(), Some(life::Service::Shop(i)), "{i} {:?}", g.p);
            g.request_interaction();
        }
        g.update_awards();
        assert_eq!(g.journal.records.badges, 0b100100);
        g.reset_round(false);
        assert_eq!(g.journal.records.badges, 0b100100);
        assert_eq!(g.progress(Taste), (0, 4));
    }
    #[test]
    fn one_physical_lap_follows_the_painted_lanes() {
        let scene = world();
        let mut g = Game::default();
        g.begin_activity(Run);
        g.request_interaction();
        for i in 1..=1600 {
            let dest = sports::runner(i as f32 * TAU / 1600.).0;
            g.nearby_solids(&scene);
            g.velocity = (dest - g.p).clamp_length_max(0.29) / 0.05;
            g.foot_step(0.05, false, false);
            g.time += 0.05;
            assert!(g.p.distance(dest) < 0.4, "step {i} at {:?}", g.p);
            g.check_in();
        }
        g.update_awards();
        assert_eq!(g.journal.records.badges, 1);
        assert!(g.journal.records.lap.is_some_and(|t| t > 79. && t <= 80.5));
    }
}
