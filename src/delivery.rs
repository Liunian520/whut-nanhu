//! The two campus errands share the existing service desks and residence gates.
use super::*;
use life::PARCELS;
use zhiyuan::PLACES;

pub(crate) const GATES: [usize; 2] = [39, 24]; // 智园12舍、越园5舍
pub const MINT: u32 = 0x64e6c3;

#[derive(Default)]
pub struct Deliveries {
    pub delivered: u8,
    pub tracking: Option<usize>,
    last_drop: Option<(usize, f32)>,
}
fn counter(j: usize) -> Vec2 {
    PLACES[PARCELS[j]].center - Vec2::Y * 2.
}
fn receiver(j: usize) -> Vec2 {
    let entry = residence::entry(GATES[j]);
    entry.point(entry.lane() + 0.82, 4.94)
}
impl Game {
    pub(crate) fn carrying(&self, j: usize) -> bool {
        self.parcels & !self.deliveries.delivered & (1 << j) != 0
    }
    pub fn delivery_place(&self) -> Option<usize> {
        self.deliveries.tracking.map(|j| {
            if self.carrying(j) {
                GATES[j]
            } else {
                PARCELS[j]
            }
        })
    }
    pub fn navigation_place(&self) -> Option<usize> {
        self.delivery_place().or(self.dorm)
    }
    pub fn delivery_goal(&self) -> Option<Vec2> {
        let j = self.deliveries.tracking?;
        if self.carrying(j) {
            Some(PLACES[GATES[j]].approach())
        } else if self.current_vehicle().is_some() {
            Some(PLACES[PARCELS[j]].approach())
        } else {
            Some(counter(j))
        }
    }
    pub fn track_service(&mut self, i: usize) {
        self.deliveries.tracking = if self.trial {
            None
        } else {
            (0..PARCELS.len()).find(|&j| {
                (PARCELS[j] == i && self.parcels & (1 << j) == 0)
                    || (GATES[j] == i && self.carrying(j))
            })
        };
    }
    pub(crate) fn next_delivery(&self) -> Option<usize> {
        (0..PARCELS.len())
            .filter(|&j| self.deliveries.delivered & (1 << j) == 0)
            .min_by(|&a, &b| {
                let cost = |j| {
                    let place = if self.carrying(j) {
                        GATES[j]
                    } else {
                        PARCELS[j]
                    };
                    self.p.distance_squared(PLACES[place].approach())
                };
                self.carrying(b)
                    .cmp(&self.carrying(a))
                    .then_with(|| cost(a).total_cmp(&cost(b)))
            })
    }
    pub fn toggle_delivery(&mut self) {
        if self.trial || self.pursuit.is_some() || self.event_active() || self.wildlife.watching {
            return;
        }
        if self.deliveries.tracking.take().is_some() {
            self.say("已暂停帮送导航，包裹保留".into());
        } else {
            self.deliveries.tracking = self.next_delivery();
            if let Some(place) = self.delivery_place() {
                self.clear_activity();
                if !self.chase.free && !self.bird {
                    self.pitch = self.pitch.max(0.15);
                }
                self.say(format!("校园帮送   /   前往{}", PLACES[place].name));
            } else {
                self.say("校园帮手   /   两件包裹已全部送达".into());
            }
        }
    }
    pub fn collect_parcel(&mut self, j: usize) {
        if self.parcels & (1 << j) != 0 {
            self.say("本站包裹已取完".into());
            return;
        }
        self.parcels |= 1 << j;
        if self.trial {
            self.say(format!(
                "已取件   /   {}   {} / 2",
                PLACES[PARCELS[j]].name,
                self.parcels.count_ones()
            ));
        } else {
            self.clear_activity();
            self.deliveries.tracking = Some(j);
            self.say(format!(
                "已取件   /   转身出站，送往{}",
                PLACES[GATES[j]].name
            ));
        }
    }
    pub fn recipient_nearby(&self) -> Option<usize> {
        if self.trial {
            return None;
        }
        (0..GATES.len()).find(|&j| {
            self.carrying(j)
                && self.p.distance_squared(receiver(j)) < 3.2 * 3.2
                && !self
                    .motion
                    .solids
                    .iter()
                    .any(|b| b.between(self.p, receiver(j), self.h))
        })
    }
    pub fn hand_over(&mut self, j: usize) {
        if self.recipient_nearby() != Some(j) {
            return;
        }
        self.deliveries.delivered |= 1 << j;
        self.deliveries.last_drop = Some((j, self.time));
        if self.deliveries.tracking == Some(j) {
            self.deliveries.tracking = self.next_delivery();
        }
        if self.deliveries.delivered.count_ones() == 2 {
            self.say("校园帮手   /   两件包裹已全部送达".into());
        } else {
            self.say(format!("{}已签收   /   送达 1 / 2", PLACES[GATES[j]].name));
        }
    }
    pub fn courier_panel(&self, font: &Font, x: f32, y: f32) {
        let Some(j) = self.deliveries.tracking else {
            return;
        };
        let carrying = self.carrying(j);
        let name = PLACES[if carrying { GATES[j] } else { PARCELS[j] }].name;
        let action = if carrying { "交件" } else { "取件" };
        let count = self.deliveries.delivered.count_ones();
        let mint = c(MINT);
        label(
            font,
            &format!("校园帮送    {count} / 2"),
            x,
            y + 26.,
            18,
            WHITE,
            false,
        );
        for n in 0..2 {
            let col = if self.deliveries.delivered & (1 << n) != 0 {
                mint
            } else if self.carrying(n) {
                c(GOLD)
            } else {
                c(0x426077)
            };
            draw_rectangle(x + 99. * n as f32, y + 36., 94., 4., col);
        }
        let distance = self.path_length();
        let text = if distance < 4. && !carrying && self.current_vehicle().is_some() {
            "到站   /   G 下车进门取件".into()
        } else {
            format!("{name} {action} · {distance:.0} 米")
        };
        label(
            font,
            &text,
            x,
            y + 69.,
            fitted_size(font, &text, 16, 168.),
            mint,
            false,
        );
        if let Some(next) = self.path.get(1).filter(|_| distance > 1.5) {
            direction_arrow(*next - self.p, self.yaw, pt(x + 185., y + 62.), mint);
        }
    }
    // Called immediately after person(), while the backpack transform is live.
    pub fn draw_cargo(&self, s: &mut Scene, ride: Ride) {
        if self.trial || self.parcels == self.deliveries.delivered && !self.library.checked_out {
            return;
        }
        let mark = street::mark(s);
        if self.library.checked_out {
            // A green field guide peeks out of the side pocket.
            s.cube(-0.184, 1.22, 0.187, 0.052, 0.225, 0.165, 0x1d7455);
            s.cube(-0.184, 1.333, 0.19, 0.041, 0.008, 0.142, 0xffebbe);
            s.cube(-0.184, 1.275, 0.272, 0.047, 0.014, 0.008, 0xf4c369);
            s.cube(-0.184, 1.145, 0.187, 0.064, 0.112, 0.172, 0x30363a);
        }
        let mut y = 1.115;
        for j in 0..PARCELS.len() {
            if !self.carrying(j) {
                continue;
            }
            s.cube(0., y, 0.39, 0.40, 0.19, 0.215, 0xc08a57);
            s.cube(0., y, 0.39, 0.055, 0.196, 0.221, band(j));
            s.cube(0.092, y, 0.5, 0.095, 0.07, 0.008, 0xfff0cd);
            for side in [-1., 1.] {
                s.cube(0.165 * side, y, 0.37, 0.022, 0.198, 0.27, 0x3a4044);
            }
            y += 0.20;
        }
        if let Ride::Action(pose) | Ride::CycleAction { pose, .. } | Ride::ScooterAction(pose) =
            ride
        {
            pose.torso(s, mark, self.face);
        }
    }
    pub fn draw_deliveries(&self, s: &mut Scene, camera: &Camera3D) {
        if self.trial {
            return;
        }
        for j in 0..PARCELS.len() {
            if self.parcels & (1 << j) == 0 {
                let p = PLACES[PARCELS[j]].center - Vec2::Y * 3.85;
                if p.distance_squared(camera.target.xz()) < 28. * 28. {
                    package(s, p, 1.19, 0., j);
                }
                continue;
            }
            let p = receiver(j);
            if p.distance_squared(camera.target.xz()) > 38. * 38.
                || p.distance_squared(camera.position.xz()) < 1.2
            {
                continue;
            }
            let age = self
                .deliveries
                .last_drop
                .filter(|(i, _)| *i == j)
                .map(|(_, t)| self.time - t);
            if !self.carrying(j) && age.is_none_or(|t| t > 6.) {
                continue;
            }
            let ground = traversal::surface_height(p, 99.) + street::ground(p);
            let to_player = self.p - p;
            let yaw = to_player.x.atan2(-to_player.y);
            let take = age.map_or(0., |t| traversal::ease(t / 0.36));
            let pose = if age.is_some() {
                traversal::Pose::receive(take)
            } else {
                traversal::Pose::wave(self.time)
            };
            person(s, p, ground, yaw, (0., 0.), Ride::Action(pose), 0x398675);
            if age.is_some() {
                package(
                    s,
                    p + dir(yaw) * (0.69 - 0.28 * take),
                    ground + 0.99,
                    yaw,
                    j,
                );
            }
        }
    }
}
fn band(j: usize) -> u32 {
    if j == 0 { 0x387ca6 } else { 0xe78042 }
}
fn package(s: &mut Scene, p: Vec2, base: f32, yaw: f32, j: usize) {
    s.origin = xyz(p, base);
    s.yaw = yaw;
    let band = band(j);
    s.cube(0., 0.13, 0., 0.45, 0.26, 0.32, 0xc08a57);
    s.cube(0., 0.132, 0., 0.068, 0.27, 0.326, band);
    s.cube(0.126, 0.263, 0., 0.13, 0.01, 0.17, 0xfff0cd);
    for i in 0..4 {
        s.cube(
            0.126,
            0.27,
            -0.048 + i as f32 * 0.028,
            0.096,
            0.004,
            0.011,
            0x4d453d,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use life::Service;
    fn stand(g: &mut Game, s: &Scene, p: Vec2) {
        g.p = p;
        g.h = traversal::surface_height(p, 99.);
        g.nearby_solids(s);
        g.foot_step(0.016, false, false);
    }

    #[test]
    fn walk_delivery_arrows_from_each_service_desk_to_the_recipient() {
        let s = world();
        for j in 0..PARCELS.len() {
            let mut g = Game::default();
            stand(&mut g, &s, counter(j));
            g.request_interaction();
            g.navigate(&s.walls);
            for _ in 0..2000 {
                if g.recipient_nearby() == Some(j) {
                    break;
                }
                let next = g.path[1];
                let old = g.p;
                g.velocity = (next - g.p).normalize_or_zero() * 6.;
                g.face = g.velocity.x.atan2(-g.velocity.y);
                g.nearby_solids(&s);
                g.foot_step(0.05, false, false);
                assert!(
                    old.distance(g.p) >= 0.001,
                    "stuck on route {j} at {old:?} heading towards {next:?}"
                );
                g.navigate(&s.walls);
            }
            assert_eq!(g.recipient_nearby(), Some(j), "{:?} {:?}", g.p, g.path);
        }
    }
    #[test]
    fn both_desks_and_recipients_are_reachable_in_either_order() {
        let s = world();
        for order in [[0, 1], [1, 0]] {
            let mut game = Game::default();
            for j in order {
                game.visit(PARCELS[j], true);
                game.navigate(&s.walls);
                assert_eq!(game.path.last().copied(), Some(counter(j)));
                let door = game.p;
                for _ in 0..200 {
                    game.velocity = -Vec2::Y * 3.;
                    game.nearby_solids(&s);
                    game.foot_step(0.05, false, false);
                    if game.nearby().is_some() {
                        break;
                    }
                }
                assert_eq!(
                    game.nearby(),
                    Some(Service::Parcel(j)),
                    "station {j}: from {door:?} to {:?}",
                    game.p
                );
                game.request_interaction();
                game.request_interaction();
                assert!(game.carrying(j));
                assert_eq!(game.delivery_place(), Some(GATES[j]));
                game.navigate(&s.walls);
                assert!(!game.path.is_empty());
                for pair in game.path.windows(2) {
                    assert!(
                        clear_segment(&s.walls, pair[0], pair[1], 0.38),
                        "route {j}: {pair:?}"
                    );
                }
                let drop = PLACES[GATES[j]].approach();
                assert_eq!(game.path.last().copied(), Some(drop));
                stand(&mut game, &s, drop);
                game.check_in();
                assert_eq!(
                    game.nearby(),
                    Some(Service::Recipient(j)),
                    "gate {j} height {}",
                    game.h
                );
                let at = receiver(j);
                let feet = traversal::surface_height(at, 99.);
                assert!(
                    !game.motion.solids.iter().any(|b| b.overlaps(
                        at,
                        0.25,
                        feet + 0.22,
                        feet + 1.82
                    )),
                    "blocked recipient {j}"
                );
                game.request_interaction();
                assert!(!game.carrying(j));
                assert!(game.nearby().is_none());
            }
            assert_eq!(game.deliveries.delivered, 3);
            assert!(game.deliveries.tracking.is_none());
            assert!(game.toast.contains("校园帮手"));
            game.toggle_delivery();
            assert!(game.deliveries.tracking.is_none());
        }
    }
    #[test]
    fn dismount_rechecks_the_service_and_never_claims_a_remote_parcel() {
        let mut g = Game {
            bike: true,
            p: counter(0),
            ..Default::default()
        };
        g.request_interaction();
        assert!(g.vehicle_action_active());
        assert_eq!(g.parcels, 0);
        g.step_vehicle_action(1.);
        assert!(!g.bike && g.carrying(0));
        g.p = counter(1);
        g.bike = true;
        g.request_interaction();
        g.p = START;
        g.step_vehicle_action(1.);
        assert!(!g.carrying(1));
        g.p = counter(1);
        g.h = 7.;
        g.request_interaction();
        assert!(!g.carrying(1));
        g.h = 0.;
        g.vy = 3.;
        g.request_interaction();
        assert!(!g.carrying(1));
    }
    #[test]
    fn courier_navigation_yields_to_landmarks_and_resumes_pending_packages_first() {
        let mut g = Game {
            dorm: Some(8),
            visited: 127,
            ..Default::default()
        };
        g.toggle_delivery();
        assert!(g.delivery_goal().is_some());
        g.toggle_delivery();
        assert_eq!(g.navigation_place(), Some(8));
        g.collect_parcel(0);
        g.visit(20, false);
        assert_eq!(g.navigation_place(), Some(20));
        g.p = counter(1);
        g.toggle_delivery();
        assert_eq!(g.delivery_place(), Some(GATES[0]));
        g.navigate(&[]);
        assert!(!g.path.is_empty());
        g.reset_round(true);
        g.toggle_delivery();
        g.collect_parcel(0);
        assert!(g.delivery_place().is_none() && g.recipient_nearby().is_none());
        g.reset_round(false);
        assert_eq!(g.parcels, 0);
    }
    #[test]
    fn car_stops_outside_then_foot_guidance_continues_to_the_desk() {
        let mut g = Game {
            driving: true,
            ..Default::default()
        };
        g.visit(PARCELS[1], true);
        assert_eq!(g.delivery_goal(), Some(g.p));
        g.request_interaction();
        assert!(g.vehicle_action_active());
        g.step_vehicle_action(1.);
        assert_eq!(g.parcels, 0);
        assert_eq!(g.delivery_goal(), Some(counter(1)));
    }
    #[test]
    fn chase_blocks_service_and_does_not_consume_the_package() {
        let mut g = Game::default();
        g.collect_parcel(0);
        g.p = PLACES[GATES[0]].approach();
        g.pursuit = Some(incident::Pursuit::new(g.p, &[]));
        g.request_interaction();
        assert!(g.carrying(0));
        g.pursuit = None;
        g.request_interaction();
        assert!(!g.carrying(0));
        assert_eq!(g.delivery_place(), Some(PARCELS[1]));
    }
}
