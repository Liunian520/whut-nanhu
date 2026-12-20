//! Long block faces traced against the road network. The station is X on
//! east-west streets, Z otherwise. The offset starts at the asphalt edge.
use super::*;

struct Verge {
    along_x: bool,
    edge: f32,
    sign: f32,
    width: f32,
    turf: f32,
    spans: &'static [(f32, f32)],
    drift: f32,
    arc: bool,
}
const fn side(edge: f32, sign: f32, width: f32, turf: f32, spans: &'static [(f32, f32)]) -> Verge {
    Verge {
        along_x: false,
        edge,
        sign,
        width,
        turf,
        spans,
        drift: 0.,
        arc: false,
    }
}
const fn avenue(edge: f32, sign: f32, turf: f32, spans: &'static [(f32, f32)]) -> Verge {
    Verge {
        along_x: true,
        ..side(edge, sign, 2.55, turf, spans)
    }
}
// Residence streets bend from one gable to the next. For a 7.5 m
// carriageway, project its normal half-width onto X at constant Z.
// The quadratic bound differs from the exact square root by under 3 cm.
const fn lane(
    start: (f32, f32),
    end: (f32, f32),
    sign: f32,
    turf: f32,
    spans: &'static [(f32, f32)],
) -> Verge {
    let drift = (end.0 - start.0) / (end.1 - start.1);
    let edge = start.0 + drift * (412. - start.1) + sign * 3.75 * (1. + 0.5 * drift * drift);
    Verge {
        drift,
        ..side(edge, sign, 2.05, turf, spans)
    }
}
const LABS: &[(f32, f32)] = &[
    (112., 136.),
    (149., 184.),
    (196., 225.),
    (244., 275.),
    (287., 317.),
    (331., 359.),
    (375., 388.),
];
const ZHUO: &[(f32, f32)] = &[
    (423., 446.),
    (460., 495.),
    (508., 542.),
    (555., 590.),
    (603., 636.),
    (649., 662.),
    (675., 699.),
];
const VERGES: &[Verge] = &[
    // Ligong Avenue. Keep the library arrival, management entrance,
    // central lawn axis and the lab service link at X=188 open.
    avenue(
        81.5,
        -1.,
        4.65,
        &[
            (-479., -411.),
            (-379., -266.),
            (-234., -182.),
            (-163., -101.),
            (108., 234.),
            (268., 333.),
        ],
    ),
    avenue(81.5, -1., 0., &[(-68., -24.), (19., 72.)]),
    avenue(
        92.5,
        1.,
        5.7,
        &[
            (-480., -417.),
            (-386., -270.),
            (-231., -102.),
            (-68., -7.),
            (7., 69.),
            (108., 182.),
            (194., 235.),
            (269., 333.),
        ],
    ),
    // North of the square, keep entry walks and crosswalks open.
    avenue(
        -223.,
        -1.,
        2.84,
        &[
            (-210., -158.),
            (-145., -99.),
            (-67., -31.),
            (31., 66.),
            (102., 132.),
            (148., 198.),
        ],
    ),
    avenue(-211., 1., 2.95, &[(-211., -101.)]),
    Verge {
        drift: 4. / 170.,
        ..avenue(-203.25, 1., 2.5, &[(100., 142.), (156., 215.)])
    },
    // Gaps at the Zhiyuan service lane, both driveways and the path
    // between the two gates. The eastern return has a garden path at -129.
    side(
        -255.3,
        -1.,
        2.16,
        1.78,
        &[
            (-185., -145.),
            (-121., -116.),
            (-102., -86.),
            (-58., -39.),
            (-23., -3.),
            (29., 46.),
            (58., 69.),
        ],
    ),
    side(
        -244.7,
        1.,
        2.32,
        2.55,
        &[
            (-185., -136.),
            (-121., -104.),
            (-96., -69.),
            (-61., -40.),
            (-24., 59.),
        ],
    ),
    side(
        248.5,
        -1.,
        2.35,
        3.05,
        &[(-183., -121.), (-109., -75.), (-56., -2.), (15., 54.)],
    ),
    side(
        259.5,
        1.,
        2.35,
        4.8,
        &[(-182., -109.), (-93., -2.), (16., 52.)],
    ),
    side(248.5, -1., 2.3, 3.35, LABS),
    side(259.5, 1., 2.3, 3.6, LABS),
    // Keep the paved entrance apron of Yueyuan 1/2 free of a tree row.
    Verge {
        drift: -5. / 316.,
        ..side(248.5, -1., 2.2, 3.35, ZHUO)
    },
    Verge {
        drift: -5. / 316.,
        ..side(259.5, 1., 2.2, 3.55, ZHUO)
    },
    // Zhiyuan. Breaks on the diagonal face dorms 2/3, 4/5 and 6/7.
    lane(
        (-516., -165.),
        (-493., -119.),
        -1.,
        1.15,
        &[(-161., -153.), (-135., -123.)],
    ),
    lane(
        (-479., -103.),
        (-424., 6.),
        -1.,
        1.42,
        &[(-93., -82.), (-65., -14.)],
    ),
    lane(
        (-479., -103.),
        (-424., 6.),
        1.,
        2.58,
        &[(-94., -82.), (-65., -14.)],
    ),
    lane((-424., 6.), (-395., 76.), -1., 2.15, &[(10., 69.)]),
    lane((-424., 6.), (-395., 76.), 1., 2.25, &[(10., 32.)]),
    lane(
        (-397., -110.),
        (-377., -224.),
        -1.,
        2.34,
        &[(-194., -177.), (-164., -141.), (-125., -117.)],
    ),
    lane((-397., -110.), (-377., -224.), 1., 2.58, &[(-194., -117.)]),
    lane(
        (-395., 76.),
        (-397., -110.),
        -1.,
        2.65,
        &[(-99., -10.), (4., 39.)],
    ),
    lane(
        (-395., 76.),
        (-397., -110.),
        1.,
        1.3,
        &[(-99., -59.), (-45., -10.), (4., 39.), (59., 71.)],
    ),
    avenue(-113.75, -1., 2.55, &[(-384., -363.), (-306., -264.)]),
    // Hui bends along the track. Protect the three courtyard approaches,
    // the path south of each block and the two links to the tennis courts.
    lane((-402., 87.), (-412., 148.), -1., 2.2, &[(101., 145.)]),
    lane((-402., 87.), (-412., 148.), 1., 2.55, &[(116., 145.)]),
    lane(
        (-412., 148.),
        (-429., 194.),
        -1.,
        2.15,
        &[(151., 157.), (173., 190.)],
    ),
    lane((-412., 148.), (-429., 194.), 1., 2.55, &[(153., 190.)]),
    lane((-429., 194.), (-446., 249.), -1., 1.62, &[(211., 231.)]),
    lane((-429., 194.), (-446., 249.), 1., 2.2, &[(199., 246.)]),
    lane((-446., 249.), (-453., 295.), -1., 1.65, &[(252., 278.)]),
    lane((-446., 249.), (-453., 295.), 1., 2.2, &[(253., 291.)]),
    lane((-453., 295.), (-450., 332.), -1., 1.6, &[(299., 315.)]),
    lane((-453., 295.), (-450., 332.), 1., 2.35, &[(299., 315.)]),
    lane((-450., 332.), (-439., 374.), -1., 1.62, &[(335., 360.)]),
    lane((-450., 332.), (-439., 374.), 1., 2.35, &[(335., 370.)]),
    lane((-439., 374.), (-426., 416.), -1., 1.45, &[(378., 394.)]),
    lane((-439., 374.), (-426., 416.), 1., 2.32, &[(377., 389.)]),
    // East side of Yueyuan, with through paths between groups.
    Verge {
        drift: -1. / 141.,
        ..side(346., -1., 2.12, 2.46, &[(428., 480.), (491., 542.)])
    },
    Verge {
        drift: -5. / 161.,
        ..side(349.4, -1., 2.12, 2.37, &[(560., 636.), (650., 696.)])
    },
    // West edge of the management lawn and the two park entrances.
    side(
        -86.,
        -1.,
        2.24,
        2.28,
        &[
            (-183., -171.),
            (-153., -97.),
            (-81., -74.),
            (-65., -40.),
            (-23., 62.),
        ],
    ),
    side(
        90.,
        1.,
        2.24,
        2.38,
        &[(-192., -163.), (-147., -101.), (-61., -44.), (-22., 62.)],
    ),
    // West track and parking, then the stadium and gym.
    side(
        -260.5,
        -1.,
        2.25,
        3.62,
        &[
            (148., 237.),
            (255., 304.),
            (333., 387.),
            (430., 491.),
            (515., 537.),
            (583., 624.),
            (643., 669.),
        ],
    ),
    side(
        -249.5,
        1.,
        2.25,
        3.15,
        &[(148., 237.), (255., 387.), (429., 548.), (582., 664.)],
    ),
    avenue(406.8, -1., 3.6, &[(-407., -269.), (-241., -119.)]),
    avenue(420.5, 1., 3.55, &[(-404., -376.)]),
    avenue(419.2, 1., 3.55, &[(-356., -296.)]),
    avenue(
        418.,
        1.,
        3.2,
        &[(-233., -222.), (-209., -182.), (-169., -141.)],
    ),
    avenue(407.5, -1., 4.3, &[(98., 238.), (270., 338.)]),
    avenue(416.5, 1., 4.45, &[(98., 236.)]),
    // Arc distances from the centre of the south bend. The outer walk
    // breaks at both slip lanes and at the road to the eastern worksite.
    Verge {
        arc: true,
        ..side(78.06, -1., 3.25, 2.84, &[(-124., 124.)])
    },
    Verge {
        arc: true,
        ..side(89.37, 1., 2.65, 3.45, &[(-121., -44.), (42., 80.)])
    },
    // East lab frontage and paths along the edge of the park.
    avenue(
        -78.3,
        -1.,
        2.46,
        &[(107., 133.), (151., 185.), (202., 229.)],
    ),
    avenue(-69.7, 1., 2.32, &[(106., 143.), (156., 187.), (199., 228.)]),
    avenue(
        -36.2,
        -1.,
        0.,
        &[(-231., -202.), (-189., -125.), (-113., -99.)],
    ),
    avenue(
        -27.8,
        1.,
        2.15,
        &[(-231., -204.), (-191., -148.), (-137., -99.)],
    ),
    // South entrance boulevard outside the median.
    side(
        -23.9,
        -1.,
        2.55,
        2.45,
        &[(521., 546.), (580., 598.), (612., 702.)],
    ),
    side(9.9, 1., 2.55, 4.65, &[(521., 546.), (580., 702.)]),
    side(-103., 1., 2.25, 2.85, &[(578., 598.), (612., 667.)]),
    Verge {
        drift: 1. / 133.,
        ..side(77.834, -1., 2.1, 3.1, &[(480., 599.)])
    },
    Verge {
        drift: 2. / 61.,
        ..side(71.91, -1., 2.1, 3.1, &[(615., 660.)])
    },
];

const CURB: f32 = 0.152;
const RUN: f32 = 2.1;
impl Verge {
    fn at(&self, t: f32, d: f32) -> Vec2 {
        if self.arc {
            let (sin, cos) = (t / 84.).sin_cos();
            return pt(-2., 412.) + pt(sin, cos) * (self.edge + self.sign * d);
        }
        let v = self.edge + self.sign * d + self.drift * (t - 412.);
        if self.along_x { pt(t, v) } else { pt(v, t) }
    }
    fn cross(&self, d: f32) -> f32 {
        let w = self.width;
        if d <= w {
            // Crossfall to the gutter, with a level granite kerbstone.
            return CURB + 0.016 * (d - 0.21).max(0.);
        }
        let x = d - w;
        let top = CURB + 0.016 * (w - 0.21);
        if self.turf == 0. {
            return 0.;
        }
        let crest = self.turf * 0.48;
        let crown = top + 0.055 + 0.032 * self.turf;
        if x <= 0.16 {
            top + 0.055
        } else if x <= crest {
            top + 0.055 + (crown - top - 0.055) * (x - 0.16) / (crest - 0.16)
        } else {
            crown * ((self.turf - x) / (self.turf - crest)).max(0.)
        }
    }
    fn level(&self, t: f32, d: f32, a: f32, b: f32) -> f32 {
        let u = (t - a).min(b - t);
        // Keep the kerb flush at the ends. Soil returns to grade over a
        // longer run, so the edge of the dropped footway is never buried.
        let run = if d > self.width { RUN + 0.54 } else { RUN };
        self.cross(d) * (u / run).clamp(0., 1.)
    }
    fn locate(&self, p: Vec2) -> Option<(f32, f32, f32, f32)> {
        let (t, v) = if self.arc {
            let q = p - pt(-2., 412.);
            if q.y < 0. || !(71. * 71. ..96. * 96.).contains(&q.length_squared()) {
                return None;
            }
            (q.x.atan2(q.y) * 84., q.length())
        } else if self.along_x {
            (p.x, p.y)
        } else {
            (p.y, p.x)
        };
        let d = (v - self.edge - self.drift * (t - 412.)) * self.sign;
        if d < -0.0001 || d > self.width + self.turf + 0.0001 {
            return None;
        }
        let d = d.clamp(0., self.width + self.turf);
        self.spans
            .iter()
            .find(|&&(a, b)| t >= a && t <= b)
            .map(|&(a, b)| (t, d, a, b))
    }
    fn height(&self, p: Vec2) -> Option<f32> {
        self.locate(p).map(|(t, d, a, b)| self.level(t, d, a, b))
    }
    fn draw(&self, s: &mut Scene, a: f32, b: f32) {
        let w = self.width;
        let at = |t, d, h| xyz(self.at(t, d), h + 0.024);
        let paving = |t: f32, d: f32| at(t, d, self.level(t, d, a, b));
        let mut knots = vec![a, a + RUN, b - RUN, b];
        // The turf falls outward and also tapers toward a crossing. Split
        // that bilinear patch so the triangle diagonal stays within 3 cm.
        if self.turf > 0. {
            for i in 1..4 {
                let d = RUN * i as f32 / 4.;
                knots.extend([a + d, b - d]);
            }
        }
        if b - a > 2. * (RUN + 0.54) {
            knots.extend([a + RUN + 0.54, b - RUN - 0.54]);
        } else {
            knots.push((a + b) * 0.5);
        }
        {
            let step = if self.arc { 1.35 } else { 12. };
            let n = ((b - a) / step).ceil() as usize;
            for i in 1..n {
                knots.push(a + (b - a) * i as f32 / n as f32);
            }
        }
        knots.sort_by(f32::total_cmp);
        knots.dedup_by(|l, r| (*l - *r).abs() < 0.001);
        for ts in knots.windows(2) {
            let (l, r) = (ts[0], ts[1]);
            let band = |s: &mut Scene, lo: f32, hi: f32, mat: u32, kind: f32| {
                s.quad(
                    [paving(l, lo), paving(l, hi), paving(r, hi), paving(r, lo)],
                    c(mat),
                    kind,
                );
            };
            s.face(
                [
                    at(l, 0., -0.04),
                    at(r, 0., -0.04),
                    paving(r, 0.),
                    paving(l, 0.),
                ],
                c(0x807b70),
            );
            if self.arc && self.sign < 0. {
                // Drainage strip beside the wider slip road junction.
                s.face(
                    [
                        at(l, 0., -0.004),
                        at(l, -0.75, -0.004),
                        at(r, -0.75, -0.004),
                        at(r, 0., -0.004),
                    ],
                    c(0x6d6c65),
                );
            }
            band(s, 0., 0.21, 0xc9c2ae, 0.);
            let (u, v) = (w * 0.53 - 0.15, w * 0.53 + 0.15);
            band(s, 0.21, u, STONE, 1.);
            band(s, u, v, 0xcaa25a, 0.);
            band(s, v, w - 0.15, STONE, 1.);
            band(s, w - 0.15, w, 0xb9b2a3, 0.);
            for i in 0..4 {
                let d = u + 0.032 + i as f32 * 0.073;
                let raised = |t, x| paving(t, x) + Vec3::Y * 0.006;
                s.face(
                    [
                        raised(l, d),
                        raised(l, d + 0.031),
                        raised(r, d + 0.031),
                        raised(r, d),
                    ],
                    c(0xe1bb72),
                );
            }
            if self.turf > 0. {
                let root = |t| at(t, w, self.level(t, w + 0.001, a, b));
                s.face([paving(l, w), paving(r, w), root(r), root(l)], c(0x817863));
                s.face(
                    [root(l), root(r), paving(r, w + 0.16), paving(l, w + 0.16)],
                    c(0xc6b99d),
                );
                band(s, w + 0.16, w + self.turf * 0.48, GRASS, 25.);
                band(s, w + self.turf * 0.48, w + self.turf, GRASS, 25.);
                let end = w + self.turf;
                s.face(
                    [
                        paving(l, end),
                        paving(r, end),
                        at(r, end, -0.05),
                        at(l, end, -0.05),
                    ],
                    c(0x78643d),
                );
            } else {
                s.face(
                    [paving(l, w), paving(r, w), at(r, w, -0.05), at(l, w, -0.05)],
                    c(0x8c8579),
                );
            }
        }
        let joint = |s: &mut Scene, t: f32, lo: f32, hi: f32, half: f32, col| {
            let p = |t, d| paving(t, d) + Vec3::Y * 0.008;
            s.face(
                [
                    p(t - half, lo),
                    p(t - half, hi),
                    p(t + half, hi),
                    p(t + half, lo),
                ],
                c(col),
            );
        };
        for i in 1..((b - a) / 1.5).ceil() as i32 {
            let t = a + i as f32 * 1.5;
            if t < b - 0.02 {
                joint(s, t, 0., if i % 2 == 0 { w } else { 0.21 }, 0.009, 0x8f8879);
            }
        }
        for t in [a + 0.55, b - 0.55] {
            for i in -2..=2 {
                joint(s, t + i as f32 * 0.105, 0.3, w - 0.23, 0.033, 0xd0a455);
            }
        }
        if self.turf < 1.9 || (self.arc && self.sign < 0.) {
            return;
        }
        let interval = if self.along_x { 7.1 } else { 8.2 };
        let count = ((b - a - 4.) / interval).round() as usize;
        for i in 0..count {
            let t = a + 2. + (b - a - 4.) * (i as f32 + 0.5) / count as f32;
            let p = self.at(t, w + self.turf * 0.48);
            if (p.x < -120. && (418. ..424.).contains(&p.y) && p.x > -240.)
                || p.x > 259. && p.x < 270. && (112. ..183.).contains(&p.y)
            {
                continue;
            }
            if landscape::free(s, p, 2.45) {
                let scale = if self.turf >= 3.5 { 0.88 } else { 0.67 };
                landscape::tree(s, p, i, scale);
            }
            if self.turf >= 3. && (i % 3 != 1 || self.along_x) {
                let q = self.at(t + 1.9, w + 0.82);
                if landscape::free(s, q, 0.85) {
                    landscape::shrub(s, q, 0.84, i);
                }
            }
        }
    }
}

// Placement checks also include the dropped kerbs at both ends.
pub(super) fn on_walk(p: Vec2) -> bool {
    VERGES
        .iter()
        .any(|v| v.locate(p).is_some_and(|(_, d, _, _)| d < v.width + 0.25))
}

pub(super) fn height(p: Vec2) -> f32 {
    if p.y < -230. || p.y > 702. {
        return 0.;
    }
    // Reused for every foot, wheel and collision sample. Only project
    // onto verges close to this 32 m map cell.
    use std::sync::OnceLock;
    const COLS: usize = 30;
    const ROWS: usize = 31;
    static GRID: OnceLock<Vec<Vec<usize>>> = OnceLock::new();
    let cell = |p: Vec2| ((p + pt(544., 256.)) / 32.).floor().as_ivec2();
    let index = |x: i32, y: i32| y as usize * COLS + x as usize;
    let q = cell(p);
    if q.x < 0 || q.x >= COLS as i32 {
        return 0.;
    }
    let grid = GRID.get_or_init(|| {
        let mut bins = vec![Vec::new(); COLS * ROWS];
        for (i, v) in VERGES.iter().enumerate() {
            for &(a, b) in v.spans {
                let mut lo = Vec2::splat(f32::INFINITY);
                let mut hi = -lo;
                for t in [a, b, 0_f32.clamp(a, b)] {
                    for d in [0., v.width + v.turf] {
                        let p = v.at(t, d);
                        lo = lo.min(p);
                        hi = hi.max(p);
                    }
                }
                let u = cell(lo - Vec2::splat(0.01));
                let w = cell(hi + Vec2::splat(0.01));
                for y in u.y..=w.y {
                    for x in u.x..=w.x {
                        let bin = &mut bins[index(x, y)];
                        if bin.last() != Some(&i) {
                            bin.push(i);
                        }
                    }
                }
            }
        }
        bins
    });
    grid[index(q.x, q.y)]
        .iter()
        .find_map(|&i| VERGES[i].height(p))
        .unwrap_or(0.)
}
pub(super) fn map(mid: Vec2, k: f32) {
    for v in VERGES {
        for &(a, b) in v.spans {
            let n = if v.arc {
                ((b - a) / 6.).ceil() as usize
            } else {
                1
            };
            for i in 0..n {
                let q = |j, d| mid + v.at(a + (b - a) * j as f32 / n as f32, d) * k;
                for (d, width, color) in [
                    (0.5 * v.width, v.width, 0xe0d7c4),
                    (v.width + v.turf * 0.5, v.turf, 0x789e58),
                ] {
                    if width <= 0. {
                        continue;
                    }
                    let (p, r) = (q(i, d), q(i + 1, d));
                    draw_line(p.x, p.y, r.x, r.y, width * k, c(color));
                }
            }
        }
    }
}

pub(super) fn build(s: &mut Scene) {
    for v in VERGES {
        for &(a, b) in v.spans {
            v.draw(s, a, b);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn export_verges(folder: &str) {
    use std::fmt::Write;
    let mut out = String::from(
        "edge_x,edge_z,end_x,end_z,normal_x,normal_z,walk_width,grass_width,kerb_height,crest_height,arc_radius,station_from,station_to,drift\n",
    );
    for v in VERGES {
        for &(a, b) in v.spans {
            let p = v.at(a, 0.);
            let q = v.at(b, 0.);
            let n = v.at(a, 1.) - p;
            writeln!(
                out,
                "{:.3},{:.3},{:.3},{:.3},{},{},{},{},{},{:.3},{},{},{},{}",
                p.x,
                p.y,
                q.x,
                q.y,
                n.x,
                n.y,
                v.width,
                v.turf,
                CURB,
                v.level((a + b) * 0.5, v.width + 0.48 * v.turf, a, b),
                if v.arc { v.edge } else { 0. },
                a,
                b,
                v.drift
            )
            .unwrap();
        }
    }
    std::fs::write(format!("{folder}/verges.csv"), out).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_verge_rises_from_the_lane_and_ends_flush() {
        let mut count = 0;
        let mut meters = 0.;
        for v in VERGES {
            for &(a, b) in v.spans {
                count += 1;
                meters += if v.arc {
                    (b - a) * v.edge / 84.
                } else {
                    v.at(a, 0.).distance(v.at(b, 0.))
                };
                let t = (a + b) * 0.5;
                let w = v.width;
                for (u, d) in [(a, w / 2.), (b, w / 2.), (t, -0.2), (t, w + v.turf + 0.1)] {
                    let p = v.at(u, d);
                    assert!(
                        height(p) < 0.002,
                        "{p:?} should return to street level, got {}",
                        height(p)
                    );
                }
                for d in [0.02, w * 0.52, w - 0.02, w + v.turf * 0.48] {
                    let p = v.at(t, d);
                    assert!(
                        (grade(p) - v.level(t, d, a, b)).abs() < 0.002,
                        "profile at {p:?} {} vs {}",
                        grade(p),
                        v.level(t, d, a, b)
                    );
                }
                assert!(height(v.at(t, 0.05)) > 0.15);
                if v.turf > 0. {
                    assert!(height(v.at(t, w + 0.48 * v.turf)) > height(v.at(t, w - 0.02)) + 0.05);
                }
            }
        }
        println!("{count} spans, {meters} metres");
    }

    #[test]
    fn through_lanes_crosswalks_and_entrances_stay_level() {
        let s = world();
        for r in &s.roads {
            if r.width < 7. {
                continue;
            }
            let n = (r.b - r.a).normalize().perp();
            let count = (r.a.distance(r.b) * 2.).ceil() as usize;
            for i in 0..=count {
                for f in [-0.49, 0., 0.49] {
                    let p = r.a.lerp(r.b, i as f32 / count as f32) + n * r.width * f;
                    assert!(
                        height(p) < 0.003,
                        "verge covers lane at {p:?} from {:?} to {:?}",
                        r.a,
                        r.b
                    );
                    assert!(landscape::height(p) < 0.003, "lawn covers lane at {p:?}");
                }
            }
        }
        for (x, z) in [
            (-256.5, -70.67),
            (-256.5, 12.32),
            (260.6, 142.13),
            (260.6, 236.75),
            (260.6, 281.),
            (260.6, 369.),
            (188., 94.),
            (-175.5, 421.),
            (-216., 421.),
            (-134., 421.),
            (0., 94.),
        ] {
            assert_eq!(height(pt(x, z)), 0.);
        }
    }
    #[test]
    fn profiles_stay_clear_of_other_terrain_and_gate_walks() {
        let s = world();
        let mut conflicts = Vec::new();
        for v in VERGES {
            for &(a, b) in v.spans {
                let mut bad = false;
                for j in 0..((b - a) * 2.) as i32 {
                    let t = a + 0.25 + j as f32 * 0.5;
                    for d in [
                        0.1,
                        v.width * 0.5,
                        v.width - 0.1,
                        v.width + v.turf * 0.5,
                        v.width + v.turf * 0.95,
                    ] {
                        let p = v.at(t, d);
                        let g = traversal::vehicle_ground(p);
                        if (g - v.level(t, d, a, b)).abs() > 0.002
                            || VERGES.iter().filter(|u| u.height(p).is_some()).count() > 1
                        {
                            conflicts.push((p, g, "overlap"));
                            bad = true;
                            break;
                        }
                        if s.roads
                            .iter()
                            .any(|r| r.width < 7. && roads::distance(*r, p) < r.width * 0.47)
                        {
                            conflicts.push((p, g, "walk"));
                            bad = true;
                            break;
                        }
                    }
                    if bad {
                        break;
                    }
                }
            }
        }
        assert!(conflicts.is_empty(), "{conflicts:?}");
    }
    #[test]
    fn fast_riders_stop_at_verges_and_can_use_the_entrance() {
        let s = world();
        for x in [139., 188.] {
            for car in [false, true] {
                let mut g = Game {
                    p: pt(x, 87.),
                    face: PI,
                    bike: !car,
                    driving: car,
                    velocity: pt(0., 20.),
                    ..Default::default()
                };
                g.nearby_solids(&s);
                g.vehicle_step(0.55);
                if x == 139. {
                    assert!(g.p.y < 92.5);
                } else {
                    assert!(g.p.y > 97.);
                }
            }
        }
    }
    #[test]
    fn walking_from_lane_to_turf_follows_both_rises() {
        let s = world();
        let mut g = Game {
            p: pt(-204.5, 83.),
            face: 0.,
            ..Default::default()
        };
        g.nearby_solids(&s);
        let mut high = 0_f32;
        for _ in 0..180 {
            g.velocity = pt(0., -3.2);
            g.foot_step(1. / 60., false, false);
            high = high.max(g.h);
            assert!(
                (g.h - height(g.p)).abs() < 0.006,
                "foot contact at {:?} {}",
                g.p,
                g.h
            );
        }
        assert!(
            high > 0.32 && g.p.y < 74. && g.h < 0.001,
            "end {:?}, peak {high}",
            g.p
        );
    }
}
