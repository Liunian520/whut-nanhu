//! Ring-road verges and paths around the two unequal arms of the lake.
use super::*;

const PAVING: u32 = 0xe9deca;
const CLIPPED: u32 = 0x4b652f;

fn path(s: &mut Scene, width: f32, points: &[(f32, f32)]) {
    for v in points.windows(2) {
        campus::road(s, v[0].into(), v[1].into(), width);
    }
}

// Short strips follow the planting lines along both road edges.
fn verge(s: &mut Scene, a: Vec2, b: Vec2, width: f32, h: f32) {
    let normal = (b - a).normalize().perp() * width * 0.5;
    let top = Vec3::Y * h;
    let base = [a - normal, b - normal, b + normal, a + normal].map(|p| xyz(p, 0.018));
    s.quad(base.map(|p| p + top), c(CLIPPED), 13.);
    for i in 0..4 {
        let p = base[i];
        let q = base[(i + 1) % 4];
        s.quad([p, q, q + top, p + top], shade(CLIPPED, 0.81), 13.);
    }
}

fn plant(s: &mut Scene, p: Vec2, i: usize, size: f32) {
    if !clear(&s.walls, p, 2.05)
        || shore(p) > -1.5
        || s.roads.iter().any(|r| {
            let d = r.b - r.a;
            let q = r.a + d * ((p - r.a).dot(d) / d.length_squared()).clamp(0., 1.);
            q.distance(p) < r.width * 0.5 + 0.84
        })
    {
        return;
    }
    s.scaled_tree(p.x, p.y, [4, 7, 1, 4, 0, 6, 4, 1, 5][i % 9], size);
}

fn row(s: &mut Scene, points: &[(f32, f32)], spacing: f32, size: f32) {
    let mut j = 0;
    let mut d = spacing * 0.22;
    for pair in points.windows(2) {
        let a: Vec2 = pair[0].into();
        let b: Vec2 = pair[1].into();
        let len = a.distance(b);
        while d < len {
            plant(s, a.lerp(b, d / len), j, size);
            d += spacing;
            j += 1;
        }
        d -= len;
    }
}

fn courtyard(s: &mut Scene) {
    // Rectangular lawns on either side of the covered walk. Narrow paths
    // link the ends of the building with the bridge landing and ring road.
    path(s, 4.2, &[(-63., -319.4), (63., -319.4)]);
    path(s, 3., &[(-64., -300.), (-26., -300.)]);
    path(s, 3., &[(26., -300.), (64., -300.)]);
    for k in [-1., 1.] {
        let edge = |x, z| (k * x, z);
        path(
            s,
            3.2,
            &[
                edge(6., -353.4),
                edge(21., -351.6),
                edge(35., -347.3),
                edge(47., -339.5),
                edge(57., -330.),
                edge(64., -319.4),
                edge(69., -307.),
                edge(72., -294.),
            ],
        );
        path(
            s,
            2.6,
            &[edge(35., -347.), edge(36., -335.), edge(36., -319.4)],
        );
        path(s, 3.1, &[edge(46., -340.), edge(55., -345.)]);
        path(s, 3.4, &[edge(65., -319.), edge(79., -314.)]);
        let x = k * 35.5;
        s.floor(x, -310., 54., 14.6, 0.014, 0x8cb451);
        for z in [-316.35, -303.4] {
            verge(s, pt(k * 8.9, z), pt(k * 60., z), 0.88, 0.49);
        }
        for side in [-1., 1.] {
            let x = x + side * 26.06;
            verge(s, pt(x, -315.8), pt(x, -304.), 0.85, 0.48);
        }
        for (i, (x, z)) in [
            (14., -308.),
            (24., -311.),
            (31., -307.),
            (42., -309.),
            (52., -306.),
            (50., -327.),
            (42., -331.),
            (45., -335.),
            (42., -324.),
            (62., -308.),
            (68., -300.),
        ]
        .into_iter()
        .enumerate()
        {
            plant(s, pt(x * k, z), i, if i % 3 == 0 { 1.14 } else { 0.86 });
        }
        for (x, z) in [
            (14., -349.),
            (23., -348.),
            (40., -337.),
            (51., -324.),
            (15., -305.),
            (56., -311.),
        ] {
            let p = pt(k * x, z);
            for i in 0..5 {
                let q = xyz(p + dir(i as f32 * 2.4) * 1.3, 0.78);
                s.ball(
                    q,
                    vec3(1.46, 0.91, 1.32),
                    [0x466337, 0x566f32, 0x415a2e][i % 3],
                );
            }
        }
        // Crescent lawn edge below the north entrance.
        verge(s, pt(k * 8., -350.), pt(k * 24., -348.6), 1.05, 0.54);
        verge(s, pt(k * 8., -350.), pt(k * 8., -347.5), 1.05, 0.54);
    }
}

fn boulevard(s: &mut Scene) {
    for k in [-1., 1.] {
        for outer in [-1., 1.] {
            let offset = outer * 8.8;
            let at = |i: i32| {
                let a = i as f32 * PI / 84.;
                pt(
                    1. + k * (87. + offset) * a.sin(),
                    -280. - (84. + offset) * a.cos(),
                )
            };
            for i in 4..42 {
                let p = at(i);
                let q = at(i + 1);
                if (p.y + 302.).abs() < 6.5
                    || (p.y + 314.).abs() < 2.7
                    || (p.x.abs() - 55.).abs() < 2.6
                {
                    continue;
                }
                verge(s, p, q, 1.44, 0.54);
            }
            for i in (4..=42).step_by(2) {
                let p = at(i);
                plant(
                    s,
                    p,
                    i as usize + usize::from(outer > 0.),
                    if k < 0. { 1.49 } else { 1.37 },
                );
            }
            let x = |z: f32| {
                let t = ((-z - 217.) / 63.).clamp(0., 1.);
                let delta = if k < 0. { 6. } else { 4. };
                2. + k * (82. + delta * t + offset)
            };
            for i in 0..8 {
                let z = -278. + 6.85 * i as f32;
                let p = pt(x(z), z);
                verge(s, p, pt(x(z + 6.85), z + 6.85), 1.27, 0.53);
                plant(s, p, i, 1.2);
            }
        }
    }
    // Second rows continue behind the inner kerb. Stop before the two
    // footpaths come together against the north wall.
    for k in [-1., 1.] {
        row(
            s,
            &[
                (k * 52., -332.),
                (k * 61., -322.),
                (k * 67., -306.),
                (k * 72., -295.),
            ],
            6.9,
            1.21,
        );
        row(
            s,
            &[
                (k * 49., -341.),
                (k * 38., -347.7),
                (k * 25., -353.),
                (k * 12., -355.5),
            ],
            6.1,
            1.24,
        );
    }
    // Zebra crossing and paved shoulders at the south abutment.
    s.floor(CENTER.x, -370.9, 29.9, 6.8, 0.014, PAVING);
    for i in -10..=10 {
        s.floor(
            CENTER.x + i as f32 * 0.82,
            -368.9,
            0.43,
            3.48,
            0.041,
            0xe8e3d7,
        );
    }
    for k in [-1., 1.] {
        let p = pt(CENTER.x + 10.46 * k, -368.);
        for i in 0..3 {
            let x = p.x + k * 1.62 * i as f32;
            s.cube(x, 0.36, p.y, 0.29, 0.72, 0.29, STONE);
            s.cube(x, 0.71, p.y, 0.34, 0.09, 0.34, COPING);
        }
    }
}

fn lookout(s: &mut Scene) {
    // The small round platform is on the outside of the east bend.
    let center = pt(104., -380.4);
    for (r, y, n) in [
        (5.36, 0.041, 0xa79e87),
        (4.92, 0.049, PAVING),
        (3.75, 0.054, 0xd3b593),
        (3.44, 0.06, PAVING),
    ] {
        s.oval(center.x, y, center.y, r, r, n);
    }
    let p = |i, y| xyz(center + dir(i as f32 * PI / 12.) * 5.07, y);
    for i in 7..=21 {
        let a = p(i, 0.);
        let b = p(i, 1.08);
        s.wall(a.x, a.z, 0.21, 0.21);
        s.rod(a, b, 0.10, 0.10, 0x806548, 6);
        if i < 21 {
            for h in [0.43, 0.99] {
                s.rod(p(i, h), p(i + 1, h), 0.069, 0.069, 0x795443, 6);
            }
        }
    }
    // Curved orange paving visible on the inner bank, separate from the
    // quieter strip of grass along the water.
    let q = |a: f32, r: f32| xyz(pt(84., -319.) + dir(a) * r, 0.028);
    for i in -3..21 {
        let a = i as f32 * 0.063;
        let b = a + 0.063;
        for (r, t, n) in [
            (7., 7.45, STONE),
            (7.45, 13.8, 0xba8567),
            (13.8, 14.4, STONE),
        ] {
            s.face([q(a, r), q(b, r), q(b, t), q(a, t)], c(n));
        }
    }
}

fn paths(s: &mut Scene) {
    // The east footpath follows the cove. On the west, leave the channel
    // beside the ring road wooded and connect only to the two clearings.
    path(
        s,
        2.45,
        &[
            (16., -369.),
            (31., -372.),
            (46., -373.),
            (58., -369.),
            (70., -362.),
            (80., -351.),
            (93., -342.),
            (103., -332.),
            (111., -319.),
            (124., -313.),
            (142., -312.),
            (161., -316.),
        ],
    );
    path(
        s,
        2.35,
        &[
            (42., -361.),
            (58., -358.),
            (70., -346.),
            (83., -331.),
            (92., -320.),
            (105., -315.),
            (112., -319.),
        ],
    );
    path(s, 2.2, &[(91., -335.), (81., -332.), (70., -320.)]);
    path(
        s,
        2.45,
        &[
            (27., -412.),
            (53., -408.),
            (73., -409.),
            (85., -399.),
            (98., -392.),
            (104., -381.),
        ],
    );
    path(
        s,
        2.55,
        &[(124., -416.), (116., -403.), (110., -391.), (104., -381.)],
    );
    path(
        s,
        2.45,
        &[
            (116., -402.),
            (131., -384.),
            (147., -371.),
            (165., -366.),
            (187., -371.),
            (217., -378.),
        ],
    );
    path(
        s,
        2.3,
        &[
            (-79., -321.),
            (-95., -325.),
            (-113., -327.),
            (-131., -326.),
            (-148., -317.),
            (-159., -305.),
        ],
    );
    path(
        s,
        2.25,
        &[
            (-139., -323.),
            (-154., -332.),
            (-171., -328.),
            (-187., -315.),
        ],
    );
}

fn groves(s: &mut Scene) {
    row(
        s,
        &[
            (-19., -379.),
            (-42., -374.),
            (-63., -365.),
            (-78., -353.),
            (-93., -334.),
        ],
        5.8,
        1.48,
    );
    row(
        s,
        &[(-32., -371.), (-64., -357.), (-86., -337.), (-97., -313.)],
        6.8,
        1.31,
    );
    row(
        s,
        &[
            (-26., -410.),
            (-71., -398.),
            (-114., -381.),
            (-160., -371.),
            (-191., -362.),
        ],
        5.9,
        1.39,
    );
    row(
        s,
        &[(-16., -418.), (-74., -408.), (-136., -391.), (-198., -376.)],
        6.2,
        1.24,
    );
    row(
        s,
        &[(-75., -415.), (-134., -397.), (-187., -382.)],
        6.9,
        1.19,
    );
    row(
        s,
        &[
            (-91., -321.),
            (-132., -330.),
            (-164., -335.),
            (-191., -327.),
        ],
        6.6,
        1.21,
    );
    row(
        s,
        &[
            (-100., -311.),
            (-127., -318.),
            (-145., -315.),
            (-177., -324.),
        ],
        7.3,
        1.12,
    );
    row(
        s,
        &[
            (18., -417.),
            (65., -416.),
            (118., -408.),
            (166., -393.),
            (203., -383.),
        ],
        7.1,
        1.17,
    );
    row(
        s,
        &[(18., -409.), (58., -405.), (80., -398.), (96., -386.)],
        8.5,
        1.06,
    );
    row(
        s,
        &[(18., -434.5), (87., -432.), (133., -422.), (210., -401.)],
        6.8,
        0.89,
    );
    row(s, &[(18., -378.), (39., -378.), (60., -367.)], 8.4, 1.04);
    row(s, &[(55., -353.), (75., -337.), (93., -314.)], 7.9, 1.18);
    row(s, &[(93., -311.), (158., -311.)], 7.1, 0.71);
    row(
        s,
        &[(14., -440.), (21., -469.), (17., -485.), (12., -517.)],
        6.7,
        1.34,
    );
    row(s, &[(-44., -454.), (-35., -472.), (-16., -485.)], 6.2, 1.22);
    // Irregular clusters on the far side leave the lawn on the inner
    // bank, the path and the wildlife observation point free.
    let mut rng = light::Seed(37892);
    for (x, z, rx, rz, n) in [
        (-50., -403., 37., 7., 36),
        (-86., -344., 9., 16., 21),
        (-94., -386., 25., 9., 29),
        (112., -396., 17., 14., 18),
        (143., -383., 36., 19., 32),
        (75., -405., 27., 12., 15),
        (58., -469., 46., 32., 121),
        (41., -506., 33., 25., 45),
        (-22., -464., 16., 21., 15),
        (-94., -380., 31., 12., 16),
        (166., -175., 67., 26., 69),
        (203., -133., 20., 31., 22),
        (-124., -317., 39., 10., 14),
        (61., -348., 13., 9., 9),
        (-174., -379., 28., 13., 24),
    ] {
        for i in 0..n {
            let p = pt(x + rx * rng.signed(), z + rz * rng.signed());
            if clear(&s.walls, p, 3.45) {
                plant(s, p, i, 0.91 + 0.49 * rng.unit());
            }
        }
    }
}

// Small blue and grey roof beside the continuation of the bridge axis.
fn north_approach(s: &mut Scene) {
    s.origin = vec3(-16.7, 0., -464.5);
    s.yaw = -0.102;
    landmarks::wing(s, 0., 0., 10.6, 22., 1);
    s.cube(0., 4.26, -4.3, 11.22, 0.24, 14.24, 0x41658a);
    for i in -6..=6 {
        s.cube(i as f32 * 0.87, 4.39, -4.3, 0.06, 0.062, 14.2, 0x7393a1);
    }
    s.yaw = 0.;
    s.origin = Vec3::ZERO;
    row(
        s,
        &[(-186., -401.), (-144., -426.), (-74., -470.), (-41., -490.)],
        6.1,
        1.2,
    );
    row(s, &[(10., -437.), (8., -467.), (10., -508.)], 6.4, 1.14);
    // Continue the pale pedestrian strips past the northern junction.
    for x in [-11., 10.] {
        campus::lamp(s, x, -421.);
    }
}
pub(super) fn build(s: &mut Scene) {
    north_approach(s);
    courtyard(s);
    paths(s);
    boulevard(s);
    lookout(s);
    groves(s);
}
