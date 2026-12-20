//! Gameplay placements, in local metres. These are estimates, not a site survey.
use super::*;
const RISE: f32 = 0.062;
const HALF: f32 = 0.265;
const ROAD: f32 = 0.022;
#[derive(Clone, Copy)]
pub struct Hump {
    pub p: Vec2,
    pub(crate) angle: f32,
    pub(crate) span: f32,
}
const fn hump(x: f32, z: f32, span: f32, angle: f32) -> Hump {
    Hump {
        p: Vec2::new(x, z),
        angle,
        span,
    }
}
const E: f32 = PI * 0.5;
// The first two are gameplay fixtures on the Z approach. The next three
// follow the visible yellow/black bands on the axial road (56889 B and D).
pub const HUMPS: [Hump; 21] = [
    hump(-395.086, 68., 7.1, -0.01075),
    hump(-395.946, -12., 7.1, -0.01075),
    hump(82., 110.8, 10.04, 0.),
    hump(82., 165.6, 10.04, 0.),
    hump(82., 397., 10.04, 0.),
    // Other bands are simulated at selected approaches, not survey points.
    hump(-417., 87., 10.4, E),
    hump(-270., 87., 10.4, E),
    hump(234., 87., 10.4, E),
    hump(-80., 68., 11.4, 0.),
    hump(84., 68., 11.4, 0.),
    hump(-86., 397., 10., 0.),
    hump(-255., 435., 10.4, 0.),
    hump(-250., -43., 10., 0.),
    hump(-250., 26., 10., 0.),
    hump(254., 127., 10.4, 0.),
    hump(254., 379., 10.4, 0.),
    hump(251.5, 570., 10.4, -0.01582),
    hump(-18., 681., 11.2, 0.),
    hump(4., 681., 11.2, 0.),
    hump(411.5, -383.2, 18.4, 0.717),
    hump(278., -238.14, 18.4, 0.762),
];
// A raised cosine has a continuous slope at both joins.
fn profile(d: f32) -> f32 {
    if d.abs() >= HALF {
        0.
    } else {
        RISE * (0.5 + 0.5 * (PI * d / HALF).cos())
    }
}
impl Hump {
    pub fn height(self, p: Vec2) -> f32 {
        let d = p - self.p;
        if d.length_squared() > self.span * self.span * 0.25 + 0.1 {
            return 0.;
        }
        let n = dir(self.angle);
        if d.perp_dot(n).abs() > self.span * 0.5 {
            return 0.;
        }
        profile(d.dot(n))
    }
    // Minimum hub height for a circular tyre to clear the profile, relative
    // to its resting height. A large wheel starts to climb before its axle
    // is directly above the leading edge. Keep the finite span at the ends.
    fn support(self, p: Vec2, radius: f32) -> f32 {
        let d = p - self.p;
        if d.length_squared() > self.span * self.span * 0.25 + 0.5 {
            return 0.;
        }
        let n = dir(self.angle);
        let x = d.dot(n).abs();
        if x >= HALF + radius || d.perp_dot(n).abs() > self.span * 0.5 {
            return 0.;
        }
        let mut y = profile(x);
        for i in 0..=10 {
            let s = HALF * i as f32 / 10.;
            let gap = (x - s).abs();
            if gap < radius {
                y = y.max(profile(s) + (radius * radius - gap * gap).sqrt() - radius);
            }
        }
        y
    }
    fn draw(self, s: &mut Scene) {
        s.yaw = self.angle;
        s.origin = xyz(self.p, ROAD + 0.003 + campus::grade(self.p));
        let segments = (self.span / 0.48).round() as i32;
        let size = self.span / segments as f32;
        for i in 0..segments {
            let x = (i as f32 + 0.5) * size - self.span * 0.5;
            let w = size * 0.493;
            let color = if i % 2 == 0 { 0xe7a525 } else { 0x25292b };
            for j in 0..10 {
                let a = HALF * (j as f32 * 0.2 - 1.);
                let b = a + HALF * 0.2;
                let l = vec3(x - w, profile(a), a);
                let r = vec3(x - w, profile(b), b);
                let t = Vec3::X * (2. * w);
                s.face(
                    [l, l + t, r + t, r],
                    shade(color, 0.89 + (a * 8.).sin() * 0.09),
                );
                if i == 0 || i == segments - 1 {
                    let u = if i == 0 { Vec3::ZERO } else { t };
                    s.face(
                        [l + u, r + u, r + u - Vec3::Y * r.y, l + u - Vec3::Y * l.y],
                        c(0x25292b),
                    );
                }
            }
            for k in [-1., 1.] {
                s.floor(x + k * 0.14, 0., 0.038, 0.045, RISE + 0.002, 0x77756b);
                s.floor(
                    x,
                    0.098 * k,
                    0.138,
                    0.019,
                    profile(0.098) + 0.004,
                    if i % 2 == 0 { 0xffdd7c } else { 0x9c9991 },
                );
            }
        }
        // Dark tapered end pieces leave the gutter open. The aerial markings
        // are narrow alternating blocks, without extra transverse strips.
        for k in [-1., 1.] {
            let x = k * (self.span * 0.5 - 0.069);
            s.floor(x, 0., 0.135, 0.093, RISE + 0.003, 0x25292b);
            for z in [-0.106, 0.106] {
                s.floor(x, z, 0.07, 0.037, profile(z) + 0.005, 0xd0cec0);
            }
        }
        s.yaw = 0.;
        s.origin = Vec3::ZERO;
    }
}
pub fn ground(p: Vec2) -> f32 {
    HUMPS.iter().map(|h| h.height(p)).fold(0., f32::max)
}

#[derive(Clone, Copy, Default)]
struct Spring {
    y: f32,
    v: f32,
    contact: f32,
}
impl Spring {
    fn update(&mut self, floor: f32, dt: f32, car: bool) -> f32 {
        let rise = floor - self.contact;
        self.contact = floor;
        let omega = if car { 17. } else { 24. };
        // Sprung contact with limited tyre compression. Let a crest unload
        // the wheel instead of following the descending slope instantly.
        let accel = omega * omega * (floor - self.y) - 1.22 * omega * self.v;
        self.v += accel * dt;
        if rise > 0. {
            self.v += (rise / dt - self.v).max(0.) * (1. - (-100. * dt).exp());
        }
        self.v = self.v.clamp(-1.45, if car { 1.1 } else { 1.86 });
        self.y += self.v * dt;
        if self.y < floor - 0.009 {
            self.y = floor - 0.009;
            self.v = self.v.max(0.);
        }
        if self.y <= 0. {
            self.y = 0.;
            self.v = (-self.v * 0.18).max(0.);
        }
        if self.y < 0.0001 && self.v.abs() < 0.01 && floor == 0. {
            self.y = 0.;
            self.v = 0.;
        }
        rise.max(0.)
    }
}
#[derive(Default)]
pub struct Suspension {
    wheels: [Spring; 4],
    pub lift: f32,
    pub pitch: f32,
    pub roll: f32,
    pub pulse: f32,
    pub spin: f32,
}
impl Suspension {
    pub fn step(
        &mut self,
        from: Vec2,
        to: Vec2,
        angle: f32,
        dt: f32,
        car: bool,
        scooter: bool,
    ) -> f32 {
        if dt <= 0. {
            return 1.;
        }
        let axis = dir(angle);
        let radius = if car {
            0.355
        } else if scooter {
            0.165
        } else {
            0.34
        };
        let track = if car { 0.934 } else { 0. };
        let base = if car { 1.258 } else { 0.59 };
        let n = if car { 4 } else { 2 };
        let count = (dt * 240.)
            .ceil()
            .max((to.distance(from) / 0.065).ceil())
            .max(1.) as i32;
        let mut up = 0.;
        self.pulse = (self.pulse - dt).max(0.);
        for j in 1..=count {
            let p = from.lerp(to, j as f32 / count as f32);
            for i in 0..n {
                let offset = axis * if i % 2 == 0 { base } else { -base }
                    + axis.perp() * if i < 2 { -track } else { track };
                let surface = HUMPS
                    .iter()
                    .map(|h| h.support(p + offset, radius))
                    .fold(0., f32::max);
                up += self.wheels[i].update(surface, dt / count as f32, car);
                if surface > 0.003 {
                    self.pulse = 0.62;
                }
            }
        }
        let [a, b, c, d] = self.wheels.map(|v| v.y);
        self.lift = (a + b + c + d) / n as f32;
        self.pitch = ((a + c - b - d) / (base * n as f32)).atan();
        self.roll = if car {
            ((c + d - a - b) / (track * 4.)).atan()
        } else {
            0.
        };
        self.spin = (self.spin + (to - from).dot(axis) / radius) % (50. * TAU);
        let speed = from.distance(to) / dt;
        (-up / n as f32 * speed.min(21.) * if car { 0.064 } else { 0.14 }).exp()
    }
    pub fn pose(&self, s: &mut Scene, mark: Mark, p: Vec2, angle: f32) {
        let yaw = Quat::from_rotation_y(-angle);
        let rot = yaw
            * Quat::from_rotation_x(self.pitch)
            * Quat::from_rotation_z(self.roll)
            * yaw.conjugate();
        pose(s, mark, xyz(p, 0.), rot, Vec3::Y * self.lift);
    }
}
// Transform only vertices belonging to the actor just submitted.
pub type Mark = (usize, usize);
pub fn mark(s: &Scene) -> Mark {
    (
        s.parts.len().saturating_sub(1),
        s.parts.last().map_or(0, |m| m.vertices.len()),
    )
}
pub fn pose(s: &mut Scene, mark: Mark, center: Vec3, rot: Quat, offset: Vec3) {
    for (i, m) in s.parts[mark.0..].iter_mut().enumerate() {
        let start = if i == 0 { mark.1 } else { 0 };
        for v in &mut m.vertices[start..] {
            v.position = center + rot * (v.position - center) + offset;
            v.normal = (rot * v.normal.truncate()).extend(v.normal.w);
        }
    }
}
// Fictional guard posts for gameplay. Positive local Z is the open doorway.
pub const POSTS: [Vec2; 8] = [
    Vec2::new(-405., 73.),
    Vec2::new(-34., -84.),
    Vec2::new(18., 79.),
    Vec2::new(-267., 405.),
    Vec2::new(30., 710.),
    Vec2::new(413., -402.),
    Vec2::new(239., 112.),
    Vec2::new(92., 337.),
];
pub fn door(i: usize) -> Vec2 {
    POSTS[i] + pt(0., 2.1)
}
pub fn build(s: &mut Scene) {
    for h in HUMPS {
        h.draw(s);
    }
    for p in POSTS {
        s.origin = xyz(p, 0.);
        s.wall(p.x, p.y, 3.18, 2.66);
        s.floor(0., 1.14, 4.62, 5.8, 0.025, 0xbdbcb5);
        s.cube(0., 0.055, 1.64, 1.48, 0.11, 0.52, 0x9d9c94);
        s.cube(0., 0.08, 0., 3.45, 0.16, 2.92, 0x8a9193);
        s.cube(0., 2.88, 0., 3.8, 0.22, 3.38, 0x364b58);
        s.cube(0., 2.69, 0., 3.51, 0.32, 3.04, 0x284a65);
        s.cube(0., 1.27, -1.25, 3.1, 2.54, 0.13, 0x66767b);
        for a in [-1., 1.] {
            s.cube(a * 1.54, 0.6, 0., 0.14, 1.2, 2.52, 0x697a83);
            s.cube(a * 1.54, 1.82, 0., 0.12, 1.36, 2.5, 0x45748a);
            s.cube(a * 1.04, 0.56, 1.21, 0.97, 1.12, 0.14, 0x536774);
            s.cube(a * 1.04, 1.82, 1.21, 0.99, 1.39, 0.11, 0x45748a);
            s.cube(a * 1.04, 1.06, 1.26, 1.07, 0.08, 0.22, 0xe7e7db);
            for x in [0.54, 1.52] {
                s.cube(a * x, 1.29, 1.25, 0.088, 2.56, 0.12, 0xc2c6c2);
            }
        }
        s.cube(0., 3.13, 0., 0.88, 0.19, 0.34, 0x324452);
        s.cube(-0.21, 3.23, 0., 0.36, 0.13, 0.28, 0x407abb);
        s.cube(0.21, 3.23, 0., 0.36, 0.13, 0.28, 0xab392c);
        s.origin = Vec3::ZERO;
    }
}
pub fn signs(font: &Font) -> (Mesh, RenderTarget) {
    let (base, rt) = sign(font, "校   园   保   安", 1.56, 2.69, 2.87, 0.29);
    let mut mesh = Mesh {
        texture: base.texture.clone(),
        vertices: vec![],
        indices: vec![],
    };
    for p in POSTS {
        let i = mesh.vertices.len() as u16;
        for v in &base.vertices {
            let mut q = *v;
            q.position += xyz(p, 0.);
            mesh.vertices.push(q);
        }
        mesh.indices.extend(base.indices.iter().map(|j| i + *j));
    }
    (mesh, rt)
}

#[derive(Clone, Copy)]
enum Kind {
    Bench,
    Barricade,
    Cone,
}
struct Prop {
    p: Vec2,
    yaw: f32,
    kind: Kind,
    broken: bool,
}
impl Prop {
    fn gap(&self, p: Vec2) -> f32 {
        let along = dir(self.yaw);
        let r = p - self.p;
        let bounds = match self.kind {
            Kind::Cone => pt(0.18, 0.18),
            Kind::Bench => pt(1.2, 0.36),
            Kind::Barricade => pt(0.22, 0.99),
        };
        let outside = pt(r.dot(along), r.dot(along.perp())).abs() - bounds;
        outside.max(Vec2::ZERO).length() + outside.max_element().min(0.)
    }
}
struct Shard {
    p: Vec3,
    v: Vec3,
    size: Vec3,
    spin: f32,
    yaw: f32,
    rot: f32,
    color: u32,
}
pub struct Props {
    items: Vec<Prop>,
    pieces: Vec<Shard>,
}
impl Default for Props {
    fn default() -> Self {
        let mut items = vec![];
        let mut add = |x, z, yaw, kind| {
            items.push(Prop {
                p: pt(x, z),
                yaw,
                kind,
                broken: false,
            })
        };
        for k in [-1., 1.] {
            for i in 0..6 {
                add(
                    k * (boxue::MAST_X - 1.36),
                    -169. + 16. * i as f32,
                    if k < 0. { PI } else { 0. },
                    Kind::Bench,
                );
            }
        }
        for (x, z, a) in [
            (-392.6, 63., 0.),
            (-397.8, 27., 0.),
            (-21., -119., 0.),
            (16., -179., 0.),
            (-84., 59., 0.),
            (-406., 88., E),
            (-115., 99., E),
            (-23., 640., 0.),
            (8., 618., 0.),
            (81., 148., 0.),
            (-254., 460., 0.),
        ] {
            add(x, z, a, Kind::Barricade);
            for d in [-2.2, 2.2] {
                let p = pt(x, z) + dir(a) * d;
                add(p.x, p.y, a, Kind::Cone);
            }
        }
        Self {
            items,
            pieces: vec![],
        }
    }
}
impl Props {
    pub fn contacts_near(&self, p: Vec2, out: &mut Vec<traversal::Solid>) {
        for item in &self.items {
            if item.broken || item.p.distance_squared(p) > 16. * 16. {
                continue;
            }
            let mut area = |x, w, d, base, top| {
                out.push(traversal::Solid::new(
                    item.p + dir(item.yaw).perp() * x,
                    item.yaw,
                    pt(w, d),
                    base,
                    top,
                ));
            };
            match item.kind {
                Kind::Bench => {
                    area(0., 0.61, 2.4, 0.44, 0.5);
                    area(0.34, 0.066, 2.4, 0.63, 1.096);
                }
                Kind::Barricade => area(0., 1.98, 0.14, 0., 1.06),
                Kind::Cone => area(0., 0.3, 0.3, 0., 0.65),
            }
        }
    }
    pub fn step(&mut self, dt: f32) {
        for q in &mut self.pieces {
            if q.v == Vec3::ZERO {
                continue;
            }
            q.v.y -= 9.81 * dt;
            q.p += q.v * dt;
            q.rot += q.spin * dt;
            let floor = q.size.y * 0.5 + 0.032;
            if q.p.y <= floor {
                q.p.y = floor;
                q.v = vec3(q.v.x * 0.61, -q.v.y * 0.29, q.v.z * 0.61);
                q.spin *= -0.52;
                if q.v.y < 0.29 {
                    q.v = Vec3::ZERO;
                    q.rot = 0.;
                }
            }
        }
    }
    // At walking speed fixtures block movement. Test only approaching
    // contacts so a player can back away or move alongside a railing.
    pub fn blocks(&self, old: Vec2, new: Vec2, face: f32, car: bool, cycle: bool) -> bool {
        let (half, r) = if car {
            (1.47, 1.05)
        } else if cycle {
            (0.39, 0.39)
        } else {
            (0., 0.29)
        };
        self.items.iter().any(|item| {
            if item.broken || item.p.distance_squared(new) > 36. {
                return false;
            }
            let gap = |p: Vec2| {
                (-1..=1)
                    .map(|k| item.gap(p + dir(face) * (k as f32 * half)))
                    .fold(f32::INFINITY, f32::min)
            };
            let dist = gap(new);
            dist < r && dist < gap(old) - 0.000001
        })
    }
    pub fn strike(&mut self, old: Vec2, new: Vec2, v: Vec2, car: bool) -> bool {
        let mut hit = false;
        if v.length_squared() < 6.25 {
            return false;
        }
        for item in &mut self.items {
            if item.broken || new.distance_squared(item.p) > 36. {
                continue;
            }
            let radius = if car { 1.05 } else { 0.39 };
            let end = new + v.normalize() * if car { 1.47 } else { 0.39 };
            if !(0..=8).any(|i| item.gap(old.lerp(end, i as f32 / 8.)) < radius) {
                continue;
            }
            item.broken = true;
            hit = true;
            let mut rng = light::Seed(item.p.x.to_bits() ^ item.p.y.to_bits());
            for j in 0..8 {
                let (size, color) = match item.kind {
                    Kind::Bench => (
                        vec3(0.14, 0.075, 0.46 + rng.unit() * 0.6),
                        if j < 2 { 0x43484b } else { 0x906344 },
                    ),
                    Kind::Barricade => (
                        vec3(0.38 + rng.unit() * 0.36, 0.078, 0.12),
                        if j % 2 == 0 { 0xe9dbbd } else { 0xb95b29 },
                    ),
                    Kind::Cone => (
                        vec3(0.14, 0.074, 0.11),
                        if j < 3 { PAPER } else { 0xd56021 },
                    ),
                };
                self.pieces.push(Shard {
                    p: xyz(item.p, 0.47 + rng.unit() * 0.42),
                    v: xyz(
                        v * 0.24 + pt(rng.signed(), rng.signed()) * 2.6,
                        1.2 + rng.unit() * 2.4,
                    ),
                    color,
                    size,
                    spin: rng.signed() * 9.,
                    yaw: rng.unit() * PI,
                    rot: 0.,
                });
            }
        }
        hit
    }
    pub fn draw(&self, s: &mut Scene, eye: Vec2) {
        for item in &self.items {
            if item.broken || eye.distance_squared(item.p) > 105. * 105. {
                continue;
            }
            s.origin = xyz(item.p, 0.);
            s.yaw = item.yaw;
            match item.kind {
                Kind::Bench => {
                    for leg in [-0.91, 0.91] {
                        s.cube(0., 0.24, leg, 0.63, 0.48, 0.11, 0x403f3d);
                    }
                    for j in 0..5 {
                        s.cube(
                            (j as f32 - 2.) * 0.122,
                            0.47,
                            0.,
                            0.104,
                            0.06,
                            2.4,
                            0x795443,
                        );
                        s.cube(
                            0.34,
                            0.68 + j as f32 * 0.094,
                            0.,
                            0.066,
                            0.079,
                            2.4,
                            0x795443,
                        );
                    }
                }
                Kind::Cone => {
                    s.cube(0., 0.075, 0., 0.38, 0.095, 0.38, 0x333635);
                    for i in 0..5 {
                        let y = 0.125 + 0.116 * i as f32;
                        let r = 0.171 - i as f32 * 0.027;
                        s.rod(
                            Vec3::Y * y,
                            Vec3::Y * (y + 0.116),
                            r,
                            r - 0.027,
                            if i % 2 == 1 { PAPER } else { 0xe46927 },
                            10,
                        );
                    }
                }
                Kind::Barricade => {
                    for side in [-0.74, 0.74] {
                        s.cube(side, 0.12, 0., 0.19, 0.19, 0.61, 0x404449);
                        s.cube(side, 0.59, 0., 0.116, 1.06, 0.13, 0xd6c9b1);
                    }
                    for h in [0.56, 0.94] {
                        s.cube(0., h, 0., 1.98, 0.223, 0.12, 0xece0cd);
                        for i in -3..=3 {
                            let x = i as f32 * 0.28;
                            for z in [-0.064, 0.064] {
                                s.face(
                                    [
                                        vec3(x - 0.12, h - 0.11, z),
                                        vec3(x + 0.015, h - 0.11, z),
                                        vec3(x + 0.12, h + 0.11, z),
                                        vec3(x - 0.015, h + 0.11, z),
                                    ],
                                    c(0xce5523),
                                );
                            }
                        }
                    }
                }
            }
        }
        for piece in &self.pieces {
            if piece.p.xz().distance_squared(eye) > 85. * 85. {
                continue;
            }
            s.origin = piece.p;
            s.yaw = piece.yaw;
            let start = mark(s);
            let d = piece.size;
            s.cube(0., 0., 0., d.x, d.y, d.z, piece.color);
            pose(
                s,
                start,
                piece.p,
                Quat::from_rotation_x(piece.rot),
                Vec3::ZERO,
            );
        }
        s.origin = Vec3::ZERO;
        s.yaw = 0.;
    }
}

impl Game {
    // WASD sets a heading. Preserve momentum while steering and coasting.
    pub fn ride(&mut self, d: Vec2, boost: bool, braking: bool, road: bool, dt: f32) {
        let v = self.velocity.length();
        let top = match (road, self.scooter) {
            (true, false) => 9.5,
            (true, true) => 11.,
            (false, false) => 6.25,
            (false, true) => 7.5,
        } * if !boost {
            1.
        } else if road {
            1.5
        } else {
            1.65
        };
        let thrust = if boost { 4.3 } else { 2.85 } * if road { 1.38 } else { 1. };
        let braking_force = if braking {
            7.4 + (v - 6.25).max(0.) * 0.65
        } else {
            1.15 + 0.026 * v * v
        };
        if braking || d.length_squared() < 0.01 {
            self.velocity = self.velocity.normalize_or_zero() * (v - braking_force * dt).max(0.);
            return;
        }
        let heading = d.normalize();
        if v < 0.15 {
            self.velocity = heading * (v + thrust * dt);
            return;
        }
        let prev = self.velocity / v;
        let angle = prev.perp_dot(heading).atan2(prev.dot(heading));
        let grip = if road { 11.8 } else { 7.8 };
        let limit = (grip / v).min(4.6) * dt;
        let turn = angle.clamp(-limit, limit);
        let desired = top * (1. - (angle.abs() * 0.54).min(1.));
        let next = v + (desired - v).clamp(-6.4 * dt, thrust * dt);
        self.velocity = Vec2::from_angle(turn).rotate(prev) * next;
    }
}

fn bump_symbol(p: Vec2, d: Vec2) {
    let a = p - d;
    let b = p + d;
    draw_line(a.x, a.y, b.x, b.y, 4.5, c(INK));
    for k in [-0.68, 0., 0.68] {
        let a = p + d * (k - 0.15);
        let b = p + d * (k + 0.15);
        draw_line(a.x, a.y, b.x, b.y, 3., c(GOLD));
    }
}
fn post_symbol(p: Vec2) {
    draw_rectangle(p.x - 4.5, p.y - 4.5, 9., 9., WHITE);
    draw_rectangle(p.x - 3.5, p.y - 3.5, 7., 7., c(0x265894));
    draw_rectangle(p.x - 2., p.y - 2., 4., 1.6, WHITE);
}
pub fn draw_symbols(center: Vec2, k: f32, inside: impl Fn(Vec2) -> bool) {
    for h in HUMPS {
        if inside(h.p) {
            bump_symbol(
                center + h.p * k,
                dir(h.angle).perp() * (h.span * k * 0.5).max(4.2),
            );
        }
    }
    for p in POSTS {
        if inside(p) {
            post_symbol(center + p * k);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixtures_fit_the_roads_and_kiosk_doors_are_clear() {
        let scene = world();
        let w = &scene.walls;
        for (i, post) in POSTS.iter().enumerate() {
            assert!(clear(w, door(i), 0.32), "blocked door {i} {post:?}");
            assert_eq!(
                w.iter().filter(|b| b.hit(*post, 1.65)).count(),
                1,
                "overlapping kiosk {i} {post:?}"
            );
        }
        for h in HUMPS {
            assert!(clear(w, h.p, 1.1), "blocked hump {:?}", h.p);
            let n = dir(h.angle);
            for k in [-0.499, 0., 0.499] {
                let q = h.p + n.perp() * (k * h.span);
                assert!(
                    scene.roads.iter().any(|r| {
                        let d = r.b - r.a;
                        let m = r.a + d * ((q - r.a).dot(d) / d.length_squared()).clamp(0., 1.);
                        m.distance(q) < r.width * 0.5 && d.normalize().dot(n).abs() > 0.995
                    }),
                    "off road {q:?}"
                );
                assert!((ground(q) - RISE).abs() < 0.0001);
            }
            assert!(ground(h.p + n * (HALF + 0.01)) < 0.0001);
            assert_eq!(ground(h.p + n.perp() * (h.span * 0.5 + 0.01)), 0.);
            assert!((h.height(h.p + n * 0.1) - h.height(h.p - n * 0.1)).abs() < 0.0001);
        }
    }
    fn cycle_over(speed: f32, dt: f32) -> (f32, f32) {
        let mut sus = Suspension::default();
        let mut p = pt(-395.2, 70.);
        let mut ratio = 1.;
        let mut pitch: f32 = 0.;
        let mut rear = false;
        while p.y > 65. {
            let to = p - Vec2::Y * speed * dt;
            ratio *= sus.step(p, to, 0., dt, false, false);
            pitch = pitch.max(sus.pitch);
            rear |= pitch > 0.025 && sus.pitch < -0.02;
            assert_eq!(sus.roll, 0.);
            p = to;
        }
        assert!(rear && ratio < 1. && ratio > 0.7);
        for _ in 0..120 {
            sus.step(p, p, 0., 1. / 60., false, false);
        }
        assert!(sus.lift < 0.0001 && sus.pitch.abs() < 0.0001 && sus.pulse == 0.);
        (ratio, pitch)
    }
    #[test]
    fn both_axles_respond_in_order_and_rebound_settles() {
        let slow = cycle_over(2., 1. / 60.);
        let fast = cycle_over(10., 1. / 60.);
        let low_fps = cycle_over(10., 1. / 20.);
        assert!(fast.0 < slow.0);
        assert!((low_fps.0 - fast.0).abs() < 0.009);
        assert!((low_fps.1 - fast.1).abs() < 0.015);
    }
    #[test]
    fn tyre_radius_controls_first_contact() {
        let h = HUMPS[0];
        let p = h.p + dir(h.angle) * 0.22;
        assert!(h.support(p, 0.34) > h.support(p, 0.165));
        assert!(h.support(p, 0.165) >= h.height(p));
        assert!((h.support(h.p, 0.34) - RISE).abs() < 0.0001);
    }
    #[test]
    fn diagonal_car_roll_and_flat_bypass() {
        let mut sus = Suspension::default();
        let h = HUMPS[0];
        let angle = 0.48;
        let n = dir(angle);
        let a = h.p - n * 1.258 + n.perp() * 0.934;
        assert!(sus.step(a - n * 0.5, a, angle, 0.05, true, false) < 1.);
        assert!(sus.roll.abs() > 0.009 && sus.pitch > 0.009);
        let far = a + Vec2::X * 20.;
        let mut bypass = Suspension::default();
        assert_eq!(
            bypass.step(far, far + n * 1.15, angle, 0.05, true, false),
            1.
        );
        assert_eq!(bypass.lift, 0.);
    }
    #[test]
    fn debris_breaks_once_settles_and_resets() {
        let mut g = Game::default();
        let from = pt(-392.6, 63.83);
        let to = pt(-392.6, 63.34);
        assert!(g.props.blocks(from, to, 0., false, true));
        assert!(!g.props.blocks(to, from, 0., false, true));
        assert!(!g.props.strike(from, to, pt(0., -1.), false));
        assert!(g.props.strike(from, to, pt(0., -10.), false));
        assert!(!g.props.strike(from, to, pt(0., -10.), false));
        assert_eq!(g.props.pieces.len(), 8);
        assert!(!g.props.blocks(from, to, 0., false, true));
        for _ in 0..180 {
            g.props.step(1. / 60.);
        }
        assert!(
            g.props
                .pieces
                .iter()
                .all(|q| q.v == Vec3::ZERO && q.p.y > 0.)
        );
        assert!(Props::default().items.iter().all(|p| !p.broken));
    }
    #[test]
    fn road_speed_respects_roundabouts_paths_and_smooth_exits() {
        let s = world();
        for p in [pt(82., 210.), pt(4., 588.), pt(254., -196.), pt(-7., 562.)] {
            assert!(campus::on_road(&s, p), "{p:?}");
        }
        for p in [
            pt(89., 210.),
            pt(-7., 588.),
            pt(254., -213.),
            pt(144., -159.),
            START,
        ] {
            assert!(!campus::on_road(&s, p), "{p:?}");
        }
        for (scooter, fast, slow) in [(false, 9.5, 6.25), (true, 11., 7.5)] {
            let mut g = Game {
                scooter,
                ..Game::default()
            };
            for (road, boost, expected) in [
                (true, false, fast),
                (true, true, fast * 1.5),
                (false, false, slow),
            ] {
                for _ in 0..240 {
                    let v = g.velocity.length();
                    g.ride(-Vec2::Y, boost, false, road, 1. / 60.);
                    assert!((v - g.velocity.length()).abs() < 0.11);
                }
                assert!((g.velocity.length() - expected).abs() < 0.001);
            }
        }
    }
    #[test]
    fn bicycle_coasts_brakes_and_turns_gradually() {
        let mut g = Game::default();
        for _ in 0..180 {
            g.ride(-Vec2::Y, false, false, false, 1. / 60.);
        }
        let v = g.velocity.length();
        g.ride(Vec2::ZERO, false, false, false, 0.05);
        assert!(g.velocity.length() < v && g.velocity.length() > 5.);
        g.ride(Vec2::X, true, false, false, 0.05);
        assert!(g.velocity.x > 0. && g.velocity.y < -4.);
        for _ in 0..60 {
            g.ride(-Vec2::Y, true, true, false, 1. / 60.);
        }
        assert_eq!(g.velocity, Vec2::ZERO);
    }
}
