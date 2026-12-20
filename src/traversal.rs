//! Contact geometry comes from the same local coordinates as the scene mesh.
//! The broad 2D footprints are still used for routing and pedestrian AI.
use super::*;

#[derive(Clone, Copy, Debug)]
pub struct Solid {
    pub p: Vec2,
    pub radius: Vec2,
    axis: Vec2,
    pub base: f32,
    pub top: f32,
}
impl Solid {
    pub fn new(p: Vec2, angle: f32, size: Vec2, base: f32, top: f32) -> Self {
        Self {
            p,
            radius: size * 0.5,
            axis: dir(angle).perp(),
            base,
            top,
        }
    }
    pub fn rotate(&mut self, angle: f32) {
        self.axis = Vec2::from_angle(angle).rotate(self.axis);
    }
    fn gap(self, p: Vec2) -> f32 {
        let d = p - self.p;
        let q = pt(d.dot(self.axis), d.dot(self.axis.perp())).abs() - self.radius;
        q.max(Vec2::ZERO).length() + q.max_element().min(0.)
    }
    pub(crate) fn guard_wall(self, s: &mut Scene) {
        s.oriented_wall(
            self.p,
            self.axis.y.atan2(self.axis.x),
            self.radius.x * 2.,
            self.radius.y * 2.,
        );
    }
    pub(crate) fn between(self, from: Vec2, to: Vec2, ground: f32) -> bool {
        if self.top <= ground + 0.45 || self.base >= ground + 1.53 {
            return false;
        }
        let local = |v: Vec2| pt(v.dot(self.axis), v.dot(self.axis.perp()));
        let half = local(to - from) * 0.5;
        let mid = local((from + to) * 0.5 - self.p);
        let radius = self.radius + Vec2::splat(0.035);
        mid.abs().cmple(half.abs() + radius).all()
            && mid.dot(half.perp()).abs() <= radius.dot(half.perp().abs())
    }
    pub(crate) fn overlaps(self, p: Vec2, r: f32, feet: f32, head: f32) -> bool {
        self.top > feet + 0.004 && self.base < head - 0.004 && self.gap(p) < r
    }
}
impl Scene {
    pub fn stage() -> Self {
        Self {
            solids: Some(Vec::new()),
            ..Default::default()
        }
    }
    pub fn collider(&mut self, center: Vec3, size: Vec3) {
        if let Some(list) = &mut self.solids {
            let mid = self.origin + Quat::from_rotation_y(-self.yaw) * center;
            let bottom = mid.y - size.y * 0.5;
            let top = bottom + size.y;
            if top > 0.09 && size.x.max(size.z) > 0.09 && size.x.min(size.z) > 0.023 {
                list.push(Solid::new(mid.xz(), self.yaw, size.xz(), bottom, top));
            }
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stance {
    #[default]
    Stand,
    Squat,
    Crawl,
}
impl Stance {
    fn height(self) -> f32 {
        match self {
            Self::Stand => 1.87,
            Self::Squat => 1.27,
            Self::Crawl => 0.57,
        }
    }
    fn length(self) -> f32 {
        if self == Self::Crawl { 0.71 } else { 0. }
    }
}
#[derive(Clone, Copy, Debug)]
struct Climb {
    start: Vec2,
    end: Vec2,
    low: f32,
    high: f32,
    age: f32,
    duration: f32,
    edge: Vec2,
}
#[derive(Default)]
pub struct Motion {
    pub stance: Stance,
    crouch: f32,
    crawl: f32,
    pub grounded: bool,
    pub step_speed: f32,
    jump_buffer: f32,
    air_grab: f32,
    current: Option<Climb>,
    takeoff: Option<Climb>,
    pub solids: Vec<Solid>,
    pub hint: &'static str,
    landing: f32,
    pub water: f32,
    pub fx: effects::Effects,
}
pub(crate) fn ease(u: f32) -> f32 {
    let a = u.clamp(0., 1.);
    a * a * (3. - 2. * a)
}
fn water(p: Vec2, h: f32) -> f32 {
    if h > 0.01 { 0. } else { lake::depth(p) }
}
const R: f32 = 0.29;
const DODGE_TIME: f32 = 0.36;
fn fits(boxes: &[Solid], p: Vec2, face: f32, stance: Stance, y: f32) -> bool {
    let len = stance.length();
    let d = dir(face) * len;
    boxes.iter().all(|b| {
        if b.base >= y + stance.height() - 0.004 || b.top <= y + 0.004 {
            return true;
        }
        if len == 0. {
            return b.gap(p) >= R;
        }
        (-2..=2).all(|j| b.gap(p + d * (j as f32 * 0.5)) >= 0.248)
    })
}
pub(crate) fn surface_height(p: Vec2, ceiling: f32) -> f32 {
    if p.y < -300. {
        lake::support(p, ceiling) + boxue::grade(p)
    } else {
        boxue::grade(p) + campus::grade(p) + residence::courtyard_height(p)
    }
}

// Vehicles use the bridge deck as their contact surface even when its crown
// is above the under-bridge clearance used by swimmers and pedestrians.
pub(crate) fn vehicle_ground(p: Vec2) -> f32 {
    if p.y < -300. {
        lake::deck(p) + boxue::grade(p)
    } else {
        surface_height(p, 99.)
    }
}
fn support(boxes: &[Solid], p: Vec2, max: f32) -> f32 {
    boxes
        .iter()
        .filter(|b| b.top <= max + 0.004 && b.gap(p) < R)
        .map(|b| b.top)
        .fold(surface_height(p, max), f32::max)
}

impl Motion {
    pub fn climbing(&self) -> bool {
        self.current.is_some() || self.takeoff.is_some()
    }
    pub fn can_ride(&self) -> bool {
        !self.climbing()
            && self.stance == Stance::Stand
            && self.water < 0.05
            && self.crouch < 0.02
            && self.crawl < 0.02
    }
    pub fn name(&self) -> &'static str {
        if self.climbing() {
            "攀爬"
        } else if self.water >= 0.62 {
            if self.fx.pace > 0.17 {
                "游泳"
            } else {
                "踩水"
            }
        } else if self.water > 0.05 {
            "涉水"
        } else if !self.grounded && !self.solids.is_empty() {
            "腾空"
        } else {
            match self.stance {
                Stance::Stand => "步行",
                Stance::Squat => "下蹲",
                Stance::Crawl => "匍匐",
            }
        }
    }
    pub fn speed(&self, run: bool) -> f32 {
        let pace = match self.stance {
            Stance::Stand if run => 7.7,
            Stance::Stand => 4.2,
            Stance::Squat => 1.92,
            Stance::Crawl => 0.91,
        };
        pace + ((if run { 2.64 } else { 1.55 }) - pace) * self.water
    }
    pub fn camera_scale(&self) -> f32 {
        (1. - self.water * 0.77) * (1. - self.crouch * 0.55 - self.crawl * 0.91)
    }
    pub fn eye(&self) -> f32 {
        1.02 - 0.84 * self.water - self.crouch * 0.45 - self.crawl * 0.747 - self.landing * 0.09
    }
    pub fn camera_hit(&self, p: Vec2, level: f32) -> bool {
        lake::camera_hit(p, level)
            || level < boxue::grade(p) + 0.13
            || self
                .solids
                .iter()
                .any(|b| b.overlaps(p, 0.125, level - 0.12, level + 0.12))
    }
    fn ledge(&self, p: Vec2, face: f32, y: f32, reach: f32) -> Option<Climb> {
        let d = dir(face);
        let mut best = None;
        let mut distance = f32::INFINITY;
        for b in &self.solids {
            let rise = b.top - y;
            if !(0.26..=reach).contains(&rise) || b.gap(p) > 1.02 || b.gap(p) < 0.05 {
                continue;
            }
            let Some(edge) = (1..=13)
                .map(|i| i as f32 * 0.08)
                .find(|&k| b.gap(p + d * k) < 0.)
            else {
                continue;
            };
            if edge >= distance {
                continue;
            }
            let Some(target) = [0.46, 0.36, 0.26, 0.17, 0.095]
                .into_iter()
                .map(|k| p + d * (edge + k))
                .find(|&q| b.gap(q) < -0.058 && fits(&self.solids, q, face, Stance::Stand, b.top))
            else {
                continue;
            };
            // Check the whole swept volume. A lintel above the hands can
            // stop a pull-up even when the landing itself is clear.
            if !fits(&self.solids, p, face, Stance::Stand, y)
                || self.solids.iter().any(|other| {
                    other.overlaps(p, R, y, b.top + 1.29)
                        || (1..=10).any(|j| {
                            other.overlaps(p.lerp(target, j as f32 * 0.1), R, b.top, b.top + 1.35)
                        })
                })
            {
                continue;
            }
            best = Some(Climb {
                start: p,
                low: y,
                high: b.top,
                end: target,
                age: 0.,
                duration: 0.4 + rise * 0.34,
                edge: p + d * edge,
            });
            distance = edge;
        }
        best
    }
    fn approach(&self, p: Vec2, face: f32, y: f32) -> Option<Climb> {
        // A projecting lip can overhang the takeoff point by a few cm.
        // Check clearance behind the player before shifting their weight.
        for k in 0..=4 {
            let start = p - dir(face) * k as f32 * 0.045;
            if k > 0
                && (!fits(&self.solids, start, face, Stance::Stand, y)
                    || support(&self.solids, start, y) < y - 0.01)
            {
                break;
            }
            if let Some(c) = self.ledge(start, face, y, 2.79) {
                return Some(c);
            }
        }
        None
    }
}
impl Game {
    pub fn nearby_solids(&mut self, s: &Scene) {
        let local = &mut self.motion.solids;
        local.clear();
        if let Some(boxes) = &s.solids {
            local.extend(boxes.iter().copied().filter(|b| {
                if b.base > self.h + 21. {
                    return false;
                }
                let delta = (b.p - self.p).abs();
                delta.max_element() <= b.radius.x + b.radius.y + 16. && b.gap(self.p) < 16.
            }));
        }
        if !self.bike && !self.driving {
            self.props.contacts_near(self.p, local);
        }
        self.library.contacts(local);
        if let Some(car) = self.pursuit.as_ref().and_then(|p| p.parked_car()) {
            local.push(car);
        }
    }
    pub fn change_stance(&mut self, stance: Stance) {
        if self.motion.climbing()
            || self.attack_timer > 0.
            || self.dodge_timer > 0.
            || self.motion.water > 0.12
            || self.bike
            || self.driving
            || self.vy != 0.
        {
            return;
        }
        let m = &mut self.motion;
        let new = if m.stance == stance {
            Stance::Stand
        } else {
            stance
        };
        if fits(&m.solids, self.p, self.face, new, self.h) {
            m.stance = new;
            self.velocity = self.velocity.clamp_length_max(m.speed(false));
        } else {
            self.say("空间不足   /   移到开阔处".into());
        }
    }
    fn climb_step(&mut self, dt: f32) -> bool {
        let m = &mut self.motion;
        let Some(c) = &mut m.current else {
            return false;
        };
        c.age += dt;
        let k = (c.age / c.duration).min(1.);
        let d = (c.end - c.start).normalize();
        let at_wall = c.edge - d * 0.38;
        let height = c.high - c.low;
        let reach = (height - 1.45).max(0.);
        let lift = reach * ease(k / 0.26) + (height - reach) * ease((k - 0.14) / 0.55);
        self.h = c.low + lift;
        self.p = c
            .start
            .lerp(at_wall, ease(k / 0.23))
            .lerp(c.end, ease((k - 0.69) / 0.31));
        self.face = d.x.atan2(-d.y);
        self.velocity = Vec2::ZERO;
        self.vy = 0.;
        m.grounded = false;
        m.hint = "";
        if k >= 1. {
            self.p = c.end;
            self.h = c.high;
            m.current = None;
            m.grounded = true;
            m.landing = 0.5;
        }
        true
    }
    pub fn start_dodge(&mut self, side: f32) {
        if self.dodge_cooldown > 0.
            || self.attack_timer > 0.
            || !self.motion.can_ride()
            || !self.motion.grounded
            || self.vy != 0.
            || self.bike
            || self.driving
        {
            return;
        }
        self.dodge_dir = dir(self.yaw).perp() * if side < 0. { -1. } else { 1. };
        self.dodge_timer = DODGE_TIME;
        self.dodge_cooldown = 0.86;
        self.motion.jump_buffer = 0.;
        self.motion.air_grab = 0.;
    }
    pub fn foot_step(&mut self, dt: f32, jump: bool, held: bool) {
        if let Some(mut c) = self.motion.takeoff {
            self.velocity = Vec2::ZERO;
            self.face = (c.end - c.start).x.atan2(-(c.end - c.start).y);
            self.p = self.p.move_towards(c.start, dt * 2.);
            if self.p.distance_squared(c.start) > 0.00001 {
                return;
            }
            self.h += (self.vy - 7.5 * dt) * dt;
            self.vy -= 15. * dt;
            if c.high - self.h <= 1.67 {
                c.low = self.h;
                c.duration = 0.4 + (c.high - c.low) * 0.34;
                self.motion.current = Some(c);
                self.motion.takeoff = None;
                self.vy = 0.;
            } else if self.vy <= 0. {
                self.motion.takeoff = None;
            }
            return;
        }
        if self.climb_step(dt) {
            return;
        }
        let m = &mut self.motion;
        let rate = dt * 4.7;
        m.landing = (m.landing - dt * 4.3).max(0.);
        let crouch = (m.stance == Stance::Squat) as u8 as f32;
        let prone = (m.stance == Stance::Crawl) as u8 as f32;
        m.crouch += (crouch - m.crouch).clamp(-rate, rate);
        m.crawl += (prone - m.crawl).clamp(-rate, rate);
        let was = m.water;
        m.water = water(self.p, self.h);
        if m.water > 0.12 {
            m.stance = Stance::Stand;
        }
        m.hint = "";
        let ground = support(&m.solids, self.p, self.h);
        m.grounded = self.h <= ground + 0.006 && self.vy <= 0.;
        if jump && m.stance != Stance::Stand {
            self.change_stance(Stance::Stand);
            return;
        }
        m.jump_buffer = if jump {
            0.155
        } else {
            (m.jump_buffer - dt).max(0.)
        };
        m.air_grab = if jump || held {
            0.86
        } else {
            (m.air_grab - dt).max(0.)
        };
        if m.stance == Stance::Stand && m.water < 0.3 {
            let face = if self.velocity.length() > 0.65 {
                self.velocity.x.atan2(-self.velocity.y)
            } else {
                self.yaw
            };
            let ledge = if m.grounded {
                m.approach(self.p, face, self.h)
            } else {
                m.ledge(self.p, face, self.h, 1.74)
            };
            if let Some(c) = ledge {
                let high = c.high - self.h > 1.62;
                m.hint = if high {
                    "空格   跳起抓沿"
                } else {
                    "空格   攀上平台"
                };
                if high && m.grounded && m.jump_buffer > 0. {
                    self.vy = 5.9;
                    m.takeoff = Some(c);
                    m.grounded = false;
                    m.jump_buffer = 0.;
                    m.air_grab = 0.;
                    m.hint = "";
                    return;
                }
                if (m.grounded && !high && m.jump_buffer > 0.)
                    || (!m.grounded && m.air_grab > 0. && self.vy > -4.5)
                {
                    m.current = Some(c);
                    m.jump_buffer = 0.;
                    m.air_grab = 0.;
                    self.climb_step(dt);
                    return;
                }
            }
            if m.grounded && m.jump_buffer > 0. {
                m.jump_buffer = 0.;
                self.vy = 5.9;
                m.grounded = false;
            }
        }
        let old = self.p;
        // Integrate a single sidestep over its duration. Never feed this
        // displacement back into the next frame's locomotion velocity.
        let before = self.dodge_timer;
        self.dodge_timer = (before - dt).max(0.);
        let side = self.dodge_dir
            * 1.85
            * (ease(before / DODGE_TIME) - ease(self.dodge_timer / DODGE_TIME));
        let travel = self.velocity * dt + side;
        let steps = (travel.length() / 0.085).ceil().max(1.);
        let delta = travel / steps;
        for _ in 0..steps as usize {
            for d in [pt(delta.x, 0.), pt(0., delta.y)] {
                if d == Vec2::ZERO {
                    continue;
                }
                let next = self.p + d;
                let ledge = if m.grounded && m.stance != Stance::Crawl {
                    0.255
                } else {
                    0.
                };
                let ground = support(&m.solids, next, self.h + ledge);
                let up = if m.grounded && self.vy <= 0. && self.h - ground < 0.21 {
                    ground
                } else {
                    ground.max(self.h)
                };
                if fits(&m.solids, next, self.face, m.stance, up) {
                    self.p = next;
                    self.h = up;
                } else if m.grounded && m.hint.is_empty() {
                    for (pose, msg) in [
                        (Stance::Squat, "J   下蹲通过"),
                        (Stance::Crawl, "N   趴下通过"),
                    ] {
                        if pose != m.stance
                            && fits(
                                &m.solids,
                                next + dir(self.face) * 0.15,
                                self.face,
                                pose,
                                self.h,
                            )
                        {
                            m.hint = msg;
                            break;
                        }
                    }
                }
            }
        }
        if dt > 0. {
            let moved = self.p - old;
            m.step_speed = moved.length() / dt;
            if before > 0. {
                if (travel.x - moved.x).abs() > 0.001 {
                    self.velocity.x = 0.;
                }
                if (travel.y - moved.y).abs() > 0.001 {
                    self.velocity.y = 0.;
                }
            } else {
                self.velocity = moved / dt;
            }
        }
        let floor = support(&m.solids, self.p, self.h);
        let level = m.stance.height();
        let mut ny = self.h + (self.vy - 7.5 * dt) * dt;
        self.vy -= 15. * dt;
        for b in &m.solids {
            if b.base >= self.h + level - 0.004 && b.base < ny + level && b.gap(self.p) < R {
                ny = b.base - level;
                self.vy = 0.;
            }
        }
        let drop = (-self.vy).max(0.);
        m.grounded = ny <= floor + 0.001;
        if m.grounded {
            if self.vy < -3. {
                m.landing = (-self.vy / 8.).min(1.);
            }
            self.vy = 0.;
            self.h = floor;
        } else {
            self.h = ny;
        }
        m.water = water(self.p, self.h);
        m.fx.swim(dt, self.p, self.velocity.length(), m.water, was, drop);
        if m.water > 0.3 {
            m.jump_buffer = 0.;
            m.air_grab = 0.;
            m.landing = 0.;
            m.hint = if m.water >= 0.62 {
                "WASD 游泳   Shift 加速"
            } else {
                ""
            };
        }
        self.phase += old.distance(self.p)
            * match m.stance {
                Stance::Stand if self.velocity.length() > 5. => 1.85,
                Stance::Stand => 3.,
                Stance::Squat => 5.2,
                Stance::Crawl => 7.8,
            };
        if self.p.abs().max_element() > 1599. {
            self.p = START;
            self.reset_motion();
            self.say("已返回博学广场".into());
        }
    }
    pub fn reset_motion(&mut self) {
        self.chase.reset();
        self.attack_timer = 0.;
        self.attack_cooldown = 0.;
        self.thrown = None;
        self.dodge_timer = 0.;
        self.dodge_cooldown = 0.;
        self.dodge_dir = Vec2::ZERO;
        self.vehicle_action = None;
        self.vehicle_pending = None;
        self.h = 0.;
        self.vy = 0.;
        self.velocity = Vec2::ZERO;
        self.motion = Motion::default();
    }
    pub fn practice(&mut self) {
        if !self.can_travel() {
            return;
        }
        if self.trial {
            self.say("计时中无法传送".into());
            return;
        }
        self.reset_motion();
        self.bird = false;
        self.bike = false;
        self.driving = false;
        self.scooter = false;
        self.suspension = Default::default();
        self.clear_activity();
        self.h = library::DECK;
        self.p = library::CENTER
            + match self.practice_spot {
                0 => pt(-10., 46.1),
                1 => pt(10., 46.7),
                _ => pt(0., 37.),
            };
        self.say(
            [
                "图书馆西侧   /   空格攀爬",
                "图书馆东侧   /   J 下蹲  N 趴下",
                "图书馆入口   /   G 开门",
            ][self.practice_spot]
                .into(),
        );
        self.practice_spot = (self.practice_spot + 1) % 3;
        self.yaw = 0.;
        self.face = 0.;
        self.pitch = 0.15;
        self.zoom = 4.;
        self.path.clear();
        self.dorm = None;
    }
}

impl Motion {
    pub fn immersion(&self) -> f32 {
        self.water
            * (1.247
                - 0.42 * self.crouch
                - 0.73 * self.crawl
                - 0.174 * self.fx.pace
                - 0.032 * (self.fx.stroke * 2.).sin())
    }
}
impl Game {
    pub fn check_turn(&mut self, previous: f32) {
        let m = &self.motion;
        if m.stance == Stance::Crawl && !fits(&m.solids, self.p, self.face, m.stance, self.h) {
            self.face = previous;
        }
    }
    pub fn movement_prompt(&self, font: &Font) -> bool {
        if self.bike
            || self.driving
            || self.bird
            || self.ttl > 0.
            || (self.motion.water > 0.3 && screen_width() > 922.)
        {
            return false;
        }
        let msg = self.library_hint().unwrap_or(self.motion.hint);
        if msg.is_empty() {
            return false;
        }
        let x = screen_width() * 0.5;
        let y = screen_height() * 0.68;
        panel(
            x - 121.,
            y,
            242.,
            39.,
            Color::new(0.025, 0.055, 0.084, 0.87),
        );
        label(font, msg, x, y + 26., 18, c(0xffdb98), true);
        true
    }
    pub fn body_pose(&self) -> Ride {
        if let Some(pose) = self.vehicle_action_pose() {
            return Ride::Action(pose);
        }
        let m = &self.motion;
        if m.crouch + m.crawl + m.landing + m.water == 0.
            && self.vy == 0.
            && !m.climbing()
            && !self.event_active()
            && self.attack_timer <= 0.
            && self.dodge_timer <= 0.
        {
            if self.pursuit.is_none()
                && (self.nearby().is_some()
                    || self.deliveries.tracking.is_some()
                    || self.journal.active.is_some()
                    || self.library_hint().is_some())
            {
                return Ride::Walk;
            }
            return match self.weapon {
                incident::Weapon::Stick => Ride::Ready(self.weapon),
                incident::Weapon::Stone if self.stones > 0 => Ride::Ready(self.weapon),
                _ => Ride::Walk,
            };
        }
        let mut pose = Pose {
            swim: ease((m.water - 0.31) / 0.62),
            stroke: m.fx.stroke,
            pace: m.fx.pace,
            crouch: m.crouch,
            crawl: m.crawl,
            // The takeoff and descent use different easing curves so the
            // knees open at the apex instead of toggling between two poses.
            jump: if self.vy > 0. {
                ease(self.vy / 5.9)
            } else {
                ease((-self.vy) / 15.)
            },
            land: m.landing,
            attack: if self.attack_timer > 0. {
                (1. - self.attack_timer / incident::SWING_TIME).clamp(0.0001, 1.)
            } else {
                0.
            },
            weapon: self.weapon,
            inset: self.attack_inset,
            ready: self.dodge_timer > 0.
                && (self.stones > 0 || self.weapon == incident::Weapon::Stick),
            sidestep: (PI * self.dodge_timer / DODGE_TIME).sin().max(0.)
                * self.dodge_dir.dot(dir(self.face).perp()),
            brace: self
                .pursuit
                .as_ref()
                .map_or(0., |p| (p.caught * 4.).min(1.) * 0.46),
            ..Default::default()
        };
        if let Some(c) = m.current {
            let k = c.age / c.duration;
            let h = c.high - self.h;
            pose.grip = ease(k / 0.20) * ease((0.88 - k) / 0.17);
            pose.pull = ease((k - 0.16) / 0.43) * ease((1. - k) / 0.25);
            pose.grab = vec3(0., h + 0.017, -(c.edge - self.p).dot(dir(self.face)) - 0.04);
            pose.jump = ease((0.57 - k) * 4.);
        }
        Ride::Action(pose)
    }
}
#[derive(Clone, Copy, Default)]
pub struct Pose {
    swim: f32,
    stroke: f32,
    pace: f32,
    brace: f32,
    sidestep: f32,
    catch: f32,
    wave: f32,
    receive: f32,
    glance: f32,
    crouch: f32,
    crawl: f32,
    jump: f32,
    land: f32,
    grip: f32,
    pull: f32,
    grab: Vec3,
    attack: f32,
    inset: f32,
    ready: bool,
    weapon: incident::Weapon,
    flinch: f32,
    away: Vec2,
}
impl Pose {
    pub fn recoil(brace: f32, crouch: f32) -> Self {
        Self {
            brace,
            crouch,
            ..Default::default()
        }
    }
    pub fn with_baton(mut self) -> Self {
        self.ready = true;
        self.weapon = incident::Weapon::Stick;
        self
    }
    pub fn held(self) -> Option<(incident::Weapon, f32)> {
        (self.ready || self.attack > 0.).then_some((self.weapon, self.attack))
    }
    #[must_use]
    pub fn alarmed(
        mut self,
        sprint: f32,
        shield: f32,
        sidestep: f32,
        glance: f32,
        counter: f32,
    ) -> Self {
        // Layer reactions on the hit pose without losing the knockback vector.
        self.crouch = (self.crouch + 0.08 * sprint).min(1.);
        self.brace = shield * 0.70;
        self.sidestep = sidestep * 0.46;
        self.glance = glance;
        let (load, extend) = incident::counter_pose(counter);
        self.brace = self.brace.max(load);
        self.catch = extend;
        self
    }
    pub fn vehicle_mount(phase: f32, entering: bool) -> Self {
        let p = phase.clamp(0., 1.);
        let q = if entering { p } else { 1. - p };
        let crouch = ease(q / 0.31) * ease((1. - q) / 0.48);
        let reach = ease((q - 0.06) / 0.26) * ease((1. - q) / 0.34);
        Self {
            crouch: 0.38 * crouch,
            pull: 0.42 * reach,
            brace: 0.34 * reach,
            sidestep: (PI * q).sin() * 0.22,
            jump: ease((0.15 - q) / 0.18) * 0.08,
            ..Default::default()
        }
    }
    pub fn stagger(flinch: f32, face: f32, away: Vec2) -> Self {
        let forward = dir(face);
        Self {
            flinch,
            away: pt(away.dot(forward.perp()), -away.dot(forward)),
            crouch: flinch * 0.31,
            ..Default::default()
        }
    }
    pub fn release_hand() -> Vec3 {
        let weapon = incident::Weapon::Stone;
        let pose = Self {
            attack: weapon.impact(),
            weapon,
            ..Default::default()
        };
        pose.arm(1., 0., 0.)[2] + vec3(-0.03, 0.02, -0.03)
    }
    pub fn blend(self) -> f32 {
        if self.attack > 0. {
            ease(self.attack / 0.18) * ease((1. - self.attack) / 0.23)
        } else if self.flinch > 0. {
            ease(self.flinch / 0.55)
        } else {
            1.
        }
    }
    // Weight shifts precede the hand. Shoulders unwind through contact,
    // then settle after the hips have already started to return.
    fn load(self) -> f32 {
        let peak = self.weapon.impact() - 0.20;
        ease(self.attack / peak) * ease((self.weapon.impact() - self.attack) / 0.20)
    }
    fn follow(self) -> f32 {
        let u = self.attack - self.weapon.impact();
        ease((u + 0.17) / 0.29) * ease((1. - self.attack) / 0.33)
    }
    fn twist(self) -> f32 {
        -0.54 * self.load() + 0.70 * self.follow() + 0.28 * self.flinch * self.away.x
    }
    pub fn stick_direction(phase: f32) -> Vec3 {
        let lift = ease(phase / 0.28);
        let sweep = ease((phase - 0.275) / 0.36);
        let rest = ease((phase - 0.635) / 0.365);
        let raised = vec3(0.25, 0.78, 0.55);
        let lowered = vec3(0.18, -0.87, 0.43);
        let ready = lowered.lerp(raised, lift) + Vec3::X * (1.5 * lift * (1. - lift));
        let finish = vec3(-0.88, -0.34, -0.28);
        // Carry the tip in an arc around the wrist, at fixed length.
        let arc =
            ready.lerp(finish, sweep) + vec3(0.24, -0.16, -1.27) * (4. * sweep * (1. - sweep));
        (arc.lerp(lowered, rest) - Vec3::Z * (2. * rest * (1. - rest))).normalize()
    }
    pub fn wave(time: f32) -> Self {
        let phase = time.rem_euclid(3.4);
        let raise = ease(phase / 0.38) * ease((2.15 - phase) / 0.45);
        Self {
            wave: raise,
            glance: (time * 8.).sin() * raise * 0.15,
            ..Default::default()
        }
    }
    pub fn receive(phase: f32) -> Self {
        Self {
            receive: phase,
            ..Default::default()
        }
    }
    pub fn catch(phase: f32) -> Self {
        Self {
            catch: ease(phase),
            ..Self::default()
        }
    }
    pub fn grip_slide(self) -> f32 {
        self.inset * 0.32 * ease((self.attack - 0.11) / 0.21) * ease((1. - self.attack) / 0.31)
    }
    pub fn guard_attack(phase: f32, inset: f32) -> Self {
        let phase = phase.clamp(0., 1.);
        Self {
            attack: phase.max(0.0001),
            inset,
            weapon: incident::Weapon::Stick,
            crouch: (PI * phase).sin().max(0.) * 0.19,
            ..Default::default()
        }
    }
    fn hip(self) -> Vec3 {
        vec3(
            0.054 * self.sidestep + 0.065 * self.load() - 0.052 * self.follow()
                + self.flinch * self.away.x * 0.09,
            0.878
                - 0.146 * self.sidestep.abs()
                - 0.065 * self.load()
                - 0.074 * self.follow()
                - 0.413 * self.crouch
                - 0.739 * self.crawl
                - 0.102 * self.jump
                - 0.451 * self.pull
                - 0.143 * self.land,
            0.134 * self.crouch + 0.103 * self.pull + 0.061 * self.land + 0.064 * self.load()
                - 0.12 * self.follow()
                + 0.11 * self.flinch * self.away.y,
        )
    }
    fn lean(self) -> f32 {
        -0.67 * self.crouch
            - 1.442 * self.crawl
            - 0.94 * self.pull
            - 0.15 * self.jump
            - 0.3 * self.land
            - self.swim * (0.21 + 1.11 * self.pace)
            + self.brace * 0.28
            + self.load() * 0.07
            - self.follow() * 0.24
            + self.flinch * (0.11 + 0.37 * self.away.y)
            - self.catch * 0.31
    }
    fn rotation(self) -> Quat {
        let roll = 0.32 * self.swim * self.pace * self.stroke.sin() + self.twist();
        Quat::from_rotation_z(
            -0.28 * self.sidestep - 0.35 * self.flinch * self.away.x + 0.09 * self.follow(),
        ) * Quat::from_rotation_x(self.lean())
            * Quat::from_rotation_y(roll)
    }
    fn body(self, v: Vec3) -> Vec3 {
        self.hip() + self.rotation() * (v - Vec3::Y * 0.878)
    }
    pub fn torso(self, s: &mut Scene, mark: street::Mark, yaw: f32) {
        let world = Quat::from_rotation_y(-yaw);
        let pivot = s.origin + Vec3::Y * 0.878;
        let rot = world * self.rotation() * world.inverse();
        street::pose(s, mark, pivot, rot, world * (self.hip() - Vec3::Y * 0.878));
    }
    pub fn head(self, s: &mut Scene, mark: street::Mark, yaw: f32) {
        let world = Quat::from_rotation_y(-yaw);
        let pivot = s.origin + world * vec3(0., 1.49, -0.04);
        let angle = 0.58 * self.crouch
            + 0.91 * self.crawl
            + 0.67 * self.pull
            + self.swim * (0.14 + 0.86 * self.pace)
            - self.brace * 0.4;
        street::pose(
            s,
            mark,
            pivot,
            world
                * Quat::from_rotation_y(-self.twist() * 0.68 + self.glance * 0.72)
                * Quat::from_rotation_x(angle + self.follow() * 0.14)
                * world.inverse(),
            Vec3::ZERO,
        );
    }
    // Bend toward a pole while keeping both segments the same length.
    fn joint(hip: Vec3, end: Vec3, pole: Vec3, length: f32) -> Vec3 {
        let axis = end - hip;
        let unit = axis.normalize_or_zero();
        let bend = (pole - unit * unit.dot(pole)).normalize_or_zero();
        (hip + end) * 0.5
            + bend
                * (length * length - axis.length_squared() * 0.25)
                    .max(0.)
                    .sqrt()
    }
    pub fn leg(self, side: f32, wave: f32, weight: f32) -> [Vec3; 3] {
        let hip = self.hip() + Vec3::X * side * 0.098;
        let w = wave.sin() * weight;
        let mut ankle = vec3(
            side * 0.128,
            0.122 + 0.089 * (-wave.cos()).max(0.) * weight,
            0.22 * w,
        );
        ankle = ankle.lerp(
            vec3(
                side * 0.172,
                0.122 + 0.04 * (-wave.cos()).max(0.) * weight,
                0.129 * w,
            ),
            self.crouch,
        );
        ankle = ankle.lerp(
            vec3(side * (0.147 + 0.038 * w), 0.208, 0.742 + 0.045 * w),
            self.crawl,
        );
        let lead = if side < 0. { 1. } else { 0. };
        ankle = ankle.lerp(
            vec3(side * 0.148, 0.235 + 0.18 * lead, 0.148 - 0.28 * lead),
            self.jump,
        );
        ankle = ankle.lerp(
            vec3(side * 0.164, 0.118 + 0.14 * lead, 0.152 - 0.432 * lead),
            self.pull,
        );
        // Flutter kick trails the hips. Treading uses a slower alternating knee tuck.
        let beat = (self.stroke * 3.).sin() * side;
        let tread = vec3(side * 0.26, 0.33 + 0.15 * side * self.stroke.cos(), 0.23);
        let kick = hip + vec3(0.055 * side, -0.135 + 0.15 * beat, 0.717 + 0.04 * beat);
        ankle = ankle.lerp(tread.lerp(kick, self.pace), self.swim);
        ankle = ankle.lerp(
            vec3(side * 0.19, 0.27 + side * 0.095, 0.31 + side * 0.24),
            self.brace,
        );
        let lead = (self.sidestep * side).max(0.);
        ankle.x += 0.19 * side * self.sidestep.abs();
        ankle.y += 0.105 * lead;
        ankle.z -= 0.09 * self.sidestep * side;
        if self.attack > 0. {
            let step = ease(self.attack / 0.39) * ease((1. - self.attack) / 0.34);
            let lift = if side < 0. {
                (PI * step).sin() * 0.065
            } else {
                0.044 * self.follow()
            };
            let plant = vec3(
                side * (0.12 + 0.085 * step),
                0.122 + lift,
                side * (0.04 + 0.19 * step),
            );
            ankle = ankle.lerp(plant, self.blend() * (1. - 0.42 * weight));
        }
        if self.flinch > 0. {
            let step = if side * self.away.x + 0.32 * side >= 0. {
                1.
            } else {
                0.16
            };
            ankle.x += self.flinch * (side * 0.065 + self.away.x * 0.15 * step);
            ankle.z += self.away.y * self.flinch * step * 0.23;
            ankle.y += step * 0.078 * (PI * self.flinch).sin();
        }
        ankle = hip + (ankle - hip).clamp_length_max(0.79);
        let knee = Self::joint(
            hip,
            ankle,
            vec3(
                side * (0.12 + self.crawl * 2.8),
                -0.035 - self.swim * self.pace,
                -1. + self.crawl,
            ),
            0.397,
        );
        [hip, knee, ankle]
    }
    pub fn arm(self, side: f32, wave: f32, weight: f32) -> [Vec3; 3] {
        let shoulder = self.body(vec3(0.193 * side, 1.363, -0.028));
        let w = wave.sin() * weight;
        let mut wrist = vec3(side * 0.262, 0.864, -0.11 - 0.18 * w);
        wrist = wrist.lerp(vec3(side * 0.285, 0.568, -0.389 - 0.135 * w), self.crouch);
        wrist = wrist.lerp(vec3(side * 0.283, 0.067, -0.891 - 0.135 * w), self.crawl);
        wrist = wrist.lerp(vec3(side * 0.344, 1.28 + side * 0.21, -0.43), self.jump);
        wrist = wrist.lerp(self.grab + Vec3::X * side * 0.236, self.grip);
        let a = self.stroke + if side > 0. { 0. } else { PI };
        let sweep = vec3(
            side * (0.31 + 0.135 * a.sin()),
            -0.20 + 0.042 * a.cos(),
            -0.278 - 0.16 * a.cos(),
        );
        let recovery = a.sin().max(0.);
        let crawl = vec3(
            side * (0.09 + 0.21 * a.sin().abs()),
            0.405 * a.sin() - 0.052,
            -0.61 * a.cos(),
        );
        wrist = wrist.lerp(shoulder + sweep.lerp(crawl, self.pace), self.swim);
        wrist = wrist.lerp(
            shoulder + vec3(side * 0.29, 0.16 + side * 0.19, -0.415),
            self.brace,
        );
        wrist = wrist.lerp(
            shoulder + vec3(side * 0.32, -0.20, -0.34),
            self.sidestep.abs(),
        );
        wrist = wrist.lerp(shoulder + vec3(-side * 0.06, -0.09, -0.59), self.catch);
        if side > 0. && self.wave > 0. {
            wrist = wrist.lerp(shoulder + vec3(0.19 + self.glance, 0.44, -0.22), self.wave);
        }
        if self.receive > 0. {
            wrist = wrist.lerp(vec3(side * 0.21, 1.04, -0.41), self.receive);
        }
        wrist = wrist.lerp(shoulder + vec3(side * 0.26, 0.01, -0.38), self.flinch);
        if self.attack > 0. && side < 0. {
            let counter = shoulder + vec3(-0.17, -0.12, -0.49);
            let tuck = shoulder + vec3(-0.22, -0.32, 0.065);
            wrist = wrist.lerp(counter, self.load()).lerp(tuck, self.follow());
        } else if self.attack > 0. {
            let (windup, arc, finish) = match self.weapon {
                incident::Weapon::Stick => (
                    vec3(0.54, 1.42, 0.17),
                    vec3(0.32, 1.36, -1.45 + self.inset * 1.36),
                    vec3(-0.32, 0.97, -0.42),
                ),
                incident::Weapon::Stone => (
                    vec3(0.36, 1.69, 0.22),
                    vec3(0.41, 1.86, -1.45),
                    vec3(-0.12, 0.85, -0.54),
                ),
            };
            let split = self.weapon.impact() - 0.19;
            let through = self.weapon.impact() + 0.18;
            wrist = if self.attack < split {
                wrist.lerp(windup, ease(self.attack / split))
            } else if self.attack < through {
                // A continuous quadratic curve carries momentum past the
                // contact frame instead of stopping and reversing there.
                let u = ease((self.attack - split) / (through - split));
                windup.lerp(arc, u).lerp(arc.lerp(finish, u), u)
            } else {
                finish.lerp(wrist, ease((self.attack - through) / (1. - through)))
            };
        }
        let hand = shoulder + (wrist - shoulder).clamp_length_max(0.615);
        let elbow = Self::joint(
            shoulder,
            hand,
            vec3(
                side * (0.29 + self.crawl * 1.65),
                -0.63 + self.crawl * 0.42 + self.swim * self.pace * (0.8 + recovery),
                0.96,
            ),
            0.312,
        );
        [shoulder, elbow, hand]
    }
    pub fn shoe(self, s: &mut Scene, mark: street::Mark, ankle: Vec3, yaw: f32) {
        let turn = Quat::from_rotation_y(-yaw);
        let pivot = s.origin + turn * ankle;
        street::pose(
            s,
            mark,
            pivot,
            turn * Quat::from_rotation_x(
                -1.22 * self.crawl - 0.31 * self.jump - 1.41 * self.swim * self.pace,
            ) * turn.inverse(),
            Vec3::ZERO,
        );
    }
}

impl Game {
    // A vehicle may follow a continuous ramp, but a curb or a stair riser
    // must be treated as an obstacle. The limit is deliberately independent
    // of speed. Increasing speed changes how far the vehicle travels before
    // the next sample, and must not turn a kerb into a jump ramp.
    fn vehicle_rise_allowed(_run: f32, car: bool) -> f32 {
        if car { 0.14 } else { 0.085 }
    }

    fn vehicle_shape(car: bool) -> (f32, f32, f32) {
        if car {
            (1.28, 1.01, 1.53)
        } else {
            (0.51, 0.355, 1.94)
        }
    }
    // Rotation alone can swing a wheel through a railing or over a kerb.
    // Sweep both ends at the same resolution as forward travel.
    pub fn limit_vehicle_turn(&mut self, previous: f32) {
        let delta = self.face - previous;
        if delta.abs() < 1e-6 {
            return;
        }
        let (half, r, head) = Self::vehicle_shape(self.driving);
        let count = (delta.abs() * half / 0.08).ceil().max(1.) as usize;
        let mut angle = previous;
        for i in 1..=count {
            let next = previous + delta * (i as f32 / count as f32);
            let blocked = [-half, -half * 0.5, half * 0.5, half].iter().any(|&arm| {
                let a = self.p + dir(angle) * arm;
                let b = self.p + dir(next) * arm;
                let level = vehicle_ground(b);
                level - vehicle_ground(a) > Self::vehicle_rise_allowed(a.distance(b), self.driving)
                    || self.motion.solids.iter().any(|s| {
                        s.overlaps(b, r, level + 0.095, level + head) && s.gap(b) < s.gap(a) - 1e-6
                    })
            });
            if blocked {
                if self.driving {
                    self.velocity = dir(angle) * self.velocity.dot(dir(self.face));
                }
                self.face = angle;
                return;
            }
            angle = next;
        }
    }
    // Check the wheelbase as well as the centre and both ends. Allow
    // backtracking out of a contact when the distance is increasing.
    pub fn vehicle_step(&mut self, dt: f32) {
        let (half, r, head) = Self::vehicle_shape(self.driving);
        let axis = dir(self.face) * half;
        let delta = self.velocity * dt;
        let steps = (delta.length() / 0.1).ceil().max(1.);
        let mut contact = None;
        let mut force = 0.;
        for _ in 0..steps as usize {
            for d in [pt(delta.x / steps, 0.), pt(0., delta.y / steps)] {
                if d == Vec2::ZERO {
                    continue;
                }
                let next = self.p + d;
                let h = vehicle_ground(next);
                let mut blocked = false;
                for offset in [-axis, -axis * 0.5, Vec2::ZERO, axis * 0.5, axis] {
                    let q = next + offset;
                    let level = vehicle_ground(q);
                    let previous = vehicle_ground(self.p + offset);
                    let rise = level - previous;
                    if rise > Self::vehicle_rise_allowed(d.length(), self.driving) {
                        let normal = -d.normalize_or_zero();
                        let incoming = self.velocity.dot(d.normalize_or_zero());
                        if incoming > force {
                            force = incoming;
                            contact = Some((xyz(q, level + 0.52), normal));
                        }
                        blocked = true;
                        break;
                    }
                    if let Some(b) = self.motion.solids.iter().find(|b| {
                        b.overlaps(q, r, level + 0.095, level + head)
                            && b.gap(q) < b.gap(q - d) - 1e-6
                    }) {
                        // SDF gradient gives the outward normal, even at an oblique corner.
                        let grad = |e: Vec2| b.gap(q + e * 0.005) - b.gap(q - e * 0.005);
                        let normal = pt(grad(Vec2::X), grad(Vec2::Y))
                            .try_normalize()
                            .unwrap_or(-d.normalize());
                        let incoming = -self.velocity.dot(normal);
                        if incoming > force {
                            force = incoming;
                            contact = Some((xyz(q - normal * r, level + 0.52), normal));
                        }
                        blocked = true;
                        break;
                    }
                }
                if !blocked {
                    self.p = next;
                    self.h = h;
                }
            }
        }
        if let Some((at, n)) = contact {
            let tangent = self.velocity + n * force;
            let bounce = if force > 2.2 { 0.16 } else { 0. };
            self.velocity = tangent * 0.86 + n * (force * bounce);
            self.motion.fx.hit(at, n, force);
        }
        self.wet_vehicle(dt);
    }
    pub fn vehicle_room(&self, scene: &Scene, car: bool) -> bool {
        if self.attack_timer > 0.
            || self.thrown.is_some()
            || self.dodge_timer > 0.
            || (self.h - surface_height(self.p, self.h + 0.01)).abs() > 0.01
            || self.vy != 0.
            || !self.motion.can_ride()
        {
            return false;
        }
        let (half, radius, head) = Self::vehicle_shape(car);
        let axis = dir(if car { self.yaw } else { self.face }) * half;
        let mut moving = Vec::new();
        self.props.contacts_near(self.p, &mut moving);
        self.library.contacts(&mut moving);
        [-axis, -axis * 0.5, Vec2::ZERO, axis * 0.5, axis]
            .into_iter()
            .all(|offset| {
                let p = self.p + offset;
                let level = vehicle_ground(p);
                water(p, level) < 0.01
                    && !scene
                        .solids
                        .as_deref()
                        .unwrap_or_default()
                        .iter()
                        .chain(&moving)
                        .any(|b| b.overlaps(p, radius, level + 0.095, level + head))
            })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn advance(g: &mut Game, frames: usize, speed: f32, jump: bool) {
        for frame in 0..frames {
            g.velocity = dir(g.face) * speed;
            g.foot_step(1. / 60., jump && frame == 0, false);
            assert!(g.p.is_finite() && g.h.is_finite());
        }
    }
    #[test]
    fn running_jump_catches_a_ledge_but_a_low_beam_blocks_it() {
        let wall = Solid::new(pt(0., -3.7), 0., pt(5., 3.), 0., 2.45);
        let mut g = Game {
            p: Vec2::ZERO,
            ..Default::default()
        };
        g.motion.solids.push(wall);
        advance(&mut g, 1, 6., true);
        assert!(g.vy > 0. && !g.motion.climbing());
        advance(&mut g, 22, 6., false);
        assert!(g.motion.climbing());
        advance(&mut g, 90, 0., false);
        assert_eq!(g.h, wall.top);
        g.reset_motion();
        g.p = pt(0., -1.8);
        g.motion
            .solids
            .extend([wall, Solid::new(pt(0., -1.8), 0., pt(4., 0.9), 2.01, 2.11)]);
        advance(&mut g, 90, 4., true);
        assert!(g.p.y > -2. && g.h == 0.);
    }
    #[test]
    fn mounting_checks_takeoff_and_both_ends_of_the_vehicle() {
        let s = Scene::stage();
        let mut g = Game {
            p: library::CENTER + pt(0., 35.22),
            h: library::DECK,
            ..Default::default()
        };
        assert!(!g.vehicle_room(&s, false) && !g.vehicle_room(&s, true));
        g.library.open = true;
        g.library.step(1.);
        assert!(!g.vehicle_room(&s, true));
        g.h = 0.;
        g.p = START;
        assert!(g.vehicle_room(&s, true));
        g.motion
            .solids
            .push(Solid::new(g.p - Vec2::Y * 2., 0., pt(3., 3.), 0., 2.4));
        advance(&mut g, 1, 0., true);
        assert!(g.motion.climbing() && !g.vehicle_room(&s, false));
    }
    #[test]
    fn pushing_against_an_overhang_does_not_cancel_the_jump() {
        let scene = world();
        for rate in [20., 30., 60., 90., 144.] {
            let dt = 1. / rate;
            let mut g = Game {
                p: library::CENTER + pt(-10., 43.012),
                h: library::DECK + 1.06,
                ..Default::default()
            };
            g.nearby_solids(&scene);
            for frame in 0..(rate * 1.85) as i32 {
                g.velocity = pt(0., -4.2);
                g.foot_step(dt, frame == 0, true);
            }
            assert!(
                (g.h - library::DECK - 3.3).abs() < 0.01,
                "{rate} {} {:?}",
                g.h,
                g.p
            );
        }
    }
    #[test]
    fn vehicles_fit_real_passages_and_enter_water() {
        let scene = world();
        for car in [false, true] {
            let mut g = Game {
                driving: car,
                bike: !car,
                p: pt(113., -349.),
                velocity: pt(0., -13.),
                ..Default::default()
            };
            g.nearby_solids(&scene);
            for _ in 0..40 {
                g.vehicle_step(0.025);
            }
            assert!(
                g.p.y < -354.2 && g.motion.water > 0.15 && g.velocity.length() < 10.,
                "{:?} {}",
                g.p,
                g.motion.water
            );
            g.p = pt(0., -256.);
            g.reset_motion();
            g.velocity = pt(0., -13.);
            for _ in 0..60 {
                g.nearby_solids(&scene);
                g.vehicle_step(0.025);
            }
            assert!(g.p.y < -274., "{:?}", g.p);
        }
    }
    #[test]
    fn continuous_run_from_plinth_to_awnings_then_fall() {
        let s = world();
        let mut g = Game::default();
        g.practice();
        g.nearby_solids(&s);
        for rise in [1.06, 3.30, 5.46] {
            let top = library::DECK + rise;
            let base = g.h;
            advance(&mut g, 1, 0., true);
            if top - base > 1.62 {
                assert!(g.vy > 0.);
            }
            advance(&mut g, 22, 0., false);
            assert!(
                g.motion.climbing(),
                "{} {:?} {} vy={} {}",
                top,
                g.p,
                g.h,
                g.vy,
                g.motion.hint
            );
            advance(&mut g, 76, 0., false);
            assert!((g.h - top).abs() < 0.02, "{} {:?}", g.h, g.p);
            if rise < 5.4 {
                advance(&mut g, 90, 4., false);
            }
        }
        g.face = PI;
        advance(&mut g, 108, 7., false);
        assert!(g.h <= library::DECK && g.p.y > library::CENTER.y + library::APRON);
        advance(&mut g, 147, 7., false);
        assert_eq!(g.h, 0.);
    }
    #[test]
    fn crawl_passes_under_the_table_and_standing_requires_headroom() {
        let s = world();
        let mut g = Game {
            practice_spot: 1,
            ..Default::default()
        };
        g.practice();
        g.nearby_solids(&s);
        advance(&mut g, 60, 4.2, false);
        assert!((g.p - library::CENTER).y > 44.39);
        g.change_stance(Stance::Squat);
        advance(&mut g, 20, 1.8, false);
        assert!(((g.p - library::CENTER).y - 44.1).abs() < 0.25);
        g.change_stance(Stance::Stand);
        assert_eq!(g.motion.stance, Stance::Squat);
        advance(&mut g, 99, 1.8, false);
        assert!(
            (42. ..42.2).contains(&(g.p - library::CENTER).y),
            "{:?}",
            g.p
        );
        g.change_stance(Stance::Crawl);
        advance(&mut g, 77, 0.91, false);
        assert!(
            (40.6..41.2).contains(&(g.p - library::CENTER).y),
            "{:?}",
            g.p
        );
        g.change_stance(Stance::Squat);
        assert_eq!(g.motion.stance, Stance::Crawl);
        advance(&mut g, 155, 0.91, false);
        assert!((g.p - library::CENTER).y < 39., "{:?}", g.p);
        g.change_stance(Stance::Stand);
        assert_eq!(g.motion.stance, Stance::Stand);
    }
    #[test]
    fn real_doors_can_open_and_the_desk_lends_one_book() {
        let s = world();
        let mut g = Game {
            practice_spot: 2,
            ..Default::default()
        };
        g.practice();
        g.nearby_solids(&s);
        advance(&mut g, 62, 4.2, false);
        assert!((g.p - library::CENTER).y > 34.6 && (g.p - library::CENTER).y < 35.1);
        assert!(g.library_action());
        g.library.step(1.);
        g.nearby_solids(&s);
        advance(&mut g, 147, 4.2, false);
        assert!(
            (26.6..27.2).contains(&(g.p - library::CENTER).y),
            "{:?}",
            g.p
        );
        assert!(g.library_action() && g.library.checked_out);
        assert!(g.library_action() && !g.library.checked_out);
    }
    #[test]
    fn library_doors_block_when_closed_and_allow_smooth_round_trips() {
        let scene = world();
        for side in [-1., 1.] {
            let heading = if side > 0. { 0. } else { PI };
            let start = |x| Game {
                p: library::CENTER + pt(x, side * 37.),
                yaw: heading,
                face: heading,
                h: library::DECK,
                ..Default::default()
            };
            let depth = |g: &Game| (g.p - library::CENTER).y * side;
            let step = |g: &mut Game| {
                g.library.step(1. / 60.);
                g.nearby_solids(&scene);
                advance(g, 1, 4.2, false);
                g.nearby_solids(&scene);
            };
            let mut g = start(0.);
            for _ in 0..55 {
                step(&mut g);
            }
            assert!(depth(&g) > 34.55, "closed door, side {side}");
            assert!(g.library_action(), "door prompt, side {side}");
            for _ in 0..45 {
                g.library.step(1. / 60.);
            }

            for outward in [false, true] {
                if outward {
                    g.yaw += PI;
                    g.face += PI;
                }
                g.nearby_solids(&scene);
                let mut previous = g.camera(&scene.walls).position;
                for _ in 0..if outward { 108 } else { 90 } {
                    step(&mut g);
                    let camera = g.camera(&scene.walls).position;
                    assert!((g.h - library::DECK).abs() < 0.02, "floor, side {side}");
                    assert!(
                        camera.is_finite()
                            && (camera.y - previous.y).abs() < 0.05
                            && !g.motion.camera_hit(camera.xz(), camera.y),
                        "camera during crossing, side {side}"
                    );
                    previous = camera;
                }
                assert!(
                    if outward {
                        depth(&g) > 36.
                    } else {
                        depth(&g) < 30.
                    },
                    "side {side}, outward {outward}: {}",
                    depth(&g)
                );
            }

            let mut wall = start(4.6);
            wall.library.open = true;
            wall.library.step(1.);
            for _ in 0..90 {
                step(&mut wall);
            }
            assert!(depth(&wall) > 34.55, "adjacent wall, side {side}");
        }
    }

    #[test]
    fn houde_paths_leave_room_for_the_approach_and_six_lower_doors() {
        let scene = world();
        let boxes = scene.solids.as_deref().unwrap();
        let passage = |x, z| {
            let p = library::CENTER + pt(x, z);
            assert!(fits(boxes, p, 0., Stance::Stand, 0.), "blocked at {p:?}");
        };
        for side in [-1., 1.] {
            for j in 0..=22 {
                let z = library::STAIR_END + 0.5 + j as f32;
                passage(0., z);
                passage(side * 9., z);
            }
            for j in 0..=14 {
                passage(side * 17.075, library::APRON + 1. + j as f32);
                for z in [-20., 20.] {
                    passage(side * (library::BASE_X + 1.5 - j as f32), z);
                }
            }
        }
    }
    #[test]
    fn roof_traces_preserve_the_light_well_and_distinct_teaching_blocks() {
        let scene = world();
        let roof = |x, z| support(scene.solids.as_deref().unwrap(), pt(x, z), 100.);
        let rim = library::DECK + library::HEIGHT;
        let hall = |x, z| roof(x + library::CENTER.x, z + library::CENTER.y);
        for k in [-1., 1.] {
            assert!((hall(k * 36., 0.) - (rim - 5.2)).abs() < 0.5);
            assert!((hall(k * 40., 29.) - rim).abs() < 0.5);
            assert!(hall(k * 46., 29.) <= library::DECK + 0.01);
            assert!((hall(0., k * 33.) - rim).abs() < 0.5);
            assert!(hall(0., k * 42.) <= library::DECK + 0.01);
        }
        assert!(hall(0., 0.) < rim - 30.);
        // Both west light wells and the larger east court must stay open.
        assert!((18. ..19.).contains(&roof(-220., -258.)));
        assert!((20. ..22.).contains(&roof(-144., -252.)));
        for x in [-179., -130.] {
            assert!(roof(x, -261.) < 0.1);
        }
        assert!(roof(140., -267.) < 0.1 && roof(140., -238.) < 0.1);
        assert!(roof(140., -279.) > 20. && roof(140., -255.) > 20.);
        assert!(roof(0., -330.) > 22. && roof(0., -302.) > 28.);
        assert!((9. ..10.).contains(&roof(0., -314.)));
        for k in [-1., 1.] {
            assert!(roof(k * 54., -264.) < 0.1);
            assert!(roof(k * 39., -334.) < 0.1);
            assert!(roof(k * 63., -246.) > 24.);
        }
    }

    #[test]
    fn garden_visits_land_on_clear_ground_and_do_not_skip_the_trial() {
        let s = world();
        let mut g = Game {
            bike: true,
            bird: true,
            ..Default::default()
        };
        for _ in 0..5 {
            g.visit_garden();
            g.nearby_solids(&s);
            assert!(!g.bird && !g.bike && !g.driving);
            assert!(
                fits(&g.motion.solids, g.p, g.face, Stance::Stand, g.h),
                "{:?}",
                g.p
            );
            assert!((g.h - surface_height(g.p, 0.)).abs() < 0.001);
            let cam = g.camera(&s.walls);
            assert!(
                cam.position.distance(cam.target) > 2.3,
                "blocked view at {:?}",
                g.p
            );
        }
        let p = g.p;
        g.trial = true;
        g.visit_garden();
        assert_eq!(g.p, p);
    }

    #[test]
    fn slopes_and_steps_support_riders_and_walkers() {
        let s = world();
        for (a, b, peak) in [
            (pt(0., -255.), pt(0., -303.), 0.71),
            (
                pt(0., -244.) + dir(0.59) * 12.,
                pt(0., -244.) + dir(0.59) * 34.,
                0.71,
            ),
            (pt(150., -201.), pt(145., -172.), 5.),
            (pt(298., -336.), pt(269., -349.), 5.9),
        ] {
            for bike in [false, true] {
                let mut g = Game {
                    p: a,
                    bike,
                    h: boxue::grade(a),
                    ..Default::default()
                };
                let mut high = 0f32;
                for (start, end) in [(a, b), (b, a)] {
                    let inc = (end - start) / 480.;
                    g.face = inc.x.atan2(-inc.y);
                    for i in 0..480 {
                        if i % 35 == 0 {
                            g.nearby_solids(&s);
                        }
                        g.velocity = inc * 60.;
                        let last = g.h;
                        if bike {
                            g.vehicle_step(1. / 60.);
                        } else {
                            g.foot_step(1. / 60., false, false);
                        }
                        high = high.max(g.h);
                        assert!(
                            (g.h - last).abs() < 0.17,
                            "abrupt change {:?} {} {}",
                            g.p,
                            last,
                            g.h
                        );
                        assert!(
                            (g.h - boxue::grade(g.p)).abs() < 0.009,
                            "ground at {:?} {}",
                            g.p,
                            g.h
                        );
                    }
                    assert!(
                        g.p.distance(end) < 18.5,
                        "{bike} {:?} expected near {end:?}",
                        g.p
                    );
                }
                if !bike {
                    assert!(high >= peak, "{a:?} {high}");
                }
            }
        }
    }

    #[test]
    fn vehicle_rise_limit_accepts_ramps_and_rejects_stair_risers() {
        let bike_slow = Game::vehicle_rise_allowed(0.1, false);
        let bike_fast = Game::vehicle_rise_allowed(1.0, false);
        let car = Game::vehicle_rise_allowed(0.1, true);
        assert!((0.08..0.09).contains(&bike_slow));
        assert_eq!(bike_slow, bike_fast);
        assert!((0.13..0.15).contains(&car));
        assert!(bike_slow < 0.145);
    }

    #[test]
    fn boxue_portal_bridge_and_portico_have_clear_spans() {
        let scene = world();
        let solids = scene.solids.as_deref().unwrap();
        // Sample both the collision volumes and the map used for routes.
        for (a, b, y) in [
            (pt(0., -270.), pt(0., -320.), 3.8),
            (pt(-43., -314.), pt(43., -314.), 4.5),
            (pt(-230., -251.), pt(-196., -251.), 3.8),
            (pt(96., -255.25), pt(148., -255.25), 3.8),
        ] {
            for i in 0..=32 {
                let p = a.lerp(b, i as f32 / 32.);
                assert!(clear(&scene.walls, p, 1.2), "map {p:?}");
                assert!(
                    !solids.iter().any(|b| b.overlaps(p, 1.2, 0., y)),
                    "span {p:?}"
                );
            }
        }
        for k in [-1., 1.] {
            for i in 0..=36 {
                let p = pt(0., boxue::COURT) + dir(k * i as f32 * PI / 72.) * 35.9;
                assert!(fits(solids, p, 0., Stance::Stand, 0.), "inside arc {p:?}");
            }
        }
    }
    #[test]
    fn stairways_reach_the_raised_doors_from_both_squares() {
        let s = world();
        for side in [-1., 1.] {
            for pace in [4.2, 7.7] {
                let mut g = Game {
                    p: library::CENTER + pt(0., side * library::ARRIVAL),
                    face: if side > 0. { 0. } else { PI },
                    ..Default::default()
                };
                let walk = |g: &mut Game| {
                    for _ in 0..11 {
                        g.nearby_solids(&s);
                        advance(g, 40, pace, false);
                    }
                };
                walk(&mut g);
                assert!(
                    (g.h - library::DECK).abs() < 0.01 && g.library_hint().is_some(),
                    "{:?} {}",
                    g.p,
                    g.h
                );
                assert!(g.library_action());
                g.face += PI;
                walk(&mut g);
                assert_eq!(g.h, 0.);
                assert!((g.p - library::CENTER).y * side > library::STAIR_END);
            }
        }
    }
    #[test]
    fn sports_hall_steps_and_pool_bridges_are_continuous() {
        let scene = world();
        let walk = |g: &mut Game| {
            for _ in 0..8 {
                g.nearby_solids(&scene);
                advance(g, 36, 4.2, false);
            }
        };
        for x in [-175.5, -216., -134.] {
            let mut g = Game {
                p: pt(x, 421.),
                face: PI,
                ..Default::default()
            };
            walk(&mut g);
            assert!(
                (g.h - 6.63).abs() < 0.01 && g.p.y > 440.,
                "{:?} {}",
                g.p,
                g.h
            );
            g.face = 0.;
            walk(&mut g);
            assert!(g.h == 0. && g.p.y < 423., "{:?} {}", g.p, g.h);
        }
        for x in [-219., -131.] {
            let mut g = Game {
                p: pt(x, 557.),
                face: PI,
                h: 6.63,
                ..Default::default()
            };
            walk(&mut g);
            assert!(
                (g.h - 7.05).abs() < 0.01 && g.p.y > 576.,
                "{:?} {}",
                g.p,
                g.h
            );
            let road = pt(x, 564.);
            assert!(clear(&scene.walls, road, 2.2));
            assert!(
                !scene
                    .solids
                    .as_ref()
                    .unwrap()
                    .iter()
                    .any(|b| b.overlaps(road, 2.2, 0.1, 4.))
            );
        }
    }

    #[test]
    fn stadium_lanes_and_access_bays_stay_open() {
        let scene = world();
        let solids = scene.solids.as_ref().unwrap();
        for i in 0..128 {
            let t = i as f32 / 128. * TAU;
            let (p, angle) = sports::runner(t);
            let ahead = sports::runner(t + 0.001).0;
            assert!(dir(angle).dot((ahead - p).normalize()) > 0.99);
            assert!(fits(solids, p, angle, Stance::Stand, 0.));
        }
        for side in [-1., 1.] {
            for end in [-1., 1.] {
                for i in 0..=10 {
                    let t = 9.5_f32 * 0.071;
                    let r = 59. + i as f32;
                    let p = landmarks::track(pt(side * r * t.sin(), end * (42.195 + r * t.cos())));
                    assert!(
                        clear(&scene.walls, p, 1.6) && fits(solids, p, 0., Stance::Stand, 0.),
                        "blocked at {p:?}"
                    );
                }
            }
            let mut g = Game {
                p: landmarks::track(pt(52.04 * side, 68.)),
                face: landmarks::TRACK_ANGLE,
                ..Default::default()
            };
            g.nearby_solids(&scene);
            advance(&mut g, 78, 4.2, false);
            assert!(g.h >= 1.77, "{:?} {}", g.p, g.h);
            g.face += side * PI * 0.5;
            for _ in 0..4 {
                g.nearby_solids(&scene);
                advance(&mut g, 36, 4.2, false);
            }
            assert!(g.h > 6.5, "{:?} {}", g.p, g.h);
        }
    }

    #[test]
    fn boxue_east_courtyard_and_main_arch_are_open() {
        let scene = world();
        for (p, angle) in [(pt(95., -255.25), PI * 0.5), (pt(0., -256.), 0.)] {
            let mut g = Game {
                p,
                face: angle,
                ..Default::default()
            };
            for _ in 0..8 {
                g.nearby_solids(&scene);
                advance(&mut g, 78, 4.2, false);
            }
            assert!(g.p.distance(p) > 42. && g.h == 0., "{:?}", g.p);
        }
    }
    #[test]
    fn destinations_and_service_aisles_remain_walkable() {
        let s = world();
        let mut g = Game::default();
        for i in 0..zhiyuan::PLACES.len() {
            g.visit(i, true);
            g.nearby_solids(&s);
            assert!(
                fits(&g.motion.solids, g.p, g.face, Stance::Stand, 0.),
                "{} {:?}",
                i,
                g.p
            );
            if life::HALLS.contains(&i) || life::PARCELS.contains(&i) {
                for _ in 0..5 {
                    g.nearby_solids(&s);
                    advance(&mut g, 71, 4., false);
                }
                assert!(g.nearby().is_some(), "{} {:?}", i, g.p);
            }
        }
        for p in (0..7).map(stop).chain([START]) {
            g.p = p;
            g.nearby_solids(&s);
            assert!(fits(&g.motion.solids, p, 0., Stance::Stand, 0.), "{p:?}");
        }
    }
    #[test]
    fn held_jump_cannot_pass_through_walls_and_prone_turns_are_checked() {
        let mut g = Game {
            p: Vec2::ZERO,
            ..Default::default()
        };
        g.motion
            .solids
            .push(Solid::new(pt(0., -1.), 0., pt(6., 0.15), 0., 5.));
        advance(&mut g, 75, 7.7, true);
        assert!(g.p.y > -0.65 && g.h == 0.);
        g.change_stance(Stance::Crawl);
        assert_eq!(g.motion.stance, Stance::Stand);
        g.face = PI * 0.5;
        g.change_stance(Stance::Crawl);
        assert_eq!(g.motion.stance, Stance::Crawl);
        g.face = 0.;
        g.check_turn(PI * 0.5);
        assert_ne!(g.face, 0.);
    }
    #[test]
    fn swimming_area_is_open_on_foot_and_resets_return_to_standing() {
        let s = world();
        let mut g = Game {
            p: pt(113., -352.),
            ..Default::default()
        };
        g.nearby_solids(&s);
        advance(&mut g, 146, 4., false);
        assert!(g.motion.water > 0.85 && !g.motion.can_ride());
        g.change_stance(Stance::Squat);
        g.visit_zhiyuan();
        assert!(g.motion.can_ride());
        assert_eq!(g.motion.stance, Stance::Stand);
    }
    #[test]
    fn zhiyuan_front_steps_and_ramp_lead_to_the_same_landing() {
        let s = world();
        for i in [39, 40] {
            let e = residence::entry(i);
            let l = residence::lobby(i).unwrap();
            for lane in [0., 3.53] {
                let mut g = Game {
                    p: e.point(lane, 6.55),
                    face: e.yaw,
                    ..Default::default()
                };
                let walk = |g: &mut Game, to: Vec2| {
                    let steps = (g.p.distance(to) / 0.07).ceil() as usize;
                    let delta = (to - g.p) / steps as f32;
                    let mut jump = 0_f32;
                    for j in 0..steps {
                        if j % 30 == 0 {
                            g.nearby_solids(&s);
                        }
                        let old = g.h;
                        g.velocity = delta * 60.;
                        g.foot_step(1. / 60., false, false);
                        jump = jump.max((g.h - old).abs());
                    }
                    assert!(
                        g.p.distance(to) < 0.02,
                        "{i} {lane} stopped at {:?}, wanted {to:?}",
                        g.p
                    );
                    jump
                };
                g.h = surface_height(g.p, 1.);
                let rise = walk(&mut g, e.point(lane, 1.52));
                if lane == 0. {
                    assert!((rise - 0.125).abs() < 0.001);
                } else {
                    assert!(rise < 0.01);
                    walk(&mut g, e.point(0., 1.52));
                }
                assert!((g.h - 0.305).abs() < 0.001);
                walk(&mut g, l.point(0., 1.42));
                assert!((g.h - 0.44).abs() < 0.001);
                walk(&mut g, e.point(0., 6.55));
                assert!((g.h - 0.055).abs() < 0.001);
            }
        }
    }

    #[test]
    fn east_drive_follows_grade_and_crosses_all_three_bands() {
        let s = world();
        for car in [true, false] {
            let mut g = Game {
                p: pt(79.35, 102.),
                driving: car,
                bike: !car,
                face: PI,
                ..Default::default()
            };
            let mut bands = 0;
            let mut prev = false;
            let mut peak = 0_f32;
            for j in 0..1530 {
                if j % 45 == 0 {
                    g.nearby_solids(&s);
                }
                let from = g.p;
                g.velocity = Vec2::Y * 12.;
                g.vehicle_step(1. / 60.);
                g.suspension.step(from, g.p, g.face, 1. / 60., car, false);
                let riding = g.suspension.pulse > 0.;
                if riding && !prev {
                    bands += 1;
                }
                peak = peak.max(g.h);
                prev = riding;
            }
            assert!(g.p.y > 407. && g.h.abs() < 0.001, "stopped at {:?}", g.p);
            assert!(peak > 0.48);
            assert_eq!(bands, 3);
        }
    }

    #[test]
    fn zhiyuan_courtyards_are_reachable_beside_the_lobby() {
        let s = world();
        let boxes = s.solids.as_ref().unwrap();
        for i in [39, 40] {
            let e = residence::entry(i);
            let l = residence::lobby(i).unwrap();
            assert!(dir(e.yaw).x < -0.99 && dir(l.yaw).x < -0.99);
            assert!(l.center.x > residence::court_center(i).x);
            let path = [
                e.approach(),
                e.point(0., -7.4),
                e.point(6.1, -7.4),
                e.point(6.1, -17.6),
                residence::court_center(i),
            ];
            for leg in path.windows(2) {
                for step in 0..=64 {
                    let p = leg[0].lerp(leg[1], step as f32 / 64.);
                    assert!(
                        clear(&s.walls, p, 0.38)
                            && fits(boxes, p, e.yaw, Stance::Stand, surface_height(p, 1.)),
                        "{} {p:?}",
                        zhiyuan::PLACES[i].name
                    );
                }
            }
        }
    }
    #[test]
    fn residential_gates_are_clear_at_eye_level_and_on_foot() {
        let s = world();
        let boxes = s.solids.as_ref().unwrap();
        let mut bad = Vec::new();
        for i in buildings::dorm_ids() {
            let e = residence::entry(i);
            let p = zhiyuan::PLACES[i];
            let mut g = Game::default();
            g.visit(i, true);
            assert!(g.p.distance(e.approach()) < 0.001);
            assert!(dir(g.face).dot(dir(e.yaw)) > 0.999);
            let through = residence::lobby(i).is_some();
            if let Some(l) = residence::lobby(i) {
                // Follow the passage axis up to the landing. Stop short
                // of a closed door when it faces the street directly.
                let run = (l.center - e.center).dot(dir(e.yaw));
                let turn = if dir(e.yaw).dot(dir(l.yaw)) > 0.99 {
                    e.point(0., 2.5 - run)
                } else {
                    e.point(0., -run)
                };
                let target = l.point(0., 1.32);
                for (a, b) in [(e.approach(), turn), (turn, target)] {
                    for k in 0..=96 {
                        let q = a.lerp(b, k as f32 / 96.);
                        if !clear(&s.walls, q, 0.38)
                            || !fits(boxes, q, l.yaw, Stance::Stand, surface_height(q, 1.))
                        {
                            bad.push((
                                p.name,
                                q,
                                boxes.iter().find(|b| b.overlaps(q, 0.38, 0., 1.9)),
                            ));
                            break;
                        }
                    }
                }
            }
            let to = if through { -35 } else { 4 };
            for j in to..=44 {
                let q = e.point(e.lane(), j as f32 * 0.25);
                if !fits(boxes, q, e.yaw, Stance::Stand, surface_height(q, 1.))
                    || !clear(&s.walls, q, 0.38)
                {
                    bad.push((
                        p.name,
                        q,
                        boxes.iter().find(|b| b.overlaps(q, 0.38, 0., 1.9)),
                    ));
                    break;
                }
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }
    #[test]
    fn dodge_has_one_fixed_distance_no_drift_and_stops_at_thin_walls() {
        for fps in [20., 30., 60., 144., 240.] {
            for side in [-1., 1.] {
                for wall in [false, true] {
                    let mut g = Game {
                        p: Vec2::ZERO,
                        ..Game::default()
                    };
                    g.motion.grounded = true;
                    if wall {
                        g.motion
                            .solids
                            .push(Solid::new(pt(side, 0.), 0., pt(0.04, 5.), 0., 2.));
                    }
                    g.start_dodge(side);
                    g.start_attack();
                    assert_eq!(g.attack_timer, 0.);
                    for _ in 0..fps as usize {
                        g.foot_step(1. / fps, false, false);
                    }
                    let dist = side * g.p.x;
                    if wall {
                        assert!((0.59..0.71).contains(&dist), "{fps} {dist}");
                    } else {
                        assert!((dist - 1.85).abs() < 0.002, "{fps} {dist}");
                    }
                    assert_eq!(g.velocity, Vec2::ZERO);
                }
            }
        }
    }

    #[test]
    fn a_turn_cannot_sweep_the_front_wheel_through_a_wall() {
        for car in [false, true] {
            let (half, radius, _) = Game::vehicle_shape(car);
            let wall = Solid::new(pt(radius + 0.09, -half), 0., pt(0.08, 3.), 0., 2.3);
            let mut g = Game {
                p: Vec2::ZERO,
                face: 0.65,
                driving: car,
                bike: !car,
                ..Game::default()
            };
            g.motion.solids.push(wall);
            g.limit_vehicle_turn(0.);
            assert!(g.face < 0.65);
            assert!(wall.gap(g.p + dir(g.face) * half) >= radius);
        }
    }

    #[test]
    fn high_speed_vehicles_stop_at_raised_road_edges_and_cross_dropped_kerbs() {
        for car in [true, false] {
            for fps in [20., 60., 144.] {
                for z in [242., 322.5] {
                    let mut g = Game {
                        p: pt(82., z),
                        face: PI * 0.5,
                        driving: car,
                        bike: !car,
                        velocity: pt(if car { 23. } else { 16.5 }, 0.),
                        ..Game::default()
                    };
                    for _ in 0..(fps * 0.45) as usize {
                        g.vehicle_step(1. / fps);
                    }
                    if z < 300. {
                        assert!(
                            g.p.x < 87.3 && g.velocity.x <= 0.,
                            "car {car}, fps {fps}, {:?}",
                            g.p
                        );
                    } else {
                        assert!(g.p.x > 88.);
                    }
                }
            }
        }
    }
    #[test]
    fn stadium_fence_blocks_fast_riders_but_its_opening_is_passable() {
        let scene = world();
        for car in [true, false] {
            for gate in [true, false] {
                // The side gate opens directly onto the stands, so use the
                // north gate for an uninterrupted full-speed crossing.
                let (start, angle) = if gate {
                    (pt(0., -sports::field::END - 43.), landmarks::TRACK_ANGLE)
                } else {
                    (pt(43., 21.), landmarks::TRACK_ANGLE + PI * 0.5)
                };
                let mut g = Game {
                    p: landmarks::track(start),
                    face: angle,
                    driving: car,
                    bike: !car,
                    ..Game::default()
                };
                g.velocity = dir(g.face) * if car { 23. } else { 16.5 };
                g.nearby_solids(&scene);
                for _ in 0..10 {
                    g.vehicle_step(0.05);
                }
                let local = Vec2::from_angle(-landmarks::TRACK_ANGLE).rotate(g.p - STADIUM);
                if gate {
                    assert!(local.y < -sports::field::END - 49., "{local:?}");
                } else {
                    assert!(
                        local.x < sports::field::RAIL && g.velocity.dot(dir(g.face)) <= 0.,
                        "{local:?}"
                    );
                }
            }
        }
    }
    #[test]
    fn attacks_blend_at_both_ends_and_move_continuously_through_contact() {
        for weapon in [incident::Weapon::Stick, incident::Weapon::Stone] {
            let at = |attack| Pose {
                attack,
                weapon,
                ..Pose::default()
            };
            let hand = |k| at(k).arm(1., 0., 0.)[2];
            assert!(at(0.001).blend() < 0.01 && at(0.999).blend() < 0.01);
            assert!(hand(weapon.impact() - 0.02).distance(hand(weapon.impact() + 0.02)) > 0.06);
            assert!(at(0.24).twist() < -0.3 && at(0.61).twist() > 0.5);
            for i in 1..=180 {
                let t = i as f32 / 180.;
                let prev = (i - 1) as f32 / 180.;
                assert!(hand(prev).distance(hand(t)) < 0.085, "{weapon:?} {t}");
                for side in [-1., 1.] {
                    let [a, b, c] = at(t).arm(side, 0., 0.);
                    assert!(
                        (a.distance(b) - 0.312).abs() < 0.001
                            && (b.distance(c) - 0.312).abs() < 0.001
                    );
                }
                let dir = Pose::stick_direction(t);
                assert!(
                    (dir.length() - 1.).abs() < 0.0001
                        && dir.distance(Pose::stick_direction(prev)) < 0.14
                );
            }
        }
    }
}
