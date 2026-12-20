use super::*;

pub const STADIUM: Vec2 = Vec2::new(-374., 541.75);
pub const TRACK_ANGLE: f32 = -0.212;
pub fn track(local: Vec2) -> Vec2 {
    STADIUM + Vec2::from_angle(TRACK_ANGLE).rotate(local)
}
pub const GATE: Vec2 = Vec2::new(434., -409.);
pub const SOUTH: Vec2 = Vec2::new(-7., 733.);
const WHITE_STONE: u32 = 0xebe9df;
const PANE: u32 = 0x45748a;

const ROOF: u32 = 0x4f5157;

pub(crate) fn wing(s: &mut Scene, x: f32, z: f32, w: f32, d: f32, levels: i32) {
    let h = 3.6 * levels as f32;
    s.oriented_wall(s.origin.xz() + pt(x, z), s.yaw, w, d);
    s.cube(x, h * 0.5, z, w, h, d, 0xc6bfac);
    s.cube(x, 0.48, z, w + 0.12, 0.96, d + 0.12, 0x938f89);
    s.cube(x, h + 0.31, z, w + 0.37, 0.62, d + 0.37, WHITE_STONE);
    s.floor(x, z, w - 0.52, d - 0.52, h + 0.633, ROOF);
    if w >= 23. {
        for sign in [-1., 1.] {
            let u = x + sign * (w * 0.5 - 4.1);
            s.cube(u, h + 1.33, z - 1., 4.9, 1.45, 4.1, 0xaca598);
            s.cube(u, h + 2.14, z - 1., 5.18, 0.22, 4.34, IVORY_TRIM);
            s.cube(u, h + 1.38, z + 1.08, 3.85, 0.85, 0.1, 0x4b5253);
            s.cube(
                x,
                h + 0.81,
                z + sign * (d * 0.5 - 1.),
                w - 4.,
                0.24,
                0.24,
                0xa4a29d,
            );
        }
    }
    let bays = (w / 10.).round().max(1.) as i32;
    for side in [-1., 1.] {
        let front = z + side * (d * 0.5 + 0.16);
        for j in 1..levels {
            s.cube(x, 3.6 * j as f32, front, w, 0.34, 0.55, WHITE_STONE);
        }
        for j in 0..=bays {
            let u = x + w * (j as f32 / bays as f32 - 0.5);
            s.cube(u, h * 0.5, front, 0.48, h, 0.53, IVORY_TRIM);
        }
        // Wrapped stone end frames and a glazed stairwell.
        let end = x + side * (w * 0.5 - 0.51);
        s.cube(end, h * 0.5, z, 1.06, h, d + 1., WHITE_STONE);
        s.cube(end + side * 0.57, h * 0.5, z, 0.13, h - 1.2, d * 0.36, PANE);
    }
}
const IVORY_TRIM: u32 = 0xd8cbbb;
pub fn north(s: &mut Scene) {
    boxue::west_building(s);
    boxue::east_building(s);
    boxue::main_building(s);
    boxue::north_building(s);
}

// Blocks immediately across the two axial streets from the library.
pub fn library_neighbors(s: &mut Scene) {
    central::management_school(s);
    central::east_library_complex(s);
}
pub fn gate(s: &mut Scene, p: Vec2) {
    s.origin = xyz(p, 0.);
    let north = p == GATE;
    if north {
        s.yaw = PI * 0.25;
    }
    let axis = pt(s.yaw.cos(), s.yaw.sin());
    s.floor(0., 0., 58., 29., 0.019, 0xe9deca);
    s.cube(0., 7., 0., 51., 2.31, 3.65, 0xa7a499);
    s.cube(0., 8.25, 0., 52., 0.38, 4.53, 0xd6d5ce);
    for k in [-1., 1.] {
        let x = k * 21.;
        s.cube(x, 3., 0., 5., 6., 5., 0xc7c0b1);
        s.cube(x, 1.71, 0., 5.3, 2.6, 5.3, PANE);
        s.cube(x, 3.2, 0., 6.6, 0.38, 7., WHITE_STONE);
        let col = p + axis * x;
        s.wall(col.x, col.y, 5.4, 5.4);
        s.cube(16. * k, 3., 0., 1.6, 6., 4., WHITE_STONE);
        let post = p + axis * 16. * k;
        s.wall(post.x, post.y, if north { 3.5 } else { 1.7 }, 4.);
    }
    s.yaw = 0.;
    if north {
        s.floor(0., 0., 26., 26., 0.018, 0xe9deca);
    }
    s.origin = Vec3::ZERO;
}
pub(crate) fn transform(world: &mut Scene, mut part: Scene, p: Vec2, scale: Vec3, angle: f32) {
    let rotation = Quat::from_rotation_y(-angle);
    let location = |q: Vec2| p + Vec2::from_angle(angle).rotate(q * scale.xz());
    for m in &mut part.parts {
        for v in &mut m.vertices {
            v.position = rotation * (v.position * scale) + xyz(p, 0.);
            v.normal =
                (rotation * (v.normal.truncate() / scale).normalize_or_zero()).extend(v.normal.w);
        }
    }
    for b in &part.walls {
        world.oriented_wall(
            location(b.p),
            angle,
            b.r.x * 2. * scale.x,
            b.r.y * 2. * scale.z,
        );
    }
    world.trees.extend(
        part.trees
            .into_iter()
            .map(|(q, w)| (location(q), w * scale.x)),
    );
    world.parts.extend(part.parts);
    if let (Some(dst), Some(solids)) = (&mut world.solids, part.solids) {
        dst.extend(solids.into_iter().map(|mut b| {
            b.p = location(b.p);
            b.rotate(angle);
            b.radius *= scale.xz();
            b.top *= scale.y;
            b.base *= scale.y;
            b
        }));
    }
}
pub fn stadium(s: &mut Scene) {
    sports::stadium_and_culture_hall(s);
    sports::gymnasium(s);
    sports::natatorium(s);
}
