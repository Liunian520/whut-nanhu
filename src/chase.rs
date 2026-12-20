//! Third-person heading. Only the player's look input can steer an existing
//! movement command. Feeding auto-rotation back into WASD makes a held
//! diagonal describe a circle.
use super::*;

#[derive(Default)]
pub(crate) struct Chase {
    pub free: bool,
    keys: Vec2,
    basis: f32,
    delay: f32,
}

impl Chase {
    pub fn reset(&mut self) {
        self.keys = Vec2::ZERO;
        self.delay = 0.;
    }

    pub fn direction(&mut self, keys: Vec2, yaw: f32, look: f32, manual: bool, dt: f32) -> Vec2 {
        self.delay = if manual {
            1.1
        } else {
            (self.delay - dt).max(0.)
        };
        if self.free || self.keys != keys {
            self.basis = yaw;
        } else {
            self.basis += look;
        }
        self.keys = keys;
        let forward = dir(self.basis);
        forward * keys.y + forward.perp() * keys.x
    }

    pub fn follow(&self, yaw: &mut f32, face: f32, speed: f32, dt: f32) {
        // Keep reverse and stationary views stable. Allow a coasting rider
        // to finish a turn, even after the keys have been released.
        if self.free || self.delay > 0. || speed < 0.65 || self.keys.y < 0. {
            return;
        }
        let delta = face - *yaw;
        let angle = delta.sin().atan2(delta.cos());
        let rate = 4.0 + (speed * 0.17).min(2.5);
        *yaw += (angle * (1. - (-dt * rate).exp())).clamp(-3.5 * dt, 3.5 * dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_strafe_and_diagonal_stay_straight_after_the_camera_turns() {
        for keys in [Vec2::X, pt(-1., 1.), pt(1., 1.)] {
            let mut cam = Chase::default();
            let mut yaw = 0.;
            let initial = pt(keys.x, -keys.y);
            for _ in 0..180 {
                let d = cam.direction(keys, yaw, 0., false, 1. / 60.);
                assert!(initial.distance(d) < 0.001);
                cam.follow(&mut yaw, d.x.atan2(-d.y), 7., 1. / 60.);
            }
            assert!(dir(yaw).dot(initial.normalize()) > 0.999);
            assert!(
                cam.direction(Vec2::Y, yaw, 0., false, 0.)
                    .distance(dir(yaw))
                    < 0.001
            );
        }
    }

    #[test]
    fn manual_pause_reverse_wrap_and_free_view() {
        let mut cam = Chase::default();
        let mut yaw = PI - 0.05;
        for keys in [-Vec2::Y, Vec2::Y] {
            cam.direction(keys, yaw, 0., keys.y > 0., 0.1);
            cam.follow(&mut yaw, -PI + 0.05, 10., 0.1);
            assert_eq!(yaw, PI - 0.05);
        }
        for _ in 0..10 {
            cam.direction(Vec2::Y, yaw, 0., false, 0.1);
            cam.follow(&mut yaw, -PI + 0.05, 10., 0.1);
        }
        assert_eq!(yaw, PI - 0.05);
        cam.direction(Vec2::Y, yaw, 0., false, 0.2);
        cam.follow(&mut yaw, -PI + 0.05, 10., 0.1);
        assert!(yaw > PI - 0.05 && yaw < PI + 0.05);
        let before = yaw;
        cam.free = true;
        cam.reset();
        cam.follow(&mut yaw, 0., 12., 0.1);
        assert_eq!(yaw, before);
    }
}
