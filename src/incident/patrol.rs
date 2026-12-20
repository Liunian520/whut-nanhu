//! Police use a vehicle only on the wide portion of the pursuit route.
use super::*;

const CLEARANCE: f32 = 2.32;

pub(super) struct Cruiser {
    pub(super) center: Vec2,
    yaw: f32,
    spin: f32,
    parked: bool,
}

impl Cruiser {
    fn fits(p: Vec2, space: ContactSpace) -> bool {
        let y = floor(p);
        clear(space.walls, p, CLEARANCE)
            && (lake::depth(p) < 0.1 || lake::deck(p) > 0.)
            && !space
                .solids
                .iter()
                .any(|s| s.overlaps(p, CLEARANCE, y + 0.1, y + 1.76))
    }

    pub(super) fn draw(&self, s: &mut Scene, time: f32) {
        let start = mark(s);
        car(s, self.center, self.yaw, 0xe6edf0, self.parked, self.spin);
        s.cube(0., 1.55, 0., 1.18, 0.055, 0.25, 0x1b2d48);
        let flash = (time * 13.).sin() > 0.;
        for side in [-1., 1.] {
            let color = if side < 0. {
                if flash { 0xff413c } else { 0x9b2229 }
            } else if flash {
                0x22427d
            } else {
                0x309cff
            };
            s.cube(side * 0.36, 1.65, 0., 0.5, 0.14, 0.22, color);
            s.cube(side * 0.977, 0.81, 0., 0.024, 0.18, 2.74, 0x233f63);
        }
        pose(
            s,
            start,
            Vec3::ZERO,
            Quat::IDENTITY,
            Vec3::Y * floor(self.center),
        );
    }
}

impl Pursuit {
    pub(super) fn dispatch_police(player: Vec2, space: ContactSpace) -> Self {
        let mut chase = Self::new(player, space.walls);
        chase.armed = true;
        // The pedestrian post door is too close to the kiosk for a car.
        let start = chase.guard;
        let spawn = [Vec2::Y, Vec2::X, -Vec2::X]
            .into_iter()
            .map(|d| start + d * 4.)
            .find(|&p| {
                p.distance(player) > 3.
                    && Cruiser::fits(p, space)
                    && clear_segment(space.walls, start, p, GUARD_RADIUS)
            });
        if let Some(p) = spawn {
            chase.guard = p;
            chase.closest = p.distance(player);
            chase.next = chase.way.len();
            chase.plan(space.walls, player, Vec2::ZERO);
            let ahead = chase.way.get(chase.next).copied().unwrap_or(player) - p;
            chase.heading = ahead.x.atan2(-ahead.y);
            chase.cruiser = Some(Cruiser {
                center: p,
                yaw: chase.heading,
                spin: 0.,
                parked: false,
            });
        }
        chase
    }

    pub(super) fn in_car(&self) -> bool {
        self.cruiser.as_ref().is_some_and(|car| !car.parked)
    }

    pub(crate) fn parked_car(&self) -> Option<traversal::Solid> {
        let car = self.cruiser.as_ref().filter(|car| car.parked)?;
        let height = floor(car.center);
        Some(traversal::Solid::new(
            car.center,
            car.yaw,
            pt(2., 4.1),
            height,
            height + 1.54,
        ))
    }

    // The swept circle covers all four corners even during a tight turn.
    pub(super) fn drive(&mut self, dt: f32, player: Vec2, space: ContactSpace) {
        let Some(car) = &mut self.cruiser else { return };
        if car.parked {
            return;
        }
        let point = self.way.get(self.next).copied();
        let delta = point.unwrap_or(self.guard) - self.guard;
        let distance = self.guard.distance(player);
        let speed = ((distance - 9.) * 1.4).clamp(3., 9.2);
        let turn = delta.x.atan2(-delta.y) - car.yaw;
        let angle = turn.sin().atan2(turn.cos());
        let step = delta.clamp_length_max(speed * dt);
        let next = self.guard + step;
        if distance > 10.
            && point.is_some()
            && !self.return_fire
            && Cruiser::fits(next, space)
            && clear_segment(space.walls, self.guard, next, CLEARANCE)
        {
            car.yaw += angle.clamp(-dt * 2.8, dt * 2.8);
            self.heading = car.yaw;
            if angle.abs() < 0.26 {
                car.spin += step.length() / 0.355;
                car.center = next;
                self.guard = next;
                if delta.length() <= speed * dt {
                    self.next += 1;
                }
            }
            return;
        }
        car.parked = true;
        let right = dir(car.yaw).perp();
        let side = if right.dot(player - self.guard) < 0. {
            -1.
        } else {
            1.
        };
        self.guard += right * (side * 1.55);
        self.run = 0.;
        self.repath = 0.;
        self.next = self.way.len();
    }
}
