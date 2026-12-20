//! Short-lived responses to water entry and contact impulses. Local state is
//! discarded with Motion on travel, so a splash cannot follow a teleport.
use super::*;

#[derive(Default)]
pub struct Effects {
    pub stroke: f32,
    pub pace: f32,
    pub sink: f32,
    trim: f32,
    splash: Vec4, // center, elapsed, strength
    impact: Vec3,
    normal: Vec2,
    impulse: f32,
    age: f32,
}

impl Effects {
    pub fn tick(&mut self, dt: f32) {
        self.age += dt;
        self.splash.z += dt;
        if self.age > 1.0 {
            self.impulse = 0.;
        }
        if self.splash.z > 1.8 {
            self.splash = Vec4::ZERO;
        }
    }
    pub fn hit(&mut self, at: Vec3, normal: Vec2, speed: f32) {
        if speed < 2.2 || (self.impulse > 0. && self.age < 0.18) {
            return;
        }
        self.age = 0.;
        self.impact = at;
        self.normal = normal;
        self.impulse = (speed / 14.).clamp(0.18, 1.25);
    }
    pub fn shake(&self) -> Vec3 {
        let k = self.impulse * (-7. * self.age).exp();
        let t = 56. * self.age;
        xyz(
            self.normal * (0.18 * k * t.sin()),
            0.09 * k * (t * 1.53).sin(),
        )
    }
    pub fn ring(&self) -> Vec4 {
        self.splash
    }
    fn enter(&mut self, p: Vec2, k: f32) {
        self.splash = vec4(p.x, p.y, 0., k);
    }
    pub fn swim(&mut self, dt: f32, p: Vec2, speed: f32, depth: f32, old: f32, fall: f32) {
        self.tick(dt);
        self.sink = 0.;
        self.trim = 0.;
        if old < 0.13 && depth >= 0.13 {
            self.enter(p, 0.28 + (fall * 0.075 + speed * 0.065).min(0.9));
        }
        let target = if depth > 0.38 {
            (speed / 1.15).min(1.)
        } else {
            0.
        };
        self.pace += (target - self.pace) * (1. - (-6. * dt).exp());
        self.stroke = (self.stroke + dt * (2.9 + speed.min(2.8) * 1.9)) % TAU;
    }
    fn ride(&mut self, dt: f32, p: Vec2, axis: Vec2, car: bool, velocity: Vec2, level: f32) -> f32 {
        self.tick(dt);
        let a = axis * if car { 1.38 } else { 0.55 };
        let wet = |q| if level > 0.01 { 0. } else { lake::depth(q) };
        let (front, rear) = (wet(p + a), wet(p - a));
        let depth = (front + rear + 2. * wet(p)) * 0.25;
        let speed = velocity.length();
        let nose = if velocity.dot(axis) >= 0. {
            p + a
        } else {
            p - a
        };
        if front.max(rear) > 0.11 && self.sink < 0.045 && self.splash.w == 0. && speed > 0.6 {
            self.enter(nose, (0.56 + speed * 0.085).min(1.85));
        }
        let rate = 1. - (-dt * 5.2).exp();
        self.sink += ((if car { 1.12 } else { 0.88 }) * depth - self.sink) * rate;
        self.trim += ((rear - front) * 0.245 - self.trim) * rate;
        if depth < 0.002 && self.sink < 0.01 {
            self.sink = 0.;
            self.trim = 0.;
        }
        depth
    }
    pub fn vehicle_pose(&self, s: &mut Scene, mark: street::Mark, g: &Game) {
        let (p, face, h, t) = (g.p, g.face, g.h, g.time);
        let forward = dir(face);
        // The rider pitches forward above the saddle, then settles back. The
        // smooth height weighting leaves wheels, pedals and grips in place.
        if g.bike && self.impulse > 0. && self.age < 0.7 && self.sink < 0.01 {
            let bend = self.impulse * (self.age * 12.).sin() * (-4.8 * self.age).exp();
            for (i, m) in s.parts[mark.0..].iter_mut().enumerate() {
                for v in m.vertices.iter_mut().skip(if i == 0 { mark.1 } else { 0 }) {
                    let mix = ((v.position.y - 1.18) / 0.64).clamp(0., 1.);
                    let rot = Quat::from_axis_angle(xyz(forward.perp(), 0.), -0.42 * bend * mix);
                    let pivot = xyz(p, 1.1);
                    v.position = pivot + rot * (v.position - pivot);
                    v.normal = (rot * v.normal.truncate()).extend(v.normal.w);
                }
            }
        }
        // Compress the bumper or leading fork locally while the suspension
        // rocks back. Keep the tyres and contact patch on the road.
        if self.impulse > 0. && self.age < 0.5 {
            let amount = self.impulse * (-7.5 * self.age).exp() * 0.24;
            for (i, m) in s.parts[mark.0..].iter_mut().enumerate() {
                for vertex in m.vertices.iter_mut().skip(if i == 0 { mark.1 } else { 0 }) {
                    let v = &mut vertex.position;
                    let d = v.xz() - self.impact.xz();
                    let k = (1. - d.length_squared() / 1.55).max(0.)
                        * (v.y / 0.42).clamp(0., 1.)
                        * (1.42 - v.y).clamp(0., 1.);
                    *v += xyz(self.normal, 0.26) * amount * k;
                }
            }
        }
        // Sample the actual wheelbase. The banking term keeps both sides
        // of the chassis planted when crossing the garden slope obliquely.
        let pitch_at = |axis: Vec2, span: f32| {
            let ground = |q| {
                lake::deck(q) + boxue::grade(q) + campus::grade(q) + residence::courtyard_height(q)
            };
            ((ground(p + axis * span) - ground(p - axis * span)) / (span * 2.)).atan()
        };
        let slope = pitch_at(forward, if g.driving { 1.28 } else { 0.61 });
        let bank = if g.driving {
            pitch_at(forward.perp(), 0.88)
        } else {
            0.
        };
        let bob = self.sink * (t * 3.9).sin() * 0.033;
        let pulse = self.impulse * (self.age * 23.).sin() * (-5.8 * self.age).exp();
        let pitch = self.trim + slope + 0.18 * pulse * self.normal.dot(forward);
        let roll = bank
            + self.sink * (t * 2.7).cos() * 0.033
            + 0.22 * pulse * self.normal.dot(forward.perp());
        let rotation = Quat::from_axis_angle(xyz(forward.perp(), 0.), pitch)
            * Quat::from_axis_angle(xyz(-forward, 0.), roll);
        street::pose(
            s,
            mark,
            xyz(p, 0.45),
            rotation,
            Vec3::Y * (h - self.sink + bob + 0.16 * pulse.abs()),
        );
    }
    pub fn draw(&self, s: &mut Scene, g: &Game) {
        s.yaw = 0.;
        s.origin = Vec3::ZERO;
        let mut rng = light::Seed(32927);
        // Ballistic droplets expand from the point of entry, independent of the mover.
        if self.splash.w > 0. {
            let a = self.splash.z;
            for i in 0..156 {
                let d = dir(i as f32 * 2.4);
                let v = (1.1 + rng.unit() * 3.15) * self.splash.w.sqrt();
                let h = (1.2 + rng.unit() * 3.3) * self.splash.w.sqrt();
                let q = xyz(
                    self.splash.xy() + d * (0.14 + a * v),
                    0.045 + a * (h - 4.905 * a),
                );
                if q.y < 0.04 {
                    continue;
                }
                let r = (0.006 + 0.017 * rng.unit()) * self.splash.w.sqrt();
                s.rod(
                    q,
                    q + xyz(d * v, h - 9.81 * a) * 0.026,
                    r,
                    r * 0.55,
                    0xd2ece9,
                    4,
                );
            }
        }
        if g.motion.water > 0.05 && g.velocity.length() > 0.37 {
            let car = g.driving;
            let unit = g.velocity.normalize_or_zero();
            for side in [-1., 1.] {
                for j in 0..22 {
                    let t = (g.time * (1.7 + 0.3 * rng.unit()) + j as f32 * 0.618).fract();
                    let power = if car {
                        (g.velocity.length() / 10.).min(1.4)
                    } else {
                        0.22 * g.motion.fx.pace + 0.07
                    };
                    let q = g.p
                        + unit * (if car { 1.38 } else { 0.34 } - t * (0.83 + power))
                        + unit.perp()
                            * side
                            * ((if car { 0.92 } else { 0.27 }) + t * (0.28 + rng.unit() * power));
                    let h = 0.04 + t * (1. - t) * power * (0.45 + rng.unit() * 1.95);
                    let r = 0.005 + 0.021 * rng.unit();
                    s.rod(
                        xyz(q, h),
                        xyz(q - unit * r * 1.6, h + 0.014),
                        r,
                        0.006,
                        0xc1ddd9,
                        4,
                    );
                }
            }
        }
        if g.incident.is_none() && self.impulse > 0. && self.age < 0.59 {
            let t = self.age;
            for i in 0..29 {
                let v = xyz(
                    self.normal * (0.4 + rng.unit() * 3.) + self.normal.perp() * rng.signed() * 4.,
                    rng.unit() * 3.3,
                ) * self.impulse.sqrt();
                let q = self.impact + v * t - Vec3::Y * 4.905 * t * t;
                if q.y < 0.04 {
                    continue;
                }
                let color = if i % 3 == 0 && t < 0.23 {
                    0xffce70
                } else {
                    0x958f84
                };
                s.rod(
                    q,
                    q + (v - Vec3::Y * 9.81 * t) * 0.045,
                    0.019,
                    0.005,
                    color,
                    4,
                );
            }
        }
    }
}

impl Game {
    pub fn wet_vehicle(&mut self, dt: f32) {
        let m = &mut self.motion;
        m.water = m.fx.ride(
            dt,
            self.p,
            dir(self.face),
            self.driving,
            self.velocity,
            self.h,
        );
        // Water resistance grows with speed. The motor cuts out at depth,
        // so a fast approach carries momentum rather than becoming a boat.
        let drag = m.water * (1.7 + 0.115 * self.velocity.length() + 1.7 * m.water);
        self.velocity *= (-drag * dt).exp();
        if m.water >= 0.72 && self.velocity.length() < 0.16 {
            self.velocity = Vec2::ZERO;
        }
    }
}
