//! Campus coordinates in approximate metres, origin at the library.
//! +Z points down the long axis towards Zhuoyue Gate. See docs/SURVEY.md.
use super::*;
use light::Seed;
mod beds;
pub(crate) use beds::Bed;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use beds::export_beds;
mod landscape;
mod roads;
mod verges;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use roads::export_markings;
pub use roads::{islands, on_road};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use verges::export_verges;
pub fn grade(p: Vec2) -> f32 {
    roads::axial_grade(p)
        .max(verges::height(p))
        .max(landscape::height(p))
        .max(beds::height(p))
}

const STONE: u32 = 0xe9deca;
const GRASS: u32 = 0x94c876;
const TAR: u32 = 0x788698;
const LINE: u32 = 0xe0ded0;
const HEDGE: u32 = 0x4b652f;

#[derive(Clone, Copy)]
pub struct Road {
    pub a: Vec2,
    pub b: Vec2,
    pub width: f32,
}
fn strip(s: &mut Scene, a: Vec2, b: Vec2, w: f32, y: f32, col: u32) {
    let u = (b - a).normalize_or_zero().perp() * w * 0.5;
    s.quad(
        [xyz(a - u, y), xyz(b - u, y), xyz(b + u, y), xyz(a + u, y)],
        c(col),
        geometry::surface(col),
    );
}
pub(super) fn road(s: &mut Scene, a: Vec2, b: Vec2, w: f32) {
    s.roads.push(Road { a, b, width: w });
    let l = a.distance(b);
    let d = (b - a) / l;
    let foot = w < 7.;
    strip(
        s,
        a - d * w * 0.51,
        b + d * w * 0.51,
        w + if foot { 0.48 } else { 4.4 },
        0.008,
        if foot { 0x8e8a7e } else { STONE },
    );
    strip(
        s,
        a - d * w * 0.5,
        b + d * w * 0.5,
        w,
        if foot { 0.012 } else { 0.022 },
        if foot { STONE } else { TAR },
    );
}
fn chain(s: &mut Scene, w: f32, points: &[(f32, f32)]) {
    for pair in points.windows(2) {
        road(s, pair[0].into(), pair[1].into(), w)
    }
}
// Meet the two kerbs at the bisector of each bend around Boxue North.
// Square end caps here would protrude across the paths by the bridge.
fn curve_road(s: &mut Scene, points: &[Vec2], width: f32) {
    let mut start_normal = (points[1] - points[0]).normalize().perp();
    for (i, pair) in points.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let d = (b - a).normalize();
        let n = d.perp();
        let next = points.get(i + 2).map_or(n, |p| (*p - b).normalize().perp());
        let end_normal = (n + next) / (1. + n.dot(next));
        s.roads.push(Road { a, b, width });
        for (r, y, color) in [(width * 0.5 + 2.2, 0.008, STONE), (width * 0.5, 0.022, TAR)] {
            s.quad(
                [
                    xyz(a - start_normal * r, y),
                    xyz(b - end_normal * r, y),
                    xyz(b + end_normal * r, y),
                    xyz(a + start_normal * r, y),
                ],
                c(color),
                geometry::surface(color),
            );
        }
        start_normal = end_normal;
    }
}
// Keep each main junction at a common node, including the narrower
// library frontage and the western road between the sports grounds.
fn network(s: &mut Scene) {
    for x in [-80., 84.] {
        road(s, pt(x, -217.), pt(x, 87.), 12.);
    }
    road(s, pt(-250., -303.), pt(-250., 87.), 10.6);
    chain(
        s,
        11.,
        &[(-250., 87.), (-255., 141.), (-255., 413.), (-255., 692.)],
    );
    chain(
        s,
        11.,
        &[(254., -213.), (254., 87.), (254., 412.), (249., 728.)],
    );
    chain(
        s,
        11.,
        &[
            (-529., 94.),
            (-480., 87.),
            (-395., 87.),
            (-250., 87.),
            (-80., 87.),
            (84., 87.),
            (254., 87.),
            (337., 87.),
            (380., 94.),
        ],
    );
    chain(
        s,
        12.,
        &[(-250., -217.), (-80., -217.), (84., -217.), (254., -213.)],
    );
    // The teaching wings are separated by lawns and footpaths.
    chain(s, 8., &[(-250., -303.), (-86., -302.)]);
    chain(
        s,
        8.,
        &[
            (85., -302.),
            (186., -299.),
            (221., -294.),
            (252., -294.),
            (278., -301.),
            (312., -307.),
            (359., -323.),
        ],
    );
    let mut curve = vec![pt(-80., -217.), pt(-86., -244.)];
    for i in -12..=12 {
        let a = i as f32 * PI / 24.;
        curve.push(pt(1. + 87. * a.sin(), -280. - 84. * a.cos()));
    }
    curve.extend([pt(85., -244.), pt(84., -217.)]);
    curve_road(s, &curve, 12.);
    let center = lake::CENTER;
    let approach = Vec2::Y * lake::HALF_RUN;
    road(s, pt(center.x, -364.), center + approach, lake::ROAD);
    s.roads.push(Road {
        a: center + approach,
        b: center - approach,
        width: lake::ROAD,
    });
    road(s, center - approach, pt(center.x, -428.), lake::ROAD);
    chain(
        s,
        10.,
        &[
            (-69., -418.),
            (1., -428.),
            (48., -428.),
            (99., -423.),
            (155., -407.),
            (215., -389.),
            (242., -383.),
            (281., -385.),
            (318., -361.),
            (359., -323.),
        ],
    );
    roads::districts(s);
    roads::southern_arc(s);
    for x in [-80., 84.] {
        for i in 0..11 {
            let z = -190. + 26. * i as f32;
            if (z + 163.).abs() < 6. || (z + 74.).abs() < 6. {
                continue;
            }
            lamp(s, x + 7.4, z);
        }
    }
}
pub fn lamp(s: &mut Scene, x: f32, z: f32) {
    let p = vec3(x, 0., z);
    s.rod(p, p + Vec3::Y * 7.4, 0.118, 0.071, 0x737c7d, 6);
    for k in [-1., 1.] {
        s.rod(
            p + Vec3::Y * 6.1,
            p + vec3(k * 1.9, 8.2, 0.),
            0.075,
            0.05,
            0xb3b7b6,
            4,
        );
        s.cube(x + k * 2.14, 8.18, z, 0.88, 0.13, 0.39, 0xc1c4bf);
    }
}
// Repeating facades use world-space window bays, with actual cornices,
// projecting stair cores, service roofs and parapets in the geometry.
pub fn block(s: &mut Scene, x: f32, z: f32, w: f32, d: f32, floors: i32, material: u32) {
    let h = 3.6 * floors as f32;
    s.wall(x, z, w + 0.6, d + 0.6);
    s.cube(x, h * 0.5, z, w, h, d, material);
    s.cube(x, h, z, w + 0.74, 0.57, d + 0.74, 0xe1d9cc);
    s.floor(x, z, w - 0.63, d - 0.63, h + 0.31, 0x676964);
    s.cube(x, 0.62, z, w + 0.32, 1.24, d + 0.32, 0x726e66);
    if matches!(material, 0xb9b3aa | 0xb39580 | 0xc7c0b1 | 0xaba69e) {
        for j in 1..floors {
            let y = 3.6 * j as f32;
            s.cube(x, y, z + d * 0.5 + 0.33, w, 0.22, 1.16, 0xc7c0b1);
            s.cube(x, y + 0.65, z + d * 0.5 + 0.88, w, 0.86, 0.11, 0x797d7b);
            s.cube(x, y + 1.12, z + d * 0.5 + 0.91, w, 0.082, 0.18, 0xe1d9cc);
        }
    }
    let cores = (w / 28.).ceil() as i32;
    for j in 0..cores {
        let u = x + w * ((j as f32 + 0.5) / cores as f32 - 0.5);
        s.cube(u, h * 0.5 + 1., z, 4.7, h + 2., d + 1.31, 0xc7c0b1);
        s.cube(u, h * 0.5, z + d * 0.5 + 0.72, 2.6, h - 1., 0.19, 0x45748a);
        s.cube(u, 3.42, z + d * 0.5 + 1.7, 6.8, 0.33, 3.6, PAPER);
        s.cube(u, 1.62, z + d * 0.5 + 0.94, 3.25, 3.24, 0.47, 0x244860);
        s.cube(u, h + 2., z, 5.3, 0.33, d + 1.7, 0xaca79c);
    }
}
fn districts(s: &mut Scene) {
    landmarks::library_neighbors(s);
    buildings::districts(s);
    zhiyuan::build(s);
    life::build(s);
    // The former court at (328,-340) overlapped the entrance roundabout.
    // The later overhead view shows three rows by Zhiyuan, the north one shorter.
    for (x, z, count) in [(-315., -202., 3), (-315., -170., 3), (-324., -138., 4)] {
        s.floor(x, z, 18. * count as f32, 32., 0.015, 0x587472);
        for j in 0..count {
            let x = x + (j as f32 - (count - 1) as f32 * 0.5) * 18.;
            s.floor(x, z, 15., 28., 0.016, LINE);
            s.floor(x, z, 14.7, 27.7, 0.018, 0x406965);
            s.floor(x, z, 14.8, 0.12, 0.024, LINE);
            for j in [-1., 1.] {
                s.floor(x, z + 11. * j, 5., 5.7, 0.023, 0xa76452);
                s.cube(x, 1.65, z + 13. * j, 0.14, 3.3, 0.14, 0xd8dedc);
                s.cube(x, 3.35, z + 12.8 * j, 1.85, 1.2, 0.13, 0xb1bdbe);
            }
        }
    }
}
// Duck feeding and observation areas within the traced bends of the lake.
pub fn pond(side: f32, j: usize) -> (Vec2, Vec2) {
    let (x, z, rx, rz) = match (side > 0., j) {
        (true, 0) => (49., -390.5, 13., 6.7),
        (true, 2) => (113., -364., 11., 10.),
        (true, 5) => (188., -331., 12., 9.5),
        (false, 0) => (-53., -385.5, 12., 6.7),
        (false, 2) => (-110., -353., 17., 17.),
        _ => unreachable!("unknown feeding area"),
    };
    (pt(x, z), pt(rx, rz))
}
fn grounds(s: &mut Scene) {
    beds::build(s);
    boxue::plaza_and_forecourt(s);
    library::square(s);
    boxue::east_garden(s);
    landscape::build(s);
    chain(
        s,
        3.2,
        &[
            (38., -428.),
            (46., -460.),
            (43., -482.),
            (67., -528.),
            (96., -579.),
        ],
    );
    chain(s, 3.2, &[(101., -421.), (117., -449.), (148., -490.)]);
    lake::build(s);
    wildlife::habitat(s);
    // Keep the old lake and entrance-canopy streams independent of the
    // replaced fields. Offsets count two coordinate samples per old site.
    let mut seed = Seed(8121);
    for _ in 0..(16 + 81) {
        seed.signed();
        seed.signed();
    }
    let (pool, radii) = pond(1., 2);
    let viewing_path = pool + pt(0., radii.y + 3.);
    for (x, z, rx, rz, n) in [
        (-224., -373., 35., 49., 21),
        (122., -431., 153., 37., 60),
        (88., -507., 66., 58., 32),
        (-103., -420., 78., 25., 32),
        (302., -242., 122., 59., 32),
        (295., -350., 64., 38., 52),
        (361., -264., 79., 47., 53),
        (-274., -169., 10., 50., 26),
        (-377., -156., 11., 39., 22),
        (-411., -242., 75., 26., 19),
        (-156., -329., 91., 25., 88),
        (148., -332., 90., 25., 81),
        (-116., -396., 95., 26., 76),
        (118., -404., 100., 41., 91),
        (0., -315., 78., 37., 65),
        (210., -252., 25., 30., 37),
        (-166., -282., 73., 11., 37),
    ] {
        let skipped = match (x, z) {
            (302., -242.) => 9 + 16 + 15 + 14 + 28 + 17,
            (-411., -242.) => 42,
            _ => 0,
        };
        for _ in 0..skipped {
            seed.signed();
            seed.signed();
        }
        for i in 0..n {
            let p = pt(x + seed.signed() * rx, z + seed.signed() * rz);
            let in_boxue_court = ((98. ..=181.).contains(&p.x) && (-295. ..=-229.).contains(&p.y))
                || ((-236. ..=-100.).contains(&p.x) && (-284. ..=-229.).contains(&p.y))
                || (p.x.abs() < 74. && (-306. ..=-224.).contains(&p.y));
            if verges::height(p) > 0.
                || roads::on_island(p)
                || boxue::grade(p) > 0.01
                || lake::reserved(p)
                || in_boxue_court
                || (p.x.abs() < 9. && (-359. ..-250.).contains(&p.y))
                || p.distance_squared(viewing_path) < 36.
                || !clear(&s.walls, p, 3.3)
                || s.roads.iter().any(|r| {
                    let d = r.b - r.a;
                    let q = r.a + d * ((p - r.a).dot(d) / d.length_squared()).clamp(0., 1.);
                    q.distance(p) < r.width * 0.5 + 1.
                })
            {
                continue;
            }
            s.origin.y = grade(p).max(boxue::grade(p));
            s.tree(p.x, p.y, i);
            s.origin.y = 0.;
        }
    }
}
fn furniture(s: &mut Scene) {
    for (x, start, n) in [
        (-31., 554., 12),
        (19.1, 555., 7),
        (96., -137., 4),
        (-92., -181., 6),
        (98., -19., 9),
    ] {
        for i in 0..n {
            let z = start + i as f32 * 6.5;
            if !clear(&s.walls, pt(x, z), 2.6)
                || s.roads
                    .iter()
                    .any(|r| r.width >= 7. && roads::distance(*r, pt(x, z)) < 0.5 * r.width + 2.8)
            {
                continue;
            }
            let col = [0xe1e1d8, 0x343b41, 0xa6a6a2, 0x453331, 0x454c51, 0xd8d6cc][i as usize % 6];
            s.floor(x, z, 3.2, 6.5, 0.019, TAR);
            s.floor(x, z - 3.15, 3.1, 0.11, 0.023, LINE);
            s.wall(x, z, 1.9, 4.6);
            // A low-cost version of the car's curved silhouette for parking bays.
            s.cube(x, 0.606, z, 1.81, 0.631, 4.32, col);
            s.cube(x, 0.87, z, 1.76, 0.17, 4.17, col);
            let p = vec3(x, 0., z);
            let ring = |w: f32, y: f32, a: f32, b: f32| {
                [
                    p + vec3(-w, y, a),
                    p + vec3(w, y, a),
                    p + vec3(w, y, b),
                    p + vec3(-w, y, b),
                ]
            };
            let bottom = ring(0.873, 0.94, -1.49, 1.63);
            s.collider(vec3(x, 1.15, z + 0.1), vec3(1.52, 0.64, 1.75));
            let top = ring(0.737, 1.42, -0.67, 0.939);
            s.quad(top, c(col), 11.);
            for i in 0..4 {
                let j = (i + 1) % 4;
                s.quad([bottom[i], bottom[j], top[j], top[i]], c(0x18252d), 12.);
                s.rod(bottom[i], top[i], 0.033, 0.046, col, 4);
            }
            for k in [-1., 1.] {
                s.cube(x + k * 0.84, 1.14, z, 0.08, 0.48, 0.09, 0x242628);
                for j in [-1., 1.] {
                    let q = vec3(x + k * 0.912, 0.36, z + j * 1.39);
                    s.rod(q - Vec3::X * k * 0.18, q, 0.355, 0.356, 0x242628, 10);
                    s.rod(q, q + Vec3::X * k * 0.01, 0.356, 0.001, 0x242628, 10);
                    s.rod(
                        q + Vec3::X * k * 0.01,
                        q + Vec3::X * k * 0.02,
                        0.217,
                        0.001,
                        0x848687,
                        8,
                    );
                    s.cube(
                        x + k * 0.63,
                        0.77,
                        z + 2.171 * j,
                        0.47,
                        0.18,
                        0.04,
                        if j > 0. { 0x893723 } else { LINE },
                    );
                }
            }
        }
    }
}
pub fn world() -> Scene {
    let mut s = Scene::stage();
    // The square spans the cut-out between these four turf panels.
    // Its own paving contains the openings below street level.
    for (a, b) in [(-1600., -210.), (-64., 1600.)] {
        s.floor(0., (a + b) * 0.5, 3200., b - a, -0.021, GRASS);
    }
    for side in [-1., 1.] {
        s.floor(
            side * (1600. + 73.5) * 0.5,
            -137.,
            1600. - 73.5,
            146.,
            -0.021,
            GRASS,
        );
    }
    network(&mut s);
    districts(&mut s);
    landmarks::north(&mut s);
    library::build(&mut s);
    landmarks::stadium(&mut s);
    landmarks::gate(&mut s, GATE);
    landmarks::gate(&mut s, landmarks::SOUTH);
    street::build(&mut s);
    precincts(&mut s);
    grounds(&mut s);
    roads::finish(&mut s);
    furniture(&mut s);
    identity::fixtures(&mut s);
    let mut rng = Seed(235);
    for i in 0..116 {
        let p = dir(i as f32 * TAU / 116.) * (840. + rng.unit() * 285.);
        let h = 24. + rng.unit() * 71.;
        s.cube(p.x, h * 0.5, p.y, 31. + rng.unit() * 41., h, 28., 0xaba69e);
    }
    s.cluster();
    s
}

// Keep the U-shaped boulevard legible from the ground. Sidewalks are
// generated independently from lane surfaces so the junctions remain open.
fn precincts(s: &mut Scene) {
    for (a, b, w) in [
        ((66., -708.), (543., -370.), 35.),
        ((543., -370.), (596., -355.), 35.),
        ((-602., 708.), (-474., 718.), 19.),
        ((-474., 718.), (-255., 733.), 19.),
        ((-255., 733.), (-7., 759.), 19.),
        ((-7., 759.), (350., 768.), 19.),
        ((-473., 688.), (-474., 718.), 8.),
        ((-255., 692.), (-255., 733.), 9.),
        ((344., 715.), (344., 767.), 8.),
        ((249., 728.), (249., 765.), 10.),
        ((-609., -177.), (-493., 94.), 6.),
        ((-516., 98.), (-563., 297.), 9.),
        ((-563., 297.), (-551., 405.), 9.),
        ((-551., 405.), (-473., 688.), 9.),
        ((-608., -238.), (-291., -284.), 7.),
        ((-291., -284.), (-250., -303.), 7.),
        ((434., -409.), (456., -434.), 19.),
        ((-213., -385.), (-211., -400.), 10.),
        ((-211., -400.), (-25., -512.), 15.),
        ((-25., -512.), (75., -576.), 15.),
        ((75., -576.), (151., -648.), 13.),
        ((-4., -474.), (-1., -519.), 12.),
        ((-291., -284.), (-213., -385.), 8.),
        ((-213., -385.), (-134., -402.), 8.),
        ((-134., -402.), (-69., -418.), 8.),
        ((1., -428.), (-4., -474.), 12.),
        ((501., -219.), (498., -127.), 8.),
        ((498., -127.), (478., -51.), 8.),
        ((478., -51.), (460., -34.), 8.),
        ((460., -34.), (460., 56.), 8.),
        ((460., 56.), (382., 56.), 7.2),
        ((388., 94.), (365., 310.), 8.),
        ((365., 310.), (350., 413.), 8.),
        ((350., 413.), (349., 554.), 8.),
        ((349., 554.), (344., 715.), 8.),
        ((-252., 104.), (-86., 104.), 5.),
        ((-255., 395.), (-86., 395.), 5.),
        ((-492., 433.), (-471., 680.), 5.),
        ((-237., -21.), (-237., 70.), 5.),
        ((-237., 70.), (-80., 70.), 5.),
        ((84., 69.), (254., 69.), 5.),
        ((82., 364.), (254., 364.), 5.),
        ((82., 393.), (254., 393.), 5.),
    ] {
        road(s, a.into(), b.into(), w);
    }
    for (x, z, w, d) in [
        (-165., 248., 148., 264.),
        (-178., 490., 120., 133.),
        (-168., 630., 119., 92.),
        (-166., 31., 138., 86.),
        (160., 214., 147., 221.),
        (157., 534., 153., 222.),
        (166., 2., 141., 131.),
        (318., 16., 103., 110.),
    ] {
        s.floor(
            x,
            z,
            w,
            d,
            0.004,
            if z == 248. { 0xafa586 } else { 0xe9deca },
        );
    }
    // Temporary overflow parking on the 2026 arrival plan. Keep the open
    // ground and the grass to the south, without inventing permanent courts.
    s.floor(-167., 325., 133., 96., 0.011, 0x9ca876);
    // The four temporary parking aisles are linked to each other and to
    // the west road. Register them for the minimap and tree clearance too.
    for x in [-231., -101.] {
        road(s, pt(x, 135.), pt(x, 246.), 7.2);
    }
    for row in 0..4 {
        let z = 135. + row as f32 * 37.;
        let left = if row == 0 || row == 3 { -255. } else { -231. };
        road(s, pt(left, z), pt(-101., z), 8.);
        for side in [-1., 1.] {
            for col in 0..37 {
                s.floor(
                    -220. + col as f32 * 3.,
                    z + side * 8.,
                    0.08,
                    5.,
                    0.021,
                    LINE,
                );
            }
        }
    }
    // Street trees, hedgerows and strips of lawn instead of empty verges.
    for (a, b, step) in [
        ((-377., 104.), (-265., 104.), 7.),
        ((-231., 110.), (-98., 110.), 7.),
        ((103., 106.), (182., 106.), 7.),
        ((195., 106.), (231., 106.), 7.),
        ((271., 105.), (365., 105.), 8.),
        ((-94., -280.), (-94., -221.), 9.),
        ((-96., -179.), (-96., -82.), 8.),
        ((97., -192.), (97., -160.), 7.),
        ((97., -146.), (97., -100.), 7.),
        ((-236., 120.), (-236., 380.), 10.),
        ((-99., 121.), (-99., 376.), 10.),
        ((-492., 431.), (-476., 629.), 11.),
        ((-396., 677.), (-126., 677.), 10.),
        ((-236., 438.), (-237., 648.), 11.),
        ((-102., 440.), (-98., 649.), 12.),
        ((-78., 501.), (-84., 661.), 10.),
        ((67., 503.), (67., 651.), 11.),
        ((-108., 702.), (122., 703.), 10.),
        ((281., -210.), (437., -376.), 9.),
        ((246., -231.), (403., -397.), 10.),
        ((-218., -315.), (-165., -315.), 12.),
        ((94., -310.), (186., -310.), 9.),
        ((-476., -98.), (-412., 35.), 14.),
        ((-218., -41.), (-103., -41.), 9.),
        ((102., -83.), (238., -83.), 9.),
    ] {
        let a: Vec2 = a.into();
        let b: Vec2 = b.into();
        let d = (b - a).normalize();
        for i in 0..(a.distance(b) / step) as i32 {
            let p = a + d * i as f32 * step;
            if !roads::on_island(p)
                && p.distance(pt(-378., 76.)) > 10.
                && verges::height(p) == 0.
                && boxue::grade(p) <= 0.01
                && !residence::reserved(p)
                && clear(&s.walls, p, 2.2)
                && !s.roads.iter().any(|r| {
                    let v = r.b - r.a;
                    p.distance(r.a + v * ((p - r.a).dot(v) / v.length_squared()).clamp(0., 1.))
                        < r.width * 0.5 + 0.7
                })
            {
                s.origin.y = grade(p).max(boxue::grade(p));
                s.tree(p.x, p.y, i + 4);
                s.origin.y = 0.;
            }
        }
    }
    // Simplified urban context beyond the map. Keep the ground near the
    // main teaching axis free of invented buildings.
    let mut rng = Seed(890);
    for i in 0..120 {
        let (x, z) = match i / 30 {
            0 => (-666. - rng.unit() * 127., -645. + (i % 30) as f32 * 48.),
            1 => (651. + rng.unit() * 155., -621. + (i % 30) as f32 * 47.),
            2 => (-674. + (i % 30) as f32 * 47., 845. + rng.unit() * 125.),
            _ => (-676. + (i % 30) as f32 * 47., -806. - rng.unit() * 95.),
        };
        let h = 11. + rng.unit() * 40.;
        s.cube(x, h * 0.5, z, 25. + rng.unit() * 17., h, 53., 0xb9b3aa);
        s.cube(x, h, z, 36., 1.2, 54., 0x737478);
        s.cube(x, h + 2., z, 9., 4., 17., 0x9c9790);
    }
}

pub fn planting_map(s: &Scene, mid: Vec2, k: f32, full: bool) {
    beds::map(mid, k);
    if !full {
        return;
    }
    verges::map(mid, k);
    for &(p, spread) in &s.trees {
        let q = mid + p * k;
        draw_poly(q.x, q.y, 6, (spread * k).max(0.75), 0., c(0x5e874e));
    }
}
