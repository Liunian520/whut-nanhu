//! Once someone sees an incident their position is simulated, including after
//! they reach safety. Only uninvolved students follow the timetable in student().
use super::*;
use std::collections::HashMap;
use traversal::{Solid, ease};

const RADIUS: f32 = 0.34;
const NOTICE: f32 = 13.;
const TILE: f32 = 16.;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Startled,
    Fleeing,
    Watching,
    Leaving,
}

#[derive(Clone, Copy)]
pub(super) struct Alert {
    who: Student,
    previous: Vec2,
    now: f32,
    velocity: Vec2,
    heading: Vec2,
    next_turn: f32,
    site: Vec2,
    danger: Vec2,
    mode: Mode,
    since: f32,
    side: f32,
    urgency: f32,
    pub(super) hit_at: Option<f32>,
    force: f32,
    carry: f32,
    dodge_at: f32,
    dodge_dir: Vec2,
    shield: f32,
    glance: f32,
    stride: f32,
    sprint: f32,
    trapped: f32,
    health: f32,
    hostile: bool,
    counter: f32,
    attack_cooldown: f32,
    dead: bool,
}

// A fleeing group can go well beyond the player's 16 m collision neighbourhood.
// Cache just the occupied tiles, with a margin for sight lines and steering.
struct Patch {
    walls: Vec<Block>,
    solids: Vec<Solid>,
}
impl Patch {
    fn build(scene: &Scene, key: (i32, i32)) -> Self {
        let center = (pt(key.0 as f32, key.1 as f32) + Vec2::splat(0.5)) * TILE;
        let margin = TILE * 0.5 + NOTICE + 2.;
        Self {
            walls: scene
                .walls
                .iter()
                .copied()
                .filter(|b| ((b.p - center).abs() - b.r).max_element() < margin)
                .collect(),
            solids: scene
                .solids
                .iter()
                .flatten()
                .copied()
                .filter(|b| (b.p - center).abs().max_element() < margin + b.radius.x + b.radius.y)
                .collect(),
        }
    }
}

struct Surroundings<'a> {
    terrain: &'a Patch,
    dynamic: &'a [Solid],
    people: &'a [Vec2],
    player: Vec2,
    guard: Option<Vec2>,
}

impl Surroundings<'_> {
    fn sees_player(&self, from: Vec2) -> bool {
        let space = ContactSpace {
            walls: &self.terrain.walls,
            solids: &self.terrain.solids,
            feet: floor(from),
        };
        space.reachable(from, self.player)
            && !self
                .dynamic
                .iter()
                .any(|b| b.between(from, self.player, space.feet))
    }
    fn clear_step(&self, p: Vec2, q: Vec2) -> bool {
        if !clear(&self.terrain.walls, q, RADIUS) {
            return false;
        }
        let ground = floor(q);
        if (ground - floor(p)).abs() > 0.23 || (lake::depth(q) > 0.16 && lake::deck(q) <= 0.) {
            return false;
        }
        !self.terrain.solids.iter().chain(self.dynamic).any(|s| {
            s.overlaps(q, RADIUS, ground + 0.23, ground + 1.79)
                && !s.overlaps(p, RADIUS, floor(p) + 0.23, floor(p) + 1.79)
        })
    }
    fn neighbours(&self, i: usize) -> impl Iterator<Item = Vec2> + '_ {
        self.people
            .iter()
            .enumerate()
            .filter(move |&(j, _)| j != i)
            .map(|(_, &p)| p)
            .chain(self.guard)
            .chain([self.player])
    }
    fn move_by(&self, i: usize, mut p: Vec2, delta: Vec2) -> Vec2 {
        let n = (delta.length() / 0.10).ceil().max(1.) as usize;
        let step = delta / n as f32;
        for _ in 0..n {
            let q = p + step;
            if !self.clear_step(p, q)
                || self.neighbours(i).any(|other| {
                    q.distance_squared(other) < 0.55f32.powi(2).min(p.distance_squared(other))
                })
            {
                break;
            }
            p = q;
        }
        p
    }
    // Prefer a clear run over following the direct escape vector into a fence.
    fn direction(&self, i: usize, who: &Alert, preferred: Vec2) -> Vec2 {
        let p = who.who.p;
        let mut bias = Vec2::ZERO;
        for other in self.neighbours(i) {
            let away = p - other;
            let d = away.length();
            if d < 1.65 {
                bias += away.normalize_or_zero() * (1.65 - d);
            }
        }
        let desired = (preferred + bias * 0.82).normalize_or_zero();
        let mut best = Vec2::ZERO;
        let mut score = f32::NEG_INFINITY;
        for offset in [
            0., 0.49, -0.49, 1., -1., 1.51, -1.51, 2.05, -2.05, 2.62, -2.62, PI,
        ] {
            let d = Vec2::from_angle(offset * who.side).rotate(desired);
            let mut q = p;
            let mut room = 0.;
            for _ in 0..9 {
                if !self.clear_step(q, q + d * 0.25) {
                    break;
                }
                q += d * 0.25;
                room += 0.25;
            }
            if room < 0.49 {
                continue;
            }
            let blocked = self.neighbours(i).any(|other| {
                let v = other - p;
                let along = v.dot(d);
                along > 0. && along < 1.38 && v.dot(d.perp()).abs() < 0.60
            });
            let value = d.dot(desired) + 0.39 * d.dot(who.heading) + room * 0.86
                - if blocked { 2.35 } else { 0. };
            if value > score {
                best = d;
                score = value;
            }
            if offset == 0. && room > 2. && !blocked && d.dot(who.heading) >= 0.88 {
                break;
            }
        }
        best
    }
}

pub struct Crowd {
    pub(super) people: Vec<Option<Alert>>,
    patches: HashMap<(i32, i32), Patch>,
}
impl Default for Crowd {
    fn default() -> Self {
        Self {
            people: vec![None; COUNT],
            patches: HashMap::new(),
        }
    }
}
impl Crowd {
    pub(super) fn walker(&self, i: usize, time: f32) -> Student {
        let Some(a) = self.people[i] else {
            return student(i, time);
        };
        let mut who = a.who;
        // Contacts use the exact previous sample. Throw prediction never advances AI.
        if time < a.now - 0.0001 {
            who.p = a.previous;
        } else {
            who.p += a.velocity * (time - a.now).clamp(0., 0.4);
        }
        if let Some(at) = a.hit_at {
            let elapsed = (time - at).max(0.);
            who.reaction = (a.carry + (a.force - a.carry) * ease(elapsed / 0.115))
                * ease((0.61 - elapsed) / 0.43);
            who.away = a.who.away;
        }
        who
    }
    pub(super) fn motion(&self, i: usize) -> (f32, Ride) {
        let Some(a) = self.people[i] else {
            return (0.72, Ride::Walk);
        };
        if a.now <= a.since && a.mode == Mode::Startled {
            return (0.72, Ride::Walk);
        }
        let pose = traversal::Pose::stagger(a.who.reaction, a.who.face, a.who.away);
        let side = a.dodge_dir.dot(dir(a.who.face).perp()) * a.dodge_weight();
        let pose = pose.alarmed(a.sprint, a.shield, side, a.glance, a.counter);
        (a.stride, Ride::Action(pose))
    }
    pub(super) fn alarm(
        &mut self,
        hit: Option<usize>,
        time: f32,
        origin: Vec2,
        site: Vec2,
        weapon: Weapon,
        space: ContactSpace,
    ) {
        let sight = ContactSpace {
            feet: floor(site),
            ..space
        };
        let attack = (site - origin).normalize_or_zero();
        for i in 0..COUNT {
            if self.dead(i) {
                continue;
            }
            let direct = hit == Some(i);
            let who = self.walker(i, time);
            let distance = who.p.distance(site);
            if !direct && (distance > NOTICE || !sight.reachable(site, who.p)) {
                continue;
            }
            let spread = ((i * 37 + 7) % 19) as f32 / 18.;
            let lateral = (who.p - site).dot(attack.perp());
            let side = if lateral.abs() > 0.23 {
                lateral.signum()
            } else if i.is_multiple_of(2) {
                1.
            } else {
                -1.
            };
            let delay = if direct {
                0.
            } else {
                0.09 + 0.026 * distance + 0.16 * spread
            };
            let a = self.people[i].get_or_insert(Alert {
                who,
                previous: who.p,
                now: time,
                velocity: Vec2::ZERO,
                heading: Vec2::ZERO,
                next_turn: time,
                site,
                danger: origin,
                mode: Mode::Startled,
                since: time + delay,
                side,
                urgency: 0.,
                hit_at: None,
                force: 0.,
                carry: 0.,
                dodge_at: time + delay + 0.12,
                dodge_dir: attack.perp() * side,
                shield: 0.,
                glance: 0.,
                stride: 0.72,
                sprint: 0.,
                trapped: 0.,
                health: 100.,
                hostile: false,
                counter: 0.,
                attack_cooldown: 0.,
                dead: false,
            });
            a.urgency = a.urgency.max(if direct {
                1.
            } else {
                0.80 - 0.46 * distance / NOTICE
            });
            a.site = site;
            a.danger = origin;
            a.next_turn = time;
            if direct {
                a.who.away = attack;
                a.hit_at = Some(time);
                a.carry = who.reaction;
                a.force = if weapon == Weapon::Stick { 1. } else { 0.72 };
                a.mode = Mode::Startled;
                a.since = time;
                a.dodge_at = time + 0.22;
                a.dodge_dir = attack.perp() * side;
                a.velocity = Vec2::ZERO;
                a.trapped = 0.;
                a.counter = 0.;
                a.attack_cooldown = 0.48;
            } else if a.mode != Mode::Startled {
                // A second incident renews the danger, never freezes a running witness.
                a.mode = Mode::Fleeing;
                a.since = time;
            }
        }
    }
    pub(super) fn damage(&mut self, i: usize, amount: f32) -> f32 {
        let now = self.people[i].get_or_insert_with(|| {
            let who = student(i, 0.);
            Alert {
                who,
                previous: who.p,
                now: 0.,
                velocity: Vec2::ZERO,
                heading: Vec2::ZERO,
                next_turn: 0.,
                site: who.p,
                danger: who.p,
                mode: Mode::Startled,
                since: 0.,
                side: 1.,
                urgency: 1.,
                hit_at: None,
                force: 0.,
                carry: 0.,
                dodge_at: 0.,
                dodge_dir: Vec2::X,
                shield: 0.,
                glance: 0.,
                stride: 0.72,
                sprint: 0.,
                trapped: 0.,
                health: 100.,
                hostile: false,
                counter: 0.,
                attack_cooldown: 0.,
                dead: false,
            }
        });
        now.health = (now.health - amount).max(0.);
        now.dead = now.health <= 0.;
        // A badly injured student disengages and follows the escape behaviour.
        now.hostile = now.health > 30.;
        now.health
    }
    pub(super) fn health(&self, i: usize) -> Option<f32> {
        self.people[i].map(|a| a.health).filter(|h| *h < 99.9)
    }
    pub(super) fn dead(&self, i: usize) -> bool {
        self.people[i].is_some_and(|a| a.dead)
    }
}
impl Game {
    pub fn step_people(&mut self, dt: f32, scene: &Scene) {
        let retaliation = {
            let crowd = &mut self.crowd;
            if dt <= 0. || crowd.people.iter().all(Option::is_none) {
                return;
            }
            let (player, time, local) = (self.p, self.time, self.motion.solids.as_slice());
            let guard = self.pursuit.as_ref().map(|g| g.guard);
            let windup = (self.attack_timer > SWING_TIME * (1. - self.weapon.impact()))
                .then_some((self.attack_yaw, self.weapon));
            let mut positions: [Vec2; COUNT] = std::array::from_fn(|i| {
                crowd.people[i].map_or_else(|| student(i, time).p, |a| a.who.p)
            });
            let mut retaliation = Vec::new();
            for (i, slot) in crowd.people.iter_mut().enumerate() {
                let Some(a) = slot else {
                    continue;
                };
                if a.dead {
                    continue;
                }
                let p = a.who.p;
                a.previous = p;
                a.now = time;
                if time < a.since {
                    a.who = student(i, time);
                    positions[i] = a.who.p;
                    continue;
                }
                let cell = (p / TILE).floor();
                let key = (cell.x as i32, cell.y as i32);
                let terrain = crowd
                    .patches
                    .entry(key)
                    .or_insert_with(|| Patch::build(scene, key));
                let area = Surroundings {
                    terrain,
                    dynamic: if p.distance_squared(player) < 18. * 18. {
                        local
                    } else {
                        &[]
                    },
                    people: &positions,
                    player,
                    guard,
                };
                let before = a.counter;
                a.step(i, dt, &area, windup);
                // Only test contact once, at full extension. A sidestep or a
                // door closing during the wind-up can evade the counter.
                if before > COUNTER_RECOVERY && a.counter <= COUNTER_RECOVERY {
                    let delta = player - a.who.p;
                    if delta.length() <= 1.58
                        && delta.dot(dir(a.who.face)) >= delta.length() * 0.58
                        && area.sees_player(a.who.p)
                    {
                        retaliation.push(a.who.p);
                    }
                }
                positions[i] = a.who.p;
            }
            retaliation
        };
        for at in retaliation {
            if self.can_reach_attacker(at, &scene.walls) {
                self.take_hit(at, 8.);
                self.say("同学被激怒了，正在反击".into());
                if self.health <= 0. {
                    break;
                }
            }
        }
    }
}

const COUNTER_RECOVERY: f32 = 0.26;
pub(super) const COUNTER_TIME: f32 = 0.56;

impl Alert {
    fn dodge_weight(&self) -> f32 {
        let t = (self.now - self.dodge_at) / 0.46;
        ease(t / 0.38) * ease((1. - t) / 0.62)
    }
    fn step(&mut self, i: usize, dt: f32, area: &Surroundings, windup: Option<(f32, Weapon)>) {
        if self.dead {
            self.velocity = Vec2::ZERO;
            return;
        }
        let p = self.who.p;
        let to_player = area.player - p;
        let distance = to_player.length();
        let visible = distance < NOTICE && area.sees_player(p);
        if visible {
            self.danger = area.player;
        }
        let injured = self.hit_at.is_some();
        let mut push = Vec2::ZERO;
        if let Some(at) = self.hit_at {
            let elapsed = self.now - at;
            self.who.reaction = (self.carry + (self.force - self.carry) * ease(elapsed / 0.115))
                * ease((0.61 - elapsed) / 0.43);
            push = self.who.away
                * (0.53 * self.force)
                * (ease(elapsed / 0.24) - ease((elapsed - dt) / 0.24));
        }
        self.attack_cooldown = (self.attack_cooldown - dt).max(0.);
        self.counter = (self.counter - dt).max(0.);
        let recovering = self.hit_at.is_some_and(|at| self.now - at < 0.40);
        let engage = self.hostile && !recovering && visible;
        if self.hostile && !visible && !recovering {
            // Losing sight of the player must not freeze a student permanently.
            self.hostile = false;
        }
        if !engage
            && !recovering
            && visible
            && let Some((face, weapon)) = windup
            && self.now - self.dodge_at > 1.3
            && distance < weapon.range() + 1.1
            && -to_player.dot(dir(face)) > distance * 0.52
        {
            self.dodge_at = self.now;
            self.dodge_dir = dir(face).perp() * self.side;
            self.next_turn = self.now;
        }
        let age = self.now - self.since;
        let safe = 11. + 13. * self.urgency;
        match self.mode {
            Mode::Startled
                if age
                    > if injured {
                        0.33
                    } else {
                        0.20 + (1. - self.urgency) * 0.34
                    } =>
            {
                self.mode = Mode::Fleeing;
                self.since = self.now;
                self.next_turn = self.now;
            }
            Mode::Fleeing
                if age > 1.6
                    && ((p.distance(self.danger) > safe
                        && p.distance(self.site) > safe * 0.54)
                        || (self.trapped > 1. && !visible)) =>
            {
                self.mode = Mode::Watching;
                self.since = self.now;
            }
            Mode::Watching | Mode::Leaving
                if visible && distance < if injured { 12.5 } else { 9.5 } =>
            {
                self.mode = Mode::Fleeing;
                self.since = self.now;
                self.next_turn = self.now;
                self.dodge_at = self.now;
                self.dodge_dir = to_player.normalize_or_zero().perp() * self.side;
            }
            Mode::Watching if age > 4. + self.urgency * 5. && !visible => {
                self.mode = Mode::Leaving;
                self.since = self.now;
                self.next_turn = self.now;
            }
            _ => {}
        }
        let age = self.now - self.since;
        let dodge = self.dodge_weight();
        let away = (p - self.danger).normalize_or_zero();
        let retreat = (p - self.site).normalize_or_zero();
        let fleeing = self.mode == Mode::Fleeing;
        let startled = self.mode == Mode::Startled;
        let leaving = self.mode == Mode::Leaving;
        let speed = if fleeing {
            (3.2 + 1.55 * self.urgency) * ease(age / 0.44)
        } else if leaving {
            1.25 * ease(age / 0.8)
        } else {
            0.
        };
        if self.now >= self.next_turn && (speed > 0. || dodge > 0.) {
            let spread = 0.16 + 0.05 * (i % 5) as f32;
            let preferred = if leaving {
                // Leave along the safe side, without looping back to the incident.
                away.perp() * self.side
                    + away * ((safe + 7. - p.distance(self.danger)) * 0.18).clamp(-0.68, 0.8)
            } else {
                away + retreat * 0.52 + away.perp() * (self.side * spread)
            };
            self.heading = area.direction(i, self, preferred.normalize_or_zero());
            self.next_turn = self.now + 0.19;
        }
        let side_step = self.dodge_dir * (dodge * (2.2 + self.urgency));
        let desired = if self.counter > 0. {
            Vec2::ZERO
        } else if engage {
            if distance < 1.48
                && self.attack_cooldown <= 0.
                && to_player.dot(dir(self.who.face)) >= 0.84 * distance
            {
                self.counter = COUNTER_TIME;
                self.attack_cooldown = 1.18;
            }
            to_player.normalize_or_zero() * ((distance - 1.18) * 5.).clamp(0., 3.15)
        } else {
            (self.heading * speed + side_step).clamp_length_max(4.85)
        };
        self.velocity = self.velocity.lerp(desired, 1. - (-dt * 15.).exp());
        let next = area.move_by(i, p, push + self.velocity * dt);
        let moved = p.distance(next);
        if moved < dt * 0.25 && (fleeing || leaving) {
            self.next_turn = self.next_turn.min(self.now + 0.04);
            self.trapped += dt;
            self.velocity *= 0.35;
        } else {
            self.trapped = 0.;
        }
        self.who.p = next;
        let pace = (moved / dt).min(self.velocity.length());
        let facing = if self.counter > 0. || (startled && injured) {
            dir(self.who.face)
        } else if engage {
            to_player
        } else if to_player == Vec2::ZERO {
            dir(self.who.face)
        } else if pace > 0.35 && !startled {
            self.velocity
        } else {
            -away
        };
        let turn = facing.x.atan2(-facing.y) - self.who.face;
        let turn_rate = if startled {
            5.4
        } else if fleeing {
            8.4
        } else {
            3.4
        };
        let angle = turn.sin().atan2(turn.cos());
        self.who.face += angle.clamp(-dt * turn_rate, dt * turn_rate);
        self.who.phase += pace * dt * (3.8 - 1.1 * self.sprint);
        let blend = 1. - (-dt * 11.).exp();
        self.stride += ((pace / 1.86).min(1.) - self.stride) * blend;
        self.sprint += (ease((pace - 1.05) / 3.) - self.sprint) * blend;
        let protect = if engage {
            0.56
        } else if startled || self.trapped > 0.25 {
            1.
        } else if fleeing {
            0.92 * ease((1.1 - age) / 0.85)
        } else if leaving {
            0.14
        } else {
            0.44 + 0.11 * (age * 4.).sin()
        };
        self.shield += (protect.max(dodge) - self.shield) * blend;
        let glance = if engage {
            0.
        } else if fleeing || leaving {
            let phase = (age + 0.07 * (i % 4) as f32) % 2.35;
            self.side * ease((phase - 0.72) / 0.24) * ease((1.56 - phase) / 0.38)
        } else {
            0.28 * (age * 2.6).sin()
        };
        self.glance += (glance - self.glance) * blend;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn struck() -> Game {
        let target = student(0, 12.).p;
        let mut game = Game {
            p: target + Vec2::Y * 1.2,
            time: 12.,
            ..Default::default()
        };
        game.resolve_hit(Target::Student(0), game.p, 0., Weapon::Stick, &[]);
        game
    }

    #[test]
    fn counter_has_windup_can_miss_and_uses_a_bounded_walk_cycle() {
        for fps in [20, 60, 144] {
            for dodge in [true, false] {
                let mut game = struck();
                let scene = Scene::default();
                let dt = 1. / fps as f32;
                let mut started = None;
                for _ in 0..(fps * 2) {
                    game.time += dt;
                    game.step_people(dt, &scene);
                    let a = game.crowd.people[0].unwrap();
                    assert!((0.0..=1.).contains(&a.stride));
                    if a.counter > 0. && started.is_none() {
                        assert_eq!(game.health, 100.);
                        assert!(game.time >= 12.4);
                        started = Some(game.time);
                        if dodge {
                            game.p.x += 2.;
                        }
                    }
                    if started.is_some_and(|t| game.time - t > 0.38) {
                        break;
                    }
                }
                assert!(started.is_some(), "fps={fps}");
                assert_eq!(game.health, if dodge { 100. } else { 92. });
            }
        }
    }

    #[test]
    fn low_health_switches_from_retaliation_to_escape() {
        let mut game = struck();
        let scene = Scene::default();
        let at = game.crowd.people[0].unwrap().who.p;
        for _ in 0..2 {
            game.resolve_hit(Target::Student(0), game.p, 0., Weapon::Stick, &[]);
        }
        for _ in 0..120 {
            game.time += 1. / 60.;
            game.step_people(1. / 60., &scene);
        }
        let a = game.crowd.people[0].unwrap();
        assert_eq!(a.health, 28.);
        assert!(!a.hostile && a.mode == Mode::Fleeing);
        assert!(a.who.p.distance(at) > 2.);
        assert_eq!(game.health, 100.);
    }
}
