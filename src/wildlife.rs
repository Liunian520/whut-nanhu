//! Small animals share the campus clock and are animated in metres.
//! Their home ranges are scenery, not a record of real animal sightings.
use super::*;
use light::Seed;

const CATS: [Vec2; 10] = [
    Vec2::new(-50.3, -100.),
    Vec2::new(-51.45, -101.),
    Vec2::new(-10.4, -111.),
    Vec2::new(35., -145.),
    Vec2::new(-390., 77.),
    Vec2::new(-460., 208.),
    Vec2::new(321., 146.),
    Vec2::new(-41., 70.),
    Vec2::new(51., 143.),
    Vec2::new(127., 360.),
];
const FLOCKS: [Vec2; 7] = [
    Vec2::new(5.6, 66.),
    Vec2::new(-14.5, -116.),
    Vec2::new(11.6, -163.),
    Vec2::new(-47., 206.),
    Vec2::new(40., -101.),
    Vec2::new(15., -238.),
    Vec2::new(-387., 73.),
];
const BIRDS: usize = 5;
const NAMES: [&str; 3] = [
    "博学广场  /  草坪上的猫",
    "龙韵湖  /  绿头鸭",
    "厚德广场  /  树麻雀",
];

#[derive(Default)]
pub struct Wildlife {
    pub watching: bool,
    spot: usize,
    pub(crate) next_spot: usize,
    orbit: f32,
    tilt: f32,
    lens: f32,
    flights: [Flight; FLOCKS.len()],
    offset: [Vec2; CATS.len()],
    flock_shift: [Vec2; GROUPS.len()],
    paddle: [Vec2; GROUPS.len()],
    damaged: Vec<AnimalState>,
}
#[derive(Clone, Copy)]
struct AnimalState {
    index: usize,
    health: f32,
    hostile: bool,
    cooldown: f32,
    offset: Vec2,
}
pub(crate) const ANIMAL_COUNT: usize = CATS.len() + GROUPS.len() * 3 + FLOCKS.len() * BIRDS;
fn ease(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn yaw(d: Vec2) -> f32 {
    d.x.atan2(-d.y)
}

#[derive(Clone, Copy)]
struct Cat {
    p: Vec2,
    facing: f32,
    stride: f32,
    walk: f32,
    sit: f32,
}
fn cat(i: usize, t: f32) -> Cat {
    let time = t * (0.92 + 0.04 * (i % 5) as f32) + i as f32 * 7.1;
    // Ease to a stop before settling onto the haunches.
    let phase = time.rem_euclid(17.);
    let u = ((phase - 5.) / 11.).clamp(0., 1.);
    let angle = 2.12 + TAU * ease(u) + i as f32 * 1.62;
    let r = pt(0.74, 0.59);
    Cat {
        p: CATS[i] + r * pt(angle.sin(), -angle.cos()),
        facing: yaw(r * pt(angle.cos(), angle.sin())),
        stride: ease(u) * TAU * 12.,
        walk: ease((phase - 5.) * 1.45) * ease((16. - phase) * 1.45),
        sit: ease((5. - phase) * 1.5).max(ease((phase - 16.) * 1.5)),
    }
}

#[derive(Clone, Copy)]
struct Duck {
    p: Vec2,
    d: Vec2,
    male: bool,
    phase: f32,
}
const GROUPS: [(f32, usize); 5] = [(1., 2), (-1., 0), (1., 0), (-1., 2), (1., 5)];
fn swimmer(group: usize, i: usize, t: f32) -> Duck {
    let (side, j) = GROUPS[group];
    let (p, r) = campus::pond(side, j);
    let phase = t * 0.205 + group as f32 * 2.4;
    let a = phase - i as f32 * 0.98;
    let span = if i == 2 {
        pt(3.45, 1.2)
    } else {
        pt(1.92, 1.01)
    };
    let offset = if i == 2 { 5.8 } else { 2.65 };
    Duck {
        p: p + pt(0., r.y - offset) + span * pt(a.sin(), a.cos()),
        d: (span * pt(a.cos(), -a.sin())).normalize(),
        male: i != 1,
        phase: t + i as f32 * 3.63 + group as f32,
    }
}
impl Wildlife {
    fn animal_offset(&self, index: usize) -> Vec2 {
        self.damaged
            .iter()
            .find(|a| a.index == index)
            .map_or(Vec2::ZERO, |a| a.offset)
    }
    pub(crate) fn animal_position(&self, index: usize, t: f32) -> Option<(Vec2, f32)> {
        if self.animal_health(index) == Some(0.) {
            return None;
        }
        if index < CATS.len() {
            return Some((self.cat_pose(index, t).p, 0.27));
        }
        let index = index - CATS.len();
        let ducks = GROUPS.len() * 3;
        if index < ducks {
            let group = index / 3;
            let bird = self.duck(group, index % 3, t);
            return Some((bird.p, 0.15));
        }
        let index = index - ducks;
        if index < FLOCKS.len() * BIRDS {
            let group = index / BIRDS;
            let bird = sparrow(group, index % BIRDS, t, self.flights[group]);
            return Some((
                bird.p + self.animal_offset(CATS.len() + ducks + index),
                bird.h + 0.08,
            ));
        }
        None
    }
    pub(crate) fn animal_health(&self, index: usize) -> Option<f32> {
        self.damaged
            .iter()
            .find(|a| a.index == index)
            .map(|a| a.health)
            .filter(|h| *h < 99.9)
    }
    pub(crate) fn damage_animal(&mut self, index: usize, amount: f32) -> f32 {
        let state = if let Some(state) = self.damaged.iter_mut().find(|a| a.index == index) {
            state
        } else {
            self.damaged.push(AnimalState {
                index,
                health: 100.,
                hostile: false,
                cooldown: 0.,
                offset: Vec2::ZERO,
            });
            self.damaged.last_mut().unwrap()
        };
        state.health = (state.health - amount).max(0.);
        state.hostile = state.health > 0.;
        state.cooldown = 0.55;
        state.health
    }
    pub(crate) fn animal_retaliation(
        &mut self,
        dt: f32,
        player: Vec2,
        t: f32,
        walls: &[Block],
    ) -> Option<(Vec2, f32)> {
        for i in 0..self.damaged.len() {
            let (index, health, hostile, cooldown) = {
                let state = &mut self.damaged[i];
                state.cooldown = (state.cooldown - dt).max(0.);
                (state.index, state.health, state.hostile, state.cooldown)
            };
            if !hostile || health <= 0. || cooldown > 0. {
                continue;
            }
            let Some((p, height)) = self.animal_position(index, t) else {
                continue;
            };
            if height < 1.75 && p.distance(player) <= 1.72 && clear_segment(walls, p, player, 0.08)
            {
                self.damaged[i].cooldown = 1.18;
                return Some((p, 7.));
            }
        }
        None
    }
    fn duck(&self, group: usize, i: usize, t: f32) -> Duck {
        let mut bird = swimmer(group, i, t);
        bird.p += self.flock_shift[group];
        bird.p += self.animal_offset(CATS.len() + group * 3 + i);
        bird.d = (bird.d + self.paddle[group] * 2.)
            .try_normalize()
            .unwrap_or(bird.d);
        bird
    }
    pub fn water_view(&self, p: Vec2, t: f32) -> Option<[Vec4; 3]> {
        let mut best = 91. * 91.;
        let mut group = None;
        for j in 0..GROUPS.len() {
            let dist = self.duck(j, 0, t).p.distance_squared(p);
            if dist < best {
                best = dist;
                group = Some(j);
            }
        }
        group.map(|j| {
            std::array::from_fn(|i| {
                let duck = self.duck(j, i, t);
                vec4(duck.p.x, duck.p.y, duck.d.x, duck.d.y)
            })
        })
    }
}
#[derive(Default, Copy, Clone)]
struct Flight {
    age: f32,
    landing: f32,
}
impl Flight {
    fn step(&mut self, dt: f32, near: bool) {
        if self.landing == 0. {
            if !near {
                return;
            }
            self.landing = 4.8;
        }
        self.age += dt;
        // Extend the circuit by precisely one period so that birds never teleport.
        if near && self.age > self.landing - 1.45 && self.age <= self.landing - 0.7 {
            self.landing += 4.8;
        }
        if self.age >= self.landing + 0.063 * (BIRDS - 1) as f32 {
            *self = Self::default();
        }
    }
}
struct Sparrow {
    p: Vec2,
    h: f32,
    angle: f32,
    air: f32,
    peck: f32,
    phase: f32,
}
fn sparrow(group: usize, i: usize, t: f32, flight: Flight) -> Sparrow {
    let seed = (i + group * BIRDS) as f32;
    let time = t + seed * 2.37;
    let base = FLOCKS[group]
        + [
            Vec2::ZERO,
            pt(-0.39, -0.33),
            pt(0.41, -0.23),
            pt(-0.83, 0.23),
            pt(0.8, -0.55),
        ][i];
    let u = time.rem_euclid(4.4);
    let hop = |s: f32| ease(s * 4.8);
    let angle = 2.12 + seed * 2.54;
    let travel = hop(u) - hop(u - 2.2);
    let mut p = base + dir(angle) * (if i == 0 { 0.062 } else { 0.137 } * travel);
    let mut h = 0.017 + 0.045 * (travel * PI).sin();
    let mut facing =
        angle + PI * (ease((u - 1.6) * 3.) - ease((u - 3.88) * 3.)) + 0.4 * (time * 3.7).sin();
    let mut air = 0.;
    if flight.landing > 0. {
        // Each bird takes off a fraction later and circles until the area clears.
        let f = (flight.age - i as f32 * 0.063).clamp(0., flight.landing);
        let a = f * TAU / 4.8;
        let radius = 3.36 + 0.36 * i as f32;
        let axis = dir(-0.51 + i as f32 * 0.255);
        let turn = if i.is_multiple_of(2) { 1. } else { -1. };
        p += radius * (axis * a.sin() + axis.perp() * (1. - a.cos()) * turn);
        air = ease(f * 5.) * ease((flight.landing - f) * 4.);
        h += (2.36 + i as f32 * 0.24) * ease(f / 1.05) * ease((flight.landing - f) / 1.05)
            + 0.18 * air * (a * 3.).sin();
        let heading = yaw(axis * a.cos() + axis.perp() * a.sin() * turn);
        facing += air * ((heading - facing + PI).rem_euclid(TAU) - PI);
    }
    Sparrow {
        p,
        h,
        angle: facing,
        air,
        peck: (time * 5.).sin().max(0.).powi(5) * (1. - air),
        phase: time,
    }
}
impl Wildlife {
    pub fn step(
        &mut self,
        dt: f32,
        t: f32,
        p: Vec2,
        speed: f32,
        walls: &[Block],
    ) -> Option<(Vec2, f32)> {
        // A family paddles away together, preserving the spacing of its route.
        // Inward bias keeps the whole group on the wet side of the bank.
        for (j, &(side, index)) in GROUPS.iter().enumerate() {
            let (center, r) = campus::pond(side, index);
            let offset = self.flock_shift[j];
            let home = center + pt(0., r.y - 3.45);
            let delta = home + offset - p;
            let range = 5.6 + (speed * 0.48).min(8.);
            let near =
                delta.length() < range && !self.watching && (speed > 0.65 || lake::depth(p) > 0.);
            let dest = if near {
                let side = if delta.x < 0. { -1. } else { 1. };
                let dist = (range - delta.length()).min(4.);
                (offset + pt(side * 0.75, -0.68) * dist).clamp_length_max(6.)
            } else {
                Vec2::ZERO
            };
            let next = offset.move_towards(dest, dt * if near { 3.6 } else { 0.61 });
            self.paddle[j] =
                self.paddle[j].lerp((next - offset) / dt.max(0.001), 1. - (-dt * 6.).exp());
            self.flock_shift[j] = next;
        }
        for (i, home) in FLOCKS.iter().enumerate() {
            let near = home.distance(p) < 2.4 + (speed * 0.25).min(5.);
            self.flights[i].step(dt, near);
        }
        for (i, offset) in self.offset.iter_mut().enumerate() {
            if CATS[i].distance_squared(p) > 100. && *offset == Vec2::ZERO {
                continue;
            }
            let base = cat(i, t).p;
            let delta = base + *offset - p;
            let alert = 1.05 + (speed * 0.30).min(4.);
            let moving = delta.length() < alert + 0.10;
            let dest = if moving {
                (*offset
                    + delta.try_normalize().unwrap_or(Vec2::X) * (alert - delta.length()).max(0.))
                .clamp_length_max(1.65)
            } else {
                Vec2::ZERO
            };
            let next = offset.move_towards(dest, dt * if moving { 3.2 } else { 0.49 });
            if next == Vec2::ZERO || clear(walls, base + next, 0.24) {
                *offset = next;
            } else {
                *offset = Vec2::ZERO;
            }
        }
        for i in 0..self.damaged.len() {
            let (index, hostile, health, current_offset) = {
                let state = &self.damaged[i];
                (state.index, state.hostile, state.health, state.offset)
            };
            if !hostile || health <= 0. {
                continue;
            }
            let Some((animal, _)) = self.animal_position(index, t) else {
                continue;
            };
            let delta = p - animal;
            if delta.length() < 12. {
                let next =
                    current_offset + delta.normalize_or_zero() * (dt * 2.6).min(delta.length());
                let target = next.clamp_length_max(6.);
                if clear_segment(walls, animal, animal + target - current_offset, 0.18) {
                    self.damaged[i].offset = target;
                }
            }
        }
        self.animal_retaliation(dt, p, t, walls)
    }
    fn cat_pose(&self, i: usize, t: f32) -> Cat {
        let mut pose = cat(i, t);
        let d = self.offset[i] + self.animal_offset(i);
        if d.length_squared() > 0.0001 {
            pose.p += d;
            let blend = ease(d.length() * 4.);
            pose.sit *= 1. - blend;
            pose.walk = pose.walk.max(blend);
            pose.facing += blend * ((yaw(d) - pose.facing + PI).rem_euclid(TAU) - PI);
            pose.stride += d.length() * 18.;
        }
        pose
    }
    fn focus(&self, t: f32) -> (Vec3, f32, f32, f32) {
        match self.spot {
            0 => {
                let p = self.cat_pose(0, t).p;
                (
                    xyz(p, traversal::surface_height(p, 99.) + 0.228),
                    1.59,
                    0.156,
                    0.506,
                )
            }
            1 => (xyz(self.duck(0, 0, t).p, 0.13), 1.96, 0.19, 0.46),
            _ => (xyz(FLOCKS[0], 0.071), 1.14, 0.198, 0.424),
        }
    }
    pub fn camera(&self, t: f32) -> Camera3D {
        let (target, dist, elev, fovy) = self.focus(t);
        let angle = elev + self.tilt;
        Camera3D {
            position: target + xyz(-dir(self.orbit) * angle.cos(), angle.sin()) * dist,
            target,
            up: Vec3::Y,
            fovy: fovy * self.lens,
            z_near: 0.065,
            z_far: 1080.,
            ..Default::default()
        }
    }
    pub fn aim(&mut self, turn: f32, tilt: f32, zoom: f32) {
        self.orbit = (self.orbit + turn).clamp(-1.3, 1.3);
        self.tilt = (self.tilt + tilt).clamp(-0.15, 0.87);
        self.lens = (self.lens + zoom).clamp(0.54, 2.);
    }
    fn subject_present(&self) -> bool {
        let i = match self.spot {
            0 => 0,
            1 => CATS.len(),
            _ => CATS.len() + GROUPS.len() * 3,
        };
        self.animal_health(i) != Some(0.)
    }
    pub fn overlay(&self, font: &Font, j: &journal::Journal) {
        let w = screen_width();
        let h = screen_height();
        let focus = j.focus;
        let present = self.subject_present();
        let ink = Color::new(0.032, 0.063, 0.091, 0.85);
        let tint = if focus >= 1. && present {
            c(0x70ebc3)
        } else {
            WHITE
        };
        let span = w.min(h) * 0.28;
        for x in [-1., 1.] {
            for y in [-1., 1.] {
                let a = pt(w / 2. + span * x, h / 2. + span * 0.75 * y);
                draw_line(a.x, a.y, a.x - 24. * x, a.y, 2., tint);
                draw_line(a.x, a.y, a.x, a.y - 24. * y, 2., tint);
            }
        }
        let hint = if !present {
            "此处暂时没有动物   /   K 换一处"
        } else if j.flash > 0. {
            "已收进相册   /   F2 查看"
        } else if focus < 1. {
            "保持镜头平稳，正在对焦"
        } else if j.photos[self.spot].is_some() {
            "G 重新拍摄   /   F2 相册"
        } else {
            "G 拍照   /   F2 校园手册"
        };
        panel(w / 2. - 142., 28., 284., 44., ink);
        label(font, hint, w / 2., 55., 17, tint, true);
        draw_rectangle(w / 2. - 142., 70., 284. * focus, 2., tint);
        if j.flash > 0.82 {
            draw_rectangle(0., 0., w, h, Color::new(1., 1., 1., (j.flash - 0.82) * 2.));
        }
        let (x, y) = (screen_width() / 2., screen_height() - 62.);
        let w = x.min(310.);
        panel(x - w, y, 2. * w, 42., Color::new(0.032, 0.063, 0.091, 0.79));
        draw_rectangle(x - w + 15., y + 12., 3., 18., c(0xf5bc5b));
        label(
            font,
            NAMES[self.spot],
            x - w + 30.,
            y + 27.,
            17,
            WHITE,
            false,
        );
        if w > 232. {
            label(
                font,
                "K  下一处     滚轮  变焦     WASD  离开",
                x + w - 259.,
                y + 26.,
                14,
                c(0xffdda2),
                false,
            );
        }
    }
}
impl Game {
    pub fn watch_next(&mut self) {
        if !self.can_travel() {
            return;
        }
        if self.trial {
            self.say("计时中无法切换观赏点".into());
            return;
        }
        self.clear_activity();
        self.journal.focus = 0.;
        self.journal.flash = 0.;
        self.journal.selected = journal::Topic::Photos;
        self.reset_motion();
        let wildlife = &mut self.wildlife;
        wildlife.spot = wildlife.next_spot;
        wildlife.next_spot = (wildlife.spot + 1) % NAMES.len();
        wildlife.watching = true;
        wildlife.orbit = 0.;
        wildlife.tilt = 0.;
        wildlife.lens = 1.;
        wildlife.flights[0] = Flight::default();
        wildlife.offset[0] = Vec2::ZERO;
        self.p = match wildlife.spot {
            0 => CATS[0] + pt(0., 3.4),
            1 => {
                let (p, r) = campus::pond(1., 2);
                p + pt(0., r.y + 3.)
            }
            _ => FLOCKS[0] + pt(0., 4.),
        };
        self.velocity = Vec2::ZERO;
        self.bird = false;
        self.bike = false;
        self.driving = false;
        self.scooter = false;
        self.suspension = Default::default();
        self.h = traversal::surface_height(self.p, 99.);
        self.vy = 0.;
        self.face = 0.;
        self.yaw = 0.;
        self.pitch = 0.245;
        self.zoom = 3.5;
        self.path.clear();
        self.ttl = 0.;
    }
    pub fn shutter(&mut self) {
        if self.journal.focus >= 1.
            && self.wildlife.subject_present()
            && self.can_travel()
            && !self.trial
        {
            self.journal.pending_photo = Some(self.wildlife.spot);
            self.journal.flash = 1.;
            self.journal.focus = 0.;
        }
    }
    pub fn observe_input(&mut self, input: &controls::Controls, dt: f32) -> bool {
        if is_key_pressed(KeyCode::K) {
            self.watch_next();
            if self.wildlife.watching {
                return true;
            }
        }
        let w = &mut self.wildlife;
        if !w.watching {
            return false;
        }
        use KeyCode::*;
        if [W, A, S, D, Space, C, F, X, Z, B, T, R, I, J, N, O]
            .iter()
            .any(|k| input.down(*k))
            || guide::shortcut().is_some()
        {
            w.watching = false;
            return false;
        }
        let key = |k| input.down(k) as u8 as f32;
        let before = (w.orbit, w.tilt, w.lens);
        w.aim(
            input.mouse.x * 0.0031 + dt * (key(E) - key(Q) + key(Right) - key(Left)) * 1.8,
            input.mouse.y * 0.0023 + dt * (key(Down) - key(Up)),
            -0.11 * mouse_wheel().1.clamp(-1., 1.),
        );
        self.journal.flash = (self.journal.flash - dt).max(0.);
        let delta =
            (w.orbit - before.0).abs() + (w.tilt - before.1).abs() + (w.lens - before.2).abs();
        self.journal.focus = if delta > dt * 0.7 || !w.subject_present() {
            0.
        } else {
            (self.journal.focus + dt / 0.6).min(1.)
        };
        if is_key_pressed(KeyCode::G) {
            self.request_interaction();
        }
        true
    }
}

// Smooth, oriented shells. UVs follow the animal, so markings stay attached
// when it turns. The short axes use the local right and up directions.
const FUR: f32 = 16.;
const TABBY: f32 = 17.;
const FEATHER: f32 = 18.;
const GREEN: f32 = 19.;
const CAT_FACE: f32 = 20.;
const HEN_FACE: f32 = 21.;
struct Body<'a> {
    s: &'a mut Scene,
    detail: i32,
}
impl Body<'_> {
    fn shell(&mut self, ends: [Vec3; 2], r: Vec2, color: u32, surface: f32, n: i32) {
        let [a, b] = ends;
        let mid = (a + b) * 0.5;
        let axis = (b - a) * 0.5;
        let right = axis.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
        let up = right.cross(axis).normalize();
        let frame = Mat3::from_cols(right * r.x, up * r.y, axis);
        let normals = Mat3::from_cols(right / r.x, up / r.y, axis / axis.length_squared());
        let rows = n / 2;
        let ring = |j: i32| {
            let (sn, cs) = (PI * (j as f32 / rows as f32 - 0.5)).sin_cos();
            move |i: i32| {
                let (x, y) = (TAU * i as f32 / n as f32).sin_cos();
                let d = vec3(x * cs, y * cs, sn);
                let p = frame * d;
                (
                    mid + p,
                    (normals * d).normalize(),
                    pt(p.z + p.x * 0.41, p.y + p.x * 0.19),
                )
            }
        };
        for j in 0..rows {
            let lo = ring(j);
            let hi = ring(j + 1);
            let (mut l, mut h) = (lo(0), hi(0));
            for i in 1..=n {
                let (next_l, next_h) = (lo(i), hi(i));
                let q = [l, next_l, next_h, h];
                self.s.tailored(q.map(|v| v.0), q.map(|v| v.1), color);
                if surface > 10. {
                    let vertices = &mut self.s.parts.last_mut().unwrap().vertices;
                    for (v, data) in vertices.iter_mut().rev().take(4).zip(q.iter().rev()) {
                        v.uv = if surface == CAT_FACE {
                            (data.0 - mid).xy()
                        } else if surface == HEN_FACE {
                            (data.0 - mid).zy()
                        } else {
                            data.2
                        };
                        v.normal.w = surface;
                    }
                }
                l = next_l;
                h = next_h;
            }
        }
    }
    fn form(&mut self, p: Vec3, r: Vec3, col: u32, kind: f32) {
        self.shell(
            [p - Vec3::Z * r.z, p + Vec3::Z * r.z],
            r.xy(),
            col,
            kind,
            self.detail,
        );
    }
    fn spot(&mut self, p: Vec3, r: Vec3, col: u32) {
        self.shell(
            [p - Vec3::Z * r.z, p + Vec3::Z * r.z],
            r.xy(),
            col,
            10.,
            self.detail.min(8),
        );
    }
    fn limb(&mut self, a: Vec3, b: Vec3, width: f32, col: u32) {
        self.shell([a, b], Vec2::splat(width), col, FUR, self.detail.min(8));
    }
    fn eye(&mut self, p: Vec3, side: f32, r: f32) {
        self.spot(p, Vec3::splat(r), 0x1c1411);
        self.spot(
            p + vec3(side * 0.79, 0.39, -0.29) * r,
            Vec3::splat(r * 0.235),
            0xfff8eb,
        );
    }
}

fn draw_cat(body: &mut Body, pose: Cat, i: usize, t: f32, observer: Vec2) {
    let Cat {
        p,
        facing,
        stride,
        walk,
        sit,
    } = pose;
    let detailed = body.detail >= 10;
    let (coat, stripe, cream) = match i % 4 {
        0 => (0xe3a05c, 0x9b542b, 0xffeed6),
        1 => (0x38373b, 0x242628, 0xf5f2e9),
        2 => (0x978578, 0x59473b, 0xece1cb),
        _ => (0xeae2cf, 0xbb9471, 0xf7f2e5),
    };
    let kind = if i.is_multiple_of(2) { TABBY } else { FUR };
    let bob = 0.008 * walk * (stride * 2.).cos() + 0.003 * (t * 3.).sin();
    let hip = vec3(0., 0.209 - 0.112 * sit + bob, 0.143 - 0.052 * sit);
    let chest = vec3(0., 0.212 + 0.033 * sit + bob, -0.123 + 0.05 * sit);
    body.shell(
        [
            hip + vec3(0., -0.008, 0.086),
            chest + vec3(0., 0.03, -0.068),
        ],
        pt(0.091, 0.098),
        coat,
        kind,
        body.detail,
    );
    body.form(hip, vec3(0.093, 0.094, 0.104), coat, kind);
    body.form(chest, vec3(0.078, 0.088, 0.086), coat, kind);
    let neck = chest + vec3(0., 0.072, -0.055 + 0.034 * sit);
    body.shell(
        [chest - Vec3::Y * 0.05, neck + Vec3::Y * 0.04],
        pt(0.065, 0.062),
        coat,
        kind,
        body.detail,
    );
    body.shell(
        [
            chest + vec3(0., -0.094, -0.044),
            neck + vec3(0., 0.044, -0.04),
        ],
        pt(0.051, 0.038),
        cream,
        FUR,
        body.detail,
    );
    for k in [-1., 1.] {
        for front in [true, false] {
            let a = stride + if front { 0. } else { 2.32 } + if k > 0. { PI } else { 0. };
            let joint = if front { chest } else { hip } + Vec3::X * k * 0.052;
            let foot = vec3(
                0.05 * k,
                0.022 + 0.05 * walk * a.sin().max(0.),
                joint.z + 0.082 * walk * a.cos() - sit * if front { 0.031 } else { 0.079 },
            );
            let knee = joint.lerp(foot, 0.47)
                + if front {
                    vec3(0., 0., 0.013)
                } else {
                    vec3(0.016 * k, 0.03, -0.056)
                };
            let heel = knee.lerp(foot, 0.69) + Vec3::Z * if front { 0.006 } else { 0.043 };
            let r = if front { 0.033 } else { 0.056 };
            body.limb(joint + Vec3::Y * 0.048, knee - Vec3::Y * 0.035, r, coat);
            body.limb(knee + Vec3::Y * 0.039, heel - Vec3::Y * 0.027, 0.024, coat);
            body.limb(heel + Vec3::Y * 0.017, foot - Vec3::Y * 0.012, 0.021, cream);
            body.spot(foot - Vec3::Z * 0.01, vec3(0.023, 0.019, 0.034), cream);
            if detailed {
                for x in [-0.011, 0., 0.011] {
                    body.spot(
                        foot + vec3(x, -0.005, -0.033),
                        vec3(0.009, 0.011, 0.012),
                        cream,
                    );
                }
            }
        }
    }
    let mut prev = hip + vec3(0., 0.024, 0.059);
    for j in 1..=13 {
        let u = j as f32 / 13.;
        let wag = (t * 1.97 + 3. * u).sin();
        let trailing = vec3(
            u * 0.052 * wag,
            u * (0.285 + 0.11 * (t * 0.92).cos()),
            0.055 + 0.13 * (u * PI * 0.79).sin(),
        );
        let curl = vec3(
            -0.184 * (u * 2.38).sin() + 0.022 * wag * u,
            0.023 - hip.y * (u * 3.).min(1.),
            0.058 + 0.165 * (u * 4.3).sin(),
        );
        let next = hip + trailing.lerp(curl, sit);
        let radius = 0.021 - 0.009 * u.powi(4);
        let col = if j >= 12 || j % 3 == 1 { stripe } else { coat };
        body.s.rod(prev, next, radius + 0.002, radius, col, 7);
        if detailed || j == 13 {
            body.spot(next, Vec3::splat(radius), col);
        }
        prev = next;
    }
    // Rotate the entire face, including markings and ear interiors.
    let mark = street::mark(body.s);
    let head = neck + vec3(0., 0.042, -0.034);
    body.form(head, vec3(0.081, 0.071, 0.078), coat, CAT_FACE);
    for side in [-1., 1.] {
        let pt = |x, y, z| head + vec3(side * x, y, z);
        let tip = pt(0.064, 0.108 + 0.004 * (t * 4. + side).sin(), -0.004);
        let l = pt(0.016, 0.049, -0.041);
        let r = pt(0.073, 0.014, -0.018);
        let back = pt(0.04, 0.026, 0.048);
        body.s.face([tip, l, r, tip], c(coat));
        body.s.face([back, l, tip, back], shade(stripe, 1.23));
        body.s.face([back, r, tip, back], c(coat));
        body.s.face(
            [
                tip.lerp(l, 0.18),
                pt(0.032, 0.051, -0.042),
                pt(0.064, 0.033, -0.028),
                tip.lerp(l, 0.18),
            ],
            c(0xcd8d7c),
        );
        body.spot(pt(0.016, -0.018, -0.066), vec3(0.023, 0.021, 0.024), cream);
        let open = 1. - 0.935 * ease((t * 0.96).cos() * 70. - 68.);
        let iris = vec3(0.013, 0.0098 * open, 0.005);
        let eye_mark = street::mark(body.s);
        body.spot(pt(0.031, 0.009, -0.0699), iris * 1.13, 0x4e3625);
        if detailed {
            body.spot(pt(0.031, 0.009, -0.0713), iris, 0xaeb164);
            body.spot(
                pt(0.031, 0.009, -0.074),
                vec3(0.004, 0.009 * open, 0.0032),
                0x211f1c,
            );
            body.spot(
                pt(0.028, 0.009 + 0.004 * open, -0.077),
                Vec3::splat(0.0019 * open),
                0xffffff,
            );
            let pivot = body.s.origin + Quat::from_rotation_y(-facing) * pt(0.031, 0.009, -0.071);
            street::pose(
                body.s,
                eye_mark,
                pivot,
                Quat::from_rotation_y(-side * 0.41),
                Vec3::ZERO,
            );
            for j in 0..3 {
                let u = j as f32;
                body.s.rod(
                    pt(0.033, -0.018 - u * 0.004, -0.086),
                    pt(0.115, -0.007 - u * 0.016, -0.102 + u * 0.008),
                    0.00078,
                    0.00024,
                    0xf5e7cd,
                    3,
                );
            }
        }
    }
    body.spot(
        head + vec3(0., -0.035, -0.063),
        vec3(0.029, 0.018, 0.022),
        cream,
    );
    body.spot(
        head + vec3(0., -0.011, -0.089),
        vec3(0.009, 0.005, 0.005),
        0x98534d,
    );
    body.s.rod(
        head + vec3(0., -0.016, -0.09),
        head + vec3(0., -0.029, -0.088),
        0.0015,
        0.001,
        0x58342d,
        4,
    );
    let delta = observer - p;
    let turn = ((yaw(delta) - facing + PI).rem_euclid(TAU) - PI).clamp(-0.94, 0.94);
    let attention = (1. - ease((delta.length() - 1.) / 3.)) * (1. - walk * 0.65);
    let a = 0.26 * (t * 1.24).sin() * (1. - attention) + turn * attention;
    let tilt = 0.115 * attention - 0.21 * walk * (t * 2.).cos().max(0.);
    let rot = Quat::from_rotation_y(-facing);
    street::pose(
        body.s,
        mark,
        body.s.origin + rot * head,
        rot * Quat::from_rotation_y(-a) * Quat::from_rotation_x(tilt) * rot.inverse(),
        Vec3::ZERO,
    );
}

fn mallard(body: &mut Body, duck: Duck) {
    let Duck { male, phase: t, .. } = duck;
    let detailed = body.detail >= 10;
    let pale = if male { 0xd6d3cb } else { 0xa77a4f };
    let back = if male { 0x817b72 } else { 0x604538 };
    let green = if male { 0x056346 } else { 0xaf895e };
    let chest = if male { 0x814029 } else { 0x916139 };
    let bill = if male { 0xf2b826 } else { 0xe08035 };
    let bob = 0.005 * (t * 3.71).sin();
    let root = vec3(0., 0.032 + bob, 0.);
    body.form(root, vec3(0.121, 0.106, 0.239), pale, FEATHER);
    body.form(
        root - Vec3::Z * 0.127,
        vec3(0.112, 0.116, 0.124),
        chest,
        FEATHER,
    );
    body.form(
        root + vec3(0., 0.033, 0.139),
        vec3(0.093, 0.077, 0.131),
        0x302b2b,
        FEATHER,
    );
    body.shell(
        [root + Vec3::Z * 0.15, root + vec3(0., 0.096, 0.312)],
        pt(0.066, 0.029),
        0xeee5d4,
        FEATHER,
        body.detail,
    );
    for k in [-1., 1.] {
        let side = |x, y, z| root + vec3(x * k, y, z);
        body.shell(
            [side(0.069, 0.082, -0.103), side(0.036, 0.076, 0.259)],
            pt(0.061, 0.045),
            back,
            FEATHER,
            body.detail,
        );
        body.shell(
            [side(0.104, 0.056, 0.021), side(0.061, 0.07, 0.208)],
            pt(0.018, 0.032),
            0xe9e1d5,
            FEATHER,
            body.detail,
        );
        body.shell(
            [side(0.109, 0.057, 0.037), side(0.068, 0.074, 0.194)],
            pt(0.018, 0.023),
            0x30334b,
            FEATHER,
            body.detail,
        );
        body.shell(
            [side(0.112, 0.058, 0.049), side(0.073, 0.074, 0.182)],
            pt(0.018, 0.017),
            0x3d5296,
            FEATHER,
            body.detail,
        );
        if detailed {
            for j in 0..7 {
                let u = j as f32 / 7.;
                let col = if male {
                    [0xb8b1a4, 0x8e8980, 0x716456][j % 3]
                } else {
                    [0x775537, 0xa97950, 0x644431][j % 3]
                };
                body.shell(
                    [
                        side(0.088 - u * 0.067, 0.115 + u * 0.011, -0.102),
                        side(0.095 - u * 0.079, 0.115, 0.152 + u * 0.117),
                    ],
                    pt(0.016, 0.012),
                    col,
                    FEATHER,
                    6,
                );
            }
            if male {
                // Two curled black tail feathers on the drake.
                let mut last = side(0.011, 0.081, 0.201);
                for j in 0..7 {
                    let angle = j as f32 * 0.47;
                    let next = side(
                        0.01,
                        0.096 + 0.028 * angle.sin(),
                        0.22 + 0.026 * angle.cos(),
                    );
                    let width = 0.006 - 0.00075 * j as f32;
                    body.s.rod(last, next, width + 0.001, width, 0x272528, 6);
                    last = next;
                }
            }
        }
    }
    // Dip the neck and bill around the breast to feed at the waterline.
    let drink = ease(((t * 0.81).cos() - 0.70) * 4.);
    let base = root + vec3(0., 0.079, -0.136);
    let head = root
        + vec3(
            0.015 * (t * 1.31).sin(),
            0.197 - 0.155 * drink,
            -0.174 - 0.132 * drink,
        );
    let iridescent = if male { GREEN } else { FEATHER };
    body.shell(
        [base - Vec3::Y * 0.038, head + Vec3::Y * 0.012],
        pt(0.052, 0.055),
        green,
        iridescent,
        body.detail,
    );
    if male {
        let ring = (base - Vec3::Y * 0.038).lerp(head + Vec3::Y * 0.012, 0.46);
        let axis = (head - base + Vec3::Y * 0.05).normalize();
        body.s.rod(
            ring - axis * 0.006,
            ring + axis * 0.006,
            0.0555,
            0.0555,
            0xfff8df,
            24,
        );
    }
    let mark = street::mark(body.s);
    body.form(
        head,
        vec3(0.059, 0.064, 0.073),
        green,
        if male { GREEN } else { HEN_FACE },
    );
    let beak = head + vec3(0., -0.022, -0.098);
    body.form(beak, vec3(0.028, 0.012, 0.055), bill, FUR);
    body.shell(
        [beak + vec3(0., 0.013, 0.045), beak - Vec3::Z * 0.022],
        pt(0.018, 0.009),
        bill,
        FUR,
        10,
    );
    body.spot(
        beak - vec3(0., 0.002, 0.052),
        vec3(0.009, 0.006, 0.006),
        0x48332b,
    );
    if detailed {
        for k in [-1., 1.] {
            let eye = head + vec3(k * 0.052, 0.005, -0.028);
            body.eye(eye, k, 0.0091);
            body.spot(
                beak + vec3(0.014 * k, 0.01, 0.009),
                vec3(0.0025, 0.002, 0.005),
                0x78501d,
            );
            body.s.rod(
                beak + vec3(k * 0.022, -0.005, 0.014),
                beak + vec3(k * 0.018, -0.005, -0.034),
                0.0018,
                0.0007,
                0x885319,
                4,
            );
        }
    }
    let rot = Quat::from_rotation_y(-body.s.yaw);
    street::pose(
        body.s,
        mark,
        body.s.origin + rot * head,
        rot * Quat::from_rotation_y(0.23 * (t * 1.31).sin())
            * Quat::from_rotation_x(-0.68 * drink)
            * rot.inverse(),
        Vec3::ZERO,
    );
}

fn wings(s: &mut Scene, center: Vec3, phase: f32, weight: f32) {
    for k in [-1., 1.] {
        let a = (phase * 32.).sin() * 0.82;
        let wrist = center + vec3(k * 0.065 * a.cos(), 0.066 * a.sin(), 0.012);
        let tip = wrist
            + vec3(
                0.058 * k * (a - 0.21).cos(),
                0.069 * (a - 0.21).sin(),
                0.025,
            );
        let elbow = wrist + Vec3::Z * 0.036;
        s.face(
            [center, wrist, elbow, center + Vec3::Z * 0.061],
            shade(0x766051, 1. - 0.22 * a),
        );
        for j in 0..5 {
            let u = j as f32 / 5.;
            let end = tip.lerp(elbow, u * 0.56) + Vec3::Z * u * 0.057;
            s.face(
                [wrist.lerp(elbow, u), end, end + Vec3::Z * 0.012, elbow],
                shade(0x463a32, 0.87 + u * 0.21 + weight * 0.08),
            );
        }
    }
}
fn draw_bird(body: &mut Body, b: Sparrow) {
    let detailed = body.detail >= 10;
    let root = vec3(0., 0.064 - 0.017 * b.peck, 0.0);
    let neck = root + vec3(0., 0.03 - 0.03 * b.peck, -0.023);
    let head = root
        + vec3(
            0.,
            0.041 - 0.025 * b.air - 0.052 * b.peck,
            -0.038 - 0.026 * b.peck,
        );
    let tail = root + vec3(0., 0.009 + b.peck * 0.03, 0.093);
    body.shell(
        [
            root + vec3(0., 0.012, 0.058),
            root + vec3(0., -0.005, -0.044),
        ],
        pt(0.034, 0.035),
        0xc6b39a,
        FEATHER,
        body.detail,
    );
    body.limb(root, neck, 0.031, 0xc3ad93);
    body.form(head, vec3(0.028, 0.027, 0.03), 0xe9ddc4, FEATHER);
    body.form(
        head + vec3(0., 0.012, 0.001),
        vec3(0.028, 0.019, 0.03),
        0x87492a,
        FEATHER,
    );
    body.spot(
        head - vec3(0., 0.014, 0.017),
        vec3(0.013, 0.011, 0.011),
        0x352e2b,
    );
    body.s.rod(
        head - Vec3::Z * 0.025,
        head + vec3(0., -0.008 - b.peck * 0.011, -0.046),
        0.008,
        0.001,
        0x292426,
        7,
    );
    for k in [-1., 1.] {
        let v = Vec3::X * k;
        let start = root + v * 0.024;
        body.shell(
            [
                start + vec3(0., 0.014, -0.024),
                tail + v * 0.003 - Vec3::Z * 0.018,
            ],
            pt(0.019, 0.021),
            0x6a4c39,
            FEATHER,
            body.detail,
        );
        body.s.face(
            [root, tail + v * 0.018, tail + v * 0.006, root + v * 0.02],
            c(0x4b3930),
        );
        if detailed {
            body.eye(head + vec3(k * 0.022, 0.004, -0.018), k, 0.0047);
            body.spot(
                head + vec3(k * 0.025, -0.006, 0.004),
                vec3(0.0038, 0.0068, 0.007),
                0x392c28,
            );
            for j in 0..5 {
                let u = j as f32 * 0.25;
                let edge = 0.018 * (1. - u * u * 0.8).sqrt();
                let col = [0x98684b, 0x4f382a, 0x815233, 0x9f7051, 0x654333][j];
                let start = root + vec3(k * (0.022 + edge), -0.001 + u * 0.03, -0.016);
                let end = tail + vec3(k * (0.024 + edge * 0.6), u * 0.017, -0.029 + u * 0.016);
                body.shell([start, end], pt(0.005, 0.0062), col, FEATHER, 8);
                for v in [0.32, 0.48] {
                    let band = start.lerp(end, v) + vec3(k * 0.0042, 0., 0.);
                    body.shell(
                        [band - Vec3::Y * 0.006, band + Vec3::Y * 0.007],
                        pt(0.0018, 0.0028),
                        0xdac598,
                        FUR,
                        6,
                    );
                }
            }
        }
        if b.air < 0.8 {
            let foot = vec3(k * 0.012, 0.002 + b.air * 0.035, -0.006);
            let ankle = foot + vec3(0., 0.017, 0.012);
            body.s
                .rod(root + v * 0.012, ankle, 0.0026, 0.0018, 0x925f49, 4);
            body.s.rod(ankle, foot, 0.0018, 0.0015, 0x925f49, 4);
            if detailed {
                for j in [-1., 1.] {
                    body.s.rod(
                        foot,
                        foot + vec3(j * 0.007, 0., -0.014),
                        0.0017,
                        0.0007,
                        0x815a48,
                        4,
                    );
                }
            }
        }
    }
    if b.air > 0.09 {
        wings(body.s, root + vec3(0., 0.014, -0.015), b.phase, b.air);
    }
}

fn animal_health_bar(s: &mut Scene, p: Vec2, base: f32, health: f32) {
    if health >= 99.9 {
        return;
    }
    let ratio = (health / 100.).clamp(0., 1.);
    s.origin = xyz(p, base);
    s.yaw = 0.;
    s.cube(0., 0.76, 0., 0.28, 0.021, 0.018, 0x332633);
    s.cube(
        -0.14 + ratio * 0.14,
        0.762,
        -0.011,
        ratio * 0.28,
        0.024,
        0.018,
        0xd34b54,
    );
}

pub fn draw(s: &mut Scene, g: &Game, cam: &Camera3D) {
    let origin = cam.position.xz();
    let gaze = (cam.target - cam.position).xz().normalize_or_zero();
    let t = g.time;
    let level = |p: Vec2, scale: f32| {
        let d = p - origin;
        if d.length_squared() > (scale * 32.).powi(2) || d.dot(gaze) < -1. {
            return 0;
        }
        let range = d.length() / scale;
        if range < 3.1 {
            16
        } else if range < 7.5 {
            10
        } else {
            6
        }
    };
    for i in 0..CATS.len() {
        if g.wildlife.animal_health(i) == Some(0.) {
            continue;
        }
        let cat = g.wildlife.cat_pose(i, t);
        let detail = level(cat.p, 1.);
        if detail > 0 {
            let base = traversal::surface_height(cat.p, 99.) + 0.023;
            s.origin = xyz(cat.p, base);
            s.yaw = cat.facing;
            draw_cat(
                &mut Body { s, detail },
                cat,
                i,
                t + i as f32,
                if g.wildlife.watching { origin } else { g.p },
            );
            if let Some(health) = g.wildlife.animal_health(i) {
                animal_health_bar(s, cat.p, base, health);
            }
        }
    }
    for group in 0..GROUPS.len() {
        for i in 0..3 {
            if g.wildlife.animal_health(CATS.len() + group * 3 + i) == Some(0.) {
                continue;
            }
            let bird = g.wildlife.duck(group, i, t);
            let detail = level(bird.p, 1.16);
            if detail == 0 {
                continue;
            }
            s.yaw = yaw(bird.d);
            s.origin = xyz(bird.p, 0.024);
            mallard(&mut Body { s, detail }, bird);
            if let Some(health) = g.wildlife.animal_health(CATS.len() + group * 3 + i) {
                animal_health_bar(s, bird.p, 0.024, health);
            }
        }
    }
    for (group, center) in FLOCKS.iter().enumerate() {
        if center.distance_squared(origin) > 38. * 38. {
            continue;
        }
        for i in 0..BIRDS {
            let mut b = sparrow(group, i, t, g.wildlife.flights[group]);
            let animal_index = CATS.len() + GROUPS.len() * 3 + group * BIRDS + i;
            if g.wildlife.animal_health(animal_index) == Some(0.) {
                continue;
            }
            b.p += g.wildlife.animal_offset(animal_index);
            let detail = level(b.p, 0.69);
            if detail == 0 {
                continue;
            }
            b.h += traversal::surface_height(b.p, 99.);
            s.origin = xyz(b.p, b.h);
            s.yaw = b.angle;
            let (bird_p, bird_h) = (b.p, b.h);
            draw_bird(&mut Body { s, detail }, b);
            if let Some(health) = g.wildlife.animal_health(animal_index) {
                animal_health_bar(s, bird_p, bird_h, health);
            }
        }
        // A few more birds periodically cross the trees above each flock.
        for j in 0..3 {
            let a = t * 0.36 + group as f32 * 1.7 + j as f32 * 0.113;
            let r = 13. + 1.4 * j as f32;
            s.origin = xyz(
                *center + dir(a) * r,
                6.6 + 1.4 * (a * 1.5).cos() + 0.43 * j as f32,
            );
            s.yaw = a + PI * 0.5;
            s.rod(Vec3::Z * 0.096, -Vec3::Z * 0.053, 0.009, 0.018, 0x423b32, 4);
            wings(s, Vec3::ZERO, t * 0.79 + j as f32, 1.);
        }
    }
    s.origin = Vec3::ZERO;
    s.yaw = 0.;
}

// Irregular reed beds, weathered stones and scattered blades of grass.
pub fn habitat(s: &mut Scene) {
    let mut rng = Seed(17324);
    for (side, j) in GROUPS {
        let (p, r) = campus::pond(side, j);
        for k in [-1., 1.] {
            for i in 0..7 {
                let a = k * (0.144 + i as f32 * 0.025);
                let q = p + (r - Vec2::splat(rng.signed() * 0.46)) * pt(a.sin(), a.cos());
                let size = 0.14 + 0.25 * rng.unit();
                s.ball(
                    xyz(q, 0.041),
                    vec3(size, size * 0.47, size * 0.82),
                    [0x8b846c, 0x989180, 0x6d6b62][i % 3],
                );
                for _ in 0..19 {
                    let base = xyz(q + pt(rng.signed() * 0.48, rng.signed() * 0.41), 0.018);
                    let d = dir(TAU * rng.unit());
                    let h = 0.19 + 0.44 * rng.unit();
                    let right = xyz(d.perp(), 0.) * 0.018;
                    let bend = base + xyz(d * 0.046, h * 0.62);
                    let tip = base + xyz(d * rng.unit() * 0.27, h);
                    let col = shade(0x7d873d, 0.65 + rng.unit() * 0.61);
                    s.face(
                        [
                            base - right,
                            base + right,
                            bend + right * 0.53,
                            bend - right * 0.53,
                        ],
                        col,
                    );
                    s.face([bend - right * 0.53, bend + right * 0.53, tip, tip], col);
                }
                let stem = xyz(q + pt(rng.signed() * 0.23, 0.), 0.05);
                let top = stem + vec3(0.055, 0.53 + 0.29 * rng.unit(), -0.04);
                s.rod(stem, top, 0.006, 0.004, 0x868533, 4);
                s.rod(
                    top - Vec3::Y * 0.05,
                    top + Vec3::Y * 0.087,
                    0.016,
                    0.011,
                    0x7b5336,
                    6,
                );
            }
        }
    }
    for home in [CATS[0], FLOCKS[0]] {
        for _ in 0..64 {
            let p = home + pt(rng.signed() * 2., rng.signed() * 2.3);
            let base = xyz(
                p,
                campus::grade(p) + if home == FLOCKS[0] { 0.021 } else { 0.026 },
            );
            let heading = dir(rng.unit() * TAU);
            let length = rng.unit() * 0.049 + 0.024;
            let tip = base + xyz(heading * length, 0.005);
            let mid = base.lerp(tip, 0.46) + Vec3::Y * 0.002;
            let scale = rng.unit() * 0.58 + 0.59;
            for k in [-1., 1.] {
                let side = xyz(heading.perp() * (length * 0.25 * k), 0.001);
                s.face(
                    [base, mid + side, tip, mid],
                    shade(0xad792c, scale + k * 0.105),
                );
            }
        }
    }
    for _ in 0..3300 {
        let p = CATS[0] + pt(rng.signed() * 1.92, rng.signed() * 2.01);
        for _ in 0..3 {
            let root = xyz(p, campus::grade(p) + 0.022);
            let side = xyz(dir(TAU * rng.unit()), 0.) * 0.005;
            let tip = root
                + vec3(
                    rng.signed() * 0.045,
                    rng.unit() * 0.046 + 0.006,
                    rng.signed() * 0.045,
                );
            s.face(
                [root - side, root + side, tip, tip],
                shade(0x68772a, rng.unit() * 0.85 + 0.52),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_shutter_only_triggers_after_focusing_on_a_live_subject() {
        let mut g = Game::default();
        g.watch_next();
        g.request_interaction();
        assert!(g.journal.pending_photo.is_none());
        g.journal.focus = 1.;
        g.request_interaction();
        assert_eq!(g.journal.pending_photo.take(), Some(0));
        assert!(g.wildlife.watching);
        g.wildlife.damage_animal(0, 100.);
        g.journal.focus = 1.;
        g.request_interaction();
        assert!(g.journal.pending_photo.is_none());
    }
    #[test]
    fn defeated_animals_stop_attacking_and_cannot_be_hit_twice() {
        let mut animals = Wildlife::default();
        let p = animals.animal_position(0, 0.).unwrap().0;
        animals.damage_animal(0, 1.);
        assert!(animals.animal_retaliation(0.01, p, 0., &[]).is_none());
        assert!(animals.animal_retaliation(0.6, p, 0., &[]).is_some());
        animals.damage_animal(0, 100.);
        assert!(animals.animal_position(0, 0.).is_none());
        assert!(animals.animal_retaliation(2., p, 0., &[]).is_none());
    }
    #[test]
    fn viewing_spots_are_reachable_and_preserve_progress() {
        let map = world();
        let mut g = Game {
            visited: 5,
            parcels: 3,
            bike: true,
            velocity: pt(0., 6.),
            ..Default::default()
        };
        for i in [0, 1, 2, 0] {
            g.watch_next();
            assert_eq!(g.wildlife.spot, i);
            assert!(g.wildlife.watching && !g.bike && !g.driving);
            assert_eq!((g.visited, g.parcels), (5, 3));
            assert_eq!(g.velocity, Vec2::ZERO);
            assert!(clear(&map.walls, g.p, 0.4), "spot {i} at {:?}", g.p);
            let path = route(&map.walls, START, g.p, 0.38);
            for pair in path.windows(2) {
                assert!(
                    slide(&map.walls, pair[0], pair[1] - pair[0], 0.38).distance(pair[1]) < 0.06,
                    "spot {i}"
                );
            }
            if i == 1 {
                assert!(g.p.y < -334. && g.p.x > 39.);
            }
        }
        let mut challenge = Game {
            trial: true,
            ..Default::default()
        };
        challenge.watch_next();
        assert!(!challenge.wildlife.watching);
        assert_eq!(challenge.p, START);
    }

    #[test]
    fn swimming_routes_stay_in_water_and_clear_of_each_other() {
        for (index, (side, j)) in GROUPS.into_iter().enumerate() {
            let (p, r) = campus::pond(side, j);
            for frame in 0..640 {
                let t = frame as f32 * 0.05;
                for i in 0..3 {
                    let duck = swimmer(index, i, t);
                    assert!(((duck.p - p) / (r - Vec2::splat(0.5))).length() < 0.99);
                    assert!(duck.d.is_normalized());
                    for other in 0..i {
                        assert!(duck.p.distance(swimmer(index, other, t).p) > 0.6);
                    }
                }
            }
        }
        assert!(Wildlife::default().water_view(START, 5.).is_none());
    }

    #[test]
    fn ducks_and_their_wakes_move_off_the_entry_line_together() {
        let mut birds = Wildlife::default();
        let (c, r) = campus::pond(1., 2);
        let p = c + pt(0., r.y - 4.);
        for frame in 0..180 {
            let t = frame as f32 / 60.;
            birds.step(1. / 60., t, p, 8., &[]);
            let wakes = birds.water_view(p, t).unwrap();
            for (i, wake) in wakes.iter().enumerate() {
                let duck = birds.duck(0, i, t);
                assert!(lake::depth(duck.p) > 0.);
                assert_eq!(wake.xy(), duck.p);
                assert!((wake.zw().length() - 1.).abs() < 0.001);
            }
        }
        assert!(birds.flock_shift[0].length() > 4.);
    }

    #[test]
    fn the_route_planner_respects_water_boundaries() {
        let map = world();
        for (side, j) in GROUPS {
            let (p, r) = campus::pond(side, j);
            for k in 0..128 {
                let bank = p + r * dir(TAU * k as f32 / 128.);
                assert!(
                    !clear(&map.walls, bank, 0.38),
                    "unprotected bank {bank:?} at {side}/{j}"
                );
            }
        }
        let (p, r) = campus::pond(1., 2);
        let edge = p + Vec2::Y * r.y;
        for radius in [0.38, 2.2] {
            let end = slide(&map.walls, edge + Vec2::Y * 5., -Vec2::Y * 11., radius);
            // A car's front corners can reach the adjoining cove first.
            assert!(end.y - edge.y >= radius && end.y < edge.y + 5.);
            assert!(clear(&map.walls, end, radius));
            assert!(!clear(&map.walls, end - Vec2::Y * 0.25, radius));
        }
    }

    #[test]
    fn cat_walks_and_bird_feeding_areas_are_clear() {
        let map = world();
        for frame in 0..160 {
            let time = frame as f32 * 0.12;
            for i in 0..CATS.len() {
                let p = cat(i, time).p;
                assert!(clear(&map.walls, p, 0.28), "cat {i} at {p:?}");
            }
            for g in 0..FLOCKS.len() {
                for i in 0..BIRDS {
                    let p = sparrow(g, i, time, Flight::default()).p;
                    assert!(clear(&map.walls, p, 0.1), "bird {g}/{i} at {p:?}");
                }
            }
        }
    }

    #[test]
    fn spooked_birds_circle_without_jumps_then_land() {
        let mut w = Wildlife::default();
        let mut prev = sparrow(0, 3, 0., w.flights[0]);
        for tick in 1..=1020 {
            let t = tick as f32 / 60.;
            w.step(
                1. / 60.,
                t,
                if tick < 600 { FLOCKS[0] } else { START },
                0.,
                &[],
            );
            let now = sparrow(0, 3, t, w.flights[0]);
            if (90..600).contains(&tick) {
                assert!(now.h > 1.7);
            }
            assert!(
                now.p.distance(prev.p) < 0.14 && (now.h - prev.h).abs() < 0.12,
                "t={t}"
            );
            prev = now;
        }
        assert_eq!(w.flights[0].landing, 0.);
        assert!(prev.h < 0.1);
    }

    #[test]
    fn wildlife_geometry_is_finite_and_batched() {
        let mut g = Game::default();
        for _ in 0..3 {
            g.watch_next();
            for t in [0., 1.7, 3.8, 6.4, 9.2, 14.6] {
                g.time = t;
                let mut scene = Scene::default();
                draw(&mut scene, &g, &g.camera(&[]));
                let mut count = 0;
                for m in &scene.parts {
                    count += m.vertices.len();
                    assert!(m.vertices.len() <= 3200);
                    assert!(
                        m.vertices
                            .iter()
                            .all(|v| v.position.is_finite() && v.normal.is_finite())
                    );
                }
                assert!(
                    (500..125000).contains(&count),
                    "{} vertices at spot {}",
                    count,
                    g.wildlife.spot
                );
                assert_eq!(scene.origin, Vec3::ZERO);
            }
        }
    }
}
