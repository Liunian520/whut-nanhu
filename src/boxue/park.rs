//! South of Boxue East, between the avenue and the eastern roundabout.
//! Clearings and forks follow the ground projection of 56889 B. Neither
//! survey elevations nor the details beneath the canopy are available.
use super::*;
use campus::Road;
use light::Seed;

mod meiling;
mod sculpture;
const STOPS: [Vec2; 2] = [Vec2::new(151., -166.), Vec2::new(182., -152.)];

fn relief(p: Vec2) -> f32 {
    // Compact ellipses close with zero slope at the kerbs.
    let hill = |x, z, w, d, peak| {
        let q = (p - pt(x, z)) / pt(w, d);
        let weight = (1. - q.length_squared()).max(0.);
        peak * weight * weight
    };
    if p.y < -220. {
        return hill(262., -343., 45., 36., 6.35)
            + hill(287., -338., 31., 29., 3.30)
            + hill(236., -327., 18., 26., 1.55)
            + hill(234., -260., 31., 30., 3.7)
            + hill(212., -273., 19., 18., 1.42);
    }
    hill(142., -169., 43., 36., 5.45)
        + hill(123., -143., 24., 31., 1.85)
        + hill(176., -157., 37., 41., 3.75)
        + hill(202., -172., 27., 27., 1.93)
        + hill(148., -127., 34., 28., 1.55)
        + hill(209., -117., 29., 27., 1.1)
}

pub(super) fn height(p: Vec2) -> f32 {
    if (192. ..=319.).contains(&p.x) && (-380. ..=-229.).contains(&p.y) {
        return relief(p);
    }
    if !(98. ..=239.).contains(&p.x) || !(-206. ..=-89.).contains(&p.y) {
        return 0.;
    }
    let mut h = relief(p);
    for q in STOPS {
        let d = p.distance_squared(q);
        if d < 100. {
            let t = ((d.sqrt() - 3.6) / 6.4).clamp(0., 1.);
            h = relief(q) + (h - relief(q)) * t * t * (3. - 2. * t);
        }
    }
    h
}

fn land(s: &mut Scene, origin: Vec2, cols: i32, rows: i32) {
    // Align the two triangles of adjacent cells on the same shared edge.
    for j in 0..rows {
        for i in 0..cols {
            let p = origin + pt(i as f32, j as f32) * 1.25;
            let cell = [p, p + pt(0., 1.25), p + Vec2::splat(1.25), p + pt(1.25, 0.)];
            let verts = cell.map(|q| xyz(q, height(q) - 0.009));
            if verts.iter().any(|v| v.y > -0.009) {
                s.quad(verts, c(0x8cb451), 25.);
            }
        }
    }
}

fn walk(s: &mut Scene, width: f32, knots: &[(f32, f32)]) {
    // Interpolate the traced waypoints, with a single normal shared by
    // the strips on both sides of each station. Short spans follow the hill.
    let at = |i: usize| Vec2::from(knots[i.min(knots.len() - 1)]);
    let mut pts = Vec::new();
    for i in 0..knots.len() - 1 {
        let (a, b) = (at(i), at(i + 1));
        let u = (b - at(i.saturating_sub(1))) * 0.5;
        let v = (at(i + 2) - a) * 0.5;
        let n = (a.distance(b) / 0.78).ceil() as usize;
        for j in 0..n {
            let t = j as f32 / n as f32;
            pts.push(a.lerp(b, t * t * (3. - 2. * t)) + (u * (1. - t) - v * t) * t * (1. - t));
        }
    }
    pts.push(at(knots.len() - 1));
    let last = pts.len() - 1;
    let w = width * 0.5;
    let row = |i: usize| {
        let n = (pts[(i + 1).min(last)] - pts[i.saturating_sub(1)])
            .normalize()
            .perp();
        [-w - 0.15, -w, -w + 0.105, 0., w - 0.105, w, w + 0.15].map(|a| {
            let p = pts[i] + n * a;
            xyz(p, height(p) + if a.abs() > w { 0.014 } else { 0.029 })
        })
    };
    let mut prev = row(0);
    for i in 1..=last {
        let next = row(i);
        for j in 0..6 {
            let color = match j {
                0 | 5 => 0x91846d,
                1 | 4 => 0xbfa780,
                _ => 0xe2d4b9,
            };
            s.quad([prev[j], prev[j + 1], next[j + 1], next[j]], c(color), 24.);
        }
        prev = next;
    }
    // A less dense polyline is enough for the map and clearance queries.
    for j in (0..last).step_by(6) {
        s.roads.push(Road {
            a: pts[j],
            b: pts[(j + 6).min(last)],
            width,
        });
    }
}

// At a fork one continuous stone apron covers the converging edge bands.
fn junction(s: &mut Scene, p: Vec2, r: f32) {
    for j in 0..24 {
        let a = dir(j as f32 * TAU / 24.);
        let b = dir((j + 1) as f32 * TAU / 24.);
        let f = |q: Vec2| xyz(q, height(q) + 0.047);
        for t in [0., 0.5] {
            s.quad(
                [
                    f(p + a * r * (t + 0.5)),
                    f(p + b * r * (t + 0.5)),
                    f(p + b * r * t),
                    f(p + a * r * t),
                ],
                c(0xe2d4b9),
                24.,
            );
        }
    }
}

fn walks(s: &mut Scene) {
    walk(
        s,
        2.5,
        &[
            (90., -93.),
            (104., -96.),
            (118., -113.),
            (122., -137.),
            (134., -152.),
            (155., -163.),
            (161., -176.),
            (154., -191.),
            (149., -209.),
        ],
    );
    walk(
        s,
        2.35,
        &[
            (90., -155.),
            (106., -148.),
            (122., -137.),
            (138., -126.),
            (149., -117.),
            (163., -134.),
            (179., -146.),
            (196., -155.),
            (219., -178.),
            (237., -196.),
        ],
    );
    walk(
        s,
        2.15,
        &[
            (90., -93.),
            (113., -86.),
            (132., -91.),
            (137., -103.),
            (132., -119.),
            (122., -137.),
        ],
    );
    walk(
        s,
        2.25,
        &[
            (137., -103.),
            (149., -117.),
            (174., -125.),
            (202., -120.),
            (228., -115.),
            (246., -115.),
        ],
    );
    walk(s, 2.2, &[(155., -163.), (167., -155.), (179., -146.)]);
    walk(
        s,
        2.1,
        &[(161., -176.), (177., -185.), (194., -179.), (196., -155.)],
    );
}

fn bench(s: &mut Scene, p: Vec2, yaw: f32) {
    s.origin = xyz(p, height(p));
    s.yaw = yaw;
    for x in [-0.79, 0.79] {
        s.cube(x, 0.1, 0., 0.19, 0.62, 0.6, 0x958e80);
        s.cube(x, 0.62, -0.26, 0.065, 0.62, 0.07, 0x4e514a);
    }
    for j in -2..=2 {
        s.cube(0., 0.43, j as f32 * 0.116, 2.16, 0.072, 0.098, 0x925b38);
    }
    for j in 0..3 {
        s.cube(
            0.,
            0.63 + j as f32 * 0.118,
            -0.223,
            2.16,
            0.099,
            0.058,
            0xa46d40,
        );
    }
    s.oriented_wall(p, yaw, 2.16, 0.6);
    s.yaw = 0.;
    s.origin = Vec3::ZERO;
}

fn margin(paths: &[Road], p: Vec2, r: f32) -> bool {
    paths.iter().all(|walk| {
        let ab = walk.b - walk.a;
        let t = (p - walk.a).dot(ab) / ab.length_squared();
        p.distance_squared(walk.a + ab * t.clamp(0., 1.)) > (walk.width * 0.5 + r).powi(2)
    }) && STOPS.iter().all(|q| q.distance(p) > 3.7 + r)
}

// Low shrubs and small flowering sprays keep sight lines across the grass.
fn thicket(s: &mut Scene, p: Vec2, scale: f32, tone: u32, seed: &mut Seed) {
    for i in 0..7 {
        let q = p + dir(2.4 * i as f32) * scale * (0.16 * i as f32);
        let r = scale * (0.54 + 0.19 * seed.unit());
        let pivot = xyz(q, height(q) + 0.35 * r);
        let a = dir(1.36 * i as f32 + seed.unit());
        for j in 0..3 {
            let u = xyz(if j == 0 { a } else { a.perp() }, 0.) * r;
            let v = if j == 2 {
                xyz(a, 0.19) * r
            } else {
                Vec3::Y * r * 0.9
            };
            let col = if j == 2 { tone } else { 0x4d722d };
            s.quad(
                [pivot - u - v, pivot + u - v, pivot + u + v, pivot - u + v],
                shade(col, 0.92 + seed.unit() * 0.32),
                6.,
            );
        }
    }
}

fn plant(s: &mut Scene, start: usize) {
    let mut seed = Seed(48159);
    // Open NW meadow, a few tall accents on the ridge, then a denser
    // grove to the east. Avoid both sculpture courts and the path edges.
    for (x, z, w, d, count) in [
        (108., -170., 8., 30., 22),
        (130., -198., 21., 5., 7),
        (180., -197., 21., 5., 8),
        (134., -163., 10., 17., 3),
        (167., -174., 7., 14., 4),
        (206., -169., 22., 25., 32),
        (219., -131., 17., 31., 30),
        (180., -110., 22., 19., 18),
        (125., -124., 20., 13., 10),
        (150., -102., 8., 14., 6),
    ] {
        for i in 0..count {
            let p = pt(x + seed.signed() * w, z + seed.signed() * d);
            if !margin(&s.roads[start..], p, 1.75) || !clear(&s.walls, p, 3.75) {
                continue;
            }
            s.origin.y = height(p) - 0.08;
            let species = [4, 1, 6, 0, 5, 7, 4, 3, 2][i % 9];
            s.scaled_tree(p.x, p.y, species, 0.6 + seed.unit() * 0.41);
            s.origin.y = 0.;
        }
    }
    for (x, z, spread, amount) in [
        (112., -186., 12., 21),
        (132., -174., 11., 8),
        (171., -174., 11., 14),
        (145., -148., 13., 12),
        (118., -126., 12., 17),
        (189., -139., 14., 18),
        (206., -169., 16., 21),
        (154., -105., 12., 13),
        (207., -117., 15., 18),
    ] {
        for i in 0..amount {
            let p = pt(x + seed.signed() * spread, z + seed.signed() * spread);
            let r = 0.55 + seed.unit() * 0.97;
            if !margin(&s.roads[start..], p, r * 1.53) || !clear(&s.walls, p, 1.) {
                continue;
            }
            let tone = [0x95a737, 0xa39e34, 0x709445, 0x466b35, 0xb45052, 0x659232][i % 6];
            thicket(s, p, r, tone, &mut seed);
        }
    }
}

impl Game {
    pub(crate) fn visit_garden(&mut self) {
        if !self.can_travel() {
            return;
        }
        if self.trial {
            self.say("计时中无法传送".into());
            return;
        }
        let views = [
            (pt(319., -329.), pt(310., -328.), "梅岭公园"),
            (pt(297., -336.5), pt(282., -346.), "梅岭公园"),
            (pt(154., -162.6), STOPS[0], "博学东楼"),
            (pt(179., -146.), STOPS[1], "博学东楼"),
            (pt(-10., -257.), pt(-6., -276.), "博学主楼"),
        ];
        let (p, look, name) = views[self.garden_stop];
        self.garden_stop = (self.garden_stop + 1) % views.len();
        self.reset_motion();
        self.clear_activity();
        self.p = p;
        self.h = grade(p);
        self.bird = false;
        self.driving = false;
        self.bike = false;
        self.scooter = false;
        self.suspension = Default::default();
        self.dorm = None;
        self.path.clear();
        self.face = (look.x - p.x).atan2(p.y - look.y);
        self.yaw = self.face;
        self.pitch = if self.garden_stop == 2 { -0.06 } else { 0.063 };
        self.zoom = 4.7;
        self.say(format!("{name}    /    O"));
    }
}

pub(crate) fn east_garden(s: &mut Scene) {
    let start = s.roads.len();
    land(s, pt(98., -206.), 113, 94);
    walks(s);
    for p in [
        pt(122., -137.),
        pt(149., -117.),
        pt(137., -103.),
        pt(155., -163.),
        pt(161., -176.),
        pt(179., -146.),
        pt(196., -155.),
    ] {
        junction(s, p, 1.85);
    }
    for (i, p) in STOPS.into_iter().enumerate() {
        sculpture::court(s, p, i);
    }
    for (x, z, a) in [
        (140., -151., 2.62),
        (172., -155., 0.6),
        (125., -108., -0.8),
        (188., -186., 0.19),
    ] {
        bench(s, pt(x, z), a);
    }
    plant(s, start);
    meiling::build(s);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paths_clear_plantings_and_roads_remain_at_grade() {
        let s = world();
        for r in &s.roads {
            let n = (r.b - r.a).normalize().perp();
            for i in 0..=(r.a.distance(r.b).ceil() as usize) {
                let p = r.a.lerp(r.b, i as f32 / r.a.distance(r.b).ceil());
                if !(90. ..=328.).contains(&p.x) || !(-390. ..=-84.).contains(&p.y) {
                    continue;
                }
                if r.width >= 7. {
                    for offset in [0., 0.5, -0.5] {
                        let q = p + n * r.width * offset;
                        assert!(height(q) < 0.006, "road lifts at {q:?} by {}", height(q));
                    }
                } else if r.width <= 2.9 && r.a.distance(r.b) < 5.5 {
                    assert!(height(p) < 8.0, "trail terrain out of range at {p:?}");
                }
            }
        }
    }
}
