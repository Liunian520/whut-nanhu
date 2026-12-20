use super::*;
impl Scene {
    pub(crate) fn tailored(&mut self, points: [Vec3; 4], normals: [Vec3; 4], color: u32) {
        self.quad(points, c(color), 10.);
        let v = &mut self.parts.last_mut().unwrap().vertices;
        let first = v.len() - 4;
        let (a, b) = self.yaw.sin_cos();
        for (v, n) in v[first..].iter_mut().zip(normals) {
            v.normal = vec4(n.x * b - n.z * a, n.y, n.x * a + n.z * b, 10.);
        }
    }
    // Vary the section, not the light, at elbows, knees and gathered cuffs.
    fn sleeve(&mut self, start: Vec3, end: Vec3, profile: &[(f32, f32)], color: u32, sides: i32) {
        let axis = (end - start).normalize();
        let r = axis.cross(Vec3::X).normalize();
        let u = r.cross(axis);
        for j in 0..sides {
            let point = |i: i32, k: usize| {
                let (t, width) = profile[k];
                let theta = TAU * i as f32 / sides as f32;
                let v = r * theta.cos() + u * theta.sin();
                let ripple = (theta * 5. + t * 11.).sin();
                let p =
                    start.lerp(end, t) + v * width * (1. + 0.034 * ripple) + axis * 0.0045 * ripple;
                let dh = profile[(k + 1).min(profile.len() - 1)].1 - profile[k.saturating_sub(1)].1;
                let n = (v + axis * (ripple * 0.105 - dh * 3.)).normalize();
                (p, n)
            };
            for k in 1..profile.len() {
                let q = [
                    point(j, k - 1),
                    point(j + 1, k - 1),
                    point(j + 1, k),
                    point(j, k),
                ];
                self.tailored(q.map(|x| x.0), q.map(|x| x.1), color);
            }
        }
    }
    fn loft(&mut self, x: f32, rings: &[(f32, f32, f32, f32)], n: u32, sides: i32) {
        let sample = |j: usize, i: i32| {
            let (y, z, w, d) = rings[j];
            let a = TAU * i as f32 / sides as f32;
            let point =
                |(_, z, w, d): (f32, f32, f32, f32)| vec3(x + w * a.sin(), 0., z + d * a.cos());
            let l = rings[j.saturating_sub(1)];
            let h = rings[(j + 1).min(rings.len() - 1)];
            let tangent = vec3(w.max(0.01) * a.cos(), 0., -d.max(0.01) * a.sin());
            let normal = tangent
                .cross(point(h) - point(l) + Vec3::Y * (h.0 - l.0))
                .normalize_or_zero();
            (point((y, z, w, d)) + Vec3::Y * y, normal)
        };
        for j in 1..rings.len() {
            for i in 0..sides {
                let q = [
                    sample(j - 1, i),
                    sample(j - 1, i + 1),
                    sample(j, i + 1),
                    sample(j, i),
                ];
                self.tailored(q.map(|x| x.0), q.map(|x| x.1), n);
            }
        }
    }
}
pub fn person(s: &mut Scene, p: Vec2, y: f32, yaw: f32, walk: (f32, f32), ride: Ride, shirt: u32) {
    let bike = matches!(
        ride,
        Ride::Cycle(_) | Ride::CycleAction { .. } | Ride::Scooter | Ride::ScooterAction(_)
    );
    let action = match ride {
        Ride::Action(pose) | Ride::CycleAction { pose, .. } | Ride::ScooterAction(pose) => {
            Some(pose)
        }
        _ => None,
    };
    let police = shirt == incident::POLICE;
    let guard = shirt == incident::GUARD || police;
    let hero = shirt == 0xff673a;
    let shirt = match shirt {
        0xff673a => 0x8d4932,
        0xe06352 => 0x763636,
        0xf1c252 => 0xc2ae8e,
        0x2a90a7 => 0x36576a,
        0x7768bc => 0x3c3d49,
        n => n,
    };
    let pants = if shirt == 0x3c3d49 {
        0x948065
    } else {
        0x343a42
    };
    let skin = 0xd3a482;
    let (phase, weight) = if bike { (0., 0.) } else { walk };
    let blend = action.map_or(0., |pose| pose.blend());
    let bob = (1. - blend) * 0.047 * weight * (phase.cos().abs() - 0.46);
    let blend_limb = |walk: [Vec3; 3], pose: [Vec3; 3]| -> [Vec3; 3] {
        std::array::from_fn(|i| walk[i].lerp(pose[i], blend))
    };
    let detail = if hero { 24 } else { 8 };
    s.yaw = yaw;
    s.origin = xyz(p, 0.);

    s.origin.y = y + match ride {
        Ride::Walk | Ride::Ready(_) | Ride::Action(_) => 0.048,
        Ride::Scooter | Ride::ScooterAction(_) => 0.217,
        Ride::Cycle(_) | Ride::CycleAction { .. } => 0.061,
    };
    for side in [-1., 1.] {
        let a = if side > 0. { phase } else { phase + PI };
        let tilt = if bike {
            side * 0.15
        } else {
            0.327 * weight * a.sin() + side * 0.032 * (1. - weight)
        };
        let lift = 0.205 * weight * (-a.cos()).max(0.);
        let x = side * (0.116 - 0.019 * weight) + 0.014 * weight * a.cos();
        let (tilt, lift) = match ride {
            Ride::Cycle(spin) | Ride::CycleAction { spin, .. } => (
                -0.054 + side * 0.156 * (spin * 0.54).sin(),
                0.306 + side * 0.156 * (spin * 0.54).cos(),
            ),
            _ => (tilt, lift),
        };
        let ankle = vec3(x, 0.122 + lift, tilt);
        let knee = vec3(
            x,
            0.49 + bob + lift * 0.64,
            tilt * 0.49 - 0.025 - lift * 0.74,
        );
        let hip = vec3(side * 0.094, 0.878 + bob, tilt * 0.102);
        let knee = if matches!(ride, Ride::Cycle(_) | Ride::CycleAction { .. }) {
            let d = ankle - hip;
            (ankle + hip) * 0.5
                + vec3(0., -d.z, d.y).normalize_or_zero()
                    * (0.411_f32.powi(2) - d.length_squared() * 0.25)
                        .max(0.)
                        .sqrt()
        } else {
            knee
        };
        let [hip, knee, ankle] = action.map_or([hip, knee, ankle], |pose| {
            blend_limb([hip, knee, ankle], pose.leg(side, a, weight))
        });
        let (x, lift, tilt) = (ankle.x, ankle.y - 0.122, ankle.z);
        if hero {
            s.sleeve(
                hip,
                knee,
                &[
                    (0., 0.11),
                    (0.19, 0.111),
                    (0.51, 0.098),
                    (0.75, 0.088),
                    (0.876, 0.091),
                    (0.94, 0.082),
                    (1.05, 0.084),
                ],
                pants,
                detail,
            );
            s.sleeve(
                knee,
                ankle,
                &[
                    (-0.08, 0.083),
                    (0.035, 0.086),
                    (0.11, 0.078),
                    (0.17, 0.086),
                    (0.36, 0.089),
                    (0.69, 0.075),
                    (0.78, 0.08),
                    (0.85, 0.066),
                    (0.91, 0.072),
                    (0.99, 0.063),
                ],
                pants,
                detail,
            );
            s.rod(
                hip + Vec3::X * side * 0.106,
                knee + Vec3::X * side * 0.083,
                0.003,
                0.003,
                0x605e5a,
                5,
            );
        } else {
            s.rod(hip, knee, 0.108, 0.078, pants, detail);
            s.rod(knee, ankle, 0.079, 0.055, pants, detail);
        }
        s.ball(knee, vec3(0.078, 0.086, 0.083), pants);

        let hem = ankle.lerp(knee, 0.08);
        s.rod(ankle, hem, 0.059, 0.061, 0x202833, detail);
        let shoe = 0xc9c6b9;
        let shoe_mark = street::mark(s);
        if hero {
            s.loft(
                x,
                &[
                    (lift - 0.014, tilt - 0.061, 0.061, 0.147),
                    (lift + 0.017, tilt - 0.061, 0.069, 0.152),
                    (lift + 0.042, tilt - 0.061, 0.067, 0.151),
                ],
                0xe7e3d9,
                detail,
            );
            s.loft(
                x,
                &[
                    (lift - 0.022, tilt - 0.06, 0.063, 0.144),
                    (lift - 0.009, tilt - 0.06, 0.067, 0.148),
                ],
                0x514b44,
                detail,
            );
            for j in 0..3 {
                s.cube(
                    x,
                    lift + 0.092 + j as f32 * 0.01,
                    tilt - 0.122 + j as f32 * 0.023,
                    0.094,
                    0.009,
                    0.009,
                    0xe8e5d9,
                );
            }
        }
        s.loft(
            x,
            &[
                (lift, tilt - 0.055, 0.056, 0.125),
                (lift + 0.036, tilt - 0.055, 0.066, 0.142),
                (lift + 0.082, tilt - 0.055, 0.063, 0.137),
                (lift + 0.13, tilt, 0.059, 0.082),
                (lift + 0.14, tilt, 0.041, 0.06),
            ],
            shoe,
            detail,
        );
        s.cube(x, lift + 0.082, tilt + 0.075, 0.064, 0.024, 0.018, 0x923c2b);
        if let Some(pose) = action {
            pose.shoe(s, shoe_mark, ankle, yaw);
        }
        let shoulder = vec3(0.184 * side, 1.363 + bob, -0.028 - tilt * 0.103);
        let elbow = vec3(
            0.246 * side,
            1.105 + bob,
            if bike { -0.12 } else { 0.024 - tilt * 0.52 },
        );
        let hand = vec3(
            side * 0.266,
            if bike {
                0.974
            } else {
                0.835 + bob + 0.17 * weight
            },
            if bike { -0.446 } else { -0.066 - tilt * 0.97 },
        );
        let [shoulder, elbow, hand] = action.map_or([shoulder, elbow, hand], |pose| {
            blend_limb([shoulder, elbow, hand], pose.arm(side, a, weight))
        });
        if hero {
            s.sleeve(
                shoulder,
                elbow,
                &[
                    (-0.09, 0.091),
                    (0.14, 0.098),
                    (0.53, 0.092),
                    (0.72, 0.081),
                    (0.8, 0.087),
                    (0.88, 0.078),
                    (1.06, 0.08),
                ],
                shirt,
                detail,
            );
        } else {
            s.rod(shoulder, elbow, 0.096, 0.074, shirt, detail);
        }
        s.ball(shoulder, vec3(0.098, 0.09, 0.102), shirt);
        s.ball(elbow, Vec3::splat(0.074), shirt);
        let wrist = hand.lerp(elbow, 0.20);
        if hero {
            s.sleeve(
                elbow,
                wrist,
                &[
                    (-0.06, 0.078),
                    (0.09, 0.079),
                    (0.21, 0.085),
                    (0.33, 0.079),
                    (0.48, 0.075),
                    (0.69, 0.071),
                    (0.79, 0.075),
                    (0.89, 0.067),
                    (0.97, 0.072),
                    (1., 0.057),
                ],
                shirt,
                detail,
            );
            s.rod(
                wrist,
                wrist.lerp(hand, 0.36),
                0.057,
                0.052,
                0x653925,
                detail,
            );
            for j in 0..4 {
                let tip = hand
                    + vec3(
                        -side * 0.012,
                        -0.085 + (j as f32 - 1.4).abs() * 0.012,
                        (j as f32 - 1.5) * 0.018,
                    );
                s.rod(hand, tip, 0.014, 0.009, skin, 7);
            }
            s.ball(
                hand + vec3(-0.031 * side, -0.004, -0.03),
                vec3(0.017, 0.046, 0.019),
                skin,
            );
        } else {
            s.rod(elbow, wrist, 0.076, 0.058, shirt, detail);
        }
        s.rod(
            wrist,
            wrist.lerp(hand, 0.38),
            0.052,
            0.048,
            0x2b3033,
            detail,
        );
        s.ball(hand, vec3(0.05, 0.076, 0.043), skin);
        let held = match ride {
            Ride::Ready(weapon) => Some((weapon, 0.)),
            Ride::Action(pose) => pose.held(),
            _ => None,
        };
        if side > 0.
            && let Some((weapon, k)) = held
        {
            match weapon {
                incident::Weapon::Stick => {
                    let direction = traversal::Pose::stick_direction(k);
                    let slide = action.map_or(0., |pose| pose.grip_slide());
                    let grip = hand + vec3(0.02, -0.01, 0.02) - direction * slide;
                    let tip = grip + direction * 0.83;
                    s.rod(grip, tip, 0.035, 0.027, 0x74472e, 8);
                    s.cube(tip.x, tip.y, tip.z, 0.065, 0.034, 0.065, 0x9b6b45);
                }
                incident::Weapon::Stone => {
                    // Release the stone near the end of the throw rather
                    // than keeping it glued to the palm through recovery.
                    if k < weapon.impact() {
                        let stone = hand + vec3(-0.03, 0.02, -0.03);
                        s.ball(stone, Vec3::splat(0.077), 0x746e64);
                    }
                }
            }
        }
    }
    if let Ride::Cycle(spin) | Ride::CycleAction { spin, .. } = ride {
        let origin = s.origin;
        bicycle(s, spin);
        s.origin = origin;
    } else if bike {
        s.cube(0., 0., 0., 0.21, 0.081, 1.27, 0x21272b);
        for z in [-0.59, 0.59] {
            let p = vec3(0., -0.027, z);
            s.rod(
                p - Vec3::X * 0.054,
                p + Vec3::X * 0.054,
                0.165,
                0.165,
                0x202224,
                16,
            );
            s.ball(p, vec3(0.07, 0.15, 0.15), 0x4b5257);
        }
        s.rod(
            vec3(0., 0., -0.56),
            vec3(0., 0.99, -0.45),
            0.042,
            0.034,
            0x334047,
            12,
        );
        s.rod(
            vec3(-0.355, 0.98, -0.45),
            vec3(0.355, 0.98, -0.45),
            0.024,
            0.024,
            INK,
            10,
        );
        s.cube(0., 0.97, -0.49, 0.12, 0.12, 0.12, GOLD);
        s.cube(0., 0.144, 0.64, 0.14, 0.05, 0.045, 0xff4128);
    }
    let torso = street::mark(s);
    s.origin.y += bob;
    s.yaw += phase.sin() * weight * (1. - blend) * 0.145;
    if hero {
        s.loft(
            0.,
            &[
                (0.871, 0., 0.19, 0.134),
                (0.883, 0., 0.207, 0.146),
                (0.918, 0., 0.208, 0.144),
            ],
            0x663925,
            detail,
        );
        for k in [-1., 1.] {
            s.rod(
                vec3(k * 0.195, 1.38, 0.012),
                vec3(k * 0.206, 1.18, 0.072),
                0.004,
                0.006,
                0xb26546,
                6,
            );
            s.rod(
                vec3(k * 0.167, 1.092, -0.07),
                vec3(k * 0.139, 0.963, -0.105),
                0.009,
                0.008,
                0x663925,
                6,
            );
        }
        s.rod(
            vec3(0., 0.91, -0.149),
            vec3(0., 1.403, -0.159),
            0.009,
            0.012,
            0x522f22,
            8,
        );
    }
    s.loft(
        0.,
        &[
            (0.79, 0., 0.18, 0.118),
            (0.86, 0., 0.21, 0.14),
            (0.99, 0., 0.192, 0.13),
        ],
        pants,
        detail,
    );
    s.loft(
        0.,
        &[
            (0.889, 0., 0.195, 0.14),
            (0.926, 0., 0.211, 0.154),
            (0.956, 0., 0.197, 0.14),
            (0.993, 0.004, 0.211, 0.143),
            (1.028, -0.003, 0.198, 0.137),
            (1.05, 0., 0.204, 0.143),
            (1.10, 0., 0.184, 0.126),
            (1.25, -0.012, 0.209, 0.146),
            (1.39, -0.026, 0.237, 0.131),
            (1.454, -0.026, 0.168, 0.116),
            (1.48, -0.029, 0.071, 0.066),
        ],
        shirt,
        detail,
    );
    s.rod(
        vec3(0., 1.397, -0.032),
        vec3(0., 1.605, -0.044),
        0.079,
        0.069,
        skin,
        detail,
    );
    s.loft(
        0.,
        &[
            (1.338, 0.07, 0.12, 0.08),
            (1.435, 0.035, 0.183, 0.157),
            (1.501, 0.025, 0.155, 0.124),
            (1.519, 0., 0.109, 0.087),
        ],
        shirt,
        detail,
    );
    let head = street::mark(s);
    s.loft(
        0.,
        &[
            (1.508, -0.108, 0.034, 0.059),
            (1.54, -0.072, 0.077, 0.106),
            (1.619, -0.059, 0.092, 0.117),
            (1.724, -0.052, 0.092, 0.111),
            (1.79, -0.05, 0.024, 0.029),
        ],
        skin,
        detail,
    );
    for a in [-1., 1.] {
        s.ball(
            vec3(a * 0.092, 1.615, -0.031),
            vec3(0.018, 0.034, 0.021),
            skin,
        );
        s.ball(
            vec3(a * 0.039, 1.64, -0.166),
            vec3(0.015, 0.006, 0.008),
            0x302321,
        );
        s.rod(
            vec3(a * 0.024, 1.658, -0.168),
            vec3(a * 0.059, 1.66, -0.154),
            0.005,
            0.004,
            0x433535,
            5,
        );
    }
    s.ball(vec3(0., 1.605, -0.174), vec3(0.013, 0.022, 0.02), 0xd89972);
    s.ball(vec3(0., 1.564, -0.177), vec3(0.028, 0.004, 0.005), 0x975c49);
    s.loft(
        0.,
        &[
            (1.568, 0.027, 0.074, 0.043),
            (1.647, 0.003, 0.105, 0.073),
            (1.693, -0.044, 0.105, 0.134),
            (1.755, -0.042, 0.101, 0.126),
            (1.80, -0.042, 0.054, 0.077),
            (1.813, -0.042, 0., 0.),
        ],
        0x251f1b,
        detail,
    );
    if hero {
        for j in 0..41 {
            let t = j as f32 * 2.4;
            let h = (j as f32 * 0.84).sin();
            let p = vec3(t.sin() * 0.088, 1.696 + h * 0.038, -0.043 + 0.113 * t.cos());
            s.rod(
                p + vec3(-0.016, 0.032, 0.),
                p + vec3(0.012, -0.022, 0.014),
                0.016,
                0.001,
                0x272523,
                6,
            );
        }
        for side in [-1., 1.] {
            let ear = vec3(0.098 * side, 1.608, -0.045);
            s.ball(ear, vec3(0.009, 0.015, 0.009), 0xe6e4dd);
            s.rod(
                ear,
                ear + vec3(0.004 * side, -0.025, 0.004),
                0.005,
                0.004,
                0xe6e4dd,
                6,
            );
        }
    }
    if guard || shirt == 0x36576a {
        s.loft(
            0.,
            &[
                (1.696, -0.046, 0.117, 0.148),
                (1.75, -0.046, 0.115, 0.142),
                (1.802, -0.042, 0.085, 0.105),
                (1.828, -0.04, 0., 0.),
            ],
            0x374148,
            detail,
        );
        s.ball(vec3(0., 1.706, -0.194), vec3(0.126, 0.015, 0.082), 0x343e44);
        s.cube(0., 1.719, 0.102, 0.087, 0.02, 0.012, 0x191c1d);
        s.cube(0., 1.719, 0.11, 0.017, 0.018, 0.004, 0xb19a6e);
    }
    let long_hair = shirt == 0x763636 || shirt == 0xe8eadb;
    if long_hair {
        s.ball(vec3(0., 1.554, 0.075), vec3(0.152, 0.222, 0.107), 0x302621);
    }
    if let Some(pose) = action {
        pose.head(s, head, yaw);
    }
    if guard {
        for side in [-1., 1.] {
            s.rod(
                vec3(side * 0.122, 1.404, -0.11),
                vec3(side * 0.119, 1.075, -0.104),
                0.028,
                0.022,
                if police { 0x6ea1ca } else { 0xc7cb53 },
                6,
            );
            s.cube(side * 0.096, 1.235, -0.161, 0.082, 0.038, 0.022, 0xe0e1cf);
        }
        s.loft(
            0.,
            &[(1.058, 0., 0.207, 0.158), (1.117, 0., 0.201, 0.148)],
            if police { 0x151e2c } else { 0xc9ce67 },
            12,
        );
        s.cube(0., 1.72, -0.191, 0.04, 0.042, 0.011, 0xe8cb86);
    } else if !long_hair {
        backpack(s, hero, detail);
    }
    // Apply the same motion to every torso, including uniforms and hair.
    if let Some(pose) = action {
        pose.torso(s, torso, yaw);
    }
}
fn backpack(s: &mut Scene, hero: bool, detail: i32) {
    let bag = 0x21282b;
    for a in [-1., 1.] {
        s.rod(
            vec3(a * 0.137, 1.422, 0.14),
            vec3(a * 0.15, 1.455, -0.072),
            0.033,
            0.031,
            bag,
            8,
        );
        s.rod(
            vec3(a * 0.15, 1.455, -0.072),
            vec3(a * 0.16, 1.122, -0.128),
            0.034,
            0.027,
            bag,
            8,
        );
    }
    s.loft(
        0.,
        &[
            (0.962, 0.18, 0., 0.),
            (0.988, 0.181, 0.164, 0.091),
            (1.082, 0.19, 0.18, 0.106),
            (1.327, 0.18, 0.169, 0.089),
            (1.405, 0.15, 0.128, 0.078),
            (1.432, 0.14, 0., 0.),
        ],
        bag,
        detail,
    );
    s.loft(
        0.,
        &[
            (1.01, 0.247, 0.082, 0.05),
            (1.046, 0.25, 0.148, 0.071),
            (1.167, 0.25, 0.137, 0.068),
            (1.193, 0.241, 0.124, 0.045),
        ],
        0x3b4344,
        detail,
    );
    if hero {
        for k in [-1., 1.] {
            s.rod(
                vec3(k * 0.141, 1.421, 0.116),
                vec3(k * 0.192, 1.121, 0.051),
                0.027,
                0.024,
                0x232629,
                10,
            );
            s.rod(
                vec3(k * 0.192, 1.121, 0.051),
                vec3(k * 0.132, 1.008, 0.21),
                0.021,
                0.03,
                0x272c2d,
                10,
            );
            s.loft(
                0.155 * k,
                &[
                    (1.04, 0.188, 0.028, 0.043),
                    (1.123, 0.19, 0.036, 0.052),
                    (1.189, 0.185, 0.033, 0.048),
                ],
                0x303536,
                12,
            );
            let zip = |i: i32| {
                let a = i as f32 * PI / 36.;
                vec3(
                    k * 0.156 * a.cos(),
                    1.187 + 0.204 * a.sin(),
                    0.221 + 0.016 * a.cos(),
                )
            };
            for j in 0..18 {
                s.rod(zip(j), zip(j + 1), 0.0035, 0.0035, 0x81796a, 5);
            }
            s.cube(k * 0.088, 1.09, 0.307, 0.012, 0.114, 0.016, 0x24292b);
        }
        s.cube(0., 1.228, 0.279, 0.209, 0.012, 0.018, 0x8a8a78);
    }
    s.cube(0., 1.281, 0.271, 0.081, 0.044, 0.006, 0xb4895e);
    s.cube(0., 1.282, 0.275, 0.054, 0.01, 0.004, 0x46372b);
    s.cube(0., 1.163, 0.316, 0.18, 0.009, 0.009, 0x1c2226);
    s.cube(0.077, 1.141, 0.32, 0.01, 0.044, 0.011, 0xc6b693);
}

#[derive(Clone, Copy)]
pub enum Ride {
    Walk,
    Ready(incident::Weapon),
    Action(traversal::Pose),
    CycleAction { spin: f32, pose: traversal::Pose },
    ScooterAction(traversal::Pose),
    Scooter,
    Cycle(f32),
}
// Local forward is -Z. The kinematic leg solution and crank use the
// same phase so both shoes follow their respective pedals.
fn bicycle(s: &mut Scene, spin: f32) {
    s.origin.y = 0.022;
    let frame = 0x236974;
    for z in [-0.59, 0.59] {
        let center = vec3(0., 0.34, z);
        let radial = |a: f32| vec3(0., a.sin(), a.cos());
        for i in 0..32 {
            let a = TAU * i as f32 / 32. + spin;
            let b = a + TAU / 32.;
            let u = radial(a);
            let v = radial(b);
            for (r, x, r2, x2, n) in [
                (0.304, -0.027, 0.339, -0.019, 0x212529),
                (0.339, -0.019, 0.339, 0.019, 0x272829),
                (0.339, 0.019, 0.304, 0.027, 0x242629),
                (0.304, 0.027, 0.29, 0.016, 0xacb4b2),
                (0.29, 0.016, 0.29, -0.016, 0x6a777b),
                (0.29, -0.016, 0.304, -0.027, 0xb8b9b2),
            ] {
                let p = center + Vec3::X * x;
                let q = center + Vec3::X * x2;
                s.face([p + u * r, p + v * r, q + v * r2, q + u * r2], c(n));
            }
            if i % 2 == 0 {
                s.rod(center, center + u * 0.30, 0.003, 0.002, 0x999c9d, 3);
            }
            if i % 16 == 0 {
                s.rod(
                    center + u * 0.22,
                    center + u * 0.272,
                    0.01,
                    0.011,
                    0xe9b156,
                    5,
                );
            }
        }
        s.rod(
            center - Vec3::X * 0.062,
            center + Vec3::X * 0.062,
            0.05,
            0.05,
            0x373d40,
            12,
        );
    }
    let crank = vec3(0., 0.312, -0.11);
    let seat = vec3(0., 0.83, 0.021);
    let head = vec3(0., 0.86, -0.495);
    for k in [-1., 1.] {
        let rear = vec3(k * 0.046, 0.34, 0.59);
        s.rod(rear, seat, 0.013, 0.015, frame, 7);
        s.rod(rear, crank, 0.014, 0.017, frame, 7);
        s.rod(
            vec3(k * 0.046, 0.34, -0.59),
            head,
            0.018,
            0.021,
            0x485459,
            7,
        );
        let a = spin * 0.54;
        let pedal = crank + vec3(k * 0.121, k * 0.156 * a.cos(), k * 0.156 * a.sin());
        s.rod(crank, pedal, 0.017, 0.017, 0x5c6260, 7);
        s.cube(pedal.x, pedal.y, pedal.z, 0.126, 0.021, 0.085, 0x323436);
        s.rod(
            vec3(k * 0.22, 1.04, -0.445),
            vec3(k * 0.347, 1.04, -0.445),
            0.024,
            0.024,
            0x23272c,
            8,
        );
        s.rod(
            vec3(k * 0.049, 0.34, 0.59),
            vec3(k * 0.049, 0.712, 0.515),
            0.008,
            0.008,
            0x455859,
            5,
        );
    }
    s.rod(crank, seat, 0.034, 0.024, frame, 10);
    s.rod(crank, head, 0.047, 0.034, frame, 10);
    s.rod(head, vec3(0., 1.04, -0.445), 0.023, 0.019, 0x949b9d, 10);
    s.rod(
        vec3(-0.25, 1.04, -0.445),
        vec3(0.25, 1.04, -0.445),
        0.017,
        0.017,
        0xb1b7b7,
        10,
    );
    s.ball(seat, vec3(0.109, 0.049, 0.159), 0x29292c);
    s.cube(0., 0.72, 0.54, 0.194, 0.032, 0.36, 0x455658);
    s.cube(0., 0.701, 0.734, 0.112, 0.052, 0.03, 0xbf4329);
    s.cube(0., 0.814, -0.621, 0.297, 0.025, 0.247, 0x283237);
    for i in -4..=4 {
        for k in [-1., 1.] {
            let p = vec3(0.034 * i as f32, 0.815, -0.62 + 0.12 * k);
            s.rod(p, p + vec3(0., 0.15, 0.015 * k), 0.005, 0.005, 0x34383b, 4);
        }
    }
    s.cube(0., 0.959, -0.62, 0.32, 0.021, 0.29, 0x3e4749);
    s.cube(0., 0.77, -0.69, 0.121, 0.074, 0.075, 0xf8edcb);
}
