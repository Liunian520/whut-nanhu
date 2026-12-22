#![windows_subsystem = "windows"]
#[cfg(feature = "frame-benchmark")]
mod benchmark;
mod boxue;
mod central;
mod chase;
mod controls;
mod delivery;
mod effects;
mod geometry;
mod guide;
mod identity;
mod incident;
mod journal;
mod lake;
mod landmarks;
mod library;
mod life;
mod light;
mod music;
mod residence;
mod sports;
mod street;
#[cfg(not(target_arch = "wasm32"))]
mod survey;
mod traversal;
mod wildlife;
mod zhiyuan;
use landmarks::{GATE, STADIUM};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};
fn c(n: u32) -> Color {
    Color::from_hex(n)
}
fn shade(n: u32, k: f32) -> Color {
    let a = c(n);
    Color::new(a.r * k, a.g * k, a.b * k, 1.)
}
fn dim_hex(n: u32, k: f32) -> u32 {
    let channel = |shift: u32| (((n >> shift) & 0xff) as f32 * k.clamp(0., 1.)) as u32;
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}
const INK: u32 = 0x203754;
const PAPER: u32 = 0xe1d9cc;
const GOLD: u32 = 0xffb332;
const STOPS: [(&str, f32, f32); 7] = [
    ("厚德广场", library::CENTER.x, library::SQUARE_Z),
    (
        "南湖图书馆",
        library::CENTER.x,
        library::CENTER.y + library::ARRIVAL,
    ),
    ("博学广场", -12., -147.),
    ("博学主楼", 0., -257.),
    ("雄楚门", GATE.x, GATE.y + 7.),
    ("南湖体育场", STADIUM.x, STADIUM.y - 13.),
    ("卓越门", -7., 721.),
];
fn pt(x: f32, z: f32) -> Vec2 {
    vec2(x, z)
}
fn xyz(p: Vec2, h: f32) -> Vec3 {
    vec3(p.x, h, p.y)
}
fn dir(a: f32) -> Vec2 {
    pt(a.sin(), -a.cos())
}
fn stop(i: usize) -> Vec2 {
    pt(STOPS[i].1, STOPS[i].2)
}
#[derive(Clone, Copy)]
struct Block {
    p: Vec2,
    r: Vec2,
}
impl Block {
    fn hit(self, p: Vec2, r: f32) -> bool {
        let d = (p - self.p).abs() - self.r;
        d.x < r && d.y < r
    }
}
#[derive(Default)]
struct Scene {
    solids: Option<Vec<traversal::Solid>>,
    parts: Vec<Mesh>,
    bounds: Vec<(Vec3, Vec3)>,
    walls: Vec<Block>,
    trees: Vec<(Vec2, f32)>,
    roads: Vec<campus::Road>,
    boards: Vec<life::Board>,
    origin: Vec3,
    yaw: f32,
}
impl Scene {
    fn face(&mut self, v: [Vec3; 4], col: Color) {
        self.quad(v, col, 0.);
    }
    #[allow(clippy::too_many_arguments)]
    fn cube(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, n: u32) {
        let p = vec3(x, y, z);
        self.collider(p, vec3(w, h, d));
        let a = Vec3::X * w * 0.5;
        let b = Vec3::Y * h * 0.5;
        let e = Vec3::Z * d * 0.5;
        for (o, u, v, k) in [
            (a, e, b, 0.72),
            (-a, e, b, 0.94),
            (e, a, b, 0.89),
            (-e, a, b, 0.78),
            (b, a, e, 1.),
            (-b, a, e, 0.6),
        ] {
            let q = p + o;
            self.quad(
                [q - u - v, q + u - v, q + u + v, q - u + v],
                shade(n, k),
                geometry::surface(n),
            );
        }
    }
    fn floor(&mut self, x: f32, z: f32, w: f32, d: f32, y: f32, n: u32) {
        let p = vec3(x, y, z);
        let a = Vec3::X * w * 0.5;
        let b = Vec3::Z * d * 0.5;
        self.quad(
            [p - a - b, p + a - b, p + a + b, p - a + b],
            c(n),
            geometry::surface(n),
        );
    }
    fn oval(&mut self, x: f32, y: f32, z: f32, w: f32, d: f32, n: u32) {
        let p = vec3(x, y, z);
        let f = |i: i32| {
            let a = i as f32 * TAU / 32.;
            p + vec3(w * a.cos(), 0., d * a.sin())
        };
        for i in (0..32).step_by(2) {
            self.quad([p, f(i), f(i + 1), f(i + 2)], c(n), geometry::surface(n));
        }
    }
    fn ball(&mut self, p: Vec3, r: Vec3, n: u32) {
        let f = |i: i32, j: i32| {
            let a = i as f32 * TAU / 7. + j as f32 * 0.35;
            let b = j as f32 * PI / 4.;
            p + r * vec3(a.cos() * b.sin(), b.cos(), a.sin() * b.sin())
        };
        for i in 0..7 {
            for j in 0..4 {
                let v = [f(i, j), f(i + 1, j), f(i + 1, j + 1), f(i, j + 1)];
                let k = 0.77
                    + 0.23
                        * ((v[0] + v[2]) * 0.5 - p)
                            .normalize_or_zero()
                            .dot(vec3(-0.6, 0.75, 0.25));
                self.face(v, shade(n, k));
            }
        }
    }
    fn wall(&mut self, x: f32, z: f32, w: f32, d: f32) {
        self.walls.push(Block {
            p: pt(x, z),
            r: pt(w, d) * 0.5,
        });
    }
    fn draw(&self) {
        for m in &self.parts {
            draw_mesh(m)
        }
    }
}
mod buildings;
mod campus;
use campus::world;
mod models;
use models::{Ride, person};
fn clear(w: &[Block], p: Vec2, r: f32) -> bool {
    p.x.abs() + r < 609.5 && p.y.abs() + r < 779.5 && !w.iter().any(|b| b.hit(p, r))
}
fn slide(w: &[Block], mut p: Vec2, d: Vec2, r: f32) -> Vec2 {
    let n = (d.length() / 0.25).ceil().max(1.);
    for _ in 0..n as i32 {
        let x = p + pt(d.x / n, 0.);
        if clear(w, x, r) {
            p = x
        }
        let z = p + pt(0., d.y / n);
        if clear(w, z, r) {
            p = z
        }
    }
    p
}
const START: Vec2 = Vec2::new(-12., -107.);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VehicleKind {
    Car,
    Bike,
    Scooter,
}
#[derive(Clone, Copy, Debug)]
struct VehicleAction {
    kind: VehicleKind,
    entering: bool,
    timer: f32,
    service: Option<life::Service>,
}
const VEHICLE_ACTION_TIME: f32 = 0.84;

struct Game {
    p: Vec2,
    yaw: f32,
    face: f32,
    chase: chase::Chase,
    zoom: f32,
    pitch: f32,
    bike: bool,
    scooter: bool,
    suspension: street::Suspension,
    props: street::Props,
    wildlife: wildlife::Wildlife,
    motion: traversal::Motion,
    combat_fx: incident::CombatFx,
    library: library::Library,
    practice_spot: usize,
    garden_stop: usize,
    incident: Option<incident::Incident>,
    pursuit: Option<incident::Pursuit>,
    crowd: incident::Crowd,
    thrown: Option<incident::Throw>,
    attack_yaw: f32,
    attack_inset: f32,
    vehicle_action: Option<VehicleAction>,
    vehicle_pending: Option<VehicleKind>,
    health: f32,
    downed: f32,
    next_meal: f32,
    weapon: incident::Weapon,
    stones: u8,
    attack_timer: f32,
    attack_cooldown: f32,
    dodge_timer: f32,
    dodge_cooldown: f32,
    dodge_dir: Vec2,
    driving: bool,
    velocity: Vec2,
    h: f32,
    vy: f32,
    phase: f32,
    visited: u8,
    goal: usize,
    revisit: Option<usize>,
    dorm: Option<usize>,
    path: Vec<Vec2>,
    car_path: bool,
    toast: String,
    ttl: f32,
    map: bool,
    directory: bool,
    parcels: u8,
    journal: journal::Journal,
    stamps: u32,
    deliveries: delivery::Deliveries,
    bird: bool,
    elapsed: f32,
    best_trial: Option<f32>,
    trial: bool,
    time: f32,
}
impl Default for Game {
    fn default() -> Self {
        Self {
            p: START,
            yaw: 0.,
            face: 0.,
            chase: Default::default(),
            zoom: 4.9,
            pitch: -0.038,
            bike: false,
            scooter: false,
            suspension: Default::default(),
            props: Default::default(),
            wildlife: Default::default(),
            motion: Default::default(),
            combat_fx: Default::default(),
            library: Default::default(),
            practice_spot: 0,
            garden_stop: 0,
            incident: None,
            pursuit: None,
            crowd: Default::default(),
            thrown: None,
            attack_yaw: 0.,
            attack_inset: 0.,
            vehicle_action: None,
            vehicle_pending: None,
            health: 100.,
            downed: 0.,
            next_meal: 0.,
            weapon: incident::Weapon::Stick,
            stones: 6,
            attack_timer: 0.,
            attack_cooldown: 0.,
            dodge_timer: 0.,
            dodge_cooldown: 0.,
            dodge_dir: Vec2::ZERO,
            driving: false,
            velocity: Vec2::ZERO,
            h: 0.,
            vy: 0.,
            phase: 0.,
            visited: 0,
            goal: 2,
            revisit: None,
            dorm: None,
            path: vec![],
            car_path: false,
            toast: String::new(),
            ttl: 0.,
            map: false,
            directory: false,
            parcels: 0,
            journal: Default::default(),
            stamps: 0,
            deliveries: Default::default(),
            bird: false,
            elapsed: 0.,
            best_trial: None,
            trial: false,
            time: 0.,
        }
    }
}
impl Game {
    fn event_active(&self) -> bool {
        self.downed > 0.
            || self.incident.is_some()
            || self.pursuit.as_ref().is_some_and(|p| p.caught > 0.)
    }
    fn reset_round(&mut self, trial: bool) {
        let free = self.chase.free;
        let records = self.journal.records;
        *self = Self {
            trial,
            bike: trial,
            best_trial: self.best_trial,

            ..Self::default()
        };
        self.chase.free = free;
        self.journal.records = records;
        if trial {
            self.pitch = 0.22;
            self.goal = self.nearest_stop();
        }
    }
    fn can_travel(&self) -> bool {
        !self.event_active()
            && self.pursuit.is_none()
            && !self.vehicle_action_active()
            && self.attack_timer <= 0.
            && self.dodge_timer <= 0.
            && self.thrown.is_none()
    }
    fn select_stop(&mut self, i: usize) {
        self.clear_activity();
        self.deliveries.tracking = None;
        self.dorm = None;
        if self.visited & (1 << i) == 0 {
            self.goal = i;
        } else if !self.trial {
            self.revisit = Some(i);
        }
    }
    fn target_stop(&self) -> usize {
        self.revisit.unwrap_or(self.goal)
    }
    fn nearest_stop(&self) -> usize {
        (0..STOPS.len())
            .filter(|i| self.visited & (1 << i) == 0)
            .min_by(|&a, &b| {
                self.p
                    .distance_squared(stop(a))
                    .total_cmp(&self.p.distance_squared(stop(b)))
            })
            .unwrap_or(self.goal)
    }
    fn step_ending(&mut self, dt: f32, restart: bool) -> bool {
        let timer = if self.downed > 0. {
            &mut self.downed
        } else if let Some(p) = self.pursuit.as_mut().filter(|p| p.caught > 0.) {
            &mut p.caught
        } else {
            return false;
        };
        if *timer >= 4.2 || (restart && *timer >= 0.64) {
            self.reset_round(false);
        } else {
            *timer += dt;
        }
        true
    }
    fn say(&mut self, s: String) {
        self.toast = s;
        self.ttl = 2.6;
    }
    fn current_vehicle(&self) -> Option<VehicleKind> {
        if self.driving {
            Some(VehicleKind::Car)
        } else if self.bike {
            Some(if self.scooter {
                VehicleKind::Scooter
            } else {
                VehicleKind::Bike
            })
        } else {
            None
        }
    }
    fn vehicle_action_active(&self) -> bool {
        self.vehicle_action.is_some()
    }
    pub(crate) fn vehicle_action_pose(&self) -> Option<traversal::Pose> {
        self.vehicle_action
            .map(|a| traversal::Pose::vehicle_mount(a.timer / VEHICLE_ACTION_TIME, a.entering))
    }
    fn vehicle_action_progress(&self) -> Option<f32> {
        self.vehicle_action
            .map(|a| (a.timer / VEHICLE_ACTION_TIME).clamp(0., 1.))
    }
    fn request_vehicle(&mut self, kind: VehicleKind, scene: &Scene) {
        if self.vehicle_action_active() || self.event_active() || self.pursuit.is_some() {
            return;
        }
        let current = self.current_vehicle();
        if self.running() {
            self.say("约跑中请步行，F2 可结束约跑".into());
            return;
        }
        if current == Some(kind) {
            self.begin_vehicle_action(kind, false);
            self.say("正在下车".into());
        } else if !self.vehicle_room(scene, kind == VehicleKind::Car) {
            self.say("请移到空旷处再召唤载具".into());
        } else if let Some(old) = current {
            self.begin_vehicle_action(old, false);
            self.vehicle_pending = Some(kind);
            self.say("正在换车".into());
        } else {
            self.begin_vehicle_action(kind, true);
            self.say(
                match kind {
                    VehicleKind::Car => "正在召唤汽车",
                    VehicleKind::Bike => "正在召唤自行车",
                    VehicleKind::Scooter => "正在召唤滑板车",
                }
                .into(),
            );
        }
    }
    fn begin_vehicle_action(&mut self, kind: VehicleKind, entering: bool) {
        if entering && kind == VehicleKind::Car {
            // Use the heading checked for clearance throughout the mount.
            self.face = self.yaw;
        }
        self.vehicle_action = Some(VehicleAction {
            kind,
            entering,
            timer: 0.,
            service: None,
        });
        self.velocity = Vec2::ZERO;
        self.attack_timer = 0.;
        self.thrown = None;
        self.dodge_timer = 0.;
        self.vehicle_pending = None;
    }
    pub(crate) fn step_vehicle_action(&mut self, dt: f32) -> bool {
        let Some(mut action) = self.vehicle_action else {
            return false;
        };
        action.timer += dt;
        if action.timer < VEHICLE_ACTION_TIME {
            self.vehicle_action = Some(action);
            self.velocity = Vec2::ZERO;
            return true;
        }
        if action.entering {
            self.driving = action.kind == VehicleKind::Car;
            self.bike = matches!(action.kind, VehicleKind::Bike | VehicleKind::Scooter);
            self.scooter = action.kind == VehicleKind::Scooter;
            self.suspension = Default::default();
        } else {
            self.driving = false;
            self.bike = false;
            self.scooter = false;
            self.h = traversal::vehicle_ground(self.p);
            self.suspension = Default::default();
        }
        self.vehicle_action = None;
        if let Some(service) = action.service {
            if self.nearby() == Some(service) {
                self.interact();
            }
            return true;
        }
        if let Some(next) = self.vehicle_pending.take() {
            self.begin_vehicle_action(next, true);
            return true;
        }
        false
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn demo_vehicle_action(&mut self, kind: VehicleKind, entering: bool) {
        self.begin_vehicle_action(kind, entering);
    }
    fn tick(&mut self, dt: f32, scene: &Scene, input: &controls::Controls) {
        self.combat_fx.step(dt);
        let w = &scene.walls;
        if self.incident.is_some() {
            self.event_tick(dt, w, is_key_pressed(KeyCode::Enter));
            return;
        }
        if self.step_ending(dt, is_key_pressed(KeyCode::Enter)) {
            return;
        }
        self.props.step(dt);
        if !self.library.open && self.library.slide > 0. && self.in_doorway() {
            self.library.open = true;
        }
        self.library.step(dt);
        self.time += dt;
        self.ttl -= dt;
        if self.trial && self.visited != 127 {
            self.elapsed += dt;
        }
        // Sense nearby barriers before resolving hits, including newly opened doors.
        let sensed_at = self.p;
        self.nearby_solids(scene);
        self.step_people(dt, scene);
        if self.downed > 0. {
            return;
        }
        self.advance_attack(dt, w);
        self.attack_cooldown = (self.attack_cooldown - dt).max(0.);
        self.dodge_cooldown = (self.dodge_cooldown - dt).max(0.);
        if let Some((at, amount)) =
            self.wildlife
                .step(dt, self.time, self.p, self.velocity.length(), w)
            && self.can_reach_attacker(at, w)
        {
            self.take_hit(at, amount);
            self.say("动物被激怒了，正在反击".into());
        }
        if self.downed > 0. || self.step_vehicle_action(dt) || self.observe_input(input, dt) {
            return;
        }
        let key = |k| input.down(k) as u8 as f32;
        if let Some((_, kind)) = [
            (KeyCode::C, VehicleKind::Car),
            (KeyCode::F, VehicleKind::Bike),
            (KeyCode::X, VehicleKind::Scooter),
        ]
        .into_iter()
        .find(|(k, _)| is_key_pressed(*k))
        {
            self.request_vehicle(kind, scene);
            if self.vehicle_action_active() {
                return;
            }
        }
        if !self.bike && !self.driving && self.attack_timer <= 0. && is_key_pressed(KeyCode::Tab) {
            self.weapon = self.weapon.next();
            self.say(if self.weapon == incident::Weapon::Stone {
                format!("已切换到石子，剩余 {} 枚", self.stones)
            } else {
                "已切换到木棍".into()
            });
        }
        if self.pursuit.is_none()
            && let Some(i) = guide::shortcut()
        {
            self.visit(i, true);
        }
        if self.pursuit.is_none() && is_key_pressed(KeyCode::O) {
            self.visit_garden();
        }
        if self.pursuit.is_none() && is_key_pressed(KeyCode::I) {
            self.practice();
        }
        if is_key_pressed(KeyCode::Enter) {
            self.toggle_delivery();
        }
        if is_key_pressed(KeyCode::G) {
            self.request_interaction();
            if self.vehicle_action_active() {
                return;
            }
        }
        if self.pursuit.is_none() && is_key_pressed(KeyCode::Z) {
            self.visit_zhiyuan();
        }
        if self.can_travel() && is_key_pressed(KeyCode::R) {
            self.clear_activity();
            self.reset_motion();
            self.dorm = None;
            self.p = START;
            self.h = 0.;
            self.vy = 0.;
            self.suspension = Default::default();
            self.yaw = 0.;
            self.face = 0.;
            self.velocity = Vec2::ZERO;
            self.pitch = if self.trial { 0.22 } else { -0.038 };
            self.bird = false;
            self.vehicle_action = None;
            self.vehicle_pending = None;
            self.zoom = 4.9;
        }
        if self.pursuit.is_none() && is_key_pressed(KeyCode::T) {
            let race = !self.trial;
            self.reset_round(race);
            self.say(
                if race {
                    "计时出发   /   集齐七处地标"
                } else {
                    "自由漫游"
                }
                .into(),
            );
        }
        if self.pursuit.is_none()
            && self.attack_timer <= 0.
            && self.thrown.is_none()
            && is_key_pressed(KeyCode::B)
        {
            self.bird = !self.bird;
            self.chase.reset();
        }
        if is_key_pressed(KeyCode::Y) {
            self.chase.free = !self.chase.free;
            self.chase.reset();
            self.say(
                if self.chase.free {
                    "自由视角   /   Y"
                } else {
                    "自动视角   /   Y"
                }
                .into(),
            );
        }
        let mouse = if is_key_pressed(KeyCode::R) {
            Vec2::ZERO
        } else {
            input.mouse
        };
        let look = (key(KeyCode::Right) - key(KeyCode::Left) + key(KeyCode::E) - key(KeyCode::Q))
            * dt
            * 2.2
            + mouse.x * 0.00198;
        self.yaw += look;
        let keys = pt(
            key(KeyCode::D) - key(KeyCode::A),
            key(KeyCode::W) - key(KeyCode::S),
        );
        if input.attack_pressed() {
            self.start_attack();
        }
        let space = is_key_pressed(KeyCode::Space);
        let dodge = self.pursuit.is_some() && keys.x != 0.;
        let jump = space && !dodge && self.dodge_timer <= 0. && self.attack_timer <= 0.;
        if space && dodge {
            self.start_dodge(keys.x);
        }
        let freelook = is_mouse_button_down(MouseButton::Right);
        let manual = freelook
            || mouse.length_squared() > 0.04
            || look.abs() > 0.0002
            || input.down(KeyCode::Up)
            || input.down(KeyCode::Down);
        let d = if self.bird {
            dir(self.yaw) * keys.y + dir(self.yaw).perp() * keys.x
        } else {
            self.chase
                .direction(keys, self.yaw, if freelook { 0. } else { look }, manual, dt)
        };
        self.pitch =
            (self.pitch + (key(KeyCode::Down) - key(KeyCode::Up)) * dt + mouse.y * 0.00182)
                .clamp(-0.57, 1.24);
        self.zoom = (self.zoom - mouse_wheel().1.clamp(-1., 1.) * 0.55).clamp(3., 14.);
        if self.p != sensed_at
            || self.motion.solids.is_empty()
                && (is_key_pressed(KeyCode::R) || is_key_pressed(KeyCode::T))
        {
            self.nearby_solids(scene);
        }
        if !self.bike && !self.driving {
            for (k, pose) in [
                (KeyCode::J, traversal::Stance::Squat),
                (KeyCode::N, traversal::Stance::Crawl),
            ] {
                if is_key_pressed(k) {
                    self.change_stance(pose);
                }
            }
        }
        let last_face = self.face;
        if self.driving {
            let gas = keys.y;
            let brake = input.down(KeyCode::Space);
            let v = self.velocity.dot(dir(self.face));
            let turn = keys.x * 1.95 * (v / 4.).clamp(-1., 1.) * dt;
            self.face += turn;
            let target = if brake {
                0.
            } else if gas < 0. {
                -8.
            } else {
                gas * 23.
            };
            let accel = if brake {
                33.
            } else if v * gas < 0. {
                21.
            } else if gas == 0. {
                5.
            } else {
                10.
            };
            let traction = (1. - self.motion.water / 0.72).clamp(0., 1.);
            let next = v + (target - v).clamp(-accel * dt, accel * dt) * traction;
            self.velocity = dir(self.face) * next;
        } else {
            let braking = self.bike && input.down(KeyCode::Space);
            let boost = input.down(KeyCode::LeftShift);
            if self.bike {
                if self.motion.water < 0.72 {
                    self.ride(d, boost, braking, campus::on_road(scene, self.p), dt);
                }
            } else {
                // Ease out of a run while planting the leading foot for a strike.
                let speed = self.motion.speed(boost) * (1. - 0.84 * self.attack_weight());
                self.velocity = self
                    .velocity
                    .lerp(d.normalize_or_zero() * speed, 1. - (-dt * 15.).exp());
            }
            if self.velocity.length() > 0.2 && self.dodge_timer <= 0. && self.attack_timer <= 0. {
                let angle = self.velocity.x.atan2(-self.velocity.y) - self.face;
                // Let the shoulders and planted foot catch up over a few
                // frames instead of snapping the whole body to the new run
                // direction.
                self.face += angle.sin().atan2(angle.cos()) * (1. - (-11. * dt).exp());
            }
        }
        if self.bike || self.driving {
            self.limit_vehicle_turn(last_face);
        }
        if !self.bird && self.attack_timer <= 0. {
            self.chase
                .follow(&mut self.yaw, self.face, self.velocity.length(), dt);
        }
        if !self.bike && !self.driving {
            self.check_turn(last_face);
            self.foot_step(
                dt,
                jump,
                !dodge
                    && self.dodge_timer <= 0.
                    && self.attack_timer <= 0.
                    && input.down(KeyCode::Space),
            );
            self.check_in();
            self.pursuit_step(dt, w);
            return;
        }
        let old = self.p;
        self.vehicle_step(dt);
        if self.p.abs().max_element() > 1599. {
            self.p = START;
            self.reset_motion();
            self.suspension = Default::default();
            return;
        }
        if self.velocity.length_squared() < 6.25
            && self
                .props
                .blocks(old, self.p, self.face, self.driving, self.bike)
        {
            self.p = old;
            self.h = traversal::vehicle_ground(old);
            self.velocity = Vec2::ZERO;
        }
        self.road_step(old, dt, w);
        self.phase += self.p.distance(old)
            * if self.velocity.length() < 5. {
                3.
            } else {
                1.85
            };
        if self.incident.is_none() {
            self.check_in();
        }
    }
    fn road_step(&mut self, old: Vec2, dt: f32, w: &[Block]) {
        if self.bike || self.driving {
            self.velocity *=
                self.suspension
                    .step(old, self.p, self.face, dt, self.driving, self.scooter);
            self.contacts(old, dt, w);
        }
    }
    fn visit_zhiyuan(&mut self) {
        if !self.can_travel() {
            return;
        }
        if self.trial {
            self.dorm = Some(0);
            self.say("已导航至智园入口".into());
            return;
        }
        self.suspension = Default::default();
        self.clear_activity();
        self.p = pt(-395., 101.);
        self.reset_motion();
        self.yaw = 0.;
        self.face = 0.;
        self.velocity = Vec2::ZERO;
        self.h = 0.;
        self.vy = 0.;
        self.zoom = 4.9;
        self.pitch = 0.03;
        self.bird = false;
        self.dorm = None;
        self.say("智园宿舍   /   M 选择楼号".into());
    }
    fn check_in(&mut self) {
        self.lap_step();
        if (self.h - traversal::vehicle_ground(self.p)).abs() > 1.6 || self.event_active() {
            return;
        }
        if let Some(i) = self.revisit
            && self.p.distance(stop(i)) < 4.5
        {
            self.revisit = None;
            self.say(format!("已到达   /   {}", STOPS[i].0));
        }
        if self.deliveries.tracking.is_none()
            && let Some(i) = self.dorm
        {
            let place = zhiyuan::PLACES[i];
            if self.p.distance(place.approach()) < 4.5 {
                self.dorm = None;
                self.say(format!("已到达   /   {}", place.name));
            }
        }
        for (i, (name, _, _)) in STOPS.iter().enumerate() {
            if self.visited & (1 << i) == 0 && self.p.distance(stop(i)) < 4.5 {
                self.visited |= 1 << i;
                self.say(format!("已打卡   /   {name}"));
                if self.visited == 127 {
                    let message = if self.trial {
                        let record = self.best_trial.is_none_or(|t| self.elapsed < t);
                        if record {
                            self.best_trial = Some(self.elapsed);
                        }
                        format!(
                            "环校完成   /   {:.2} 秒{}",
                            self.elapsed,
                            if record { "   本次最佳" } else { "" }
                        )
                    } else {
                        "七处地标已集齐   /   南湖探索家".into()
                    };
                    self.say(message);
                } else if self.goal == i {
                    self.goal = self.nearest_stop();
                }
            }
        }
    }
    // Anchor the arrows to distance from the next turn so they stay on
    // the pavement as the rider approaches instead of sliding with the camera.
    fn course_marks(&self, mut emit: impl FnMut(Vec2, Vec2)) {
        let mut a = self.p;
        let mut remaining: f32 = if self.driving { 42. } else { 27. };
        for &b in self.path.iter().skip(1) {
            let distance = a.distance(b);
            let forward = (b - a).normalize_or_zero();
            let mut along = (distance - 2.).rem_euclid(6.);
            while along < remaining.min(distance) {
                let p = a + forward * along;
                if p.distance(self.p) > 3. && self.path.last().is_some_and(|q| p.distance(*q) > 5.)
                {
                    emit(p, forward);
                }
                along += 6.;
            }
            remaining -= distance;
            if remaining <= 0. {
                break;
            }
            a = b;
        }
    }
    fn draw_course(&self, s: &mut Scene) {
        self.course_marks(|p, forward| {
            if self
                .motion
                .solids
                .iter()
                .any(|b| b.between(self.p, p, self.h))
            {
                return;
            }
            let y = traversal::vehicle_ground(p) + street::ground(p);
            s.origin = xyz(p, y + 0.105);
            s.yaw = forward.x.atan2(-forward.y);
            for sign in [-1., 1.] {
                let x = 0.68 * sign;
                let points = [
                    vec3(0., 0., -0.58),
                    vec3(x, 0., 0.10),
                    vec3(x, 0., 0.44),
                    vec3(0., 0., -0.24),
                ];
                s.face(
                    points,
                    c(if self.deliveries.tracking.is_some() {
                        delivery::MINT
                    } else {
                        0xffc643
                    }),
                );
            }
        });
    }
    fn path_length(&self) -> f32 {
        let mut last = self.p;
        self.path
            .iter()
            .skip(1)
            .map(|p| {
                let segment = last.distance(*p);
                last = *p;
                segment
            })
            .sum()
    }
    fn navigate(&mut self, w: &[Block]) {
        if self.wildlife.watching || self.pursuit.is_some() || self.incident.is_some() {
            self.path.clear();
            return;
        }
        if self.lap_route() {
            return;
        }
        if self.journal.active.is_some()
            || self.navigation_place().is_none() && self.revisit.is_none() && self.visited == 127
        {
            self.path.clear();
            return;
        }
        let goal = self.delivery_goal().unwrap_or_else(|| {
            self.dorm.map_or_else(
                || stop(self.target_stop()),
                |i| zhiyuan::PLACES[i].approach(),
            )
        });
        let q = self.p - library::CENTER;
        if q.x.abs() <= library::BASE_X + 0.4 && q.y.abs() <= library::STAIR_END + 0.4 {
            let in_hall = q.x.abs() < 15.5 && q.y.abs() < library::DOOR + 0.05;
            let side = if in_hall {
                (goal.y - library::CENTER.y).signum()
            } else {
                q.y.signum()
            };
            let point = |x, z| library::CENTER + pt(x, z);
            // The recessed lower doors lead back out to ground level. Their
            // paths must clear the full podium before joining the street grid.
            let ground_exit = if self.h < 0.35 && q.x.abs() > library::STAIR_X {
                if q.x.abs() > library::BASE_X - 14. && (q.y.abs() - 20.).abs() <= 2.5 {
                    Some(point(q.x.signum() * (library::BASE_X + 1.4), q.y))
                } else if q.y >= library::APRON {
                    Some(point(q.x, library::STAIR_END + 1.4))
                } else {
                    None
                }
            } else {
                None
            };
            let exit = ground_exit.unwrap_or_else(|| point(0., side * library::ARRIVAL));
            if self.path.last() != Some(&goal)
                || self.path.first().is_none_or(|p| p.distance(self.p) > 2.)
                || !self.path.contains(&exit)
            {
                self.path = vec![self.p];
                if ground_exit.is_some()
                    || (q.x.abs() <= library::STAIR_X && q.y.abs() >= library::APRON)
                {
                    self.path.extend(route(w, exit, goal, 0.38));
                    return;
                }
                if in_hall {
                    // Walk around the checkout desk before turning into the south door.
                    if side > 0. && q.y < 27.5 {
                        let x = if q.x < 0. { -3.85 } else { 3.85 };
                        self.path.extend([point(x, q.y), point(x, 28.)]);
                    }
                    self.path.push(point(0., 32. * side));
                } else if q.x.abs() > library::HALF_WIDTH {
                    self.path.push(point(50. * q.x.signum(), side * 46.));
                }
                self.path.push(point(0., side * 47.));
                self.path.extend(route(w, exit, goal, 0.38));
            }
            return;
        }
        if self.path.last() != Some(&goal)
            || self.path[0].distance(self.p) > 6.
            || self.path.len() > 2 && self.path[1].distance(self.p) < 2.
            || self.car_path != self.driving
        {
            self.path = route(w, self.p, goal, if self.driving { 2.2 } else { 0.38 });
            self.car_path = self.driving;
        }
    }
    fn camera(&self, w: &[Block]) -> Camera3D {
        if self.wildlife.watching {
            return self.wildlife.camera(self.time);
        }
        if let Some(cam) = self.incident.as_ref().and_then(|e| e.post_camera(w)) {
            return cam;
        }
        let d = dir(self.yaw);
        let zoom = self.zoom
            + if self.driving {
                3.35
            } else if self.bike {
                0.8
            } else {
                0.
            };
        if self.bird {
            let height = zoom * 40.;
            let target = xyz(self.p, 0.);
            return Camera3D {
                position: target + xyz(-d * height * (0.82 - self.pitch * 0.52), height),
                target,
                up: Vec3::Y,
                z_near: height * 0.32,
                z_far: 2200.,
                fovy: 1.09,
                ..Default::default()
            };
        }
        let ceiling = life::ceiling(self.p);
        let foot = !self.driving && !self.bike && self.incident.is_none();
        let eye = if foot {
            self.motion.eye()
        } else {
            1.02 - 0.74 * self.motion.fx.sink
        };
        let extension = if foot {
            self.motion.camera_scale()
        } else {
            1. - 0.48 * self.motion.water
        };
        let mut dist = if ceiling && self.pitch > 0.1 {
            zoom.min(2.1 / (self.pitch.sin() + 0.19))
        } else {
            zoom
        };
        let ray_length = dist;
        for i in 1..=40 {
            let l = ray_length * i as f32 / 40.;
            let point = self.p - d * l * self.pitch.cos();
            let blocked = if self.incident.is_none() && !self.motion.solids.is_empty() {
                self.motion.camera_hit(
                    point,
                    self.h + eye + 0.19 * dist * extension + l * self.pitch.sin(),
                )
            } else {
                !clear(w, point, 0.18)
            };
            if blocked {
                dist = (l - 0.2).max(0.1);
                break;
            }
        }
        let target = xyz(
            self.p,
            eye + self.h
                + self.suspension.lift * 0.83
                + dist * 0.19 * extension
                + if dist < 1. {
                    0.54 * (1. - dist) * extension
                } else {
                    0.
                },
        );
        Camera3D {
            position: target
                + self.motion.fx.shake()
                + xyz(
                    -d * dist * self.pitch.cos(),
                    (dist * (self.pitch - self.suspension.pitch * 0.28).sin())
                        .max(0.34 + boxue::grade(self.p - d * dist * self.pitch.cos()) - target.y),
                ),
            target,
            up: Vec3::Y,
            z_near: 0.24,
            z_far: 1080.,
            fovy: 0.98,
            ..Default::default()
        }
    }
}
// The HUD uses one dynamic font. A new glyph can grow its atlas, which
// invalidates the texture and UVs referenced by earlier batched labels.
fn text_width(font: &Font, text: &str, size: u16) -> f32 {
    thread_local! {
        static SEEN: std::cell::RefCell<std::collections::HashSet<(char, u16)>> = Default::default();
    }
    let px = (size as f32 * screen_dpi_scale()).ceil() as u16;
    let changed = SEEN.with_borrow_mut(|set| {
        let count = set.len();
        set.extend(text.chars().map(|ch| (ch, px)));
        set.len() != count
    });
    if changed {
        // Finish on the permanent white texture. Otherwise miniquad restores
        // the previous atlas binding after Macroquad has deleted it on growth.
        draw_rectangle(0., 0., 0., 0., BLANK);
        // SAFETY: on the main render thread, with no active backend borrow.
        unsafe {
            macroquad::window::get_internal_gl().flush();
        }
    }
    measure_text(text, Some(font), size, 1.).width
}
fn fitted_size(font: &Font, text: &str, max: u16, width: f32) -> u16 {
    (11..=max)
        .rev()
        .find(|&size| text_width(font, text, size) <= width)
        .unwrap_or(11)
}
fn label(font: &Font, t: &str, x: f32, y: f32, size: u16, col: Color, center: bool) {
    // Measuring also rasterizes every new character before drawing the line,
    // so a new name needs a single texture upload, not one per character.
    let width = text_width(font, t, size);
    let dx = if center { width * 0.5 } else { 0. };
    draw_text_ex(
        t,
        x - dx,
        y,
        TextParams {
            font: Some(font),
            font_size: size,
            color: col,
            ..Default::default()
        },
    );
}
fn sign(font: &Font, t: &str, z: f32, y: f32, w: f32, h: f32) -> (Mesh, RenderTarget) {
    let rt = render_target(1024, 96);
    set_camera(&Camera2D {
        render_target: Some(rt.clone()),
        ..Camera2D::from_display_rect(Rect::new(0., 0., 1024., 96.))
    });
    clear_background(c(0x3c4447));
    label(font, t, 512., 73., 70, c(0xe1d1aa), true);
    set_default_camera();
    let mut m = Mesh {
        vertices: vec![],
        indices: vec![],
        texture: Some(rt.texture.clone()),
    };
    for side in [-1., 1.] {
        for (u, v) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
            m.vertices.push(Vertex::new(
                (u - 0.5) * side * w,
                y + (v - 0.5) * h,
                z * side,
                u,
                v,
                WHITE,
            ));
        }
        let i = m.vertices.len() as u16 - 4;
        m.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    (m, rt)
}
fn actors(g: &Game, cam: &Camera3D) -> Scene {
    let mut s = Scene::default();
    // The vestibule glazing is part of the facade even in aerial views.
    g.library.draw(&mut s, cam.target.xz());
    if g.bird {
        return s;
    }
    let in_sight = |p: Vec2| {
        let diff = p - cam.target.xz();
        diff.length() < 53. && diff.dot((cam.target - cam.position).xz().normalize_or_zero()) > -17.
    };
    g.props.draw(&mut s, cam.target.xz());
    // Keep people immediately behind the avatar from filling the lens.
    g.draw_people(&mut s, |p| {
        in_sight(p) && p.distance_squared(cam.position.xz()) > 1.96
    });
    life::staff(&mut s, cam);
    wildlife::draw(&mut s, g, cam);
    g.combat_fx.draw_world(&mut s);
    if g.wildlife.watching {
        return s;
    }
    g.draw_deliveries(&mut s, cam);
    g.activity_props(&mut s);
    let delivery = g.deliveries.tracking.is_some();
    if (g.trial || delivery || g.running()) && !g.map && !g.event_active() {
        g.draw_course(&mut s);
    }
    if let Some(dest) = g
        .path
        .last()
        .copied()
        .filter(|p| !g.running() && g.incident.is_none() && in_sight(*p))
    {
        s.origin = xyz(dest, traversal::vehicle_ground(dest) + street::ground(dest));
        s.yaw = g.time * 1.4;
        let n = if delivery { delivery::MINT } else { GOLD };
        let radius = if delivery { 1.4 } else { 4.4 };
        for j in 0..36 {
            let a = j as f32 * TAU / 36.;
            s.cube(
                a.sin() * radius,
                0.09,
                a.cos() * radius,
                radius * 0.078,
                0.028,
                radius * 0.042,
                n,
            );
        }
        let y = (if delivery { 2.35 } else { 1.7 }) + (g.time * 2.).sin() * 0.1;
        let scale = if delivery { 0.55 } else { 1. };
        for j in 0..8 {
            let a = j as f32 * TAU / 8.;
            let b = a + TAU / 8.;
            let p = vec3(0., y, 0.);
            let q = p + xyz(dir(a) * (scale * 0.28), 0.);
            let r = p + xyz(dir(b) * (scale * 0.28), 0.);
            for k in [-1., 1.] {
                let v = p + Vec3::Y * k * (0.45 * scale);
                s.face([v, q, r, v], shade(n, 0.78 + 0.14 * k + 0.08 * a.sin()));
            }
        }
    }
    g.motion.fx.draw(&mut s, g);
    let distance = cam.position.distance(cam.target);
    if distance < if g.driving { 2.34 } else { 0.82 } {
        return s;
    }
    let action = g.vehicle_action_active();
    let actor_start = street::mark(&s);
    if g.driving && !action {
        car(
            &mut s,
            g.p,
            g.face,
            0x39646e,
            is_key_down(KeyCode::Space) || is_key_down(KeyCode::S),
            g.suspension.spin,
        );
    } else {
        if let Some(vehicle_action) = g.vehicle_action {
            // Keep the vehicle in the scene while the character mounts or
            // dismounts. This gives the hands and feet a visible target and
            // avoids a pop-in at the end of the transition.
            if vehicle_action.kind == VehicleKind::Car {
                let phase = g.vehicle_action_progress().unwrap_or(0.);
                let reveal = if vehicle_action.entering {
                    ((phase - 0.10) / 0.58).clamp(0., 1.)
                } else {
                    ((0.92 - phase) / 0.58).clamp(0., 1.)
                };
                car(
                    &mut s,
                    g.p,
                    g.face,
                    dim_hex(0x39646e, 0.56 + 0.44 * reveal),
                    is_key_down(KeyCode::Space) || is_key_down(KeyCode::S),
                    g.suspension.spin,
                );
            }
        }
        let pose = if action {
            let pose = g.body_pose();
            match g.vehicle_action.map(|a| a.kind) {
                Some(VehicleKind::Bike) => Ride::CycleAction {
                    spin: g.suspension.spin,
                    pose: match pose {
                        Ride::Action(pose) => pose,
                        _ => traversal::Pose::default(),
                    },
                },
                Some(VehicleKind::Scooter) => Ride::ScooterAction(match pose {
                    Ride::Action(pose) => pose,
                    _ => traversal::Pose::default(),
                }),
                _ => pose,
            }
        } else if g.bike {
            if g.scooter {
                Ride::Scooter
            } else {
                Ride::Cycle(g.suspension.spin)
            }
        } else {
            g.body_pose()
        };
        person(
            &mut s,
            g.p,
            if g.bike && !action {
                0.
            } else {
                g.h + street::ground(g.p) - g.motion.immersion()
            },
            g.face,
            (g.phase, (g.velocity.length() / 5.).min(1.)),
            pose,
            0xff673a,
        );
        g.draw_cargo(&mut s, pose);
    }
    if !action && (g.bike || g.driving) {
        g.suspension.pose(&mut s, actor_start, g.p, g.face);
        g.motion.fx.vehicle_pose(&mut s, actor_start, g);
    }
    s
}
fn panel(x: f32, y: f32, w: f32, h: f32, color: Color) {
    draw_rectangle(x, y, w, h, color);
}
fn map_rect() -> (Vec2, f32) {
    (pt(screen_width(), screen_height()) * 0.5, {
        let k = (screen_height() - 136.).min(screen_width() - 64.).max(120.) / 1560.;
        if screen_width() >= 820. {
            k.min((screen_width() * 0.5 - 289.) / 610.)
        } else {
            k
        }
    })
}
fn marker(i: usize, mid: Vec2, k: f32) -> Vec2 {
    let offset = match i {
        0 => 13.,
        1 => -13.,
        _ => 0.,
    };
    mid + stop(i) * k + pt(offset, 0.)
}
fn left_label(i: usize) -> bool {
    matches!(i, 1 | 3 | 4)
}
fn map(g: &Game, scene: &Scene, font: &Font) {
    let (mid, k) = if g.map {
        map_rect()
    } else {
        (pt(110., screen_height() - 120.), 0.11)
    };
    let left = mid.x - 610. * k;
    let top = mid.y - 780. * k;
    panel(
        left - 6.,
        top - 6.,
        1220. * k + 12.,
        1560. * k + 12.,
        c(INK),
    );
    draw_rectangle(left, top, 1220. * k, 1560. * k, c(0x99b189));
    draw_rectangle(
        mid.x - 73. * k,
        mid.y - 210. * k,
        146. * k,
        292. * k,
        c(0xe2dacf),
    );
    campus::planting_map(scene, mid, k, g.map);
    for road in &scene.roads {
        let (p, q) = (mid + road.a * k, mid + road.b * k);
        draw_line(p.x, p.y, q.x, q.y, (road.width * k).max(0.65), c(0xf6f0df));
    }
    for b in &scene.walls {
        if b.r.max_element() < 4. || (b.p == library::CENTER && b.r.x == library::BASE_X) {
            continue;
        }
        let p = mid + (b.p - b.r) * k;
        draw_rectangle(
            p.x,
            p.y,
            b.r.x * 2. * k,
            b.r.y * 2. * k,
            c(if b.p.y < -338. && b.r.x < 2.2 && b.r.y > 4. {
                0x559699
            } else {
                0x586c76
            }),
        );
    }
    campus::islands(mid, k);
    let forecourt = mid + pt(0., boxue::COURT) * k;
    let rim = |i: i32| forecourt + dir(i as f32 * PI / 24.) * 35.8 * k;
    for i in -12..12 {
        draw_triangle(forecourt, rim(i), rim(i + 1), c(0xe2dacf));
    }
    draw_rectangle(
        forecourt.x - 35.8 * k,
        forecourt.y,
        71.6 * k,
        20.5 * k,
        c(0xe2dacf),
    );
    draw_circle(forecourt.x, forecourt.y, 10.1 * k, c(0x79965a));
    let center = mid + lake::CENTER * k;
    draw_rectangle(
        center.x - lake::WIDTH * k,
        center.y - lake::HALF_RUN * k,
        2. * lake::WIDTH * k,
        2. * lake::HALF_RUN * k,
        c(0xf1e2bd),
    );
    guide::draw_academic(mid, k, g);
    for b in buildings::SITE {
        let corner = mid + (b.center - b.size * 0.5) * k;
        draw_rectangle(corner.x, corner.y, b.size.x * k, b.size.y * k, c(0xb67945));
    }
    // The pathfinder blocks the raised base. Show the smaller building,
    // planted podium, central roof void and entrance stairs separately.
    library::map_footprint(mid, k);
    sports::map(mid, k);
    if g.map {
        let a = mid + pt(-532., 726.) * k;
        draw_line(a.x, a.y, a.x + 100. * k, a.y, 3., c(INK));
        label(font, "100 米", a.x, a.y - 6., 13, c(INK), false);
    }
    let mut from = mid + g.p * k;
    for pos in g.path.iter().skip(1) {
        let to = mid + *pos * k;
        draw_line(
            from.x,
            from.y,
            to.x,
            to.y,
            if g.map { 5. } else { 2.5 },
            c(0xb53a59),
        );
        from = to;
    }
    if g.map {
        street::draw_symbols(mid, k, |_| true);
    }
    for (i, (name, _, _)) in STOPS.iter().enumerate() {
        let origin = mid + stop(i) * k;
        let p = if g.map { marker(i, mid, k) } else { origin };
        if p != origin {
            draw_line(origin.x, origin.y, p.x, p.y, 1.75, c(INK));
        }
        let done = g.visited & (1 << i) != 0;
        let r = if g.map { 7. } else { 2.6 };
        let n = if g.revisit == Some(i) {
            GOLD
        } else if done {
            0x16946f
        } else if g.navigation_place().is_none() && g.goal == i {
            GOLD
        } else {
            0xfffaf1
        };
        draw_circle(p.x, p.y, r + 1.4, c(INK));
        draw_circle(p.x, p.y, r, c(n));
        if g.map {
            let w = text_width(font, name, 15) + 16.;
            let tx = if left_label(i) {
                p.x - w - 12.
            } else {
                p.x + 12.
            };
            panel(tx, p.y - 13., w, 26., c(INK));
            label(font, name, tx + 8., p.y + 5., 15, c(n), false);
        }
    }
    guide::markers(mid, k, g, font);
    zhiyuan::draw_map(g, scene, font, mid, k);
    if let Some(chase) = &g.pursuit {
        let threat = mid + chase.guard * k;
        draw_circle(threat.x, threat.y, 6., c(INK));
        draw_circle(threat.x, threat.y, 4., c(0xff7f65));
    }
    let p = mid + g.p * k;
    let d = dir(g.yaw);
    let a = dir(g.yaw + PI * 0.5);
    for (r, col) in [(11., WHITE), (8., c(0xec4827))] {
        draw_triangle(
            p + d * r * 1.35,
            p - (d + a) * r * 0.72,
            p - (d - a) * r * 0.72,
            col,
        );
    }
    label(font, "北", left + 9., top + 18., 14, c(INK), false);
    draw_line(left + 17., top + 35., left + 14., top + 21., 2., c(INK));
}
fn direction_arrow(d: Vec2, yaw: f32, p: Vec2, color: Color) {
    let a = d.x.atan2(-d.y) - yaw;
    draw_triangle(
        p + dir(a) * 10.,
        p + dir(a + 2.44) * 8.,
        p + dir(a - 2.44) * 8.,
        color,
    );
}

fn trial_clock(seconds: f32) -> String {
    let ticks = (seconds * 100.).round() as u32;
    format!(
        "{:02} : {:02}.{:02}",
        ticks / 6000,
        ticks / 100 % 60,
        ticks % 100
    )
}

fn hud(g: &Game, s: &Scene, font: &Font) {
    if g.wildlife.watching {
        g.wildlife.overlay(font, &g.journal);
        return;
    }
    let (w, h) = (screen_width(), screen_height());
    let dark = Color::new(0.034, 0.075, 0.115, 0.85);
    let gold = c(0xffca56);
    panel(26., 24., 250., 78., dark);
    draw_rectangle(41., 40., 4., 21., gold);
    label(font, "武理人生-南湖", 55., 59., 20, WHITE, false);
    label(
        font,
        if g.trial { "计时" } else { "自由漫游" },
        195.,
        58.,
        15,
        gold,
        false,
    );
    label(
        font,
        "武汉理工大学   /   南湖校区",
        41.,
        85.,
        15,
        c(0xc5dde6),
        false,
    );
    panel(w - 256., 24., 230., 87., dark);
    if let Some(pursuit) = &g.pursuit {
        let d = pursuit.guard - g.p;
        let status = pursuit.status();
        let progress = pursuit.escape_progress();
        let color = if progress > 0. {
            c(0x65e3b2)
        } else {
            c(0xff936e)
        };
        let title = format!("{}追捕   ·   {:.0} 米", pursuit.who(), d.length());
        label(
            font,
            &title,
            w - 239.,
            52.,
            fitted_size(font, &title, 18, 164.),
            WHITE,
            false,
        );
        draw_rectangle(w - 239., 63., 196., 4., c(0x426077));
        let amount = if progress > 0. {
            progress
        } else {
            (1. - d.length() / 45.).clamp(0., 1.)
        };
        draw_rectangle(w - 239., 63., 196. * amount, 4., color);
        label(
            font,
            &status,
            w - 239.,
            95.,
            fitted_size(font, &status, 16, 196.),
            color,
            false,
        );
        direction_arrow(d, g.yaw, pt(w - 54., 46.), color);
    } else if g.journal.active.is_some() {
        g.activity_hud(font, w - 239., 26.);
    } else if g.deliveries.tracking.is_some() {
        g.courier_panel(font, w - 239., 26.);
    } else {
        let count = g.visited.count_ones();
        label(
            font,
            &format!("校园打卡     {count} / 7"),
            w - 239.,
            52.,
            18,
            WHITE,
            false,
        );
        for i in 0..7 {
            draw_rectangle(
                w - 238. + i as f32 * 28.,
                63.,
                24.,
                4.,
                if g.visited & (1 << i) != 0 {
                    gold
                } else {
                    c(0x426077)
                },
            );
        }
        let hint = if g.path.is_empty() {
            "全部集齐".to_string()
        } else {
            // The full department name stays on the sign and navigation toast.
            // Keep the compact distance line clear of the direction arrow.
            let name = match g.dorm {
                Some(i) if zhiyuan::LABS.contains(&i) => zhiyuan::LAB_NAME,
                Some(i) => zhiyuan::PLACES[i].name,
                None => STOPS[g.target_stop()].0,
            };
            format!("{}  ·  {:.0} 米", name, g.path_length())
        };
        label(
            font,
            &hint,
            w - 239.,
            95.,
            fitted_size(font, &hint, 16, 164.),
            gold,
            false,
        );
        if let Some(p) = g.path.get(1) {
            direction_arrow(*p - g.p, g.yaw, pt(w - 54., 88.), gold);
        }
    }
    if g.trial && !g.map {
        let top = if w >= 700. { 24. } else { 181. };
        let show_best = g.best_trial.is_some() && w >= 700.;
        panel(
            w * 0.5 - 84.,
            top,
            168.,
            if show_best { 68. } else { 45. },
            dark,
        );
        label(
            font,
            &trial_clock(g.elapsed),
            w * 0.5,
            top + 31.,
            22,
            gold,
            true,
        );
        if let Some(best) = g.best_trial.filter(|_| show_best) {
            label(
                font,
                &format!("最佳   {}", trial_clock(best)),
                w * 0.5,
                top + 55.,
                15,
                WHITE,
                true,
            );
        }
    }
    if g.ttl > 0. {
        let room = if w > 785. { w - 504. } else { w - 40. };
        let size = fitted_size(font, &g.toast, 19, room - 32.);
        let width = text_width(font, &g.toast, size) + 32.;
        let top = (h * 0.22).max(if w > 785. {
            100.
        } else if g.trial && w < 700. {
            234.
        } else {
            186.
        });
        panel((w - width) * 0.5, top, width, 46., dark);
        label(font, &g.toast, w * 0.5, top + 30., size, gold, true);
    }
    if !g.bike && !g.driving && !g.map && !g.bird {
        let panel_w = 209.;
        panel(26., 112., panel_w, 64., dark);
        label(font, "生命", 41., 136., 15, WHITE, false);
        draw_rectangle(78., 127., 139., 8., c(0x3f515e));
        draw_rectangle(
            78.,
            127.,
            139. * (g.health / 100.).clamp(0., 1.),
            8.,
            if g.health <= 30. {
                c(0xff754e)
            } else {
                c(0x5fc486)
            },
        );
        label(
            font,
            &format!("{:.0} / 100", g.health),
            148.,
            148.,
            13,
            WHITE,
            true,
        );
        let ammo = if g.journal.active.is_some() && g.pursuit.is_none() {
            if g.running() {
                "操场约跑"
            } else if g.library.checked_out {
                "已借阅植物图鉴"
            } else {
                "校园活动"
            }
            .into()
        } else if g.weapon == incident::Weapon::Stone {
            format!("{} × {}", g.weapon.label(), g.stones)
        } else {
            g.weapon.label().to_string()
        };
        label(font, &ammo, 41., 168., 14, gold, false);
        if g.pursuit.is_some() {
            let dodge = if g.dodge_timer > 0. {
                "侧闪中".into()
            } else if g.dodge_cooldown > 0. {
                format!("侧闪 {:.1} 秒", g.dodge_cooldown)
            } else {
                "侧闪就绪".into()
            };
            label(
                font,
                &dodge,
                130.,
                168.,
                14,
                if g.dodge_cooldown > 0. {
                    c(0xff9d72)
                } else {
                    c(0x65e3b2)
                },
                false,
            );
        }
    }
    if g.map {
        draw_rectangle(0., 0., w, h, Color::new(0.04, 0.1, 0.15, 0.77));
        label(
            font,
            "南湖校区   /   漫游地图",
            w / 2.,
            42.,
            24,
            WHITE,
            true,
        );
        let controls = if g.trial {
            "计时挑战    ·    点击或按数字键导航    ·    M 返回"
        } else {
            "点击导航    ·    数字键直达    ·    L 生活    ·    M 返回"
        };
        label(
            font,
            controls,
            w / 2.,
            h - 39.,
            fitted_size(font, controls, 17, w - 28.),
            WHITE,
            true,
        );
    } else {
        let mode = if let Some(action) = g.vehicle_action {
            if action.entering { "上车" } else { "下车" }
        } else if (g.driving || g.bike) && g.motion.water >= 0.72 {
            if g.driving { "熄火" } else { "入水" }
        } else if g.driving {
            "驾驶"
        } else if g.bike {
            if g.scooter { "滑板车" } else { "骑行" }
        } else if g.dodge_timer > 0. {
            "侧闪"
        } else if g.attack_timer > 0. {
            if g.weapon == incident::Weapon::Stick {
                "挥棍"
            } else {
                "投石"
            }
        } else {
            g.motion.name()
        };
        let speed = if g.dodge_timer > 0. {
            g.motion.step_speed
        } else {
            g.velocity.length()
        };
        if (g.suspension.pulse > 0. || g.motion.water > 0.13) && (g.bike || g.driving) {
            panel(w - 219., h - 129., 193., 31., dark);
            label(
                font,
                if g.motion.water > 0.13 {
                    if g.driving {
                        "入水   C 下车游泳"
                    } else if g.scooter {
                        "入水   X 下车游泳"
                    } else {
                        "入水   F 下车游泳"
                    }
                } else {
                    "减速带    /    注意减速"
                },
                w - 123.,
                h - 107.,
                15,
                gold,
                true,
            );
        }
        panel(w - 219., h - 91., 193., 55., dark);
        label(font, mode, w - 201., h - 56., 18, gold, false);
        label(
            font,
            &format!("{:02.0}", speed * 3.6),
            w - 134.,
            h - 53.,
            29,
            WHITE,
            false,
        );
        label(font, "千米/时", w - 90., h - 56., 15, WHITE, false);
        if w > 690. {
            let info = if g.bird {
                "WASD 移动    滚轮 缩放    B 返回    M 地图"
            } else if g.vehicle_action.is_some() {
                "上车或下车中    请稍候"
            } else if g.pursuit.is_some() && g.motion.water > 0.3 {
                "WASD 游泳    Shift 加速    靠岸自动站起"
            } else if !g.bike && !g.driving && g.motion.stance != traversal::Stance::Stand {
                if g.pursuit.is_some() {
                    "WASD 移动    躲到遮挡物后藏身    空格 起身"
                } else {
                    "WASD 移动    空格 起身    J 下蹲    N 趴下    M 地图"
                }
            } else if g.pursuit.is_some() {
                "Shift 加速    A / D + 空格 侧闪    J / N 藏身    左键 攻击    Tab 切换武器"
            } else if g.motion.water >= 0.72 && (g.bike || g.driving) {
                "R 返回博学广场    U 将军桥    M 地图"
            } else if g.motion.water > 0.3 && !g.bike && !g.driving {
                "WASD 游泳   Shift 加速    靠岸自动站起    U 将军桥"
            } else if g.running() {
                "Shift 加速    沿跑道通过标线    F2 校园手册"
            } else if g.journal.active.is_some() {
                "G 互动    F2 前往下一站    M 地图"
            } else if g.deliveries.tracking.is_some() {
                if g.driving || g.bike {
                    "空格 刹车    G 下车办理    M 地图    回车 暂停帮送导航"
                } else {
                    "Shift 加速    G 取件或交件    M 地图    回车 暂停帮送导航"
                }
            } else if g.driving {
                "W/S 前进倒车    A/D 转向    空格 刹车    C 下车    M 地图"
            } else if g.bike {
                "WASD 骑行    Shift 加速    空格 刹车    M 地图"
            } else if g.trial {
                "WASD 移动    Shift 加速    空格 跳跃    G 互动    M 地图    T 退出计时"
            } else {
                "WASD 移动    Shift 加速    空格 跳跃    G 互动    回车 帮送    左键 攻击    Tab 武器    M 地图    T 计时"
            };
            let info = if text_width(font, info, 13) <= w - 498. {
                info
            } else if g.bike || g.driving {
                "空格 刹车    M 地图"
            } else if g.motion.stance != traversal::Stance::Stand {
                "空格 起身    J / N 切换姿势"
            } else if g.pursuit.is_some() {
                "A / D + 空格 侧闪    J / N 藏身"
            } else if g.trial {
                "空格 跳跃    M 地图"
            } else {
                "G 互动    回车 帮送    M 地图"
            };
            let size = fitted_size(font, info, 15, w - 498.);
            let len = text_width(font, info, size) + 32.;
            panel((w - len) / 2., h - 74., len, 38., dark);
            label(font, info, w / 2., h - 49., size, WHITE, true);
        }
    }
    if g.bird && !g.map {
        draw_circle(w / 2., h / 2., 7., WHITE);
        draw_circle(w / 2., h / 2., 5., c(0xc44235));
    }
    map(g, s, font);
    if g.map {
        guide::overlay(g, font);
    } else {
        if !g.trial && g.pursuit.is_none() && w > 575. {
            let y = if g.bike || g.driving || g.bird {
                112.
            } else {
                185.
            };
            panel(26., y, 134., 30., dark);
            label(font, "F2  校园手册", 42., y + 21., 15, gold, false);
        }
        g.shop_book(font);
        if !g.prompt(font) {
            g.movement_prompt(font);
        }
    }
    // Draw this after the minimap and map overlay so the vehicle shortcuts
    // remain readable at every window size and in every UI mode.
    let vehicle_hint = if g.running() && g.pursuit.is_none() {
        "约跑中   C 汽车  F 自行车  X 滑板车  暂停使用"
    } else if g.pursuit.is_some() {
        "追捕中   C 汽车  F 自行车  X 滑板车  暂停使用"
    } else if g.driving {
        "C 下车    F 自行车    X 滑板车"
    } else if g.scooter {
        "C 汽车    F 自行车    X 下车"
    } else if g.bike {
        "C 汽车    F 下车    X 滑板车"
    } else {
        "C 汽车    F 自行车    X 滑板车    J 下蹲    N 趴下"
    };
    let hint_size = fitted_size(font, vehicle_hint, 14, (w - 36.).clamp(196., 286.) - 20.);
    let hint_len = text_width(font, vehicle_hint, hint_size) + 20.;
    // Keep the dorm numbers in the map's right-hand guide unobstructed.
    let hint_x = if !g.map && w > 690. {
        w - hint_len - 26.
    } else {
        (w - hint_len) * 0.5
    };
    let hint_y = if g.map {
        h - 33.
    } else if w > 690. {
        119.
    } else {
        148.
    };
    panel(hint_x, hint_y, hint_len, 31., dark);
    label(
        font,
        vehicle_hint,
        hint_x + hint_len * 0.5,
        hint_y + 21.,
        hint_size,
        WHITE,
        true,
    );
}
fn config() -> macroquad::conf::Conf {
    macroquad::conf::Conf {
        draw_call_index_capacity: 15000,
        miniquad_conf: Conf {
            window_title: "武理人生-南湖 · 武汉理工大学南湖校区".into(),
            window_width: 1280,
            window_height: 720,
            sample_count: 4,
            #[cfg(all(feature = "frame-benchmark", target_os = "windows"))]
            platform: macroquad::miniquad::conf::Platform {
                swap_interval: std::env::args().any(|a| a == "--uncapped").then_some(0),
                ..Default::default()
            },
            ..Default::default()
        },
        ..Default::default()
    }
}
#[macroquad::main(config)]
async fn main() {
    let font = load_ttf_font_from_bytes(include_bytes!("../assets/campus.ttf")).unwrap();
    let scene = world();
    let light = light::Light::bake(&scene);
    let (life_signs, life_atlas) = life::signs(&font, &scene.boards);
    identity::finish_texture(&life_atlas);
    let mut campus_signs = identity::Signs::bake();
    let (post_signs, _post_atlas) = street::signs(&font);
    let (dorm_signs, dorm_atlas) = zhiyuan::signs(&font);
    identity::finish_texture(&dorm_atlas);
    let mut g = Game::default();
    #[cfg(target_arch = "wasm32")]
    let preview = false;
    #[cfg(not(target_arch = "wasm32"))]
    let preview = std::env::args().any(|a| matches!(a.as_str(), "--preview" | "--lake"));
    let mut frame = 0;
    #[cfg(not(target_arch = "wasm32"))]
    let shots = survey::shots(&scene);
    #[cfg(not(target_arch = "wasm32"))]
    if !shots.is_empty()
        && std::env::args().any(|a| {
            matches!(
                a.as_str(),
                "--boxue"
                    | "--library"
                    | "--sports"
                    | "--north"
                    | "--doors"
                    | "--dorm-pano"
                    | "--zhi-courts"
                    | "--roads"
                    | "--landscape"
                    | "--park"
            )
        })
    {
        // No player or route marker in the architectural views.
        g.bird = true;
    }
    #[cfg(target_arch = "wasm32")]
    let shots: Vec<(String, Camera3D)> = Vec::new();
    #[cfg(not(target_arch = "wasm32"))]
    let demo = survey::demo_dir();
    #[cfg(target_arch = "wasm32")]
    let recording = false;
    #[cfg(not(target_arch = "wasm32"))]
    let recording = demo.is_some();
    #[cfg(not(target_arch = "wasm32"))]
    let combat = recording && std::env::args().any(|a| a == "--combat");
    #[cfg(not(target_arch = "wasm32"))]
    let vehicle = recording && std::env::args().any(|a| a == "--vehicle");
    let scripted = recording || !shots.is_empty() || preview || cfg!(feature = "frame-benchmark");
    let mut saved = if scripted { [0; 3] } else { g.load_records() };
    #[cfg(feature = "frame-benchmark")]
    let (mut bench, mut sample) = (benchmark::Benchmark::new(), 0);
    let mut hide = false;
    #[cfg(not(target_arch = "wasm32"))]
    if preview && std::env::args().any(|a| a == "--lake") {
        frame = 183;
        hide = true;
    }
    #[cfg(target_os = "windows")]
    let mut fullscreen = false;
    let mut controls = controls::Controls::new(scripted);
    let mut music = music::Music::new(scripted);
    loop {
        #[cfg(feature = "frame-benchmark")]
        if !preview && benchmark::Benchmark::starts_scene(sample) {
            let Some(pose) = benchmark::Benchmark::pose(sample) else {
                bench.finish();
                break;
            };
            g = pose;
        }
        #[cfg(feature = "frame-benchmark")]
        let t0 = get_time();
        if !scripted {
            #[cfg(target_os = "windows")]
            if is_key_pressed(KeyCode::F11) {
                fullscreen = !fullscreen;
                set_fullscreen(fullscreen);
            }
            controls.update(&mut g, &mut hide, &scene);
            music.update(&mut g, controls.paused());
        }
        if !recording {
            g.navigate(&scene.walls);
        }
        clear_background(c(0x89c6e1));
        #[cfg(not(target_arch = "wasm32"))]
        let player_cam = if combat {
            incident::combat_demo(frame, &mut g, &scene)
        } else if vehicle {
            incident::vehicle_demo(frame, &mut g, &scene)
        } else if recording {
            survey::demo(frame, &mut g, &scene)
        } else {
            g.camera(&scene.walls)
        };
        #[cfg(target_arch = "wasm32")]
        let player_cam = g.camera(&scene.walls);
        let cam = shots.get(frame / 2).map_or(&player_cam, |shot| &shot.1);
        #[cfg(feature = "frame-benchmark")]
        let light_start = get_time();
        light.render(cam, &g, &scene);
        #[cfg(feature = "frame-benchmark")]
        let light_cpu = get_time() - light_start;
        campus_signs.draw(g.time, cam.position.z);
        draw_mesh(&dorm_signs);
        draw_mesh(&post_signs);
        draw_mesh(&life_signs);
        set_default_camera();
        if !scripted {
            g.capture_photo();
            g.update_awards();
            g.save_records(&mut saved);
        }
        if !hide && !g.map && (scripted || !controls.paused()) {
            g.combat_fx.draw_ui(&font, cam);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = &demo {
            get_screen_data()
                .export_png(path.join(format!("frame{frame:04}.png")).to_str().unwrap());
            frame += 1;
            let frames = if combat {
                incident::DEMO_FRAMES
            } else if vehicle {
                incident::VEHICLE_DEMO_FRAMES
            } else {
                survey::FRAMES
            };
            if frame == frames {
                break;
            }
            next_frame().await;
            continue;
        }
        if !shots.is_empty() {
            if frame % 2 == 1 {
                get_screen_data().export_png(&shots[frame / 2].0);
            }
            frame += 1;
            if frame == shots.len() * 2 {
                break;
            }
        } else if !scripted && controls.paused() {
            controls::pause(&font, &music);
        } else if controls.journal() || preview && (223..227).contains(&frame) {
            g.journal_panel(&font);
        } else if g.downed > 0. {
            incident::end_screen(&font, g.downed, "生命耗尽");
        } else if let Some(event) = &g.incident {
            event.draw_ui(&font);
        } else if let Some(pursuit) = &g.pursuit {
            if pursuit.caught > 0. {
                pursuit.draw_ui(&font, g.health, g.weapon);
            } else if !hide {
                hud(&g, &scene, &font);
            }
        } else if !hide {
            hud(&g, &scene, &font);
        }
        if preview {
            frame += 1;
            match frame {
                5 => {
                    get_screen_data().export_png("preview.png");
                    g.p = library::CENTER + pt(0., 134.);
                    g.bike = true;
                    g.pitch = -0.28;
                    g.goal = 1;
                }
                9 => {
                    get_screen_data().export_png("library.png");
                    g.map = true;
                    g.dorm = Some(7);
                }
                12 => {
                    get_screen_data().export_png("map.png");
                    g = Game::default();
                    g.driving = true;
                    g.p = pt(-19., 663.);
                    g.pitch = 0.067;
                    g.yaw = 0.042;
                }
                16 => {
                    get_screen_data().export_png("drive.png");
                    g = Game::default();
                    g.p = pt(-18., 703.);
                    g.yaw = PI - 0.32;
                    g.face = g.yaw;
                    g.pitch = -0.078;
                    g.goal = 6;
                }
                20 => {
                    get_screen_data().export_png("gate.png");
                    g = Game::default();
                    g.p = STADIUM + pt(-29., 5.);
                    g.yaw = 1.46;
                    g.face = g.yaw;
                    g.pitch = 0.06;
                }
                24 => {
                    get_screen_data().export_png("stadium.png");
                    g = Game::default();
                    g.bird = true;
                    g.p = pt(4., -169.);
                    g.zoom = 3.52;
                    g.yaw = -0.12;
                    hide = true;
                }
                28 => {
                    get_screen_data().export_png("boxue.png");
                    g.zoom = 14.;
                    g.yaw = 0.;
                    g.pitch = 0.95;
                    g.p = pt(0., 223.);
                }
                32 => {
                    get_screen_data().export_png("aerial.png");
                    g = Game::default();
                    g.p = pt(-33.2, -115.);
                    g.yaw = 0.126;
                    g.zoom = 3.95;
                    g.face = 1.04;
                    g.pitch = 0.061;
                    g.phase = 1.73;
                    g.velocity = dir(g.face) * 4.01;
                }
                36 => {
                    get_screen_data().export_png("walk.png");
                    g = Game::default();
                    g.visit_zhiyuan();
                    g.yaw = 0.22;
                    g.pitch = -0.06;
                }
                40 => {
                    get_screen_data().export_png("zhiyuan.png");
                    g.p = residence::entry(5).point(-1.2, 10.);
                    g.yaw = residence::entry(5).yaw + 0.07;
                    g.pitch = -0.21;
                    g.zoom = 5.;
                }
                44 => {
                    get_screen_data().export_png("dorms.png");
                    g = Game::default();
                    g.visit_zhiyuan();
                    g.bike = true;
                    g.ttl = 0.;
                    g.p = pt(-395.3, 71.2);
                    g.yaw = -0.54;
                    g.pitch = 0.23;
                    g.zoom = 3.45;
                    g.velocity = pt(0., -9.);
                    hide = true;
                }
                48 => {
                    get_screen_data().export_png("speedbump.png");
                    for _ in 0..18 {
                        let old = g.p;
                        g.p.y -= 0.15;
                        g.road_step(old, 1. / 60., &scene.walls);
                    }
                    g.yaw = -1.12;
                    g.pitch = 0.15;
                    g.zoom = 3.34;
                }
                52 => {
                    get_screen_data().export_png("cycle.png");
                    g = Game::default();
                    g.bike = true;
                    g.p = pt(-392.6, 63.38);
                    g.velocity = pt(0., -10.);
                    g.road_step(g.p + pt(0., 0.5), 0.05, &scene.walls);
                    for _ in 0..15 {
                        g.props.step(1. / 60.);
                    }
                    g.yaw = -0.74;
                    g.pitch = 0.23;
                    g.zoom = 4.3;
                }
                56 => {
                    get_screen_data().export_png("debris.png");
                    g = Game::default();
                    g.bike = true;
                    g.p = pt(-395.7, 44.);
                    g.time = 3.2;
                    g.velocity = pt(0., -11.);
                    g.road_step(g.p + pt(0., 0.55), 0.05, &scene.walls);
                    assert!(
                        g.incident.is_some(),
                        "missing pedestrian contact in preview"
                    );
                    for _ in 0..39 {
                        g.event_tick(1. / 60., &scene.walls, false);
                    }
                }
                60 => {
                    get_screen_data().export_png("impact.png");
                    for _ in 0..65 {
                        g.event_tick(1. / 60., &scene.walls, false);
                    }
                }
                61 => {
                    get_screen_data().export_png("landing.png");
                    for _ in 0..43 {
                        g.event_tick(1. / 60., &scene.walls, false);
                    }
                }
                62 => {
                    get_screen_data().export_png("post.png");
                    for _ in 0..192 {
                        g.event_tick(1. / 60., &scene.walls, false);
                    }
                }
                64 => {
                    get_screen_data().export_png("guard.png");
                    for _ in 0..64 {
                        g.event_tick(1. / 60., &scene.walls, false);
                    }
                }
                68 => {
                    assert!(g.incident.as_ref().is_some_and(|e| e.caught > 0.64));
                    get_screen_data().export_png("restart.png");
                    hide = true;
                    g = Game::default();
                    g.p = residence::entry(16).point(1., 9.);
                    g.yaw = residence::entry(16).yaw - 0.06;
                    g.pitch = -0.17;
                    g.zoom = 9.;
                }
                72 => {
                    get_screen_data().export_png("huiyuan.png");
                    g.p = residence::entry(20).point(-2., 10.5);
                    g.yaw = residence::entry(20).yaw + 0.1;
                    g.pitch = -0.14;
                    g.zoom = 9.;
                }
                76 => {
                    get_screen_data().export_png("yueyuan.png");
                    g.p = zhiyuan::PLACES[33].approach() + pt(-3., 10.);
                    g.yaw = 0.07;
                    g.pitch = -0.12;
                    g.zoom = 8.;
                }
                80 => {
                    get_screen_data().export_png("canteen.png");
                    g.p = zhiyuan::PLACES[32].center + pt(0., 9.);
                    g.time = 4.9;
                    g.yaw = -0.09;
                    g.pitch = 0.04;
                    g.zoom = 4.;
                }
                84 => {
                    get_screen_data().export_png("dining.png");
                    g.p = zhiyuan::PLACES[34].center;
                    g.time = 0.;
                    g.yaw = 0.07;
                    g.pitch = 0.041;
                    g.zoom = 4.;
                }
                88 => {
                    get_screen_data().export_png("parcels.png");
                    g.p = zhiyuan::PLACES[35].approach() + pt(0., 8.);
                    g.yaw = 0.07;
                    g.yaw = 0.31;
                    g.pitch = 0.048;
                    g.zoom = 4.;
                }
                92 => {
                    get_screen_data().export_png("pickup.png");
                    g.p = pt(472., 95.);
                    g.yaw = 1.12;
                    g.face = 1.49;
                    g.pitch = -0.12;
                    g.zoom = 5.6;
                }
                96 => {
                    get_screen_data().export_png("shops.png");
                    g.p = pt(397., 94.);
                    g.yaw = 1.57;
                    g.pitch = -0.03;
                    g.zoom = 4.5;
                }
                100 => {
                    get_screen_data().export_png("eastgate.png");
                    g.visit(34, true);
                    g.p.y += 3.;
                    g.pitch = -0.15;
                }
                104 => {
                    get_screen_data().export_png("cainiao.png");
                    g = Game::default();
                    g.p = pt(495.8, 78.);
                    g.yaw = -0.18;
                    g.pitch = 0.047;
                    g.zoom = 3.25;
                }
                108 => {
                    get_screen_data().export_png("store.png");
                    g = Game::default();
                    g.p = pt(-3., -229.);
                    g.yaw = -0.036;
                    g.pitch = -0.245;
                }
                112 => {
                    get_screen_data().export_png("screen.png");
                    g.p = pt(-14.5, -119.);
                    g.pitch = -0.02;
                    g.yaw = -0.115;
                    g.zoom = 2.84;
                    g.face = g.yaw;
                }
                116 => {
                    get_screen_data().export_png("wayfinding.png");
                    g.p = library::CENTER + pt(-1.9, 75.);
                    g.yaw = 0.055;
                    g.pitch = -0.326;
                    g.face = g.yaw;
                    g.zoom = 4.5;
                }
                120 => {
                    get_screen_data().export_png("reading.png");
                    g.zoom = 4.3;
                    g.p = pt(-32.3, -151.);
                    g.yaw = -0.22;
                    g.face = g.yaw;
                    g.pitch = -0.195;
                }
                124 => {
                    get_screen_data().export_png("banners.png");
                    g = Game::default();
                    g.time = 2.14;
                    g.watch_next();
                }
                128 => {
                    get_screen_data().export_png("cats.png");
                    g.watch_next();
                    g.time = 1.92;
                }
                132 => {
                    get_screen_data().export_png("mallards.png");
                    g.time = 4.1;
                    g.wildlife.aim(-0.67, 0.085, 1.);
                }
                136 => {
                    get_screen_data().export_png("pond.png");
                    g.watch_next();
                    g.time = 1.8;
                }
                140 => {
                    get_screen_data().export_png("sparrows.png");
                    g = Game::default();
                    g.practice();
                    g.nearby_solids(&scene);
                    g.foot_step(0.016, true, false);
                    for _ in 0..18 {
                        g.foot_step(0.016, false, false);
                    }
                    g.yaw = 1.17;
                    g.pitch = 0.05;
                    g.zoom = 3.23;
                }
                144 => {
                    get_screen_data().export_png("mantle.png");
                    for _ in 0..41 {
                        g.foot_step(0.016, false, false);
                    }
                    g.yaw = 0.;
                    for _ in 0..38 {
                        g.velocity = pt(0., -4.);
                        g.foot_step(0.016, false, false);
                    }
                    g.foot_step(0.016, true, false);
                    for _ in 0..22 {
                        g.foot_step(0.016, false, false);
                    }
                    g.yaw = 0.97;
                    g.pitch = 0.04;
                    g.zoom = 3.46;
                }
                148 => {
                    get_screen_data().export_png("climb.png");
                    g.practice();
                    g.p = library::CENTER + pt(10., 44.11);
                    g.nearby_solids(&scene);
                    g.change_stance(traversal::Stance::Squat);
                    for _ in 0..21 {
                        g.foot_step(0.016, false, false);
                    }
                    g.yaw = 1.26;
                    g.pitch = -0.02;
                    g.zoom = 3.26;
                }
                152 => {
                    get_screen_data().export_png("squat.png");
                    g.p = library::CENTER + pt(10., 40.84);
                    g.change_stance(traversal::Stance::Crawl);
                    for _ in 0..21 {
                        g.foot_step(0.016, false, false);
                    }
                    g.yaw = 0.82;
                    g.pitch = 0.063;
                    g.zoom = 3.3;
                }
                156 => {
                    get_screen_data().export_png("crawl.png");
                    g.practice();
                    g.library_action();
                    g.library.step(1.);
                    g.p = library::CENTER + pt(-2.65, 29.8);
                    g.nearby_solids(&scene);
                    g.yaw = 0.31;
                    g.pitch = 0.048;
                    g.zoom = 3.8;
                }
                160 => {
                    get_screen_data().export_png("lobby.png");
                    g = Game::default();
                    g.bird = true;
                    g.p = library::CENTER;
                    g.pitch = 0.25;
                    g.zoom = 3.23;
                    g.yaw = -0.46;
                }
                164 => {
                    get_screen_data().export_png("atrium.png");
                    g.p = pt(-18., -255.);
                    g.yaw = 0.;
                    g.pitch = 1.21;
                    g.zoom = 6.12;
                }
                168 => {
                    get_screen_data().export_png("courts.png");
                    g = Game::default();
                    g.p = library::CENTER + pt(0., 113.);
                    g.face = 0.;
                    g.yaw = 0.;
                    g.pitch = -0.31;
                    g.zoom = 5.;
                }
                172 => {
                    get_screen_data().export_png("facade.png");
                    hide = false;
                    g = Game::default();
                    g.p = street::door(1) + pt(0., 5.);
                    g.yaw = 0.;
                    g.pitch = 0.12;
                    g.zoom = 4.25;
                    g.weapon = incident::Weapon::Stone;
                    g.nearby_solids(&scene);
                    g.foot_step(1. / 60., false, false);
                    g.start_attack();
                    for _ in 0..35 {
                        g.advance_attack(1. / 60., &scene.walls);
                        g.pursuit_step(1. / 60., &scene.walls);
                    }
                    g.yaw = -0.55;
                }
                175 => {
                    get_screen_data().export_png("pursuit.png");
                    g.ttl = 0.;
                    for _ in 0..84 {
                        g.pursuit_step(1. / 60., &scene.walls);
                    }
                    g.start_dodge(-1.);
                    for _ in 0..10 {
                        g.foot_step(1. / 60., false, false);
                        g.pursuit_step(1. / 60., &scene.walls);
                    }
                }
                178 => {
                    get_screen_data().export_png("dodge.png");
                    g = Game::default();
                    g.p = street::door(1) + pt(0., 1.52);
                    g.yaw = 0.;
                    g.pitch = 0.12;
                    g.zoom = 4.05;
                    g.nearby_solids(&scene);
                    g.foot_step(1. / 60., false, false);
                    g.start_attack();
                    for _ in 0..18 {
                        g.advance_attack(1. / 60., &scene.walls);
                        g.pursuit_step(1. / 60., &scene.walls);
                    }
                    g.yaw = 1.05;
                }
                181 => {
                    get_screen_data().export_png("swing.png");
                    for _ in 0..240 {
                        g.pursuit_step(1. / 60., &scene.walls);
                    }
                }
                184 => {
                    #[cfg(not(target_arch = "wasm32"))]
                    if !std::env::args().any(|a| a == "--lake") {
                        get_screen_data().export_png("caught.png");
                    }
                    hide = true;
                    #[cfg(not(target_arch = "wasm32"))]
                    survey::lakeside(0, &mut g, &scene);
                }
                #[cfg(not(target_arch = "wasm32"))]
                185..=205 if survey::lakeside(frame - 184, &mut g, &scene) => {
                    if std::env::args().any(|a| a == "--lake") {
                        break;
                    }
                    hide = false;
                    g.reset_round(true);
                }
                #[cfg(not(target_arch = "wasm32"))]
                208 => {
                    get_screen_data().export_png("trial.png");
                    g.reset_round(false);
                    g.p = street::door(0) + Vec2::Y * 21.;
                    g.pitch = 0.11;
                    g.yaw = 0.12;
                    g.zoom = 3.6;
                    g.nearby_solids(&scene);
                    g.demo_police(&scene);
                }
                211 => {
                    get_screen_data().export_png("police.png");
                    g.reset_round(false);
                    g.visit(zhiyuan::CAINIAO, true);
                    g.p = zhiyuan::PLACES[zhiyuan::CAINIAO].center - Vec2::Y * 1.2;
                    g.nearby_solids(&scene);
                    g.foot_step(0.016, false, false);
                    g.pitch = 0.12;
                    g.yaw = -0.38;
                    g.zoom = 3.4;
                    g.ttl = 0.;
                }
                214 => {
                    get_screen_data().export_png("courier-desk.png");
                    g.request_interaction();
                    g.visit(39, true);
                    g.p -= dir(g.yaw) * 1.2;
                    g.nearby_solids(&scene);
                    g.foot_step(0.016, false, false);
                    g.time = 1.;
                    g.pitch = 0.11;
                    g.zoom = 3.8;
                    g.yaw -= 0.42;
                    g.ttl = 0.;
                }
                217 => {
                    get_screen_data().export_png("courier.png");
                    g.request_interaction();
                    g.time += 0.49;
                }
                220 => {
                    get_screen_data().export_png("courier-done.png");
                    g.reset_round(false);
                    g.p = pt(495.8, 78.);
                    g.pitch = 0.05;
                    g.zoom = 3.25;
                    g.yaw = -0.24;
                    g.request_interaction();
                }
                223 => {
                    get_screen_data().export_png("shop-stamp.png");
                    g = Game::default();
                }
                227 => {
                    get_screen_data().export_png("journal.png");
                    g.begin_activity(journal::Topic::Run);
                    g.request_interaction();
                    g.ttl = 0.;
                }
                231 => {
                    get_screen_data().export_png("track-run.png");
                    g.begin_activity(journal::Topic::Taste);
                    g.p =
                        zhiyuan::PLACES[12].center + pt(0., zhiyuan::PLACES[12].depth * 0.5 - 14.5);
                    g.pitch = 0.15;
                    g.zoom = 3.4;
                    g.ttl = 0.;
                }
                235 => {
                    get_screen_data().export_png("signature.png");
                    g.begin_activity(journal::Topic::Photos);
                    g.journal.focus = 1.;
                }
                239 => {
                    get_screen_data().export_png("camera.png");
                    break;
                }
                _ => {}
            }
        }
        #[cfg(feature = "frame-benchmark")]
        let cpu = get_time() - t0;
        next_frame().await;
        #[cfg(feature = "frame-benchmark")]
        if !preview {
            bench.record(sample, get_time() - t0, cpu, light_cpu);
            sample += 1;
        }
    }
}
mod vehicle;
use vehicle::car;
// Find a path over a four-metre grid, then remove redundant bends using
// the same clearance checks as movement. A direct line is the fallback
// indicator when the player is in a pocket narrower than one grid cell.
fn open_line(w: &[Block], p: Vec2, q: Vec2, r: f32) -> bool {
    let padding = if clear(w, p, r + 0.28) && clear(w, q, r + 0.28) {
        0.28
    } else {
        0.
    };
    clear_segment(w, p, q, r + padding)
}
fn clear_segment(w: &[Block], p: Vec2, q: Vec2, r: f32) -> bool {
    let delta = q - p;
    // Separating axes of the segment and each expanded building footprint.
    let normal = pt(-delta.y, delta.x);
    !w.iter().any(|b| {
        let extent = b.r + Vec2::splat(r);
        let diff = (p + q) * 0.5 - b.p;
        diff.abs().cmple(extent + delta.abs() * 0.5).all()
            && diff.dot(normal).abs() <= extent.dot(normal.abs())
    })
}
fn route(w: &[Block], start: Vec2, end: Vec2, r: f32) -> Vec<Vec2> {
    if open_line(w, start, end, r) {
        return vec![start, end];
    }
    // A four-metre cell plus car clearance is wider than a track gate.
    // Link the inner oval to the concourse at a real gate, checking both
    // parts against the same expanded footprints as ordinary routes.
    let inside = |p: Vec2| {
        let local = Vec2::from_angle(-landmarks::TRACK_ANGLE).rotate(p - STADIUM);
        pt(local.x, (local.y.abs() - sports::field::END).max(0.)).length() < sports::field::RAIL
    };
    if inside(start) != inside(end) {
        let (inner, outer) = if inside(start) {
            (start, end)
        } else {
            (end, start)
        };
        let side = if outer.y < STADIUM.y { -1. } else { 1. };
        for sign in [side, -side] {
            let gate = landmarks::track(pt(
                0.,
                sign * (sports::field::END + sports::field::RAIL + 7.),
            ));
            let mut path = grid_route(w, outer, gate, r);
            let tail = grid_route(w, gate, inner, r);
            path.extend_from_slice(&tail[1..]);
            if path
                .windows(2)
                .all(|pair| clear_segment(w, pair[0], pair[1], r))
            {
                if inside(start) {
                    path.reverse();
                }
                return path;
            }
        }
    }
    grid_route(w, start, end, r)
}
fn grid_route(w: &[Block], start: Vec2, end: Vec2, r: f32) -> Vec<Vec2> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    if open_line(w, start, end, r) {
        return vec![start, end];
    }
    const WIDTH: usize = 306;
    const COUNT: usize = WIDTH * 391;
    fn pos(i: usize) -> Vec2 {
        pt(
            (i % WIDTH) as f32 * 4. - 610.,
            (i / WIDTH) as f32 * 4. - 780.,
        )
    }
    let mut costs = vec![i32::MAX; COUNT];
    let mut prev = vec![usize::MAX; COUNT];
    let mut heap = BinaryHeap::new();
    let mut free = vec![true; COUNT];
    for b in w {
        let min = ((b.p - b.r - Vec2::splat(r + 2.05) + pt(610., 780.)) * 0.25)
            .ceil()
            .max(Vec2::ZERO);
        let max = ((b.p + b.r + Vec2::splat(r + 2.05) + pt(610., 780.)) * 0.25)
            .floor()
            .min(pt(305., 390.));
        for y in min.y as usize..=max.y as usize {
            for x in min.x as usize..=max.x as usize {
                free[y * WIDTH + x] = false;
            }
        }
    }
    // Cover a complete dormitory frontage when the courtyard lane is too
    // narrow for the conservative grid. Each shortcut still needs clear sight.
    const REACH: f32 = 60.;
    let estimate = |p: Vec2| (p.distance(end) * 2.5) as i32;
    // Every connector lies inside the endpoint's 60 m square. Avoid
    // scanning the entire campus for each candidate on every replan.
    let near = |point| {
        w.iter()
            .copied()
            .filter(|b| b.hit(point, REACH + r + 0.29))
            .collect::<Vec<_>>()
    };
    let start_blocks = near(start);
    let end_blocks = near(end);
    for i in 0..COUNT {
        let p = pos(i);
        if free[i]
            && p.distance_squared(start) < REACH * REACH
            && p.x.abs() + r < 609.5
            && p.y.abs() + r < 779.5
            && open_line(&start_blocks, start, p, r)
        {
            costs[i] = (p.distance(start) * 2.5) as i32;
            heap.push(Reverse((costs[i] + estimate(p), i)));
        }
    }
    while let Some(Reverse((score, i))) = heap.pop() {
        let p = pos(i);
        if costs[i] + estimate(p) != score {
            continue;
        }
        if p.distance_squared(end) < REACH * REACH && open_line(&end_blocks, p, end, r) {
            let mut way = vec![end];
            let mut j = i;
            while j != usize::MAX {
                way.push(pos(j));
                j = prev[j];
            }
            way.reverse();
            let mut path = vec![start];
            let mut last = start;
            for pair in way.windows(2) {
                if !open_line(w, last, pair[1], r) {
                    last = pair[0];
                    path.push(last);
                }
            }
            path.push(end);
            return path;
        }
        for dy in [-1, 0, 1] {
            for dx in [-1, 0, 1] {
                let q = p + pt(dx as f32, dy as f32) * 4.;
                if q.x.abs() + r >= 609.5 || q.y.abs() + r >= 779.5 {
                    continue;
                }
                let j = (i as i32 + dy * WIDTH as i32 + dx) as usize;
                let diagonal = dx != 0 && dy != 0;
                let cost = costs[i] + if diagonal { 14 } else { 10 };
                if cost >= costs[j] || !free[j] {
                    continue;
                }
                if diagonal
                    && (!free[(i as i32 + dx) as usize]
                        || !free[(i as i32 + dy * WIDTH as i32) as usize])
                {
                    continue;
                }
                prev[j] = i;
                costs[j] = cost;
                heap.push(Reverse((cost + estimate(q), j)));
            }
        }
    }
    vec![start, end]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fast_travel_respects_busy_states() {
        let mut g = Game::default();
        g.begin_vehicle_action(VehicleKind::Car, true);
        g.visit(34, true);
        assert_eq!(g.p, START);
        assert!(g.vehicle_action_active());
        g.step_vehicle_action(1.);
        g.downed = 1.;
        g.visit(35, true);
        assert_eq!(g.p, START);
    }
    #[test]
    fn library_desk_requires_stable_footing_and_no_pursuit() {
        let mut g = Game {
            p: library::CENTER + pt(0., 27.65),
            h: library::DECK,
            vy: 1.,
            ..Default::default()
        };
        g.request_interaction();
        assert!(!g.library.checked_out);
        g.vy = 0.;
        g.pursuit = Some(incident::Pursuit::new(g.p, &[]));
        g.request_interaction();
        assert!(!g.library.checked_out);
        g.pursuit = None;
        g.request_interaction();
        assert!(g.library.checked_out);
    }
    #[test]
    fn selected_landmark_remains_reachable_after_all_seven_stamps() {
        let mut g = Game {
            goal: 2,
            visited: 127,
            ..Default::default()
        };
        g.navigate(&[]);
        assert!(g.path.is_empty());
        g.select_stop(1);
        g.navigate(&[]);
        assert_eq!(g.path.last(), Some(&stop(1)));
        g.p = stop(1);
        g.check_in();
        g.navigate(&[]);
        assert!(g.path.is_empty());
        assert_eq!(g.visited, 127);
    }
    #[test]
    fn checkpoint_requires_a_real_arrival() {
        let mut g = Game {
            p: stop(2),
            h: 24.,
            ..Default::default()
        };
        g.check_in();
        assert_eq!(g.visited, 0);
        g.h = traversal::vehicle_ground(g.p);
        g.check_in();
        assert_eq!(g.visited, 4);
    }
    #[test]
    fn every_fast_arrival_has_the_right_floor_and_vehicle_clearance() {
        let scene = world();
        let mut blocked = Vec::new();
        for i in 0..zhiyuan::PLACES.len() {
            let mut g = Game {
                driving: true,
                ..Default::default()
            };
            g.visit(i, true);
            if (g.h - traversal::vehicle_ground(g.p)).abs() > 0.01
                || (g.driving && !g.vehicle_room(&scene, true))
            {
                blocked.push((i, g.h, traversal::vehicle_ground(g.p)));
            }
        }
        assert!(blocked.is_empty(), "{blocked:?}");
    }
    #[test]
    fn field_notes_require_the_book_and_two_distinct_places() {
        let mut g = Game::default();
        g.visit_garden();
        g.request_interaction();
        assert!(g.toast.contains("借阅"), "{}", g.toast);
        g.p = library::CENTER + pt(0., 27.6);
        g.h = library::DECK;
        g.request_interaction();
        for (site, progress) in [(0, "1 / 2"), (0, "1 / 2"), (2, "2 / 2")] {
            g.garden_stop = site;
            g.visit_garden();
            g.request_interaction();
            assert!(g.toast.contains(progress), "{}", g.toast);
        }
        g.p = library::CENTER + pt(0., 27.6);
        g.h = library::DECK;
        g.request_interaction();
        assert!(!g.library.checked_out && g.toast.contains("植物观察员"));
    }
    #[test]
    fn four_signature_dishes_are_collectible_even_during_heal_cooldown() {
        let mut g = Game {
            health: 10.,
            ..Default::default()
        };
        for (num, (hall, window)) in [(12, 2), (12, 2), (32, 0), (33, 0), (41, 2)]
            .into_iter()
            .enumerate()
        {
            let place = zhiyuan::PLACES[hall];
            g.p = place.center + pt((window as f32 - 2.) * 5.9, place.depth * 0.5 - 15.);
            g.h = traversal::vehicle_ground(g.p);
            g.request_interaction();
            assert!(
                g.toast.contains(&format!("{} / 4", num.max(1))),
                "{}",
                g.toast
            );
            assert_eq!(g.health, 45.);
        }
        assert!(g.toast.contains("南湖食客"));
    }
    #[test]
    fn lap_starts_on_foot_and_requires_the_whole_track() {
        let mut g = Game {
            p: sports::runner(0.).0,
            ..Default::default()
        };
        g.request_interaction();
        assert!(g.toast.contains("起跑"), "{}", g.toast);
        for i in 1..=800 {
            g.p = sports::runner(i as f32 * TAU / 800.).0;
            g.time += 0.1;
            g.check_in();
        }
        assert!(g.toast.contains("完赛"), "{}", g.toast);
        g.request_interaction();
        g.p = STADIUM;
        g.check_in();
        assert!(g.toast.contains("离开跑道"));
    }
    #[test]
    fn all_routes_fit_on_foot_and_by_car() {
        let s = world();
        for r in [0.38, 2.2] {
            for a in 0..=7 {
                for b in 0..7 {
                    let start = if a == 7 { START } else { stop(a) };
                    let path = route(&s.walls, start, stop(b), r);
                    assert_eq!(path.first(), Some(&start));
                    assert_eq!(path.last(), Some(&stop(b)));
                    for pair in path.windows(2) {
                        let arrived = slide(&s.walls, pair[0], pair[1] - pair[0], r);
                        assert!(
                            arrived.distance(pair[1]) < 0.05,
                            "{a} to {b} for {r} failed at {arrived:?} via {path:?}"
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn route_planner_avoids_the_raised_library_and_boundary() {
        let s = world();
        let p = slide(&s.walls, pt(0., 80.), pt(0., -140.), 0.38);
        let foot = library::CENTER.y + library::STAIR_END;
        assert!((0.25..0.6).contains(&(p.y - foot)));
        assert!(slide(&s.walls, pt(0., 755.), pt(0., 200.), 2.2).y < 780.);
    }
    #[test]
    fn lower_library_approaches_navigate_out_to_the_pavement() {
        let s = world();
        for side in [-1., 1.] {
            for p in [
                pt(side * 17., 50.),
                pt(side * 54., 20.),
                pt(side * 54., -20.),
            ] {
                let mut g = Game {
                    p: library::CENTER + p,
                    goal: 0,
                    ..Default::default()
                };
                g.navigate(&s.walls);
                let exit = g.path[1] - library::CENTER;
                if p.y > library::APRON {
                    assert!(exit.y > library::STAIR_END && exit.x == p.x);
                } else {
                    assert!(exit.x.abs() > library::BASE_X && exit.y == p.y);
                }
                assert_eq!(g.path.last(), Some(&stop(0)));
            }
        }
    }
    #[test]
    fn landmarks_match_relative_positions() {
        let library = stop(1);
        assert!(stop(0).y > library.y && stop(2).y < library.y);
        assert!(stop(3).y < stop(2).y);
        assert!(stop(4).x > library.x && stop(4).y < stop(3).y);
        assert!(stop(5).x < library.x && stop(5).y > stop(0).y);
        assert!(stop(6).y > stop(5).y);
    }
    #[test]
    fn trial_accepts_any_order_and_ignores_repeat_visits() {
        let mut game = Game {
            trial: true,
            elapsed: 62.75,
            ..Game::default()
        };
        for i in [2, 2, 4, 6, 0, 5, 1, 3] {
            game.p = stop(i);
            game.check_in();
            if game.visited != 127 {
                assert_eq!(game.visited & (1 << game.goal), 0);
            }
        }
        assert_eq!(game.visited, 127);
        assert!(game.toast.contains("62.75"));
        game.navigate(&[]);
        assert!(game.path.is_empty());
    }
    #[test]
    fn vehicle_mount_and_dismount_actions_finish_in_order() {
        let mut g = Game::default();
        g.begin_vehicle_action(VehicleKind::Bike, true);
        assert!(g.vehicle_action_active() && g.vehicle_action_pose().is_some());
        for _ in 0..100 {
            if !g.step_vehicle_action(0.01) {
                break;
            }
        }
        assert!(g.bike && !g.driving && g.vehicle_action.is_none());
        g.vehicle_pending = Some(VehicleKind::Scooter);
        g.vehicle_action = Some(VehicleAction {
            kind: VehicleKind::Bike,
            entering: false,
            timer: 0.,
            service: None,
        });
        for _ in 0..200 {
            if !g.step_vehicle_action(0.01) {
                break;
            }
        }
        assert!(g.scooter && g.bike && !g.driving && g.vehicle_action.is_none());
    }
    #[test]
    fn every_vehicle_can_switch_to_both_others_without_double_mounts() {
        use VehicleKind::*;
        let scene = world();
        for first in [Car, Bike, Scooter] {
            for second in [Car, Bike, Scooter] {
                let mut game = Game::default();
                game.request_vehicle(first, &scene);
                assert!(game.vehicle_action_active(), "{first:?}");
                game.step_vehicle_action(1.);
                assert_eq!(game.current_vehicle(), Some(first));
                game.request_vehicle(second, &scene);
                game.request_vehicle(first, &scene);
                assert!(game.vehicle_action_active());
                assert_eq!(game.step_vehicle_action(1.), first != second);
                assert_eq!(game.current_vehicle(), None);
                game.step_vehicle_action(1.);
                assert_eq!(game.current_vehicle(), (first != second).then_some(second));
                assert!(game.vehicle_pending.is_none());
            }
        }
    }
    #[test]
    fn no_switch_into_a_wall_or_out_of_a_pursuit() {
        let mut g = Game {
            bike: true,
            ..Default::default()
        };
        let mut scene = Scene::stage();
        scene.cube(START.x, 1., START.y - 1.9, 2., 2., 0.1, 0xffffff);
        g.request_vehicle(VehicleKind::Car, &scene);
        assert!(g.bike && !g.vehicle_action_active());
        g.bike = false;
        g.pursuit = Some(incident::Pursuit::new(g.p, &[]));
        g.request_vehicle(VehicleKind::Bike, &Scene::default());
        assert!(!g.vehicle_action_active());
    }
    #[test]
    fn trial_marks_point_forward_on_both_sides_of_a_turn() {
        let mut g = Game::default();
        g.path = vec![g.p, g.p + pt(0., -11.), g.p + pt(30., -11.)];
        let mut marks = vec![];
        g.course_marks(|p, d| marks.push((p - g.p, d)));
        assert!(marks.iter().any(|&(p, d)| p.x == 0. && d == -Vec2::Y));
        assert!(marks.iter().any(|&(p, d)| p.x > 0. && d == Vec2::X));
        assert!(
            marks
                .iter()
                .all(|(p, _)| p.length() <= 27. && p.length() >= 3.)
        );
    }
    #[test]
    fn best_time_and_camera_survive_restarts_but_checkpoints_reset() {
        let mut g = Game::default();
        g.chase.free = true;
        for seconds in [85., 95., 81.] {
            g.reset_round(true);
            assert_eq!(g.visited, 0);
            assert_eq!(g.goal, 2);
            assert!(g.chase.free);
            g.elapsed = seconds;
            for _ in 0..7 {
                g.p = stop(g.goal);
                g.check_in();
            }
            assert_eq!(g.visited, 127);
            assert_eq!(g.best_trial, Some(seconds.min(85.)));
        }
        g.reset_round(false);
        assert_eq!(g.best_trial, Some(81.));
        assert_eq!(trial_clock(59.999), "01 : 00.00");
    }
    #[test]
    fn scale_and_map_selection() {
        assert!((715. ..750.).contains(&landmarks::SOUTH.length()));
        assert!((590. ..645.).contains(&GATE.length()));
        assert!((635. ..680.).contains(&STADIUM.length()));
        for k in [0.19, 0.37, 0.63] {
            assert!(marker(0, Vec2::ZERO, k).distance(marker(1, Vec2::ZERO, k)) > 24.);
        }
    }
    #[test]
    fn all_destination_routes_and_free_travel() {
        let scene = world();
        let mut g = Game::default();
        g.visit_zhiyuan();
        let entrance = g.p;
        assert!(clear(&scene.walls, entrance, 2.2));
        assert!(entrance.x < stop(1).x && entrance.y > zhiyuan::PLACES[7].approach().y);
        for (i, place) in zhiyuan::PLACES.iter().enumerate() {
            let to = place.approach();
            for radius in [0.38, 2.2] {
                assert!(
                    clear(&scene.walls, to, radius),
                    "{} blocked at {to:?}",
                    place.name
                );
                for (from, to) in [(entrance, to), (START, to), (to, entrance)] {
                    let path = route(&scene.walls, from, to, radius);
                    for pair in path.windows(2) {
                        let end = slide(&scene.walls, pair[0], pair[1] - pair[0], radius);
                        assert!(
                            end.distance(pair[1]) < 0.05,
                            "{} via {path:?} blocked at {end:?} for {radius}",
                            place.name
                        );
                    }
                }
            }
            g.dorm = Some(i);
            g.p = to;
            g.check_in();
            assert_eq!(g.dorm, None);
            assert_eq!(g.visited, 0);
        }
        g.trial = true;
        g.p = START;
        g.visit_zhiyuan();
        assert_eq!(g.p, START);
        assert_eq!(g.dorm, Some(0));
    }
    #[test]
    fn meshes_fit_renderer() {
        let scene = world();
        assert!(!scene.bounds.is_empty());
        assert_eq!(scene.parts.len(), scene.bounds.len());
        for m in scene.parts {
            assert!(m.indices.len() < 5000);
            assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
        }
    }
}
