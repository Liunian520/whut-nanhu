//! Repeatable native inspection cameras, omitted from WebAssembly.
use super::*;
use std::fmt::Write;
pub fn shots(scene: &Scene) -> Vec<(String, Camera3D)> {
    let Some(folder) = std::env::args().skip_while(|a| a != "--survey").nth(1) else {
        return Vec::new();
    };
    std::fs::create_dir_all(&folder).unwrap();
    if std::env::args().any(|a| a == "--park") {
        return park(&folder);
    }
    if std::env::args().any(|a| a == "--roads" || a == "--landscape") {
        return roads(&folder, scene);
    }
    if std::env::args().any(|a| a == "--zhi-courts") {
        return zhiyuan_courts(&folder);
    }
    if std::env::args().any(|a| a == "--dorm-pano") {
        return dorm_panorama(&folder);
    }
    if std::env::args().any(|a| a == "--doors") {
        return doors(&folder);
    }
    let library = std::env::args().any(|a| a == "--library");
    let sports = std::env::args().any(|a| a == "--sports");
    let north = std::env::args().any(|a| a == "--north");
    if north || sports || library || std::env::args().any(|a| a == "--boxue") {
        // Each group starts with a fixed viewpoint fitted to its cube face
        // in 56889. The remaining views expose occluded roof lines.
        let eye = vec3(104., 162., 303.);
        let views: &[(&str, Vec3, Vec3, f32)] = if north {
            &[
                (
                    "north-plan",
                    vec3(0., 310., -358.),
                    vec3(0., 0., -358.),
                    0.623,
                ),
                (
                    "north-lake",
                    vec3(61., 72., -475.),
                    vec3(0., 4., -360.),
                    0.775,
                ),
                (
                    "north-facade",
                    vec3(1., 5., -405.),
                    vec3(0., 12., -341.),
                    0.775,
                ),
                (
                    "north-end",
                    vec3(53., 23., -373.),
                    vec3(4., 11., -332.),
                    0.79,
                ),
                (
                    "north-garden",
                    vec3(-46., 17., -313.),
                    vec3(0., 9., -319.),
                    0.81,
                ),
                (
                    "north-bridge",
                    vec3(47., 9., -384.),
                    vec3(1., 3., -396.),
                    0.827,
                ),
                (
                    "north-deck",
                    vec3(-5., 2.6, -369.),
                    vec3(1., 2., -408.),
                    0.94,
                ),
                (
                    "north-bend",
                    vec3(98., 38., -309.),
                    vec3(37., 2., -368.),
                    0.85,
                ),
                (
                    "north-plaza",
                    vec3(0., 230., -145.),
                    vec3(0., 0., -145.),
                    0.699,
                ),
                ("north-pano", eye, vec3(48., 1., -144.), 0.144),
                ("north-roof", eye, vec3(0., 25., -335.), 0.083),
                // Looking back towards the lake elevation from Jianhu 56888/l.
                (
                    "north-jianhu",
                    vec3(822.709, 111.044, -577.534),
                    vec3(0., 13., -334.),
                    0.063,
                ),
                (
                    "north-ramp",
                    vec3(55., -1.04, -164.7),
                    vec3(78., 1.2, -163.),
                    0.88,
                ),
                (
                    "north-east",
                    vec3(90., 4.2, -158.),
                    vec3(61., 1.4, -165.),
                    0.758,
                ),
                (
                    "north-west",
                    vec3(-90., 4.7, -80.),
                    vec3(-61., 1., -74.),
                    0.81,
                ),
                (
                    "north-steps",
                    vec3(39., 3.1, -125.),
                    vec3(49., 0.45, -122.),
                    0.85,
                ),
                (
                    "north-approach",
                    vec3(75., 1.67, -163.),
                    vec3(53., 0.1, -163.),
                    0.94,
                ),
            ]
        } else if sports {
            // Fit to the west-facing cube face 56889/r. Six perspectives
            // share a lens centre so photo comparisons don't shift the scene.
            let eye = vec3(99.07044, 159.72813, 298.50662);
            &[
                ("sports-zone", eye, vec3(-266.6, -13.64, 533.56), 0.43),
                ("sports-stadium", eye, vec3(-353.34, 18.03, 557.05), 0.282),
                ("sports-east", eye, vec3(-256.07, 26.09, 500.78), 0.163),
                ("sports-gym", eye, vec3(-149.2, 14.14, 475.74), 0.282),
                ("sports-dome", eye, vec3(-152.78, 25.88, 474.24), 0.171),
                ("sports-art", eye, vec3(-355.51, 19.87, 670.81), 0.159),
                (
                    "sports-plan",
                    vec3(-296., 415., 546.),
                    vec3(-296., 0., 546.),
                    0.724,
                ),
                (
                    "sports-bowl",
                    vec3(-348., 163., 698.),
                    vec3(-374., 1., 540.),
                    0.954,
                ),
                (
                    "sports-west",
                    vec3(-334., 4.7, 532.),
                    vec3(-425., 11., 553.),
                    0.85,
                ),
                (
                    "sports-seats",
                    vec3(-399., 5., 548.),
                    vec3(-320., 8., 527.),
                    0.98,
                ),
                (
                    "sports-stairs",
                    vec3(-250., 14., 601.),
                    vec3(-297., 6., 532.),
                    0.81,
                ),
                (
                    "sports-entry",
                    vec3(-123., 8.1, 392.),
                    vec3(-175., 11., 468.),
                    0.834,
                ),
                (
                    "sports-glass",
                    vec3(-108., 10., 447.),
                    vec3(-164., 14., 499.),
                    0.81,
                ),
                (
                    "sports-bridge",
                    vec3(-75., 38., 586.),
                    vec3(-172., 9., 559.),
                    0.923,
                ),
                (
                    "sports-court",
                    vec3(-377., 11., 595.),
                    vec3(-364., 15., 666.),
                    0.922,
                ),
            ]
        } else if library {
            // Same lens centre as the Boxue survey, using the unrounded fit.
            let eye = vec3(104.03922, 162.01974, 303.20615);
            &[
                ("library-wide", eye, vec3(-3., 30., 29.), 0.417),
                ("library-south", eye, vec3(-3., 34., 27.), 0.286),
                ("library-crown", eye, vec3(-3., 55., 2.), 0.198),
                ("library-entry", eye, vec3(-3., 13., 41.), 0.149),
                ("library-houde", eye, vec3(-3., 2., 60.), 318. / 1000.),
                (
                    "library-axis",
                    vec3(-3.25, 3., 113.),
                    vec3(-3.25, 29., 35.),
                    0.87,
                ),
                (
                    "library-north",
                    vec3(-43., 29., -134.),
                    vec3(-3., 29., -10.),
                    0.76,
                ),
                (
                    "library-screen",
                    vec3(103., 26., 29.),
                    vec3(38., 31., 0.),
                    0.946,
                ),
                (
                    "library-roof",
                    vec3(28., 117., 58.),
                    vec3(-3., 44., -4.),
                    0.98,
                ),
                (
                    "library-stairs",
                    vec3(11., 2.6, 71.),
                    vec3(-5., 10., 39.),
                    1.06,
                ),
                (
                    "library-plan",
                    vec3(-3.25, 237., 21.),
                    vec3(-3.25, 0., 21.),
                    0.82,
                ),
                (
                    "library-square",
                    vec3(36., 54., 126.),
                    vec3(-3., 0., 65.),
                    1.01,
                ),
            ]
        } else {
            &[
                ("boxue-south", eye, vec3(-21., 11., -258.), 0.453),
                ("boxue-arc", eye, vec3(0., 14., -256.), 0.171),
                ("boxue-west-pano", eye, vec3(-166., 11., -262.), 0.142),
                ("boxue-east-pano", eye, vec3(140., 11., -264.), 0.111),
                ("boxue-plaza-pano", eye, vec3(48., 1., -144.), 0.144),
                (
                    "boxue-front",
                    vec3(0., 7., -177.),
                    vec3(0., 12., -268.),
                    1.16,
                ),
                (
                    "boxue-west",
                    vec3(-113., 40., -143.),
                    vec3(-163., 11., -260.),
                    0.74,
                ),
                (
                    "boxue-east",
                    vec3(162., 38., -172.),
                    vec3(140., 10., -266.),
                    0.66,
                ),
                (
                    "boxue-north",
                    vec3(67., 56., -411.),
                    vec3(0., 13., -308.),
                    0.72,
                ),
                (
                    "boxue-plaza",
                    vec3(2., 126., -36.),
                    vec3(0., 4., -154.),
                    0.92,
                ),
                (
                    "boxue-plan",
                    vec3(-24., 385., -272.),
                    vec3(-24., 0., -272.),
                    0.674,
                ),
                (
                    "boxue-court",
                    vec3(122., 1.7, -259.),
                    vec3(149., 8., -269.),
                    1.08,
                ),
                (
                    "boxue-passage",
                    vec3(0., 1.75, -270.),
                    vec3(0., 7., -322.),
                    0.95,
                ),
            ]
        };
        return views
            .iter()
            .copied()
            .map(|(name, position, target, fovy)| {
                (
                    format!("{folder}/{name}.png"),
                    Camera3D {
                        position,
                        target,
                        fovy,
                        up: if position.xz() == target.xz() {
                            -Vec3::Z
                        } else {
                            Vec3::Y
                        },
                        z_near: if position.y > 90. { 5. } else { 0.35 },
                        z_far: 1600.,
                        ..Default::default()
                    },
                )
            })
            .collect();
    }
    let mut poses = Vec::new();
    let mut table = String::from("name,x,z,w,d,angle,levels\n");
    for (i, b) in zhiyuan::PLACES.iter().enumerate() {
        if !b.name.ends_with('舍') || b.depth == 0. {
            continue;
        }
        writeln!(
            table,
            "{},{},{},{},{},{},{}",
            b.name,
            b.center.x,
            b.center.y,
            b.width,
            b.depth,
            b.angle,
            buildings::levels(i)
        )
        .unwrap();
        let u = dir(b.angle).perp();
        for (j, (x, z, h)) in [
            (0., 1., 0.15),
            (0., -1., 0.15),
            (0.60, 0.78, 0.88),
            (0., 0., 1.15),
        ]
        .into_iter()
        .enumerate()
        {
            let court = matches!(i, 39 | 40) && j >= 2;
            let target = xyz(
                if court {
                    residence::court_center(i)
                } else if matches!(i, 39 | 40) && j == 1 {
                    // The north view must face the outside of the other wing.
                    2. * residence::court_center(i) - b.center
                } else {
                    b.center
                },
                buildings::levels(i) as f32 * 1.84,
            );
            let scale = if court { 80. } else { b.width.max(54.) };
            poses.push((
                format!("{folder}/d{i:02}-{j}.png"),
                Camera3D {
                    target,
                    position: target + xyz(u * x + u.perp() * z, h) * scale,
                    up: if j == 3 { -xyz(u.perp(), 0.) } else { Vec3::Y },
                    fovy: if j < 2 { 0.73 } else { 0.85 },
                    z_near: if j < 2 { scale - 16. } else { 1. },
                    z_far: 800.,
                    ..Default::default()
                },
            ));
        }
    }
    std::fs::write(format!("{folder}/dorm.csv"), table).unwrap();
    let mut layout = String::new();
    for b in &scene.walls {
        if b.r.max_element() >= 4. {
            writeln!(layout, "B,{},{},{},{}", b.p.x, b.p.y, b.r.x, b.r.y).unwrap();
        }
    }
    for r in &scene.roads {
        writeln!(
            layout,
            "R,{},{},{},{},{}",
            r.a.x, r.a.y, r.b.x, r.b.y, r.width
        )
        .unwrap();
    }
    std::fs::write(format!("{folder}/layout.csv"), layout).unwrap();
    for (name, x, z, h) in [
        ("zhi", -422., -74., 410.),
        ("hui", -411., 263., 380.),
        ("yue", 260., 244., 380.),
        ("zhuo", 226., 548., 435.),
        ("sport", -260., 565., 405.),
        ("north", 0., -173., 435.),
        ("east", 295., -82., 378.),
    ] {
        poses.push((
            format!("{folder}/{name}.png"),
            Camera3D {
                target: vec3(x, 0., z),
                position: vec3(x, h * 0.74, z + h * 0.46),
                up: Vec3::Y,
                fovy: 1.04,
                z_near: 3.,
                z_far: 1600.,
                ..Default::default()
            },
        ));
    }
    let a1 = zhiyuan::A1;
    poses.push((
        format!("{folder}/a1.png"),
        Camera3D {
            position: xyz(a1.center + pt(0., 39.), 11.5),
            target: xyz(a1.center + pt(0., a1.depth * 0.5), 4.7),
            up: Vec3::Y,
            fovy: 1.23,
            z_far: 800.,
            ..Default::default()
        },
    ));
    for (prefix, j, i) in [
        ("lab", zhiyuan::LABS.as_slice()),
        ("east", zhiyuan::EAST.as_slice()),
    ]
    .into_iter()
    .flat_map(|(prefix, ids)| ids.iter().enumerate().map(move |(j, &id)| (prefix, j, id)))
    {
        let p = zhiyuan::PLACES[i];
        let normal = p.along().perp();
        let front = p.center + normal * p.depth * 0.5;
        poses.push((
            format!("{folder}/{prefix}{}.png", j + 1),
            Camera3D {
                position: xyz(front + normal * 17., 3.4),
                target: xyz(front, 5.6),
                up: Vec3::Y,
                fovy: 0.91,
                z_near: if i == zhiyuan::LABS[1] {
                    11.
                } else if prefix == "east" {
                    7.
                } else {
                    1.
                },
                z_far: 800.,
                ..Default::default()
            },
        ));
    }
    for (name, position, target) in [
        ("longyun-air", vec3(51., 66., -334.), xyz(lake::CENTER, 0.)),
        (
            "zhiyuan-court",
            vec3(-196., 70., -21.),
            vec3(-284., 7., -31.),
        ),
        (
            "zhuoyuan-spine",
            vec3(388., 78., 541.),
            vec3(311., 12., 504.),
        ),
        ("arts-park", vec3(344., 83., -81.), vec3(438., 3., -140.)),
        ("science", vec3(236., 95., -17.), vec3(322., 3., -78.)),
        ("workshops", vec3(302., 84., 278.), vec3(165., 3., 204.)),
        ("mgmt-air", vec3(-118., 54., 118.), vec3(-172., 8., 31.)),
        ("eastlib-air", vec3(92., 72., 126.), vec3(166., 8., 4.)),
        ("library-air", vec3(52., 64., 122.), vec3(0., 24., 0.)),
        (
            "gym-pool-air",
            vec3(-46., 76., 522.),
            vec3(-176., 10., 555.),
        ),
        (
            "stadium-air",
            vec3(-210., 84., 490.),
            vec3(-382., 12., 560.),
        ),
    ] {
        poses.push((
            format!("{folder}/{name}.png"),
            Camera3D {
                position,
                target,
                up: Vec3::Y,
                fovy: 1.05,
                z_near: 0.35,
                z_far: 900.,
                ..Default::default()
            },
        ));
    }
    if std::env::args().any(|a| a == "--overview") {
        poses.retain(|s| {
            !["-0.png", "-1.png", "-2.png", "-3.png"]
                .iter()
                .any(|suffix| s.0.ends_with(suffix))
        });
    }
    poses
}

// Capture real simulation steps rather than posing separate models for previews.
pub fn lakeside(frame: usize, g: &mut Game, scene: &Scene) -> bool {
    match frame {
        0 => {
            *g = Game::default();
            g.visit(zhiyuan::BRIDGE, true);
            g.time = 8.;
            g.p = pt(9., -365.);
            g.zoom = 5.5;
            g.pitch = 0.03;
        }
        3 => {
            get_screen_data().export_png("bridge.png");
            g.p = pt(33., -381.);
            g.yaw = -1.19;
            g.zoom = 6.4;
            g.pitch = 0.087;
            g.bike = false;
        }
        6 => {
            get_screen_data().export_png("longyun.png");
            g.p = pt(29., -394.);
            g.yaw = -0.68;
            g.face = -PI * 0.5;
            g.pitch = 0.22;
            g.zoom = 2.86;
            g.nearby_solids(scene);
            for _ in 0..73 {
                g.velocity = dir(g.face) * 1.62;
                g.foot_step(1. / 60., false, false);
                g.time += 1. / 60.;
            }
        }
        9 => {
            get_screen_data().export_png("swim.png");
            g.velocity = Vec2::ZERO;
            for _ in 0..90 {
                g.foot_step(1. / 60., false, false);
                g.time += 1. / 60.;
            }
            g.yaw = 0.57;
            g.pitch = 0.19;
            g.zoom = 2.43;
        }
        12 => {
            get_screen_data().export_png("tread.png");
            *g = Game {
                p: pt(113., -347.),
                driving: true,
                velocity: pt(0., -18.),
                yaw: -1.08,
                pitch: 0.21,
                zoom: 2.5,
                ..Default::default()
            };
            for _ in 0..37 {
                g.nearby_solids(scene);
                g.wildlife
                    .step(1. / 60., g.time, g.p, g.velocity.length(), &scene.walls);
                g.vehicle_step(1. / 60.);
                g.time += 1. / 60.;
            }
        }
        15 => {
            get_screen_data().export_png("splash.png");
            *g = Game {
                p: pt(4., -367.),
                driving: true,
                velocity: pt(0., -14.),
                yaw: 0.54,
                pitch: 0.19,
                zoom: 4.,
                ..Default::default()
            };
            for _ in 0..117 {
                g.nearby_solids(scene);
                g.vehicle_step(1. / 60.);
                g.time += 1. / 60.;
            }
        }
        18 => {
            get_screen_data().export_png("crossing.png");
            *g = Game {
                p: lake::CENTER,
                driving: true,
                face: PI * 0.5,
                h: lake::deck(lake::CENTER),
                velocity: pt(17., 0.),
                yaw: 0.64,
                pitch: 0.24,
                zoom: 2.05,
                ..Default::default()
            };
            for _ in 0..48 {
                g.nearby_solids(scene);
                g.vehicle_step(1. / 60.);
                g.time += 1. / 60.;
            }
        }
        21 => {
            get_screen_data().export_png("rebound.png");
            return true;
        }
        _ => {}
    }
    false
}

pub const FRAMES: usize = 690;
pub fn demo_dir() -> Option<std::path::PathBuf> {
    let folder = std::path::PathBuf::from(std::env::args().skip_while(|a| a != "--demo").nth(1)?);
    std::fs::create_dir_all(&folder).unwrap();
    Some(folder)
}

// Silent 30 fps inspection reel. Two fixed simulation steps per output frame.
// The cameras follow the real contact, pose and water code used during play.
pub fn demo(frame: usize, g: &mut Game, scene: &Scene) -> Camera3D {
    const DT: f32 = 1. / 60.;
    let t = frame as f32 / 30.;
    let camera = |position, target| Camera3D {
        position,
        target,
        up: Vec3::Y,
        z_near: 0.12,
        z_far: 900.,
        fovy: 0.86,
        ..Default::default()
    };
    match frame {
        0 => {
            *g = Game {
                p: pt(5., -364.),
                velocity: pt(0., -14.),
                driving: true,
                ..Default::default()
            }
        }
        120 => {
            *g = Game {
                p: pt(31., -395.),
                face: -PI * 0.5,
                ..Default::default()
            };
            for _ in 0..120 {
                g.foot_step(DT, false, false);
            }
        }
        270 => {
            *g = Game {
                p: pt(113., -341.),
                velocity: pt(0., -18.),
                driving: true,
                ..Default::default()
            }
        }
        360 => {
            *g = Game {
                p: lake::CENTER - Vec2::X * 2.,
                h: lake::deck(lake::CENTER),
                face: PI * 0.5,
                velocity: pt(17., 0.),
                driving: true,
                ..Default::default()
            }
        }
        420 => {
            *g = Game {
                p: pt(-395.7, 52.8),
                velocity: pt(0., -11.),
                bike: true,
                time: 2.4,
                ..Default::default()
            }
        }
        510 => {
            *g = Game {
                bird: true,
                ..Default::default()
            }
        }
        _ => {}
    }
    for _ in 0..2 {
        if g.incident.is_some() {
            g.event_tick(DT, &scene.walls, false);
            continue;
        }
        g.time += DT;
        if g.bird {
            continue;
        }
        g.wildlife
            .step(DT, g.time, g.p, g.velocity.length(), &scene.walls);
        g.nearby_solids(scene);
        if g.driving || g.bike {
            let old = g.p;
            g.vehicle_step(DT);
            g.road_step(old, DT, &scene.walls);
        } else {
            let speed = if frame < 225 { 2.12 } else { 0. };
            g.velocity = g.velocity.lerp(dir(g.face) * speed, 0.19);
            g.foot_step(DT, false, false);
        }
    }
    match frame {
        0..120 => camera(
            vec3(38. - 1.7 * t, 4.45 + t * 3.6, -385. - t * 2.56),
            vec3(4., 2., -389. - t * 3.24),
        ),
        120..270 => {
            let d = dir(-1.05 + (t - 4.) * 0.56);
            camera(xyz(g.p - d * 2.95, 1.08), xyz(g.p, 0.21))
        }
        270..360 => camera(xyz(g.p + pt(6.4, 3.6), 2.54), xyz(g.p, 0.49)),
        360..420 => camera(
            xyz(g.p + pt(-3.3, 5.4), 5.26) + g.motion.fx.shake(),
            xyz(g.p + pt(0.84, 0.), 3.54),
        ),
        420..510 => camera(
            xyz(g.p + pt(5.8, 3.1), 2.46) + g.motion.fx.shake(),
            xyz(g.p + pt(0., -1.92), 0.93),
        ),
        510..570 => camera(
            vec3(-229., 48., -54. - (t - 17.) * 14.),
            vec3(-285., 10., -71.),
        ),
        570..630 => camera(
            vec3(349., 67., -60. - (t - 19.) * 15.),
            vec3(443., 5., -135.),
        ),
        _ => camera(
            vec3(258. + (t - 21.) * 16., 94., 275.),
            vec3(172., 4., 201.),
        ),
    }
}

fn doors(folder: &str) -> Vec<(String, Camera3D)> {
    let mut poses = Vec::new();
    let mut add = |name: String, position: Vec3, target: Vec3, fovy: f32| {
        poses.push((
            format!("{folder}/door-{name}.png"),
            Camera3D {
                target,
                position,
                up: if position.xz() == target.xz() {
                    -Vec3::Z
                } else {
                    Vec3::Y
                },
                fovy,
                z_near: if position.y > 100. { 4. } else { 0.18 },
                z_far: 1600.,
                ..Default::default()
            },
        ));
    };
    let mut table = String::from(
        "id,name,x,z,w,d,angle,levels,gateX,gateZ,normalX,normalZ,arrivalX,arrivalZ,doorX,doorZ,doorNormalX,doorNormalZ\n",
    );
    for i in buildings::dorm_ids() {
        let b = zhiyuan::PLACES[i];
        let e = residence::entry(i);
        let n = -dir(e.yaw);
        let a = e.approach();
        let door = residence::lobby(i).unwrap_or(e);
        let inward = dir(door.yaw);
        let h = buildings::levels(i);
        writeln!(
            table,
            "{i},{},{},{},{},{},{},{h},{:.2},{:.2},{:.4},{:.4},{:.2},{:.2},{:.2},{:.2},{:.4},{:.4}",
            b.name,
            b.center.x,
            b.center.y,
            b.width,
            b.depth,
            b.angle,
            e.center.x,
            e.center.y,
            n.x,
            n.y,
            a.x,
            a.y,
            door.center.x,
            door.center.y,
            -inward.x,
            -inward.y
        )
        .unwrap();
        if residence::lobby(i).is_some() {
            add(
                format!("{i:02}-inside"),
                xyz(door.point(0., 7.), 1.78),
                xyz(door.center, 1.97),
                0.82,
            );
        }
        add(
            format!("{i:02}"),
            xyz(e.point(e.label, 11.9), 2.3),
            xyz(e.point(0., 0.), 3.65),
            0.935,
        );
        let target = if matches!(i, 39 | 40) {
            residence::court_center(i)
        } else {
            b.center
        };
        let end = if (20..=31).contains(&i) { -1. } else { 1. };
        let depth = if matches!(i, 39 | 40) {
            78.
        } else {
            b.width.max(60.)
        };
        add(
            format!("{i:02}-wing"),
            xyz(
                target + Vec2::from_angle(b.angle).rotate(pt(end * 0.78, 0.61)) * depth,
                depth * 0.8,
            ),
            // Keep the camera fixed to the pre-correction height.
            xyz(target, if (27..=31).contains(&i) { 15.03 } else { 10.02 }),
            0.79,
        );
    }
    for (name, p, h, t, fov) in [
        ("zhi", pt(-381., -54.), 151., pt(-500., -103.), 1.22),
        ("zhi-east", pt(-180., -22.), 128., pt(-316., -26.), 1.13),
        ("hui", pt(-285., 265.), 130., pt(-486., 286.), 1.23),
        ("yue", pt(144., 208.), 132., pt(316., 224.), 1.15),
        ("zhuo", pt(138., 497.), 156., pt(303., 520.), 1.08),
        ("spine", pt(432., 508.), 125., pt(300., 529.), 1.25),
    ] {
        add(name.into(), xyz(p, h), xyz(t, 6.), fov);
    }
    std::fs::write(format!("{folder}/doors.csv"), table).unwrap();
    poses
}

// Inspection cameras for the 4470 px L/R faces of 720yun Nanhu 56889.
// Fix them independently of PLACES so revisions can be compared directly.
fn dorm_panorama(folder: &str) -> Vec<(String, Camera3D)> {
    let right = vec3(106.63442, 161.44444, 305.18683);
    let left = vec3(104.03922, 162.01974, 303.20615);
    [
        (
            "zhi-eight",
            right,
            vec3(-267.98514, 68.99853, -12.79735),
            0.083,
        ),
        ("zhi", right, vec3(-310.28317, 58.75148, 48.99573), 0.186),
        ("hui", right, vec3(-377.3496, 37.20968, 287.15384), 0.279),
        ("yue", left, vec3(437.65018, -87.14252, 26.39952), 0.386),
    ]
    .into_iter()
    .map(|(name, position, target, fovy)| {
        (
            format!("{folder}/{name}.png"),
            Camera3D {
                position,
                target,
                up: Vec3::Y,
                fovy,
                z_near: 3.,
                z_far: 1600.,
                ..Default::default()
            },
        )
    })
    .collect()
}

fn zhiyuan_courts(folder: &str) -> Vec<(String, Camera3D)> {
    let mut out = Vec::new();
    let mut shot = |name: &str, position: Vec3, target: Vec3, fovy: f32| {
        out.push((
            format!("{folder}/{name}.png"),
            Camera3D {
                position,
                target,
                fovy,
                up: if position.xz() == target.xz() {
                    -Vec3::Z
                } else {
                    Vec3::Y
                },
                z_near: 0.24,
                z_far: 1600.,
                ..Default::default()
            },
        ));
    };
    // The B/R seam crosses the parcel. Reuse the exact west camera
    // rather than inventing new roof correspondences for the empty plot.
    shot(
        "site",
        vec3(106.63442, 161.44444, 305.18683),
        vec3(-284., 10.5, -31.),
        0.18,
    );
    shot("pair", vec3(-174., 65., -24.), vec3(-284., 9., -31.), 0.902);
    for i in [39, 40] {
        let c = residence::court_center(i);
        let e = residence::entry(i);
        let n = i - 27;
        shot(&format!("top-{n}"), xyz(c, 98.), xyz(c, 0.), 0.91);
        shot(
            &format!("approach-{n}"),
            xyz(e.point(0., 23.), 5.7),
            xyz(e.center, 7.2),
            1.04,
        );
        shot(
            &format!("court-{n}"),
            xyz(e.point(6.4, -7.7), 2.8),
            xyz(c - pt(8., 3.), 8.6),
            0.91,
        );
    }
    out
}

fn park(folder: &str) -> Vec<(String, Camera3D)> {
    let mut out = Vec::new();
    let mut shot = |key: &str, eye: Vec3, look: Vec3, fovy: f32| {
        out.push((
            format!("{folder}/{key}.png"),
            Camera3D {
                position: eye,
                target: look,
                fovy,
                up: if eye.xz() == look.xz() {
                    -Vec3::Z
                } else {
                    Vec3::Y
                },
                z_near: 0.12,
                z_far: 2100.,
                ..Default::default()
            },
        ));
    };

    shot(
        "east-garden",
        vec3(132., 78., -55.),
        vec3(156., 1., -173.),
        0.87,
    );
    shot(
        "meadow",
        vec3(130., 2.3, -209.),
        vec3(148., 5., -164.),
        0.71,
    );
    shot("path", vec3(149., 4.5, -126.), vec3(166., 4., -163.), 0.79);
    shot(
        "statue",
        vec3(157., 7.6, -161.),
        vec3(151., 7., -166.),
        0.72,
    );
    shot(
        "grove",
        vec3(176., 4.7, -142.),
        vec3(182., 4.65, -152.),
        0.74,
    );
    shot("court", vec3(-15., 32., -215.), vec3(0., 0., -255.), 0.9);
    shot(
        "terrace",
        vec3(-10., 1.85, -254.),
        vec3(-6., 1.4, -277.),
        0.72,
    );
    shot("lawn", vec3(15., 1.6, -233.), vec3(1., 0.9, -249.), 0.74);
    shot(
        "meiling",
        vec3(324., 74., -257.),
        vec3(267., 1., -331.),
        0.89,
    );
    shot(
        "stone",
        vec3(319., 1.93, -325.),
        vec3(311., 1.42, -327.6),
        0.73,
    );
    shot(
        "plums",
        vec3(298., boxue::grade(pt(298., -335.)) + 1.72, -335.),
        vec3(279., 6.88, -349.),
        0.88,
    );
    shot(
        "hill",
        vec3(134., 1.97, -201.),
        vec3(143., 4.6, -163.),
        0.75,
    );
    out
}

fn roads(folder: &str, scene: &Scene) -> Vec<(String, Camera3D)> {
    let mut csv = String::from("kind,x,z,end_x,end_z,width\n");
    for r in &scene.roads {
        writeln!(csv, "R,{},{},{},{},{}", r.a.x, r.a.y, r.b.x, r.b.y, r.width).unwrap();
    }
    for h in street::HUMPS {
        let half = dir(h.angle).perp() * h.span * 0.5;
        let (a, b) = (h.p - half, h.p + half);
        writeln!(csv, "H,{},{},{},{},0.53", a.x, a.y, b.x, b.y).unwrap();
    }
    campus::export_markings(&mut csv);
    std::fs::write(format!("{folder}/roads.csv"), csv).unwrap();
    let mut out = Vec::new();
    let mut shot = |key: &str, eye: Vec3, look: Vec3, fovy: f32| {
        out.push((
            format!("{folder}/{key}.png"),
            Camera3D {
                position: eye,
                target: look,
                fovy,
                up: if eye.xz() == look.xz() {
                    -Vec3::Z
                } else {
                    Vec3::Y
                },
                z_near: if eye.y > 80. { 4. } else { 0.12 },
                z_far: 2100.,
                ..Default::default()
            },
        ));
    };
    if std::env::args().any(|a| a == "--landscape") {
        let mut trees = String::from("x,z,ground,crown_radius\n");
        for &(p, r) in &scene.trees {
            writeln!(
                trees,
                "{:.2},{:.2},{:.3},{r:.2}",
                p.x,
                p.y,
                traversal::surface_height(p, 99.)
            )
            .unwrap();
        }
        std::fs::write(format!("{folder}/trees.csv"), trees).unwrap();
        campus::export_verges(folder);
        campus::export_beds(folder);
        shot("lawn-plan", vec3(-2., 282., 286.), vec3(-2., 0., 286.), 1.3);
        shot("lawn-ring", vec3(-23., 23., 469.), vec3(1., 0., 389.), 0.85);
        shot(
            "lawn-walk",
            vec3(19., 2.05, 279.),
            vec3(36., 0.85, 252.),
            0.82,
        );
        shot(
            "west-lawn",
            vec3(-165., 142., -122.),
            vec3(-165., 0., -122.),
            1.24,
        );
        shot(
            "ligong",
            vec3(126., 1.24, 89.),
            vec3(137., 0.43, 95.5),
            0.81,
        );
        shot(
            "kerb",
            vec3(-201., 0.69, 82.8),
            vec3(-193., 0.4, 78.65),
            0.74,
        );
        shot("ramp", vec3(183., 1.14, 92.4), vec3(177., 0.23, 94.2), 0.82);
        shot("axial", vec3(78., 2.25, 226.), vec3(73., 1.1, 243.), 0.87);
        shot(
            "zhiyuan",
            vec3(-252., 1.64, -61.),
            vec3(-259., 1.22, -72.),
            0.91,
        );
        shot(
            "yueyuan",
            vec3(258., 1.6, 257.),
            vec3(263., 0.9, 282.),
            0.88,
        );
        shot("plaza", vec3(42., 1.5, -142.), vec3(54., 0.78, -137.), 0.93);
        shot("houde", vec3(-19., 1.25, 76.9), vec3(-39., 1.1, 70.5), 0.91);
        shot("sports", vec3(-82., 90., 575.), vec3(-108., 0., 481.), 1.12);
        shot("south", vec3(6., 145., 624.), vec3(-3., 0., 477.), 0.96);
        shot("avenue", vec3(55., 47., 148.), vec3(84., 0., 86.), 0.91);
        shot("hui", vec3(-444., 1.56, 253.), vec3(-450., 1.02, 279.), 0.9);
        shot("zhi", vec3(-384., 145., 85.), vec3(-375., 0., -65.), 0.98);
        return out;
    }
    for i in [39, 40] {
        let e = residence::entry(i);
        let l = residence::lobby(i).unwrap();
        shot(
            &format!("gate-{}", i - 27),
            xyz(e.point(-3.6, 12.2), 2.1),
            xyz(e.point(0., 0.6), 2.25),
            0.81,
        );
        shot(
            &format!("door-{}", i - 27),
            xyz(l.point(2.05, 8.3), 1.98),
            xyz(l.point(0., 1.25), 1.77),
            0.83,
        );
    }
    shot("avenue", vec3(55., 47., 148.), vec3(84., 0., 86.), 0.91);
    shot("east", vec3(79., 2.3, 390.), vec3(82., 0.38, 405.), 0.78);
    shot("ridge", vec3(86.1, 1.89, 157.), vec3(80., 0.26, 172.), 0.86);
    shot("south", vec3(6., 145., 624.), vec3(-3., 0., 477.), 0.96);
    shot("median", vec3(-58., 30., 583.), vec3(-7., 0., 565.), 0.85);
    shot(
        "west",
        vec3(-305., 68., -163.),
        vec3(-245., 0., -222.),
        0.84,
    );
    shot("hui", vec3(-381., 125., 395.), vec3(-423., 2., 255.), 0.94);
    shot("gym", vec3(-175., 150., 657.), vec3(-174., 0., 563.), 0.92);
    shot(
        "north",
        vec3(278., 172., -115.),
        vec3(298., 0., -276.),
        0.89,
    );
    shot("labs", vec3(305., 114., -15.), vec3(314., 1., -88.), 0.94);
    shot(
        "south-east",
        vec3(250., 221., 565.),
        vec3(250., 0., 410.),
        1.0,
    );
    shot("zhi", vec3(-384., 145., 85.), vec3(-375., 0., -65.), 0.98);
    out
}
