//! Fictional campus events. Timing uses simulation seconds.
use super::*;
use street::{POSTS, door, mark, pose};
pub const GUARD: u32 = 0x273b4d;
pub const POLICE: u32 = 0x17305b;
const COUNT: usize = 93 + life::LOCALS;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Weapon {
    #[default]
    Stick,
    Stone,
}
#[derive(Clone, Copy)]
struct BloodBurst {
    p: Vec3,
    normal: Vec2,
    age: f32,
    seed: u32,
    amount: f32,
}
#[derive(Clone, Copy)]
struct DamageNumber {
    p: Vec3,
    amount: f32,
    age: f32,
}
#[derive(Default)]
pub struct CombatFx {
    bursts: Vec<BloodBurst>,
    numbers: Vec<DamageNumber>,
    sequence: u32,
}
impl CombatFx {
    pub fn step(&mut self, dt: f32) {
        for burst in &mut self.bursts {
            burst.age += dt;
        }
        for number in &mut self.numbers {
            number.age += dt;
        }
        self.bursts.retain(|b| b.age < 0.82);
        self.numbers.retain(|n| n.age < 1.05);
    }
    pub fn damage(&mut self, p: Vec2, height: f32, amount: f32, normal: Vec2) {
        self.sequence = self.sequence.wrapping_add(1);
        self.bursts.push(BloodBurst {
            p: xyz(p, height),
            normal: normal.normalize_or_zero(),
            age: 0.,
            seed: self.sequence,
            amount,
        });
        self.numbers.push(DamageNumber {
            p: xyz(p, height + 0.42),
            amount,
            age: 0.,
        });
    }
    pub fn draw_world(&self, s: &mut Scene) {
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
        for burst in &self.bursts {
            let t = burst.age;
            let fade = (1. - t / 0.82).clamp(0., 1.);
            let amount = (burst.amount / 24.).clamp(0.45, 1.35);
            for i in 0..24 {
                let seed = burst.seed as f32 * 0.731 + i as f32 * 17.17;
                let unit = (seed.sin() * 43_758.547).fract().abs();
                let side = (seed.cos() * 24_634.635).fract();
                let tangent = burst.normal.perp();
                let velocity = burst.normal * (1.1 + unit * 2.2) * amount
                    + tangent * side * 2.4
                    + Vec2::Y * 0.;
                let q = burst.p
                    + xyz(velocity * t, (0.8 + unit * 2.3) * t - 4.2 * t * t)
                    + Vec3::Y * 0.03;
                if q.y < burst.p.y - 0.04 {
                    continue;
                }
                let radius = (0.012 + 0.022 * unit) * fade.sqrt();
                s.ball(
                    q,
                    Vec3::splat(radius),
                    if i % 5 == 0 { 0x8f1426 } else { 0xc32639 },
                );
            }
        }
    }
    pub fn draw_ui(&self, font: &Font, cam: &Camera3D) {
        let matrix = cam.matrix();
        for number in &self.numbers {
            let p = matrix.project_point3(number.p + Vec3::Y * number.age * 0.72);
            if !(-1. ..=1.).contains(&p.z) {
                continue;
            }
            let x = (p.x * 0.5 + 0.5) * screen_width();
            let y = (1. - (p.y * 0.5 + 0.5)) * screen_height();
            if !(-32. ..=screen_width() + 32.).contains(&x)
                || !(-32. ..=screen_height() + 32.).contains(&y)
            {
                continue;
            }
            let fade = (1. - number.age / 1.05).clamp(0., 1.);
            label(
                font,
                &format!("-{}", number.amount.round() as i32),
                x,
                y,
                18,
                Color::new(1., 0.24, 0.26, fade),
                true,
            );
        }
    }
}
impl Weapon {
    pub fn label(self) -> &'static str {
        match self {
            Self::Stick => "木棍",
            Self::Stone => "石子",
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::Stick => Self::Stone,
            Self::Stone => Self::Stick,
        }
    }
    pub fn range(self) -> f32 {
        match self {
            Self::Stick => 1.75,
            Self::Stone => 8.5,
        }
    }
    pub fn impact(self) -> f32 {
        match self {
            Self::Stick => 0.46,
            Self::Stone => 0.51,
        }
    }
    fn stun(self) -> f32 {
        match self {
            Self::Stick => 0.85,
            Self::Stone => 0.55,
        }
    }
    fn damage(self) -> f32 {
        match self {
            Self::Stick => 24.,
            Self::Stone => 12.,
        }
    }
}

pub const SWING_TIME: f32 = 0.58;

pub(super) fn counter_pose(remaining: f32) -> (f32, f32) {
    let t = crowd::COUNTER_TIME - remaining;
    let load = traversal::ease(t / 0.17) * traversal::ease((0.30 - t) / 0.13);
    let extend = traversal::ease((t - 0.17) / 0.13) * traversal::ease(remaining / 0.26);
    (load, extend)
}
const GUARD_RADIUS: f32 = 0.25;

// Bend the elbow and slide the grip forward for a shorter swing at close range.
fn close_grip(distance: f32) -> f32 {
    (1.78 - distance).clamp(0., 0.52)
}

fn floor(p: Vec2) -> f32 {
    traversal::surface_height(p, 99.) + street::ground(p)
}

// The broad map protects building envelopes. Local, oriented colliders
// also catch glass, fences and doors which have no map footprint.
#[derive(Clone, Copy)]
struct ContactSpace<'a> {
    walls: &'a [Block],
    solids: &'a [traversal::Solid],
    feet: f32,
}
impl ContactSpace<'_> {
    fn reachable(self, from: Vec2, to: Vec2) -> bool {
        let ground = floor(to);
        (self.feet - ground).abs() <= 1.05
            && clear_segment(self.walls, from, to, 0.035)
            && !self
                .solids
                .iter()
                .any(|s| s.between(from, to, self.feet.max(ground)))
    }
    fn obstructed(self, p: Vec2) -> bool {
        let height = floor(p);
        self.solids
            .iter()
            .any(|b| b.overlaps(p, GUARD_RADIUS, height + 0.25, height + 1.82))
    }
    fn aimed(self, from: Vec2, face: f32, to: Vec2, weapon: Weapon) -> bool {
        let delta = to - from;
        let cone = if weapon == Weapon::Stick { 0.18 } else { 0.80 };
        delta.length_squared() <= weapon.range().powi(2)
            && delta.dot(dir(face)) >= delta.length() * cone
            && self.reachable(from, to)
    }
}

mod patrol;

pub struct Pursuit {
    post: usize,
    pub guard: Vec2,
    way: Vec<Vec2>,
    next: usize,
    repath: f32,
    last_target: Vec2,
    pub caught: f32,
    pub health: f32,
    cruiser: Option<patrol::Cruiser>,
    pub armed: bool,
    shot: bool,
    return_fire: bool,
    stun: f32,
    guard_attack: f32,
    guard_attack_hit: bool,
    attack_cooldown: f32,
    hit_flash: f32,
    recoil: Vec2,
    inset: f32,
    heading: f32,
    stride: f32,
    run: f32,
    closest: f32,
    escape: f32,
    hidden: f32,
}
impl Pursuit {
    pub fn new(player: Vec2, w: &[Block]) -> Self {
        let post = (0..POSTS.len())
            .min_by(|&a, &b| {
                door(a)
                    .distance_squared(player)
                    .total_cmp(&door(b).distance_squared(player))
            })
            .unwrap();
        Self::dispatch(post, player, w)
    }
    fn dispatch(post: usize, player: Vec2, w: &[Block]) -> Self {
        // The kiosk interior is deliberately solid for navigation.
        let guard = door(post);
        let mut chase = Self {
            post,
            guard,
            way: Vec::new(),
            next: 0,
            repath: 0.,
            last_target: player,
            caught: 0.,
            health: 100.,
            cruiser: None,
            armed: false,
            shot: false,
            return_fire: false,
            stun: 0.,
            guard_attack: 0.,
            guard_attack_hit: false,
            attack_cooldown: 0.,
            hit_flash: 0.,
            recoil: Vec2::ZERO,
            inset: 0.,
            heading: PI,
            stride: 0.,
            run: 0.,
            closest: guard.distance(player),
            escape: 0.,
            hidden: 0.,
        };
        chase.plan(w, player, Vec2::ZERO);
        chase
    }
    fn plan(&mut self, w: &[Block], player: Vec2, velocity: Vec2) {
        let lead =
            velocity.clamp_length_max(7.7) * (self.guard.distance(player) / 10.).clamp(0., 0.62);
        let ahead = (player + lead).clamp(pt(-608., -778.), pt(608., 778.));
        let target = if clear_segment(w, player, ahead, GUARD_RADIUS) {
            ahead
        } else {
            player
        };
        self.repath = 0.26;
        if self.next < self.way.len()
            && target.distance(self.last_target) < 3.5
            && self.next + 1 < self.way.len()
        {
            return;
        }
        self.last_target = target;
        self.next = 0;
        self.way.clear();
        if !clear(w, target, GUARD_RADIUS) || !clear(w, self.guard, GUARD_RADIUS) {
            // A roof/interior may be inside the conservative map footprint.
            // Wait at the last reachable point instead of searching every frame.
            self.repath = 0.65;
            return;
        }
        if clear_segment(w, self.guard, target, GUARD_RADIUS) {
            self.way.push(target);
            return;
        }
        let path = route(w, self.guard, target, GUARD_RADIUS);
        // The map returns a straight indicator if its grid has no path.
        // Never walk along such an indicator through an obstacle.
        if path.len() > 2 {
            self.way = path;
            self.next = 1;
        } else {
            self.repath = 0.7;
        }
    }
    fn detour(&mut self, space: ContactSpace, player: Vec2) {
        // Promote nearby physical barriers missing from the map to temporary
        // footprints only after contact. This also handles movable doors.
        let mut obstacles = Scene::default();
        for b in space.solids {
            let h = floor(b.p);
            if b.top > h + 0.25 && b.base < h + 1.82 {
                b.guard_wall(&mut obstacles);
            }
        }
        obstacles
            .walls
            .retain(|b| !b.hit(self.guard, GUARD_RADIUS) && !b.hit(player, GUARD_RADIUS));
        obstacles.walls.extend_from_slice(space.walls);
        self.next = self.way.len();
        self.plan(&obstacles.walls, player, Vec2::ZERO);
        self.repath = 0.65;
    }
    fn advance(&mut self, mut dist: f32, w: &[Block]) {
        while dist > 0. && self.next < self.way.len() {
            let delta = self.way[self.next] - self.guard;
            let length = delta.length();
            let step = delta.clamp_length_max(dist);
            let moved = slide(w, self.guard, step, GUARD_RADIUS);
            let blocked = moved.distance(self.guard + step) > 0.0002;
            self.guard = moved;
            if blocked {
                self.repath = 0.14;
                self.next = self.way.len();
                break;
            }
            if length > dist {
                break;
            }
            dist -= length;
            self.next += 1;
        }
    }
    fn step(
        &mut self,
        dt: f32,
        player: Vec2,
        velocity: Vec2,
        space: ContactSpace,
        health: &mut f32,
    ) {
        if self.caught > 0. {
            self.caught += dt;
            return;
        }
        let flash = self.hit_flash;
        self.hit_flash = (flash - dt).max(0.);
        self.attack_cooldown = (self.attack_cooldown - dt).max(0.);
        let old = self.guard;
        if self.stun > 0. {
            self.stun = (self.stun - dt).max(0.);
            if flash > 0. {
                let shift = traversal::ease(flash / 0.18) - traversal::ease(self.hit_flash / 0.18);
                let next = slide(space.walls, self.guard, self.recoil * shift, GUARD_RADIUS);
                if !space.obstructed(next) && (floor(next) - floor(self.guard)).abs() < 0.23 {
                    self.guard = next;
                }
            }
        } else if self.guard_attack > 0. {
            self.guard_attack = (self.guard_attack - dt).max(0.);
            if !self.guard_attack_hit
                && self.guard_attack <= SWING_TIME * (1. - Weapon::Stick.impact())
            {
                self.guard_attack_hit = true;
                let delta = player - self.guard;
                if delta.length() <= Weapon::Stick.range()
                    && delta.dot(dir(self.heading)) > delta.length() * 0.55
                    && space.reachable(player, self.guard)
                {
                    *health = (*health - 18.).max(0.);
                }
            }
            if self.guard_attack <= 0. {
                self.repath = 0.;
            }
        } else if self.health > 0. {
            self.repath -= dt;
            if self.repath <= 0. {
                self.plan(space.walls, player, velocity);
            }
            let distance = self.guard.distance(player);
            // Turn before striking instead of running straight through the
            // wind-up distance just because the player came from behind.
            if self.in_car() {
                self.drive(dt, player, space);
            } else if self.armed
                || distance > Weapon::Stick.range()
                || self.attack_cooldown > 0.
                || !space.reachable(player, self.guard)
            {
                let chase_speed = self.foot_speed();
                self.advance((dt * chase_speed).min(distance), space.walls);
                if self.guard != old
                    && distance < 18.
                    && space.obstructed(self.guard)
                    && !space.obstructed(old)
                {
                    self.guard = old;
                    self.detour(space, player);
                }
            }
            let delta = if self.guard.distance(player) < 3. {
                player - self.guard
            } else {
                self.guard - old
            };
            if !self.in_car() && delta.length_squared() > 0.000001 {
                let turn = delta.x.atan2(-delta.y) - self.heading;
                self.heading += turn.sin().atan2(turn.cos()).clamp(-dt * 11., dt * 11.);
            }
        }
        // Being pushed back must not drive the forward running cycle.
        let travel = if flash > 0. || self.in_car() || old.distance(self.guard) > 1. {
            0.
        } else {
            old.distance(self.guard)
        };
        self.stride += travel * 2.86;
        let chase_speed = self.foot_speed();
        self.run += ((travel / (dt * chase_speed).max(0.0001)).min(1.) - self.run)
            * (1. - (-16. * dt).exp());
        let distance = self.guard.distance(player);
        self.closest = self.closest.min(distance);
        self.escape = if distance > 45. && distance > self.closest + 12. {
            self.escape + dt
        } else {
            0.
        };
        if self.armed
            && self.return_fire
            && self.health > 0.
            && self.stun <= 0.
            && distance <= 14.
            && space.reachable(player, self.guard)
        {
            self.shot = true;
            self.caught = 0.001;
            *health = 0.;
            return;
        }
        if self.health > 0.
            && self.stun <= 0.
            && distance <= Weapon::Stick.range()
            && space.reachable(player, self.guard)
        {
            if distance < 1.24 {
                self.caught = 0.001;
            } else if !self.armed
                && self.guard_attack <= 0.
                && self.attack_cooldown <= 0.
                && (player - self.guard).dot(dir(self.heading)) > 0.90 * distance
            {
                self.guard_attack = SWING_TIME;
                self.inset = close_grip(distance);
                self.guard_attack_hit = false;
                self.attack_cooldown = 1.12;
            }
        }
        if *health <= 0. {
            self.caught = 0.001;
        }
    }
    fn strike(&mut self, player: Vec2, face: f32, weapon: Weapon, space: ContactSpace) -> bool {
        if self.caught > 0. || self.health <= 0. || !space.aimed(player, face, self.guard, weapon) {
            return false;
        }
        self.health = (self.health - weapon.damage()).max(0.);
        if self.armed {
            self.return_fire = true;
        }
        self.stun = if self.health <= 0. {
            2.4
        } else if self.armed {
            0.34
        } else {
            weapon.stun()
        };
        self.guard_attack = 0.;
        self.guard_attack_hit = false;
        self.repath = 0.;
        self.next = self.way.len();
        self.hit_flash = 0.18;
        self.recoil = (self.guard - player).normalize_or_zero()
            * if weapon == Weapon::Stick { 0.42 } else { 0.18 };
        true
    }
    fn foot_speed(&self) -> f32 {
        if self.armed { 5.15 } else { 3.85 }
    }
    pub fn who(&self) -> &'static str {
        if self.in_car() {
            "警车"
        } else if self.armed {
            "警察"
        } else {
            "保安"
        }
    }
    pub fn escape_progress(&self) -> f32 {
        (self.escape / 4.).max(self.hidden / 6.).clamp(0., 1.)
    }
    pub fn status(&self) -> String {
        if self.hidden / 6. > self.escape / 4. {
            format!("已藏好   保持 {} 秒", (6. - self.hidden).ceil() as u8)
        } else if self.escape > 0. {
            format!("脱身还需 {} 秒", (4. - self.escape).ceil() as u8)
        } else if self.return_fire {
            "警察已举枪   快找掩护".into()
        } else if self.stun > 0. {
            "保安眩晕   快拉开距离".into()
        } else if self.guard_attack > 0. {
            "注意攻击   立即侧闪".into()
        } else {
            format!(
                "拉开至 {:.0} 米   保持 4 秒",
                (self.closest + 12.).max(45.).floor() + 1.
            )
        }
    }
    fn pose(&self) -> Ride {
        if self.health <= 0. {
            Ride::Action(traversal::Pose::stagger(
                1.,
                self.heading,
                self.recoil.normalize_or_zero(),
            ))
        } else if self.caught > 0. {
            Ride::Action(traversal::Pose::catch((self.caught / 0.35).min(1.)))
        } else if self.stun > 0. && self.hit_flash < 0.18 {
            let weight =
                traversal::ease((0.18 - self.hit_flash) / 0.09) * traversal::ease(self.stun / 0.32);
            Ride::Action(
                traversal::Pose::stagger(
                    weight * 0.85,
                    self.heading,
                    self.recoil.normalize_or_zero(),
                )
                .with_baton(),
            )
        } else if self.armed {
            Ride::Walk
        } else if self.guard_attack > 0. {
            Ride::Action(traversal::Pose::guard_attack(
                1. - self.guard_attack / SWING_TIME,
                self.inset,
            ))
        } else {
            Ride::Ready(Weapon::Stick)
        }
    }
    pub fn draw_ui(&self, font: &Font, health: f32, weapon: Weapon) {
        let x = screen_width() * 0.5;
        if self.caught >= 0.64 {
            end_screen(
                font,
                self.caught,
                if self.shot {
                    "袭警后被警察击毙"
                } else if health <= 0. {
                    "生命耗尽"
                } else if self.armed {
                    "你已被警察抓获"
                } else {
                    "你已被保安抓获"
                },
            );
        } else {
            let w = (x * 1.9).min(390.);
            panel(
                x - w * 0.5,
                28.,
                w,
                78.,
                Color::new(0.12, 0.065, 0.07, 0.94),
            );
            draw_rectangle(x - w * 0.5, 28., 4., 78., c(0xed7744));
            let reason = if self.shot {
                "袭警后被警察击毙"
            } else if health <= 0. {
                "生命耗尽"
            } else if self.armed {
                "已被警察抓获"
            } else {
                "已被保安抓获"
            };
            label(font, reason, x, 56., 20, c(0xffcc9e), true);
            label(
                font,
                &format!("剩余生命 {:.0}    ·    装备 {}", health, weapon.label()),
                x,
                86.,
                15,
                WHITE,
                true,
            );
        }
    }
}

pub(super) fn end_screen(font: &Font, caught: f32, reason: &str) {
    let (x, y) = (screen_width() * 0.5, screen_height() * 0.5);
    draw_rectangle(0., 0., x * 2., y * 2., Color::new(0.047, 0.05, 0.069, 0.84));
    let w = (x * 1.85).min(554.);
    panel(x - w * 0.5, y - 119., w, 238., c(0x14202b));
    draw_rectangle(x - w * 0.5, y - 119., w, 4., c(0xd96549));
    label(
        font,
        "武理人生-南湖    /    虚构剧情",
        x,
        y - 72.,
        17,
        c(0xedb093),
        true,
    );
    label(font, "你已被开除", x, y - 4., 42, c(0xffeee3), true);
    label(font, reason, x, y + 36., 19, WHITE, true);
    let left = (4.2 - caught).max(0.);
    label(
        font,
        &format!("{} 秒后自动重开    ·    按回车立即重开", left.ceil() as u8),
        x,
        y + 85.,
        16,
        c(0xbccedc),
        true,
    );
    draw_rectangle(x - w * 0.5, y + 116., w * left / 3.56, 3., c(0xd96549));
}

fn health_bar(s: &mut Scene, p: Vec2, y: f32, health: f32) {
    if health >= 99.9 {
        return;
    }
    let ratio = (health / 100.).clamp(0., 1.);
    s.origin = xyz(p, 0.);
    s.yaw = 0.;
    s.cube(0., y, 0., 0.34, 0.026, 0.022, 0x332633);
    s.cube(
        -0.17 + ratio * 0.17,
        y + 0.002,
        -0.013,
        ratio * 0.34,
        0.03,
        0.022,
        0xd34b54,
    );
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Student(usize),
    Animal(usize),
    Post(usize),
    Guard,
}

#[derive(Clone, Copy)]
pub struct Throw {
    origin: Vec2,
    height: f32,
    from: Vec3,
    to: Vec3,
    target: Option<Target>,
    age: f32,
    duration: f32,
}
impl Throw {
    fn position(self) -> Vec3 {
        let u = (self.age / self.duration).clamp(0., 1.);
        self.from.lerp(self.to, u) + Vec3::Y * (4.905 * self.duration.powi(2) * u * (1. - u))
    }
}

mod crowd;
pub use crowd::Crowd;

#[derive(Copy, Clone)]
struct Student {
    p: Vec2,
    face: f32,
    color: u32,
    phase: f32,
    reaction: f32,
    away: Vec2,
}
fn student(i: usize, time: f32) -> Student {
    let sign = if i.is_multiple_of(2) { 1. } else { -1. };
    let start = i as f32 * 19.3;
    let (p, face) = if i >= 93 {
        life::walker(i - 93, time)
    } else if i < 64 {
        let (x, z, span) = match i % 10 {
            0 | 1 => (19., -138., 42.),
            2 | 3 => (3.7 + (i / 10) as f32 * 1.87, 72., 9.),
            4 | 5 => (63.7, 241., 125.),
            6 | 7 => (23., -136., 49.),
            _ => (74.6, 0., 125.),
        };
        let t = (time * (1.06 + (i % 3) as f32 * 0.25) + start) % (span * 4.);
        let z = z + span - (2. * span - t).abs();
        // Stay on the kerb side of the west garage mouth.
        let side = if i % 10 == 9 {
            2. - ((-z - 60.) / 6.).clamp(0., 1.)
        } else if i % 10 == 8 {
            2.
        } else {
            0.
        };
        (
            pt(side + sign * (x + (i % 3) as f32 * 0.38), z),
            if t < 2. * span { PI } else { 0. },
        )
    } else if i < 69 {
        let a = time * 0.063 + (i - 64) as f32 * TAU / 5.;
        sports::runner(a)
    } else {
        let (center, axis, half) = match (i - 69) % 8 {
            0 => (pt(-395.7, 44.), Vec2::X, 5.4),
            1 => (pt(-403.5, 86.), Vec2::Y, 11.),
            2 => (pt(-20., -131.), Vec2::X, 7.8),
            3 => (pt(19., -149.), Vec2::X, 7.4),
            4 => (pt(-86., 103.), Vec2::X, 9.),
            5 => (pt(82., 103.), Vec2::X, 9.),
            6 => (pt(-19., 573.), Vec2::X, 8.2),
            _ => (pt(5., 573.), Vec2::X, 8.2),
        };
        let t = (time * 1.28 + ((i - 69) / 8) as f32 * half * 1.33 + half * 0.24) % (half * 4.);
        let d = if t < 2. * half { axis } else { -axis };
        (
            center
                + axis * (half - (t - half * 2.).abs())
                + axis.perp() * (((i - 69) / 8) as f32 - 1.) * 0.84,
            d.x.atan2(-d.y),
        )
    };
    Student {
        p,
        face,
        color: [0x803f37, 0xd8bb8c, 0x36576a, 0xe8eadb, 0x3c3d49, 0x763636][i % 6],
        phase: time * if (64..69).contains(&i) { 8. } else { 5. } + i as f32,
        reaction: 0.,
        away: Vec2::ZERO,
    }
}
// Swept relative motion of a pedestrian and a rounded vehicle footprint.
fn touches(start: Vec2, end: Vec2, face: f32, car: bool) -> bool {
    let along = dir(face);
    let side = along.perp();
    let (body, r) = if car { (1.17, 1.15) } else { (0.47, 0.49) };
    let a = pt(start.dot(side), start.dot(along));
    let b = pt(end.dot(side), end.dot(along));
    let d = b - a;
    let nearest = |c: Vec2| {
        let t = ((c - a).dot(d) / d.length_squared().max(0.000001)).clamp(0., 1.);
        (a + t * d).distance_squared(c)
    };
    let distance = |p: Vec2| p.distance_squared(pt(0., p.y.clamp(-body, body)));
    let cross = if d.x.abs() > 0.00001 {
        let t = (-a.x / d.x).clamp(0., 1.);
        distance(a + t * d)
    } else {
        f32::INFINITY
    };
    distance(a)
        .min(distance(b))
        .min(nearest(pt(0., body)))
        .min(nearest(pt(0., -body)))
        .min(cross)
        <= r * r
}
// Keep the landing and short slide in frame before cutting to the guard.
const CUT: f32 = 2.04;
struct Flight {
    student: Student,
    index: usize,
    v: Vec2,
    h: f32,
    vy: f32,
    age: f32,
    rest: f32,
}
impl Flight {
    fn step(&mut self, dt: f32, w: &[Block]) {
        let t = dt * if self.age < 0.9 { 0.65 } else { 1. };
        self.age += t;
        if self.rest > 0. {
            self.rest += dt;
            self.student.p = slide(w, self.student.p, self.v * dt, 0.34);
            self.v *= (-8. * dt).exp();
            return;
        }
        self.student.p = slide(w, self.student.p, self.v * t, 0.33);
        self.h += (self.vy - 4.905 * t) * t;
        self.vy -= 9.81 * t;
        self.v *= (-0.64 * t).exp();
        if self.h <= 0. && self.vy < 0. {
            self.h = 0.;
            self.v *= 0.53;
            if self.vy < -3.1 {
                self.vy = -self.vy * 0.19;
            } else {
                self.vy = 0.;
                self.rest = 0.001;
            }
        }
    }
    fn draw(&self, s: &mut Scene) {
        Self::draw_landing(s, self.student, self.age, self.h, self.rest);
    }
    fn draw_landing(s: &mut Scene, student: Student, age: f32, height: f32, rest: f32) {
        let p = student.p;
        let recover = ((rest - 0.65) / 1.03).clamp(0., 1.);
        let stand = recover * recover * (3. - 2. * recover);
        let rot = (age * 3.4).min(1.41) * (1. - stand);
        let brace = (age * 8.).min(1.) * (1. - stand);
        let bend = (stand * PI).sin() * 0.82;
        let first = mark(s);
        person(
            s,
            p,
            0.,
            student.face,
            (age * 6., 0.),
            Ride::Action(traversal::Pose::recoil(brace, bend)),
            student.color,
        );
        let center = xyz(p, 0.9);
        let axis = xyz(dir(student.face).perp(), 0.);
        let rotation = Quat::from_axis_angle(axis, -rot)
            * Quat::from_rotation_y(0.29 * brace * (age.min(1.) * 4.).sin());
        // Use the lowest joint or piece of clothing as the support point during
        // landing and recovery. A fixed pivot lets the hands penetrate the ground.
        let low = s.parts[first.0..]
            .iter()
            .enumerate()
            .flat_map(|(i, m)| m.vertices.iter().skip(if i == 0 { first.1 } else { 0 }))
            .map(|v| (rotation * (v.position - center)).y + center.y)
            .fold(f32::INFINITY, f32::min);
        let floor = street::ground(p)
            + campus::grade(p)
            + boxue::grade(p)
            + residence::courtyard_height(p)
            + 0.036;
        let flying = 0.64 * (1. - rot.cos());
        let airborne = (height / 0.42).min(1.);
        let lift = height - (low - floor) * (1. - airborne) - flying.min(low - floor) * airborne;
        pose(s, first, center, rotation, Vec3::Y * lift);
    }
}
pub struct Incident {
    flight: Flight,
    post: usize,
    guard: Vec2,
    way: Vec<Vec2>,
    next: usize,
    pub elapsed: f32,
    pub caught: f32,
    skip: bool,
    stop: f32,
}
impl Incident {
    fn new(index: usize, who: Student, player: Vec2, v: Vec2, car: bool, w: &[Block]) -> Self {
        let post = (0..POSTS.len())
            .min_by(|&a, &b| {
                door(a)
                    .distance_squared(player)
                    .total_cmp(&door(b).distance_squared(player))
            })
            .unwrap();
        let guard = POSTS[post] + pt(0., 0.49);
        let way = route(w, door(post), player, 0.25);
        let speed = v.length();
        let flight = Flight {
            student: Student {
                face: v.x.atan2(-v.y),
                ..who
            },
            index,
            v: v.normalize() * (speed * 0.6).clamp(2., 8.8),
            h: 0.,
            vy: (1.9 + speed * 0.22).min(5.35),
            age: 0.,
            rest: 0.,
        };
        Self {
            flight,
            post,
            guard,
            way,
            next: 0,
            elapsed: 0.,
            caught: 0.,
            skip: false,
            stop: if car { 2.65 } else { 1.52 },
        }
    }
    // Cut to the kiosk before eliding off-screen travel.
    pub fn post_camera(&self, w: &[Block]) -> Option<Camera3D> {
        if !(CUT..CUT + 1.28).contains(&self.elapsed) {
            return None;
        }
        let p = POSTS[self.post];
        let offset = [pt(-3.8, 7.4), pt(3.8, 7.4), pt(0., 8.), pt(0., 4.)]
            .into_iter()
            .find(|&d| open_line(w, door(self.post), p + d, 0.15))?;
        Some(Camera3D {
            position: xyz(p + offset, 2.2),
            target: xyz(self.guard.lerp(p, 0.45), 1.52),
            up: Vec3::Y,
            z_near: 0.15,
            z_far: 1080.,
            fovy: 0.88,
            ..Default::default()
        })
    }
    fn remaining(&self) -> f32 {
        let mut p = self.guard;
        let mut sum = 0.;
        for &q in &self.way[self.next..] {
            sum += p.distance(q);
            p = q;
        }
        sum
    }
    fn advance(&mut self, mut dist: f32) {
        while dist > 0. && self.next < self.way.len() {
            let delta = self.way[self.next] - self.guard;
            if delta.length() > dist {
                self.guard += delta.normalize() * dist;
                break;
            }
            self.guard = self.way[self.next];
            dist -= delta.length();
            self.next += 1;
        }
    }
    fn step(&mut self, dt: f32, w: &[Block]) {
        self.elapsed += dt;
        self.flight.step(dt, w);
        if self.caught > 0. {
            self.caught += dt;
            return;
        }
        if self.elapsed < CUT + 0.06 {
            return;
        }
        let remaining = self.remaining();
        // Cut out long off-camera travel, leaving the exit and approach visible.
        if self.elapsed > CUT + 1.30 && !self.skip && remaining > 16. {
            self.skip = true;
            self.advance(remaining - 14.);
        }
        let remaining = self.remaining();
        self.advance((dt * 5.45).min((remaining - self.stop).max(0.)));
        if remaining <= self.stop + 0.02 && self.elapsed > CUT + 1.42 {
            self.caught = 0.001;
        }
    }
    pub fn draw_ui(&self, font: &Font) {
        let x = screen_width() * 0.5;
        if self.caught >= 0.64 {
            end_screen(font, self.caught, "撞到同学，已被保安带回警亭");
        } else {
            let w = (x * 1.9).min(360.);
            panel(
                x - w * 0.5,
                28.,
                w,
                67.,
                Color::new(0.12, 0.065, 0.07, 0.94),
            );
            draw_rectangle(x - w * 0.5, 28., 4., 67., c(0xed7744));
            let title = if self.caught > 0. {
                "已被保安抓获"
            } else {
                "碰撞事故    /    保安正在赶来"
            };
            label(font, title, x, 56., 20, c(0xffcc9e), true);
            label(font, "车辆已停下，等待处理", x, 82., 15, WHITE, true);
        }
    }
}
impl Game {
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn demo_police(&mut self, scene: &Scene) {
        self.foot_step(1. / 60., false, false);
        let space = ContactSpace {
            walls: &scene.walls,
            solids: &self.motion.solids,
            feet: self.h,
        };
        self.pursuit = Some(Pursuit::dispatch_police(self.p, space));
        for _ in 0..24 {
            self.time += 1. / 60.;
            self.pursuit_step(1. / 60., &scene.walls);
        }
    }
    pub(super) fn can_reach_attacker(&self, at: Vec2, walls: &[Block]) -> bool {
        !self.driving
            && !self.wildlife.watching
            && !self.event_active()
            && ContactSpace {
                walls,
                solids: &self.motion.solids,
                feet: self.h + street::ground(self.p),
            }
            .reachable(self.p, at)
    }
    pub(super) fn take_hit(&mut self, from: Vec2, amount: f32) {
        let loss = self.health.min(amount);
        self.health -= loss;
        if loss > 0. {
            self.combat_fx.damage(
                self.p,
                self.h + street::ground(self.p) + 1.06 - self.motion.immersion(),
                loss,
                self.p - from,
            );
        }
        if self.health <= 0. && !self.event_active() {
            self.downed = 0.001;
            self.velocity = Vec2::ZERO;
            self.attack_timer = 0.;
            self.thrown = None;
            self.dodge_timer = 0.;
            self.vehicle_action = None;
            self.vehicle_pending = None;
        }
    }
    pub fn start_attack(&mut self) {
        if self.bike
            || self.driving
            || self.map
            || self.bird
            || !self.motion.can_ride()
            || self.vy != 0.
            || self.attack_cooldown > 0.
            || self.dodge_timer > 0.
        {
            return;
        }
        if self.weapon == Weapon::Stone && self.stones == 0 {
            self.say("石子已用完，按 Tab 切换木棍".into());
            return;
        }
        self.attack_yaw = self.yaw;
        self.attack_inset = 0.;
        self.attack_timer = SWING_TIME;
        self.attack_cooldown = if self.weapon == Weapon::Stick {
            0.64
        } else {
            0.81
        };
    }
    pub fn attack_weight(&self) -> f32 {
        let phase = 1. - self.attack_timer / SWING_TIME;
        traversal::ease(phase / 0.26) * traversal::ease((1. - phase) / 0.32)
    }

    fn target_position(&self, target: Target, after: f32) -> Option<Vec2> {
        match target {
            Target::Student(i) => {
                (!self.crowd.dead(i)).then(|| self.crowd.walker(i, self.time + after).p)
            }
            Target::Animal(i) => self
                .wildlife
                .animal_position(i, self.time + after)
                .map(|(p, _)| p),
            Target::Post(i) => self.pursuit.is_none().then(|| door(i)),
            Target::Guard => self.pursuit.as_ref().filter(|g| !g.in_car()).map(|g| {
                g.guard
                    + dir(g.heading)
                        * (after * g.foot_speed() * g.run).min(g.guard.distance(self.p))
            }),
        }
    }
    fn choose_target(&self, space: ContactSpace, after: f32) -> Option<Target> {
        // The active guard joins the same candidate pool as the walkers.
        // At contact only the highest ranked person receives the hit.
        let mut best = None;
        let mut score = f32::INFINITY;
        let mut consider = |target| {
            let Some(p) = self.target_position(target, after) else {
                return;
            };
            if !space.aimed(self.p, self.attack_yaw, p, self.weapon) {
                return;
            }
            let delta = p - self.p;
            let alignment = delta.normalize_or_zero().dot(dir(self.attack_yaw));
            let cost = delta.length() / self.weapon.range()
                + (1. - alignment)
                    * if self.weapon == Weapon::Stone {
                        3.
                    } else {
                        0.65
                    };
            if cost < score {
                score = cost;
                best = Some(target);
            }
        };
        if self.pursuit.is_some() {
            consider(Target::Guard);
        } else {
            for i in 0..POSTS.len() {
                consider(Target::Post(i));
            }
        }
        for i in 0..COUNT {
            consider(Target::Student(i));
        }
        for i in 0..wildlife::ANIMAL_COUNT {
            consider(Target::Animal(i));
        }
        best
    }

    fn resolve_hit(
        &mut self,
        target: Target,
        origin: Vec2,
        height: f32,
        weapon: Weapon,
        w: &[Block],
    ) {
        let Some(pos) = self.target_position(target, 0.) else {
            return;
        };
        let space = ContactSpace {
            walls: w,
            solids: &self.motion.solids,
            feet: height,
        };
        if origin.distance(pos) > weapon.range() || !space.reachable(origin, pos) {
            if weapon == Weapon::Stone {
                self.say("石子未命中".into());
            }
            return;
        }
        let first = self.pursuit.is_none();
        match target {
            Target::Student(i) => {
                let amount = weapon.damage().min(self.crowd.health(i).unwrap_or(100.));
                self.crowd
                    .alarm(Some(i), self.time, origin, pos, weapon, space);
                let remaining = self.crowd.damage(i, amount);
                self.combat_fx.damage(
                    pos,
                    floor(pos) + 1.06,
                    amount,
                    (pos - origin).normalize_or_zero(),
                );
                if remaining <= 0. && !self.pursuit.as_ref().is_some_and(|p| p.armed) {
                    self.pursuit = Some(Pursuit::dispatch_police(self.p, space));
                } else if first {
                    self.pursuit = Some(Pursuit::new(self.p, w));
                }
                self.say(
                    if remaining <= 0. {
                        "同学死亡，警车已出动"
                    } else if first {
                        "命中同学，保安正在追赶"
                    } else {
                        "命中同学，注意躲避追捕"
                    }
                    .into(),
                );
            }
            Target::Animal(i) => {
                let amount = weapon
                    .damage()
                    .min(self.wildlife.animal_health(i).unwrap_or(100.));
                let remaining = self.wildlife.damage_animal(i, amount);
                self.combat_fx.damage(
                    pos,
                    floor(pos) + 0.34,
                    amount,
                    (pos - origin).normalize_or_zero(),
                );
                self.crowd
                    .alarm(None, self.time, origin, pos, weapon, space);
                self.say(
                    if remaining > 0. {
                        "动物受伤并发怒了"
                    } else {
                        "动物已倒下"
                    }
                    .into(),
                );
            }
            Target::Guard | Target::Post(_) => {
                if let Target::Post(i) = target {
                    self.pursuit = Some(Pursuit::dispatch(i, self.p, w));
                }
                let delta = pos - origin;
                let amount = self
                    .pursuit
                    .as_ref()
                    .map_or(0., |p| weapon.damage().min(p.health));
                if let Some(chase) = &mut self.pursuit
                    && chase.strike(origin, delta.x.atan2(-delta.y), weapon, space)
                {
                    let defeated = chase.health <= 0.;
                    self.combat_fx.damage(
                        pos,
                        floor(pos) + 1.22,
                        amount,
                        (pos - origin).normalize_or_zero(),
                    );
                    self.crowd
                        .alarm(None, self.time, origin, pos, weapon, space);
                    let police = chase.armed;
                    if defeated {
                        self.pursuit = Some(Pursuit::dispatch_police(self.p, space));
                        self.say("警车已出动".into());
                    } else if police {
                        self.say("袭警   /   警察准备还击".into());
                    } else {
                        self.say("保安暂时眩晕，快拉开距离".into());
                    }
                }
            }
        }
    }

    fn launch_stone(&self, target: Option<Target>, space: ContactSpace) -> Throw {
        let hand = traversal::Pose::release_hand();
        let from = xyz(self.p, self.h + street::ground(self.p) + 0.048)
            + Quat::from_rotation_y(-self.face) * hand;
        let aimed = target.and_then(|t| self.target_position(t, 0.));
        let distance = aimed.map_or(Weapon::Stone.range(), |p| p.distance(self.p));
        let duration = (distance / 22.).clamp(0.065, 0.4);
        let end = target
            .and_then(|t| self.target_position(t, duration))
            .unwrap_or(self.p + dir(self.face) * distance);
        let end = self.p + (end - self.p).clamp_length_max(Weapon::Stone.range());
        let mut to = xyz(end, floor(end) + if target.is_some() { 1.18 } else { 0.08 });
        let mut flight = duration;
        let mut hit = target;
        // Clip a missed throw at the first wall instead of drawing through it.
        if !space.reachable(self.p, end) {
            hit = None;
            let mut low = 0.;
            let mut high = 1.;
            for _ in 0..8 {
                let mid = 0.5 * (low + high);
                if space.reachable(self.p, self.p.lerp(end, mid)) {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            to = xyz(self.p.lerp(end, low), from.y + (to.y - from.y) * low);
            flight *= low;
        }
        Throw {
            origin: self.p,
            height: self.h,
            from,
            to,
            target: hit,
            age: 0.,
            duration: flight.max(0.01),
        }
    }
    fn advance_stone(&mut self, dt: f32, w: &[Block]) {
        let Some(mut stone) = self.thrown.take() else {
            return;
        };
        stone.age += dt;
        if stone.age < stone.duration {
            self.thrown = Some(stone);
        } else if let Some(target) = stone.target
            && let Some(p) = self.target_position(target, 0.)
            && p.distance(stone.to.xz()) <= 0.55
        {
            self.resolve_hit(target, stone.origin, stone.height, Weapon::Stone, w);
        } else {
            self.say("石子未命中".into());
        }
    }
    pub fn advance_attack(&mut self, dt: f32, w: &[Block]) {
        self.advance_stone(dt, w);
        let old = self.attack_timer;
        if old <= 0. {
            return;
        }
        self.attack_timer = (old - dt).max(0.);
        let impact = SWING_TIME * (1. - self.weapon.impact());
        if old <= impact {
            return;
        }
        // Turn into the camera heading during preparation, even from idle.
        let remaining = old - impact;
        if !self.motion.can_ride() || self.bike || self.driving {
            self.attack_timer = 0.;
            return;
        }
        let space = ContactSpace {
            walls: w,
            solids: &self.motion.solids,
            feet: self.h,
        };
        let after = (remaining - dt).max(0.);
        let target = self.choose_target(space, after);
        // Keep the aim cone anchored to the click while anticipating a moving
        // target. Only the actual contact frame can register a hit.
        let mut yaw = self.attack_yaw;
        if let Some(p) = target.and_then(|t| self.target_position(t, after)) {
            let delta = p - self.p;
            let angle = delta.x.atan2(-delta.y) - yaw;
            yaw += angle.sin().atan2(angle.cos()).clamp(-0.46, 0.46);
            if self.weapon == Weapon::Stick {
                self.attack_inset +=
                    (close_grip(delta.length()) - self.attack_inset) * (1. - (-dt * 29.).exp());
            }
        }
        let turn = yaw - self.face;
        let fraction = 1. - (after / remaining).powi(2);
        let limit = dt * 22.;
        self.face += (turn.sin().atan2(turn.cos()) * fraction).clamp(-limit, limit);
        if self.attack_timer > impact {
            return;
        }
        if self.weapon == Weapon::Stone {
            self.stones = self.stones.saturating_sub(1);
            self.thrown = Some(self.launch_stone(target, space));
            self.advance_stone(dt - remaining, w);
        } else if let Some(target) = target {
            self.resolve_hit(target, self.p, self.h, self.weapon, w);
        } else {
            self.say("前方没有可攻击的目标".into());
        }
    }
    pub fn pursuit_step(&mut self, dt: f32, w: &[Block]) {
        let Some(pursuit) = &mut self.pursuit else {
            return;
        };
        let (guard, caught, escape, amount) = {
            let space = ContactSpace {
                walls: w,
                solids: &self.motion.solids,
                feet: self.h,
            };
            let mut health = self.health;
            pursuit.step(dt, self.p, self.velocity, space, &mut health);
            // Concealment requires real cover. A height mismatch, a jump or
            // simply being out of striking range does not break line of sight.
            let hidden = self.motion.stance != traversal::Stance::Stand
                && self.motion.grounded
                && self.motion.water <= 0.12
                && self.p.distance_squared(pursuit.guard) > 36.
                && (!clear_segment(w, self.p, pursuit.guard, 0.)
                    || space.solids.iter().any(|s| {
                        s.between(self.p, pursuit.guard, self.h.max(floor(pursuit.guard)))
                    }));
            pursuit.hidden = if hidden { pursuit.hidden + dt } else { 0. };
            (
                pursuit.guard,
                pursuit.caught,
                pursuit.escape_progress(),
                (health < self.health).then_some(self.health - health),
            )
        };
        let police = pursuit.armed;
        if let Some(amount) = amount {
            self.take_hit(guard, amount);
            self.say(format!("受到攻击，生命 -{:.0}", amount));
        }
        if caught > 0. {
            self.velocity = Vec2::ZERO;
            self.attack_timer = 0.;
            self.thrown = None;
            self.dodge_timer = 0.;
        } else if escape >= 1. {
            self.pursuit = None;
            self.say(
                if police {
                    "已摆脱警察追捕"
                } else {
                    "已摆脱保安追捕"
                }
                .into(),
            );
        }
    }
    pub fn contacts(&mut self, old: Vec2, dt: f32, w: &[Block]) {
        if self.incident.is_some() || (!self.driving && !self.bike) || dt <= 0. {
            return;
        }
        // A rebound can reverse velocity before contacts are evaluated.
        // Sweep the actual movement, never the post-impact velocity.
        let v = (self.p - old) / dt;
        let speed = v.length();
        if speed < 0.12 {
            return;
        }
        if self.props.strike(old, self.p, v, self.driving) {
            self.motion.fx.hit(
                xyz(self.p + v.normalize() * 0.85, 0.6),
                -v.normalize(),
                speed,
            );
            self.velocity *= 0.68;
            self.say("设施损坏   /   注意减速".into());
        }
        for i in 0..COUNT {
            if self.crowd.dead(i) {
                continue;
            }
            let who = self.crowd.walker(i, self.time);
            if self.p.distance_squared(who.p) > 20. {
                continue;
            }
            let a = self.crowd.walker(i, self.time - dt).p - old;
            if !touches(a, who.p - self.p, self.face, self.driving)
                || !clear_segment(w, self.p, who.p, 0.)
                || (self.h - floor(who.p)).abs() > 1.2
            {
                continue;
            }
            if speed < 2.4 && (who.p - self.p).dot(v) < 0. {
                continue;
            }
            if speed < 2.4 {
                self.velocity = Vec2::ZERO;
                self.p = old;
                self.h = traversal::vehicle_ground(old);
                break;
            }
            self.motion.fx.hit(xyz(who.p, 0.75), -v.normalize(), speed);
            self.incident = Some(Incident::new(i, who, self.p, v, self.driving, w));
            self.velocity = Vec2::ZERO;
            self.bird = false;
            self.ttl = 0.;
            self.yaw = v.x.atan2(-v.y) + 0.69;
            self.pitch = 0.14;
            self.zoom = 5.6;
            break;
        }
    }
    pub fn resolve(&mut self, dt: f32, enter: bool) {
        let Some(incident) = self.incident.as_mut() else {
            return;
        };
        if incident.elapsed >= CUT {
            let toward = incident.guard - self.p;
            let d = toward.x.atan2(-toward.y) - 0.47 - self.yaw;
            self.yaw += d.sin().atan2(d.cos()) * (1. - (-dt * 5.2).exp());
        }
        if incident.caught >= 4.2 || (incident.caught >= 0.64 && enter) {
            self.reset_round(false);
        }
    }
    pub fn event_tick(&mut self, dt: f32, w: &[Block], enter: bool) {
        self.time += dt;
        self.motion.fx.tick(dt);
        self.props.step(dt);
        self.suspension
            .step(self.p, self.p, self.face, dt, self.driving, self.scooter);
        if let Some(e) = &mut self.incident {
            e.step(dt, w);
        }
        self.resolve(dt, enter);
    }
    pub fn draw_people(&self, s: &mut Scene, in_sight: impl Fn(Vec2) -> bool) {
        if let Some(stone) = self.thrown {
            s.origin = Vec3::ZERO;
            s.yaw = 0.;
            s.ball(stone.position(), Vec3::splat(0.077), 0x746e64);
        }
        for i in 0..COUNT {
            if self.incident.as_ref().is_some_and(|e| e.flight.index == i) {
                continue;
            }
            let who = self.crowd.walker(i, self.time);
            if in_sight(who.p) {
                if self.crowd.dead(i) {
                    let at = self.crowd.people[i].and_then(|a| a.hit_at).unwrap_or(0.);
                    Flight::draw_landing(s, who, (self.time - at).clamp(0., 0.6), 0., 0.);
                    continue;
                }
                let (stride, ride) = self.crowd.motion(i);
                person(
                    s,
                    who.p,
                    floor(who.p),
                    who.face,
                    (who.phase, stride),
                    ride,
                    who.color,
                );
                if let Some(health) = self.crowd.health(i) {
                    health_bar(s, who.p, floor(who.p) + 1.96, health);
                }
            }
        }
        for (i, &p) in POSTS.iter().enumerate() {
            if let Some(e) = self.incident.as_ref().filter(|e| e.post == i) {
                e.flight.draw(s);
                let dir = e.way.get(e.next).copied().unwrap_or(self.p) - e.guard;
                if in_sight(e.guard) {
                    person(
                        s,
                        e.guard,
                        street::ground(e.guard)
                            + campus::grade(e.guard)
                            + boxue::grade(e.guard)
                            + residence::courtyard_height(e.guard)
                            + 0.14
                                * (door(i).y - e.guard.y).clamp(0., 1.)
                                * (e.next == 0) as u8 as f32,
                        dir.x.atan2(-dir.y),
                        (
                            e.elapsed * 11.,
                            if e.caught > 0. || e.elapsed < CUT + 0.06 {
                                0.
                            } else {
                                1.
                            },
                        ),
                        Ride::Ready(Weapon::Stick),
                        GUARD,
                    );
                }
            } else if self.pursuit.as_ref().is_none_or(|chase| chase.post != i) && in_sight(p) {
                person(
                    s,
                    door(i),
                    floor(door(i)),
                    PI,
                    (0., 0.),
                    Ride::Ready(Weapon::Stick),
                    GUARD,
                );
            }
        }
        if let Some(car) = self.pursuit.as_ref().and_then(|p| p.cruiser.as_ref())
            && in_sight(car.center)
        {
            car.draw(s, self.time);
        }
        if let Some(pursuit) = &self.pursuit
            && !pursuit.in_car()
            && in_sight(pursuit.guard)
        {
            person(
                s,
                pursuit.guard,
                floor(pursuit.guard),
                pursuit.heading,
                (pursuit.stride, pursuit.run),
                pursuit.pose(),
                if pursuit.armed { POLICE } else { GUARD },
            );
            health_bar(
                s,
                pursuit.guard,
                floor(pursuit.guard) + 1.98,
                pursuit.health,
            );
        }
    }
}

// For visual regression checks, record two real-time side views at 60 Hz.
#[cfg(not(target_arch = "wasm32"))]
pub const DEMO_FRAMES: usize = 330;
#[cfg(not(target_arch = "wasm32"))]
pub const VEHICLE_DEMO_FRAMES: usize = 220;
#[cfg(not(target_arch = "wasm32"))]
pub fn vehicle_demo(frame: usize, g: &mut Game, _scene: &Scene) -> Camera3D {
    const DT: f32 = 1. / 60.;
    if frame == 0 {
        *g = Game::default();
        g.p = pt(-12., -107.);
        g.yaw = 0.18;
        g.face = g.yaw;
        g.demo_vehicle_action(VehicleKind::Bike, true);
    } else if frame == 82 {
        g.demo_vehicle_action(VehicleKind::Bike, false);
    } else if frame == 154 {
        g.demo_vehicle_action(VehicleKind::Car, true);
    }
    g.time += DT;
    g.step_vehicle_action(DT);
    let target = xyz(g.p, street::ground(g.p) + 0.94) + Vec3::Y * 0.10;
    let angle = 1.04 + frame as f32 * 0.001;
    Camera3D {
        position: target + vec3(angle.sin(), 0.19, angle.cos()) * 4.15,
        target,
        up: Vec3::Y,
        z_near: 0.12,
        z_far: 1080.,
        fovy: 0.78,
        ..Default::default()
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn combat_demo(frame: usize, g: &mut Game, scene: &Scene) -> Camera3D {
    const DT: f32 = 1. / 60.;
    let throw = frame >= 174;
    let local = if throw { frame - 174 } else { frame };
    if local == 0 {
        *g = Game::default();
        if throw {
            g.weapon = Weapon::Stone;
            g.time = 1.1;
            g.p = student(69, g.time).p + pt(1.1, 4.25);
        } else {
            g.time = 12.;
            g.p = student(0, g.time).p + Vec2::Y * 2.34;
        }
        g.nearby_solids(scene);
    }
    g.time += DT;
    g.step_people(DT, scene);
    g.advance_attack(DT, &scene.walls);
    g.attack_cooldown = (g.attack_cooldown - DT).max(0.);
    if local == 24 || (!throw && local == 87) {
        g.start_attack();
    }
    g.foot_step(DT, false, false);
    g.pursuit_step(DT, &scene.walls);
    let target = xyz(g.p, floor(g.p) + 1.06) - Vec3::Z * if throw { 2.0 } else { 0.68 };
    let angle = (if throw { 0.84 } else { 1.23 }) + local as f32 * 0.001;
    Camera3D {
        position: target + vec3(angle.sin(), 0.20, angle.cos()) * if throw { 5.7 } else { 3.95 },
        target,
        up: Vec3::Y,
        z_near: 0.12,
        z_far: 1080.,
        fovy: 0.8,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn space(walls: &[Block]) -> ContactSpace<'_> {
        ContactSpace {
            walls,
            solids: &[],
            feet: 0.,
        }
    }
    fn crossing(speed: f32) -> Game {
        Game {
            time: 3.2,
            bike: true,
            visited: 7,
            p: pt(-395.7, 44.),
            velocity: pt(0., -speed),
            ..Game::default()
        }
    }
    fn advance(g: &mut Game, w: &[Block]) {
        let prev = g.p - g.velocity * 0.05;
        g.road_step(prev, 0.05, w);
    }
    #[test]
    fn pedestrian_contact_only_triggers_for_moving_vehicles() {
        let mut g = crossing(1.);
        let before = g.p - g.velocity * 0.05;
        advance(&mut g, &[]);
        assert_eq!(g.p, before);
        assert!(g.incident.is_none() && g.velocity == Vec2::ZERO);
        let mut walker = Game {
            bike: false,
            ..crossing(5.)
        };
        advance(&mut walker, &[]);
        assert!(walker.incident.is_none());
        let mut scooter = Game {
            scooter: true,
            ..crossing(5.)
        };
        advance(&mut scooter, &[]);
        assert!(scooter.incident.is_some());
        let mut car = Game {
            driving: true,
            bike: false,
            ..crossing(12.)
        };
        advance(&mut car, &[]);
        assert!(car.incident.is_some());
        assert!(touches(pt(-1., 0.), pt(1., 0.), 0., false));
        assert!(!touches(pt(0.72, -1.), pt(0.72, 1.), 0., false));
    }
    #[test]
    fn guard_leaves_the_post_then_end_screen_resets_the_round() {
        let scene = world();
        let w = &scene.walls;
        for enter in [false, true] {
            let mut g = crossing(10.);
            advance(&mut g, w);
            assert_eq!(g.velocity, Vec2::ZERO);
            let here = g.p;
            g.visit_zhiyuan();
            assert_eq!(g.p, here);
            let event = g.incident.as_ref().unwrap();
            assert_eq!(event.post, 0);
            assert_eq!(event.flight.index, 69);
            let start = event.guard;
            let mut shown = false;
            let mut airborne = false;
            let mut saw_guard = false;
            let mut caught = false;
            for frame in 0..680 {
                g.event_tick(1. / 60., w, frame == 1 || (enter && shown));
                let Some(e) = g.incident.as_ref() else { break };
                assert_eq!(g.p, here);
                assert!(e.flight.h >= 0.);
                airborne |= e.flight.h > 0.6;
                saw_guard |= e.guard.distance(start) > 1.8 && e.post_camera(w).is_some();
                if e.caught > 0. {
                    assert!(e.guard.distance(here) <= 1.55);
                    assert_eq!(e.flight.h, 0.);
                    caught = true;
                }
                if e.caught >= 0.64 {
                    assert!(!enter || !shown);
                    shown = true;
                }
            }
            assert!(shown && airborne && caught && saw_guard);
            assert!(g.incident.is_none() && !g.bike && !g.driving);
            assert_eq!(g.p, START);
            assert_eq!(g.visited, 0);
            assert_eq!(g.velocity, Vec2::ZERO);
        }
    }
    #[test]
    fn walkways_and_guard_routes_avoid_buildings() {
        let s = world();
        let mut failures = vec![];
        for i in 0..COUNT {
            for t in 0..600 {
                let p = student(i, t as f32 * 0.55).p;
                if !clear(&s.walls, p, 0.28) {
                    failures.push((i, p));
                    break;
                }
            }
        }
        assert!(
            failures.is_empty(),
            "pedestrian lanes through buildings {failures:?}"
        );
        for i in 69..77 {
            let who = student(i, 3.2);
            let e = Incident::new(i, who, who.p, pt(0., -6.), false, &s.walls);
            for pair in e.way.windows(2) {
                let q = slide(&s.walls, pair[0], pair[1] - pair[0], 0.25);
                assert!(q.distance(pair[1]) < 0.05, "guard route {i}: {:?}", e.way);
            }
        }
    }

    #[test]
    fn pursuit_allows_distance_but_contact_is_terminal() {
        let scene = world();
        let player = pt(-395.7, 44.);
        let mut chase = Pursuit::new(player, &scene.walls);
        let mut health = 100.;
        for _ in 0..60 {
            chase.step(
                1. / 60.,
                player + pt(0., -20.),
                Vec2::ZERO,
                space(&scene.walls),
                &mut health,
            );
            assert!(chase.guard.is_finite());
        }
        assert_eq!(chase.caught, 0.);
        chase.guard = player;
        chase.step(
            1. / 60.,
            player,
            Vec2::ZERO,
            space(&scene.walls),
            &mut health,
        );
        assert!(chase.caught > 0.);
    }

    #[test]
    fn stick_and_stone_have_distinct_reach_and_stun() {
        assert!(Weapon::Stone.range() > Weapon::Stick.range());
        let player = pt(-395.7, 44.);
        let mut chase = Pursuit::new(player, &[]);
        chase.guard = player + dir(0.) * 1.2;
        assert!(chase.strike(player, 0., Weapon::Stick, space(&[])));
        assert!(chase.stun > 0. && chase.hit_flash > 0.);
    }

    #[test]
    fn guard_attack_has_a_windup_and_damages_after_contact() {
        let player = pt(-395.7, 44.);
        let mut chase = Pursuit::new(player, &[]);
        chase.guard = player + dir(0.) * 1.8;
        let mut health = 100.;
        let mut saw_windup = false;
        for _ in 0..45 {
            chase.step(1. / 60., player, Vec2::ZERO, space(&[]), &mut health);
            saw_windup |= chase.guard_attack > 0.;
        }
        assert!(saw_windup && health < 100.);
    }
    #[test]
    fn police_drive_and_exit_on_open_campus_approaches() {
        let scene = world();
        for i in [0, 2, 3, 4, 5] {
            let mut game = Game {
                p: door(i) + Vec2::Y * 21.,
                ..Default::default()
            };
            game.nearby_solids(&scene);
            game.demo_police(&scene);
            assert!(game.pursuit.as_ref().unwrap().in_car());
            for _ in 0..160 {
                game.nearby_solids(&scene);
                game.pursuit_step(0.05, &scene.walls);
                if game.event_active() {
                    break;
                }
            }
            let p = game.pursuit.unwrap();
            assert!(
                !p.in_car() && p.caught > 0. && !p.shot,
                "post {i}: {:?}, {:?}",
                p.guard,
                p.way
            );
        }
    }
    #[test]
    fn police_stop_and_arrest_without_unprovoked_fire() {
        let player = door(1) + Vec2::Y * 34.;
        let mut g = Game {
            p: player,
            ..Default::default()
        };
        let mut chase = Pursuit::dispatch_police(g.p, space(&[]));
        let start = chase.guard;
        assert!(chase.in_car());
        let mut parked = None;
        for _ in 0..700 {
            let mut local = Vec::new();
            if let Some(car) = chase.parked_car() {
                assert_eq!(*parked.get_or_insert(car.p), car.p);
                assert!(!car.overlaps(chase.guard, GUARD_RADIUS, 0.1, 1.8));
                local.push(car);
            }
            chase.step(
                1. / 60.,
                player,
                Vec2::ZERO,
                ContactSpace {
                    solids: &local,
                    ..space(&[])
                },
                &mut g.health,
            );
            if chase.caught > 0. {
                break;
            }
        }
        assert!(parked.is_some_and(|p| p.distance(start) > 10.));
        assert!(chase.caught > 0. && !chase.shot && g.health == 100.);
    }
    #[test]
    fn narrow_gate_forces_a_stop_before_the_cruiser_crosses_it() {
        let p = door(1);
        let player = p + Vec2::Y * 42.;
        let walls = [-1., 1.].map(|sign| Block {
            p: p + pt(sign * 5.65, 16.),
            r: pt(5., 0.05),
        });
        let mut chase = Pursuit::dispatch_police(player, space(&walls));
        let mut health = 100.;
        assert!(chase.in_car());
        for _ in 0..180 {
            chase.step(0.02, player, Vec2::ZERO, space(&walls), &mut health);
            if let Some(car) = chase.parked_car() {
                assert!(car.p.y < p.y + 14.);
                assert!(clear(&walls, car.p, 2.3));
                return;
            }
        }
        panic!("cruiser did not park");
    }
    #[test]
    fn police_cannot_shoot_through_a_wall_or_up_to_another_floor() {
        let wall = [Block {
            p: pt(0., -3.),
            r: pt(4., 0.08),
        }];
        let mut police = Pursuit::new(Vec2::ZERO, &[]);
        police.armed = true;
        police.return_fire = true;
        police.guard = pt(0., -5.);
        let mut health = 100.;
        for ctx in [
            space(&wall),
            ContactSpace {
                feet: 3.,
                ..space(&[])
            },
        ] {
            police.step(0.02, Vec2::ZERO, Vec2::ZERO, ctx, &mut health);
            assert_eq!(health, 100.);
            assert!(!police.shot);
        }
    }
    #[test]
    fn guard_defeat_dispatches_a_live_pursuer_and_last_hit_is_clamped() {
        let mut g = Game {
            p: door(1) + Vec2::Y,
            ..Default::default()
        };
        let mut guard = Pursuit::new(g.p, &[]);
        guard.health = 5.;
        g.pursuit = Some(guard);
        g.resolve_hit(Target::Guard, g.p, 0., Weapon::Stick, &[]);
        let police = g.pursuit.as_ref().unwrap();
        assert!(police.armed && police.health == 100.);
        assert_eq!(g.combat_fx.numbers[0].amount, 5.);
    }
    #[test]
    fn lethal_player_damage_outside_a_chase_ends_and_resets_the_round() {
        let mut g = Game {
            p: pt(9., 7.),
            health: 3.,
            ..Default::default()
        };
        g.take_hit(g.p + Vec2::X, 7.);
        assert_eq!(g.health, 0.);
        assert!(g.event_active());
        assert_eq!(g.combat_fx.numbers[0].amount, 3.);
        assert_eq!(g.combat_fx.numbers[0].p.xz(), g.p);
        g.step_ending(0.7, true);
        assert!(g.event_active());
        g.step_ending(0., true);
        assert!(!g.event_active());
        assert_eq!(g.p, START);
        assert_eq!(g.health, 100.);
    }
    #[test]
    fn hiding_needs_six_continuous_seconds_behind_cover() {
        let mut g = Game {
            p: Vec2::ZERO,
            ..Default::default()
        };
        let mut chase = Pursuit::new(g.p, &[]);
        chase.guard = pt(0., -12.);
        chase.stun = 40.;
        g.pursuit = Some(chase);
        g.motion.grounded = true;
        let wall = [Block {
            p: pt(0., -3.),
            r: pt(4., 0.08),
        }];
        for _ in 0..130 {
            g.pursuit_step(0.05, &wall);
        }
        assert_eq!(g.pursuit.as_ref().unwrap().escape_progress(), 0.);
        g.change_stance(traversal::Stance::Squat);
        for _ in 0..80 {
            g.pursuit_step(0.05, &wall);
        }
        assert!(g.pursuit.as_ref().unwrap().escape_progress() > 0.6);
        g.pursuit_step(0.05, &[]);
        assert_eq!(g.pursuit.as_ref().unwrap().escape_progress(), 0.);
        g.change_stance(traversal::Stance::Crawl);
        for _ in 0..119 {
            g.pursuit_step(0.05, &wall);
        }
        assert!(g.pursuit.is_some());
        for _ in 0..2 {
            g.pursuit_step(0.05, &wall);
        }
        assert!(g.pursuit.is_none());
    }
    #[test]
    fn armed_police_returns_fire_after_being_attacked() {
        let player = Vec2::ZERO;
        let mut chase = Pursuit::new(player, &[]);
        chase.armed = true;
        chase.guard = pt(0., -1.48);
        let mut health = 100.;
        assert!(chase.strike(player, 0., Weapon::Stick, space(&[])));
        chase.step(0.9, player, Vec2::ZERO, space(&[]), &mut health);
        assert!(chase.shot && chase.caught > 0. && health <= 0.);
    }
    #[test]
    fn dispatch_reaches_players_outside_every_post_without_crossing_the_kiosk() {
        let scene = world();
        for (i, post) in POSTS.iter().enumerate() {
            // Prefer the far side of the kiosk, forcing an actual detour.
            let player = [-Vec2::Y, Vec2::X, -Vec2::X, Vec2::Y]
                .into_iter()
                .map(|axis| *post + axis * 6.)
                .find(|&p| clear(&scene.walls, p, 0.5))
                .unwrap();
            let mut chase = Pursuit::new(player, &scene.walls);
            assert_eq!(chase.post, i);
            assert_eq!(chase.guard, door(i));
            let mut health = 100.;
            for _ in 0..400 {
                let last = chase.guard;
                chase.step(0.025, player, Vec2::ZERO, space(&scene.walls), &mut health);
                assert!(clear(&scene.walls, chase.guard, GUARD_RADIUS));
                assert!(last.distance(chase.guard) <= 0.097);
                if chase.caught > 0. {
                    break;
                }
            }
            assert!(
                chase.caught > 0.,
                "post {i}, player {player:?}, guard {:?}, path {:?}",
                chase.guard,
                chase.way
            );
        }
    }
    #[test]
    fn wall_or_floor_separation_prevents_catches_swings_and_throws() {
        let player = Vec2::ZERO;
        let guard = pt(0., -0.9);
        let wall = Block {
            p: guard * 0.5,
            r: pt(2., 0.05),
        };
        let boxes = [traversal::Solid::new(wall.p, 0.25, 2. * wall.r, 0., 1.8)];
        let walls = [wall];
        for ctx in [
            space(&walls),
            ContactSpace {
                solids: &boxes,
                ..space(&[])
            },
            ContactSpace {
                feet: 3.,
                ..space(&[])
            },
        ] {
            let mut chase = Pursuit::new(player, &[]);
            chase.guard = guard;
            chase.heading = PI;
            chase.guard_attack = SWING_TIME * 0.49;
            let mut health = 100.;
            for weapon in [Weapon::Stick, Weapon::Stone] {
                assert!(!chase.strike(player, 0., weapon, ctx));
            }
            chase.step(0.04, player, Vec2::ZERO, ctx, &mut health);
            assert_eq!((health, chase.caught), (100., 0.));
        }
    }
    #[test]
    fn stun_disables_capture_and_knockback_respects_walls() {
        let mut chase = Pursuit::new(Vec2::ZERO, &[]);
        chase.guard = pt(0., -0.88);
        let walls = [Block {
            p: pt(0., -1.31),
            r: pt(3., 0.08),
        }];
        assert!(!chase.strike(Vec2::ZERO, PI, Weapon::Stone, space(&walls)));
        assert!(chase.strike(Vec2::ZERO, 0., Weapon::Stick, space(&walls)));
        assert!(clear(&walls, chase.guard, GUARD_RADIUS));
        let mut health = 100.;
        for _ in 0..30 {
            chase.step(0.02, Vec2::ZERO, Vec2::ZERO, space(&walls), &mut health);
        }
        assert_eq!((health, chase.caught), (100., 0.));
        assert!(clear(&walls, chase.guard, GUARD_RADIUS));
    }
    #[test]
    fn guard_recoils_over_time_and_cannot_hit_a_player_beyond_the_tip() {
        let mut chase = Pursuit::new(Vec2::ZERO, &[]);
        chase.guard = pt(0., -1.48);
        let mut health = 100.;
        assert!(chase.strike(Vec2::ZERO, 0., Weapon::Stick, space(&[])));
        assert_eq!(chase.guard, pt(0., -1.48));
        for _ in 0..12 {
            let last = chase.guard;
            chase.step(1. / 60., Vec2::ZERO, Vec2::ZERO, space(&[]), &mut health);
            assert!(chase.guard.distance(last) < 0.065);
        }
        assert!((chase.guard.y + 1.90).abs() < 0.001);
        chase.stun = 0.;
        chase.guard_attack = SWING_TIME * 0.55;
        chase.heading = PI;
        chase.step(0.04, Vec2::ZERO, Vec2::ZERO, space(&[]), &mut health);
        assert!(chase.guard_attack_hit);
        assert_eq!(health, 100.);
    }
    #[test]
    fn stone_leaves_the_hand_once_and_hits_only_after_flight() {
        let mut g = Game {
            weapon: Weapon::Stone,
            p: door(1) + Vec2::Y * 5.,
            ..Game::default()
        };
        g.start_attack();
        g.advance_attack(0.21, &[]);
        assert!(g.pursuit.is_none() && g.stones == 6);
        g.advance_attack(0.09, &[]);
        assert!(g.thrown.is_some() && g.stones == 5 && g.pursuit.is_none());
        g.advance_attack(0.25, &[]);
        assert!(g.thrown.is_none() && g.pursuit.is_some());
        assert_eq!(g.stones, 5);
        let p = g.p;
        g.watch_next();
        g.visit_zhiyuan();
        g.visit(1, true);
        assert_eq!(g.p, p);
        g.pursuit = None;
        g.reset_motion();
        g.start_attack();
        g.reset_motion();
        g.advance_attack(1., &[]);
        assert_eq!(g.stones, 5);
        assert!(g.pursuit.is_none());
    }
    #[test]
    fn successful_escape_requires_sustained_distance_gain() {
        let mut g = Game {
            p: door(1) + Vec2::Y * 10.,
            ..Game::default()
        };
        g.pursuit = Some(Pursuit::new(g.p, &[]));
        g.velocity = Vec2::Y * 7.7;
        for _ in 0..200 {
            g.p += g.velocity * 0.05;
            g.pursuit_step(0.05, &[]);
        }
        assert!(g.pursuit.is_some());
        for _ in 0..100 {
            g.p += g.velocity * 0.05;
            g.pursuit_step(0.05, &[]);
        }
        assert!(g.pursuit.is_none() && g.health == 100.);
    }
    #[test]
    fn no_swept_vehicle_movement_means_no_impact() {
        let mut g = crossing(10.);
        g.contacts(g.p, 0.05, &[]);
        assert!(g.incident.is_none());
        let first = g.p - g.velocity * 0.05;
        g.h = 3.5;
        g.contacts(first, 0.05, &[]);
        assert!(g.incident.is_none());
    }
    #[test]
    fn guard_routes_around_a_physical_barrier_missing_from_the_map() {
        let player = pt(0., -3.);
        let mut chase = Pursuit::new(player, &[]);
        chase.guard = pt(0., 3.);
        chase.plan(&[], player, Vec2::ZERO);
        let block = traversal::Solid::new(Vec2::ZERO, 0., pt(2., 0.09), 0., 2.);
        let solids = [block];
        let ctx = ContactSpace {
            solids: &solids,
            ..space(&[])
        };
        let mut health = 100.;
        for _ in 0..500 {
            chase.step(0.02, player, Vec2::ZERO, ctx, &mut health);
            assert!(!ctx.obstructed(chase.guard));
            if chase.caught > 0. {
                break;
            }
        }
        assert!(chase.caught > 0., "{:?} {:?}", chase.guard, chase.way);
    }
    #[test]
    fn moving_student_can_be_hit_before_and_during_pursuit_at_different_frame_rates() {
        let scene = world();
        for fps in [20, 60, 144] {
            for weapon in [Weapon::Stick, Weapon::Stone] {
                let mut g = Game {
                    time: 12.,
                    weapon,
                    face: PI * 0.5,
                    yaw: 0.,
                    p: student(0, 12.).p
                        + Vec2::Y * if weapon == Weapon::Stick { 1.66 } else { 5.4 },
                    ..Game::default()
                };
                g.nearby_solids(&scene);
                let dt = 1. / fps as f32;
                for attempt in 0..2 {
                    let before = g.time;
                    let mut first_hit = None;
                    let mut peak = 0f32;
                    let mut last = g.crowd.walker(0, g.time).p;
                    g.start_attack();
                    for _ in 0..fps {
                        g.time += dt;
                        g.advance_attack(dt, &scene.walls);
                        g.attack_cooldown = (g.attack_cooldown - dt).max(0.);
                        g.pursuit_step(dt, &scene.walls);
                        if let Some(at) = g.crowd.people[0]
                            .and_then(|r| r.hit_at)
                            .filter(|&at| at > before)
                        {
                            assert_eq!(at, *first_hit.get_or_insert(at));
                        }
                        let who = g.crowd.walker(0, g.time);
                        assert!(last.distance(who.p) < dt * 4.5 + 0.001);
                        peak = peak.max(who.reaction);
                        last = who.p;
                    }
                    assert!(
                        first_hit.is_some() && peak > 0.67,
                        "{fps} {weapon:?} attempt {attempt} {}",
                        g.toast
                    );
                    assert!(g.pursuit.is_some() && g.incident.is_none());
                    assert_eq!(
                        g.crowd
                            .people
                            .iter()
                            .flatten()
                            .filter(|a| a.hit_at.is_some())
                            .count(),
                        1
                    );
                    assert!(g.crowd.walker(0, g.time + 0.75).reaction < 0.001);
                    assert_eq!(g.crowd.walker(1, g.time).p, student(1, g.time).p);
                }
                assert_eq!(g.stones, if weapon == Weapon::Stick { 6 } else { 4 });
            }
        }
    }

    #[test]
    fn students_behind_barriers_are_not_hit_and_knockback_stops_at_walls() {
        let time = 12.;
        let p = student(0, time).p;
        let wall = |z| Block {
            p: p + Vec2::Y * z,
            r: pt(3., 0.05),
        };
        for weapon in [Weapon::Stick, Weapon::Stone] {
            let mut g = Game {
                time,
                weapon,
                p: p + Vec2::Y * 1.43,
                ..Game::default()
            };
            g.start_attack();
            g.advance_attack(0.7, &[wall(0.75)]);
            assert!(g.pursuit.is_none() && g.crowd.people.iter().all(Option::is_none));
            let barrier = Scene {
                walls: vec![wall(-0.61)],
                ..Default::default()
            };
            g.crowd
                .alarm(Some(0), time, g.p, p, weapon, space(&barrier.walls));
            for tick in 0..36 {
                g.time = time + tick as f32 / 60.;
                g.step_people(1. / 60., &barrier);
                let who = g.crowd.walker(0, g.time);
                assert!(clear(&[wall(-0.61)], who.p, 0.28));
            }
        }
    }

    #[test]
    fn stone_tracks_crossing_student_until_release_and_misses_if_blocked_in_flight() {
        let mut g = Game {
            time: 3.2,
            weapon: Weapon::Stone,
            p: student(69, 3.2).p + Vec2::Y * 4.,
            ..Game::default()
        };
        g.start_attack();
        g.time += 0.30;
        g.advance_attack(0.30, &[]);
        let stone = g.thrown.unwrap();
        assert!(matches!(stone.target, Some(Target::Student(69))));
        assert!(stone.position().distance(stone.from) < 0.2);
        assert!(stone.to.x > student(69, g.time).p.x);
        let wall = Block {
            p: g.p - Vec2::Y * 2.,
            r: pt(3., 0.05),
        };
        g.time += 0.2;
        g.advance_attack(0.2, &[wall]);
        assert!(g.thrown.is_none() && g.pursuit.is_none());
        assert!(g.crowd.people[69].is_none());
        assert_eq!(g.toast, "石子未命中");
    }

    #[test]
    fn nearby_students_keep_fleeing_after_the_hit() {
        let scene = world();
        let time = 12.;
        let target = student(0, time).p;
        let mut g = Game {
            time,
            p: target + Vec2::Y * 1.66,
            face: PI * 0.5,
            ..Game::default()
        };
        g.nearby_solids(&scene);
        g.crowd.alarm(
            Some(0),
            time,
            g.p,
            target,
            Weapon::Stick,
            space(&scene.walls),
        );
        let alerted = g
            .crowd
            .people
            .iter()
            .flatten()
            .filter(|a| a.hit_at.is_none())
            .count();
        assert!(alerted >= 1, "no nearby witness reacted");
        for _ in 0..90 {
            g.time += 1. / 60.;
            g.step_people(1. / 60., &scene);
        }
        let witness = g
            .crowd
            .people
            .iter()
            .enumerate()
            .find_map(|(i, a)| a.filter(|a| a.hit_at.is_none()).map(|_| i))
            .expect("witness disappeared");
        let who = g.crowd.walker(witness, g.time);
        let ordinary = student(witness, g.time);
        assert!(who.p.distance(ordinary.p) > 0.25 || who.phase > ordinary.phase + 0.4);
        assert!(g.crowd.people[witness].is_some());
    }

    #[test]
    fn moving_runner_and_local_student_use_the_same_contacts_as_their_models() {
        let scene = world();
        for i in [64, 93] {
            let time = 7.;
            let who = student(i, time + SWING_TIME * Weapon::Stick.impact());
            let mut g = Game {
                time,
                p: who.p + dir(who.face) * 1.36,
                yaw: who.face + PI,
                ..Game::default()
            };
            g.h = floor(g.p);
            g.nearby_solids(&scene);
            g.start_attack();
            for _ in 0..18 {
                g.time += 1. / 60.;
                g.advance_attack(1. / 60., &scene.walls);
            }
            assert!(g.crowd.people[i].is_some(), "{i} {}", g.toast);
            assert!(g.pursuit.is_some());
        }
    }
}
