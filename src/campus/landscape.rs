//! Campus metres. Tree groups and clearings use the rectified 56889 views
//! and roof mosaic. The heights are inferred, not survey readings.
use super::*;
use traversal::ease;

const RING: Vec2 = Vec2::new(-2., 401.);
enum Outline {
    Rect,
    Central,
    Zhiyuan,
}
struct Meadow {
    outline: Outline,
    min: Vec2,
    max: Vec2,
    // Compact swells within the boundary, with no elevation at the road.
    crowns: &'static [(f32, f32, f32, f32, f32)],
}
const MEADOWS: &[Meadow] = &[
    Meadow {
        outline: Outline::Central,
        min: Vec2::new(-70., 110.),
        max: Vec2::new(66., 478.),
        crowns: &[
            (-31., 177., 43., 77., 0.53),
            (20., 247., 61., 106., 0.68),
            (-17., 329., 54., 89., 0.4),
            (21., 404., 39., 47., 0.34),
        ],
    },
    Meadow {
        outline: Outline::Rect,
        min: Vec2::new(-239., -205.),
        max: Vec2::new(-99., -38.),
        crowns: &[
            (-187., -138., 56., 71., 0.41),
            (-132., -166., 31., 43., 0.62),
            (-132., -65., 46., 29., 0.48),
        ],
    },
    Meadow {
        outline: Outline::Rect,
        min: Vec2::new(96., 327.),
        max: Vec2::new(242., 360.),
        crowns: &[(150., 340., 51., 17., 0.47), (212., 345., 32., 13., 0.32)],
    },
    Meadow {
        outline: Outline::Rect,
        min: Vec2::new(-234., 276.),
        max: Vec2::new(-105., 375.),
        crowns: &[(-148., 343., 42., 28., 0.25), (-204., 298., 31., 32., 0.32)],
    },
    Meadow {
        outline: Outline::Rect,
        min: Vec2::new(21., 582.),
        max: Vec2::new(72., 696.),
        crowns: &[(39., 608., 31., 41., 0.8), (54., 659., 24., 48., 0.55)],
    },
    Meadow {
        outline: Outline::Rect,
        min: Vec2::new(-97., 612.),
        max: Vec2::new(-30., 694.),
        crowns: &[(-62., 660., 35., 42., 0.76)],
    },
    Meadow {
        outline: Outline::Zhiyuan,
        min: Vec2::new(-463., -94.),
        max: Vec2::new(-406., 13.),
        crowns: &[(-433., -72., 26., 23., 0.41), (-416., -33., 14., 31., 0.43)],
    },
    Meadow {
        outline: Outline::Rect,
        min: Vec2::new(-200., 696.),
        max: Vec2::new(-40., 727.),
        crowns: &[(-155., 712., 51., 17., 0.61), (-73., 716., 34., 15., 0.49)],
    },
];

impl Meadow {
    fn level(&self, p: Vec2) -> f32 {
        let mut edge = (p - self.min).min(self.max - p).min_element();
        if edge <= 0. {
            return 0.;
        }
        match self.outline {
            Outline::Central if p.y > 410. => edge = 68. - p.distance(pt(-2., 410.)),
            // The planted wedge ends at the pavement of the slanted street.
            Outline::Zhiyuan => {
                edge = edge.min((p.x + 424. - (p.y - 6.) * 55. / 109. - 10.4) * 0.89)
            }
            _ => {}
        }
        let mut h = 0.21;
        for &(x, z, rx, rz, rise) in self.crowns {
            let q = (p - pt(x, z)) / pt(rx, rz);
            h += rise * (1. - q.length_squared()).max(0.).powi(2);
        }
        h * ease(edge / 6.)
    }
    fn draw(&self, s: &mut Scene) {
        let n = ((self.max - self.min) / 2.).ceil().as_ivec2();
        let step = (self.max - self.min) / n.as_vec2();
        let vertex = |i, j| {
            let p = self.min + pt(i as f32, j as f32) * step;
            xyz(p, self.level(p) - 0.006)
        };
        for j in 0..n.y {
            let mut left = [vertex(0, j), vertex(0, j + 1)];
            for i in 1..=n.x {
                let right = [vertex(i, j), vertex(i, j + 1)];
                let face = [left[0], left[1], right[1], right[0]];
                if face.iter().any(|q| q.y > -0.006) {
                    s.quad(face, c(GRASS), 25.);
                }
                left = right;
            }
        }
    }
}

pub(super) fn height(p: Vec2) -> f32 {
    if p.y < -205. || p.y > 727. || p.x < -463. || p.x > 242. {
        return 0.;
    }
    MEADOWS
        .iter()
        .find(|m| p.cmpge(m.min).all() && p.cmple(m.max).all())
        .map_or(0., |m| m.level(p))
}
pub(super) fn free(s: &Scene, p: Vec2, r: f32) -> bool {
    clear(&s.walls, p, r)
        && !roads::on_island(p)
        && !verges::on_walk(p)
        && !residence::reserved(p)
        && street::POSTS.iter().all(|q| q.distance_squared(p) > 10.)
        && s.roads
            .iter()
            .all(|road| roads::distance(*road, p) > road.width * 0.5 + 0.72)
}
pub(super) fn tree(s: &mut Scene, p: Vec2, i: usize, scale: f32) {
    let species = [4, 1, 7, 4, 5, 6, 1, 0, 4, 2, 7][i % 11];
    s.origin.y = traversal::surface_height(p, 99.) - 0.045;
    s.scaled_tree(
        p.x,
        p.y,
        species,
        scale * [1., 0.94, 1.12, 0.88, 1.04][i % 5],
    );
    s.origin.y = 0.;
}
pub(super) fn shrub(s: &mut Scene, p: Vec2, r: f32, i: usize) {
    // Overlapping leaf sprays follow the soil at each root. Keep these low
    // and permeable along the footway, including at the dropped ends.
    let tone = [0x557630, 0x6f8736, 0x456b2b, 0x6c8329, 0x41652c][i % 5];
    for j in 0..5 {
        let d = dir(i as f32 + 2.4 * j as f32);
        let q = p + d * r * (0.15 * j as f32);
        let o = xyz(q, grade(q) + 0.24 * r);
        let u = xyz(d, 0.) * r * 0.74;
        let v = xyz(d.perp(), 0.14) * r * 0.54;
        let y = Vec3::Y * r * (0.45 + 0.045 * (j % 3) as f32);
        for (a, b) in [(u, y), (v, y), (u, v)] {
            s.quad(
                [o - a - b, o + a - b, o + a + b, o - a + b],
                shade(tone, 0.87 + j as f32 * 0.07),
                6.,
            );
        }
    }
}

// Use the same polyline on the map and in the world. A shared normal
// prevents cracks between adjacent strips. Three lanes follow the camber.
fn path(s: &mut Scene, pts: &[Vec2], w: f32, closed: bool) {
    let last = pts.len() - 1;
    let row = |i: usize| {
        let prev = if i == 0 && closed {
            last - 1
        } else {
            i.saturating_sub(1)
        };
        let next = if i == last && closed {
            1
        } else {
            (i + 1).min(last)
        };
        let n = (pts[next] - pts[prev]).normalize().perp();
        [-w * 0.5 - 0.1, -w * 0.5, w * 0.5, w * 0.5 + 0.1].map(|d| {
            let p = pts[i] + n * d;
            xyz(p, grade(p) + if d.abs() > w * 0.5 { 0.027 } else { 0.036 })
        })
    };
    let mut left = row(0);
    for j in 1..=last {
        let right = row(j);
        for k in 0..3 {
            let (col, kind) = if k == 1 {
                (0xc8b899, 24.)
            } else {
                (0x90846a, 0.)
            };
            s.quad([left[k], left[k + 1], right[k + 1], right[k]], c(col), kind);
        }
        left = right;
    }
    for j in (0..last).step_by(5) {
        s.roads.push(Road {
            a: pts[j],
            b: pts[(j + 5).min(last)],
            width: w,
        });
    }
}
fn trail(s: &mut Scene, w: f32, knots: &[(f32, f32)]) {
    let at = |i: usize| Vec2::from(knots[i.min(knots.len() - 1)]);
    let mut points = vec![];
    for i in 0..knots.len() - 1 {
        let (a, b) = (at(i), at(i + 1));
        let (u, v) = ((b - at(i.saturating_sub(1))) * 0.5, (at(i + 2) - a) * 0.5);
        let n = (a.distance(b) / 1.3).ceil() as usize;
        for j in 0..n {
            let t = j as f32 / n as f32;
            points.push(a.lerp(b, ease(t)) + (u * (1. - t) - v * t) * t * (1. - t));
        }
    }
    points.push(at(knots.len() - 1));
    path(s, &points, w, false);
}

fn walks(s: &mut Scene) {
    // Three light clearings, the circular walk and the S-curves show up
    // in the later mosaic. The older D face still has rough open grass.
    let ring: Vec<_> = (0..=120)
        .map(|i| RING + dir((i % 120) as f32 * TAU / 120.) * 21.)
        .collect();
    path(s, &ring, 2., true);
    trail(s, 2.2, &[(-76., 401.), (-23., 401.)]);
    trail(s, 2.2, &[(19., 401.), (72., 401.)]);
    trail(
        s,
        1.8,
        &[
            (0., 93.),
            (0., 104.),
            (-5., 111.),
            (-25., 121.),
            (-32., 129.),
            (-29., 139.),
            (-23., 148.),
            (-12., 178.),
            (4., 202.),
            (23., 225.),
            (31., 264.),
            (34., 296.),
            (26., 325.),
            (4., 346.),
            (-38., 362.),
            (-51., 392.),
            (-45., 418.),
            (-26., 437.),
            (1., 443.),
            (27., 436.),
            (51., 415.),
            (62., 401.),
        ],
    );
    trail(
        s,
        1.6,
        &[
            (0., 104.),
            (4., 111.),
            (22., 123.),
            (23., 134.),
            (16., 169.),
            (26., 198.),
            (47., 221.),
            (54., 241.),
            (43., 255.),
            (31., 264.),
            (-6., 285.),
            (-25., 311.),
            (-33., 338.),
            (-38., 362.),
        ],
    );
    trail(
        s,
        1.6,
        &[
            (-70., 201.),
            (-60., 204.),
            (-38., 214.),
            (-10., 226.),
            (9., 230.),
            (23., 225.),
            (42., 229.),
            (54., 241.),
            (66., 217.),
        ],
    );
    trail(
        s,
        1.55,
        &[
            (-23., 148.),
            (-38., 186.),
            (-38., 214.),
            (-22., 232.),
            (8., 248.),
            (31., 264.),
            (56., 251.),
            (66., 238.),
        ],
    );
    trail(
        s,
        1.55,
        &[
            (66., 273.),
            (49., 301.),
            (34., 337.),
            (40., 365.),
            (62., 390.),
            (66., 401.),
        ],
    );
    trail(
        s,
        1.65,
        &[
            (-51., 392.),
            (-38., 362.),
            (-46., 321.),
            (-31., 278.),
            (-8., 256.),
            (8., 248.),
        ],
    );
    // Rise from the foot of the bank to the pavement. Explicit vertices
    // at both edges of the slope avoid burying the last metres of trail.
    for (side, z, w) in [
        (-1., 201., 1.6),
        (1., 217., 1.6),
        (1., 238., 1.55),
        (1., 273., 1.55),
    ] {
        let axis = -2. + side * 84.;
        let pts = [16., 12.35, 9.85, 9.61].map(|d| pt(axis - side * d, z));
        path(s, &pts, w, false);
    }
    // A narrow worn crossing of the west field terminates at the lane.
    trail(
        s,
        1.65,
        &[
            (-244.7, -100.),
            (-215., -92.),
            (-172., -81.),
            (-143., -77.),
            (-86., -69.),
        ],
    );
    trail(
        s,
        1.4,
        &[
            (-244.7, -65.),
            (-229., -65.),
            (-201., -73.),
            (-172., -81.),
            (-145., -107.),
            (-119., -145.),
            (-106., -173.),
            (-94., -188.),
            (-86., -188.),
        ],
    );
    for (x, z, yaw) in [(-23., 148., -0.48), (31., 264., 0.36), (-38., 362., -0.86)] {
        // A small fan of pale compacted paving between the diverging paths.
        let p = pt(x, z);
        let at = |q: Vec2| xyz(q, height(q) + 0.044);
        let v = dir(yaw);
        let a = p - v * 8.;
        for i in -5..5 {
            let edge = |i: i32| a + dir(yaw + i as f32 * 0.105) * 14.;
            for j in 0..6 {
                let row = |k| at(a.lerp(edge(k), j as f32 / 6.));
                let next = |k| at(a.lerp(edge(k), (j + 1) as f32 / 6.));
                s.quad([row(i), next(i), next(i + 1), row(i + 1)], c(0xcabc9d), 24.);
            }
        }
    }
}

pub(super) fn build(s: &mut Scene) {
    for m in MEADOWS {
        m.draw(s);
    }
    walks(s);
    // Keep the axis and the west field open. Concentrate crowns along
    // the east edge of the field, in the smaller groups visible by the fork.
    for (i, (x, z, r)) in [
        (-139., -191., 0.94),
        (-134., -181., 1.21),
        (-127., -177., 0.85),
        (-137., -148., 0.82),
        (-125., -119., 1.12),
        (-127., -92., 1.24),
        (-120., -87., 0.93),
        (-161., -54., 0.86),
        (-148., -52., 1.02),
        (-132., -58., 1.24),
        (-122., -55., 1.33),
        (-108., -49., 1.09),
        (-135., -44., 0.86),
        (-110., -186., 0.77),
    ]
    .into_iter()
    .enumerate()
    {
        let p = pt(x, z);
        if free(s, p, 2.7) {
            tree(s, p, i, r);
        }
    }
    // Irregular edges of the woods between the sports buildings and
    // Zhuoyue Gate, and tree runs at the track and tennis courts.
    for (a, b, spacing, scale) in [
        ((-454., -87.), (-411., -88.), 6.2, 1.02),
        ((-444., -78.), (-414., -78.), 6.2, 1.09),
        ((-440., -67.), (-411., -59.), 6.4, 0.87),
        ((-428., -46.), (-412., -19.), 6.7, 1.04),
        ((-413., -70.), (-410., 3.), 7.2, 0.84),
        ((-189., 710.), (-49., 713.), 6.4, 1.11),
        ((-177., 717.), (-59., 722.), 6.8, 0.94),
        ((-153., 725.), (-94., 726.), 6.6, 1.13),
        ((-385., 116.), (-270., 116.), 6.8, 0.97),
        ((-271., 122.), (-271., 298.), 6.6, 1.02),
        ((-407., 306.), (-272., 306.), 6.5, 1.01),
        ((-407., 314.), (-271., 314.), 7., 0.83),
        ((-415., 393.), (-271., 393.), 7.1, 1.03),
        ((-471., 440.), (-457., 622.), 6.9, 1.06),
        ((-326., 431.), (-281., 440.), 7., 0.86),
        ((-278., 439.), (-272., 482.), 7., 1.01),
        ((-218., 691.), (-117., 694.), 7., 1.13),
        ((-201., 701.), (-53., 701.), 7.5, 1.1),
        ((-101., 448.), (-96., 540.), 6.8, 1.11),
        ((-92., 468.), (-50., 538.), 7.1, 1.13),
        ((-81., 495.), (-74., 542.), 7.4, 0.93),
        ((-99., 546.), (-35., 544.), 7.7, 0.89),
        ((-99., 591.), (-36., 590.), 7.8, 0.78),
        ((-93., 618.), (-91., 681.), 7.5, 1.05),
        ((-79., 616.), (-74., 694.), 7., 1.1),
        ((-64., 617.), (-61., 683.), 6.9, 0.88),
        ((-51., 612.), (-40., 674.), 7.2, 1.),
        ((-94., 682.), (-45., 687.), 6., 1.05),
        ((-96., 502.), (-85., 532.), 6.2, 1.12),
        ((-68., 519.), (-40., 534.), 6.3, 1.1),
        ((-89., 489.), (-60., 502.), 6.2, 1.14),
        ((-93., 635.), (-42., 631.), 7., 0.91),
        ((-93., 667.), (-47., 658.), 7.5, 1.1),
        ((64., 482.), (26., 539.), 7., 1.08),
        ((68., 468.), (43., 491.), 6.7, 1.12),
        ((62., 512.), (56., 557.), 6.6, 1.03),
        ((33., 516.), (27., 559.), 6.5, 1.09),
        ((38., 562.), (46., 627.), 6.3, 1.15),
        ((26., 573.), (62., 584.), 7.6, 1.16),
        ((33., 655.), (68., 665.), 6.4, 1.1),
        ((26., 589.), (25., 696.), 6.5, 1.13),
        ((38., 596.), (41., 685.), 7.3, 0.96),
        ((61., 635.), (58., 703.), 8.4, 0.82),
        ((115., 335.), (197., 341.), 11., 0.64),
        ((187., 352.), (231., 351.), 8.8, 0.81),
    ] {
        let (a, b) = (Vec2::from(a), Vec2::from(b));
        let n = (a.distance(b) / spacing).round() as usize;
        for i in 0..=n {
            let p = a.lerp(b, i as f32 / n as f32)
                + (b - a).normalize().perp() * [0., 1.3, -0.72, 0.34, -1.15][i % 5];
            if free(s, p, 3.1) {
                tree(s, p, i, scale);
                if i % 2 == 0 && (p.x < -400. && p.y < 0. || p.y > 695.) {
                    let q = p + dir(1.83 * i as f32) * 2.;
                    if height(q) > 0.1 && free(s, q, 1.) {
                        shrub(s, q, 1.1, i);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lawns_are_open_and_tree_trunks_clear_the_network() {
        let s = world();
        let mut conflicts = Vec::new();
        for &(p, _) in &s.trees {
            assert!(
                !((p.x + 2.).abs() < 68. && (111. ..410.).contains(&p.y)),
                "interior tree at {p:?}"
            );
            assert!(!verges::on_walk(p), "trunk blocks sidewalk {p:?}");
            if roads::on_island(p) {
                continue;
            }
            for &r in &s.roads {
                if roads::distance(r, p) < r.width * 0.5 + 0.34 {
                    conflicts.push((p, r.a, r.b));
                    break;
                }
            }
        }
        assert!(
            conflicts.is_empty(),
            "trees inside road or trail {conflicts:?}"
        );
    }
    #[test]
    fn paths_and_lawns_match_foot_and_wheel_contact() {
        let mut s = Scene::stage();
        walks(&mut s);
        for face in s.parts.iter().flat_map(|m| m.vertices.as_chunks::<4>().0) {
            let q = (face[0].position + face[2].position) * 0.5;
            let h = traversal::vehicle_ground(q.xz());
            assert!((q.y - h).abs() < 0.062, "trail at {q:?} vs {h}");
        }
        for m in MEADOWS {
            for &(x, z, _, _, _) in m.crowns {
                let p = pt(x, z);
                assert!(height(p) > 0.3);
                assert_eq!(traversal::surface_height(p, 99.), height(p));
                assert_eq!(traversal::vehicle_ground(p), height(p));
            }
        }
    }
}
