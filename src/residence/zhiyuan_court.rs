//! Zhiyuan 12 & 13. The original 56889 B/R views show the site before
//! construction. Plan dimensions are estimates from the later roof images.
use super::*;
use wing::pane;

// Local +Z runs out to the road. Heights are estimated from the threshold,
// not from the later vertical imagery. Both addresses use the same datum.
const APRON: f32 = 0.055;
const COURT: f32 = 0.305;
const TOP: f32 = 2.48;
const TREAD: f32 = 0.41;
const RAMP: f32 = 3.5;
const SPLIT: f32 = 2.65;
const EDGE: f32 = 4.55;
pub(super) const SILL: f32 = COURT + 0.135;

pub(super) fn grade(p: Vec2) -> f32 {
    if !(-308. ..-256.).contains(&p.x) || !(-85. ..25.).contains(&p.y) {
        return 0.;
    }
    let plan = Plan::of(if p.y < -30. { 39 } else { 40 });
    let e = plan.gate();
    let (x, z) = (e.center.y - p.y, p.x - e.center.x);
    if (x - plan.offset).abs() > plan.gap() * 0.5 || z < -plan.back() || z > plan.recess + 3.4 {
        return 0.;
    }
    if z <= TOP {
        if x.abs() <= 2.55 && (0. ..=2.58).contains(&(z + plan.run)) {
            SILL
        } else {
            COURT
        }
    } else if x.abs() > EDGE {
        APRON
    } else if x > SPLIT {
        ramp_height(z)
    } else if z <= TOP + TREAD {
        (APRON + COURT) * 0.5
    } else {
        APRON
    }
}
fn ramp_height(z: f32) -> f32 {
    COURT - (COURT - APRON) * ((z - TOP) / RAMP).clamp(0., 1.)
}
const WALL: u32 = 0xe1d9cc;
const FRAME: u32 = 0xf3f1e9;
const BASE: u32 = 0x888680;
const BLUE: u32 = 0x395567;
const ROOF: u32 = 0xcac7b9;
const BRONZE: u32 = 0x9f7c57;

#[derive(Clone, Copy)]
struct Wing {
    p: Vec2,
    w: f32,
    d: f32,
}

pub(super) struct Plan {
    id: usize,
    south: Wing,
    north: Wing,
    spine: f32,
    offset: f32,
    recess: f32,
    run: f32,
}

impl Plan {
    pub(super) fn of(id: usize) -> Self {
        let b = PLACES[id];
        let (dx, pitch, w, d, spine, offset, recess, run) = match id {
            39 => (0.7, 39.6, 45.4, 17.7, 10.7, 2.1, 4.6, 11.8),
            40 => (0.4, 39.0, 45.8, 17.9, 10.3, 2.9, 4.1, 12.6),
            _ => unreachable!(),
        };
        Self {
            id,
            north: Wing {
                p: b.center + pt(dx, -pitch),
                w,
                d,
            },
            south: Wing {
                p: b.center,
                w: b.width,
                d: b.depth,
            },
            spine,
            offset,
            recess,
            run,
        }
    }

    fn gap(&self) -> f32 {
        self.south.p.y - self.north.p.y - (self.north.d + self.south.d) * 0.5
    }

    pub(super) fn center(&self) -> Vec2 {
        self.south.p - pt(0., (self.south.d + self.gap()) * 0.5)
    }

    pub(super) fn gate(&self) -> Entry {
        Entry {
            center: self.center() + pt(self.south.w * 0.5 - self.recess, self.offset),
            yaw: -FRAC_PI_2,
            label: 0.,
        }
    }

    pub(super) fn door(&self) -> Entry {
        let e = self.gate();
        Entry {
            center: e.point(0., -self.run),
            ..e
        }
    }

    pub(super) fn build(&self, s: &mut Scene) {
        let floors = buildings::levels(self.id);
        self.north.build(s, floors, false, self.spine);
        self.south.build(
            s,
            floors,
            true,
            self.spine + self.north.p.x - self.north.w * 0.5 - self.south.p.x + self.south.w * 0.5,
        );
        self.west(s, floors);
        self.forecourt(s);
        reset(s);
    }

    fn west(&self, s: &mut Scene, floors: i32) {
        let gap = self.gap();
        let w = self.spine;
        let top = floors as f32 * 3.6;
        let west = self.north.p.x - self.north.w * 0.5;
        s.origin = vec3(west, 0., self.center().y);
        s.yaw = 0.;
        s.cube(w * 0.5, top * 0.5, 0., w, top, gap, WALL);
        local_wall(s, w * 0.5, 0., w, gap);
        s.cube(w * 0.5, top + 0.12, 0., w + 0.25, 0.31, gap, ROOF);
        s.cube(0., top + 0.36, 0., 0.24, 0.75, gap, FRAME);
        s.cube(w * 0.5, top + 0.48, -gap * 0.21, w - 2.1, 0.47, 3.6, BASE);
        // Gallery on the inside of the return. The outside has a narrower
        // line of punched windows and no second entrance.
        for side in [-1., 1.] {
            let x = if side > 0. { w } else { 0. };
            s.origin = vec3(west + x, 0., self.center().y);
            s.yaw = -side * FRAC_PI_2;
            let width = gap - 1.;
            for row in 0..floors {
                let y = row as f32 * 3.6;
                if side > 0. {
                    pane(s, 0., y + 1.75, 0.045, width, 2.97, GLASS);
                    s.cube(0., y + 3.35, 0.23, width + 0.58, 0.48, 0.56, FRAME);
                    s.cube(0., y + 0.97, 0.12, width, 0.083, 0.15, METAL);
                } else {
                    for k in -2..=2 {
                        pane(s, k as f32 * 3.6, y + 1.83, 0.065, 2.37, 1.91, GLASS);
                    }
                }
            }
            if side > 0. {
                for j in -4..=4 {
                    s.cube(
                        width * j as f32 / 8.,
                        top * 0.5,
                        0.16,
                        0.16,
                        top,
                        0.31,
                        IVORY,
                    );
                }
            }
        }
    }

    fn back(&self) -> f32 {
        self.gate().center.x - (self.north.p.x - self.north.w * 0.5 + self.spine)
    }

    fn paving(&self, s: &mut Scene) {
        let (back, gap) = (self.back(), self.gap());
        let lip = self.recess + 3.4;
        s.floor(
            self.offset,
            (lip - back) * 0.5,
            gap,
            back + lip,
            APRON,
            0xbcbbb4,
        );
        // Tile joints run to the channel, with a border at the change of grade.
        for j in -6..=6 {
            let x = j as f32 * 1.42;
            s.floor(
                x,
                (TOP + lip) * 0.5,
                0.025,
                lip - TOP,
                APRON + 0.003,
                0x99958b,
            );
        }
        for j in 1..=4 {
            let z = TOP + (lip - TOP) * j as f32 / 5.;
            s.floor(0., z, 17.4, 0.021, APRON + 0.003, 0x99958b);
        }
        // Riser faces, the apron drain and the two separate non-slip nosings.
        let riser = |s: &mut Scene, l: f32, r: f32, z: f32, lo: f32, hi: f32| {
            s.face(
                [
                    vec3(l, lo, z),
                    vec3(r, lo, z),
                    vec3(r, hi, z),
                    vec3(l, hi, z),
                ],
                c(0x827d74),
            );
        };
        let span = gap * 0.5;
        riser(s, self.offset - span, self.offset + span, TOP, APRON, COURT);
        let mid = (APRON + COURT) * 0.5;
        let x = (SPLIT - EDGE) * 0.5;
        let w = EDGE + SPLIT;
        riser(s, -EDGE, SPLIT, TOP + TREAD, APRON, mid);
        s.floor(x, TOP + TREAD * 0.5, w, TREAD, mid, 0xcac3b1);
        for (z, y) in [(TOP, COURT), (TOP + TREAD, mid)] {
            s.floor(x, z - 0.045, w, 0.078, y + 0.004, 0xf1e7cf);
            for j in 0..3 {
                s.floor(
                    x,
                    z - 0.11 - j as f32 * 0.034,
                    w,
                    0.016,
                    y + 0.005,
                    0x625f59,
                );
            }
        }
        for x in [-EDGE, SPLIT] {
            s.face(
                [
                    vec3(x, APRON, TOP),
                    vec3(x, mid, TOP),
                    vec3(x, mid, TOP + TREAD),
                    vec3(x, APRON, TOP + TREAD),
                ],
                c(BASE),
            );
        }
        let ramp = |s: &mut Scene, l: f32, r: f32, z: f32, t: f32, y: f32, n| {
            let q = |x, z| vec3(x, ramp_height(z) + y, z);
            s.face([q(l, z), q(r, z), q(r, t), q(l, t)], c(n));
        };
        ramp(s, SPLIT, EDGE, TOP, TOP + RAMP, 0., 0xb5afa1);
        for j in 1..23 {
            let z = TOP + j as f32 * RAMP / 23.;
            ramp(s, SPLIT + 0.14, EDGE - 0.14, z, z + 0.023, 0.006, 0x837f74);
        }
        for x in [SPLIT, EDGE] {
            s.face(
                [
                    vec3(x, APRON, TOP),
                    vec3(x, COURT, TOP),
                    vec3(x, APRON, TOP + RAMP),
                    vec3(x, APRON, TOP),
                ],
                c(BASE),
            );
            ramp(s, x - 0.09, x + 0.09, TOP, TOP + RAMP, 0.023, IVORY);
            for z in [TOP + 0.06, TOP + RAMP * 0.5, TOP + RAMP - 0.06] {
                let p = vec3(x, ramp_height(z), z);
                s.rod(p, p + Vec3::Y * 0.91, 0.038, 0.038, METAL, 6);
                local_wall(s, x, z, 0.08, 0.08);
                s.collider(p + Vec3::Y * 0.45, vec3(0.085, 0.9, 0.085));
            }
            for h in [0.5, 0.92] {
                s.rod(
                    vec3(x, COURT + h, TOP),
                    vec3(x, APRON + h, TOP + RAMP),
                    0.04,
                    0.04,
                    METAL,
                    8,
                );
            }
        }
        s.floor(0., 6.4, 9.4, 0.22, APRON + 0.005, 0x3b4446);
        for i in -46..=46 {
            s.floor(i as f32 * 0.1, 6.4, 0.038, 0.21, APRON + 0.01, 0x8c9291);
        }
        s.floor(
            self.offset,
            (TOP - back) * 0.5,
            gap,
            back + TOP,
            COURT,
            0xd5d7cc,
        );
        let length = self.run + TOP;
        s.floor(0., TOP - length * 0.5, 6.7, length, COURT + 0.005, 0xe9deca);
        for j in 1..(length / 1.2) as i32 {
            s.floor(
                0.,
                TOP - 1.2 * j as f32,
                6.4,
                0.026,
                COURT + 0.011,
                0xa49c8f,
            );
        }
        for k in [-1., 1.] {
            s.floor(
                k * 3.19,
                TOP - length * 0.5,
                0.15,
                length,
                COURT + 0.013,
                BASE,
            );
            s.floor(
                k * 2.92,
                TOP - length * 0.5,
                0.057,
                length,
                COURT + 0.013,
                BRONZE,
            );
        }
        // The glazed lobby is a further single step above the main gallery.
        riser(s, -2.55, 2.55, 2.58 - self.run, COURT, SILL);
        s.floor(0., 1.29 - self.run, 5.1, 2.58, SILL, 0xb5aca1);
        for k in [-1., 1.] {
            let x = k * 2.55;
            s.face(
                [
                    vec3(x, COURT, -self.run),
                    vec3(x, SILL, -self.run),
                    vec3(x, SILL, 2.58 - self.run),
                    vec3(x, COURT, 2.58 - self.run),
                ],
                c(BASE),
            );
        }
        s.floor(0., 2.52 - self.run, 5.1, 0.093, SILL + 0.006, IVORY);
        s.floor(0., 1.59 - self.run, 3.54, 1.21, SILL + 0.006, 0x465356);
        for j in -8..=8 {
            s.floor(
                0.,
                1.59 - self.run + j as f32 * 0.066,
                3.49,
                0.018,
                SILL + 0.012,
                0x768081,
            );
        }
    }

    fn forecourt(&self, s: &mut Scene) {
        let e = self.gate();
        let r = self.run;
        let gap = self.gap();
        s.origin = xyz(e.center, 0.);
        s.yaw = e.yaw;
        self.paving(s);
        for k in [-1., 1.] {
            // The north side is wider. Keep a passage around the vestibule.
            let extent = gap * 0.5 + k * self.offset;
            let width = extent - 3.45;
            let x = k * (3.45 + width * 0.5);
            let depth = if k > 0. { 4.4 } else { 6.6 };
            s.cube(x, 1.74, -depth * 0.5, width, 3.48, depth, WALL);
            local_wall(s, x, -depth * 0.5, width, depth);
            s.cube(x, 0.38, 0.055, width, 0.76, 0.12, BASE);
            s.cube(x, 1.98, 0.055, width - 1., 2.13, 0.14, GLASS);
            for j in -2..=2 {
                s.cube(
                    x + j as f32 * (width - 1.) * 0.25,
                    1.98,
                    0.16,
                    0.078,
                    2.16,
                    0.085,
                    METAL,
                );
            }
            s.cube(x, 1.01, 0.18, width - 0.42, 0.11, 0.39, IVORY);
            s.cube(k * 4.34, 1.74, 0.21, 1.62, 3.48, 0.56, FRAME);
            s.cube(k * 4.34, 2.8, 0.55, 0.17, 0.69, 0.09, LAMP);
            s.cube(k * 3.4, 1.74, 0., 0.26, 3.48, 0.69, BRONZE);
            local_wall(s, k * 3.4, 0., 0.26, 0.69);
            s.cube(k * 3.47, 1.71, -depth * 0.5, 0.16, 1.83, depth - 1., GLASS);
            s.cube(k * 3., 1.23, 0.04, 0.58, 2.46, 0.15, BLUE);
            local_wall(s, k * 3., 0.04, 0.58, 0.15);
            s.cube(k * 2.74, 1.23, 0.16, 0.09, 2.48, 0.12, METAL);
            s.cube(k * 3.09, 1.19, 0.19, 0.12, 0.53, 0.16, IVORY);
            let side = k * 4.13;
            s.cube(side, 3.91, 2.58, 2.16, 1.0, 0.36, BRONZE);
            for j in -3..=3 {
                s.cube(
                    side + j as f32 * 0.28,
                    3.93,
                    2.802,
                    0.095,
                    0.96,
                    0.16,
                    IVORY,
                );
            }
            s.cube(k * 4.97, 1.72, 2.11, 0.34, 3.44, 0.46, FRAME);
            local_wall(s, k * 4.97, 2.11, 0.34, 0.46);
            // Suspended light channels, side returns and access reader.
            s.cube(k * 2.46, 3.39, -3.22, 0.15, 0.08, 5.85, METAL);
            s.cube(k * 2.46, 3.34, -3.22, 0.09, 0.03, 5.72, LAMP);
            s.cube(k * 2.96, 1.53, 0.29, 0.26, 0.48, 0.15, METAL);
            s.cube(k * 2.96, 1.61, 0.373, 0.19, 0.19, 0.022, 0x18252d);
            s.cube(k * 2.96, 1.41, 0.376, 0.13, 0.044, 0.02, 0x85ddb8);
            for j in 0..4 {
                s.cube(
                    k * 2.46,
                    3.63,
                    -6.4 - (r - 6.7) * j as f32 / 3.,
                    0.12,
                    0.08,
                    1.09,
                    LAMP,
                );
            }
            for j in 0..5 {
                s.cube(
                    k * 1.98,
                    3.295,
                    1.94 - j as f32 * 1.36,
                    0.08,
                    0.045,
                    0.98,
                    BRONZE,
                );
            }
        }
        // Shallow transverse roof, then a narrower covered walk. This
        // leaves the rear courtyard open to the sky.
        s.cube(self.offset, 3.61, -2.11, gap, 0.31, 5.47, FRAME);
        s.cube(-2.1, 3.61, -5.62, 8.2, 0.31, 2., FRAME);
        s.cube(0., 3.52, 1.33, 10.81, 0.26, 2.62, FRAME);
        s.cube(0., 3.95, 2.53, 10.46, 1.01, 0.34, BLUE);
        s.cube(0., 4.56, 2.52, 10.89, 0.16, 0.83, IVORY);
        s.cube(0., 3.81, -(r + 4.78) * 0.5, 6.33, 0.22, r - 4.65, FRAME);
        s.cube(0., 3.61, -4.78, 6.4, 0.57, 0.28, BASE);
        for j in 0..=4 {
            s.cube(
                0.,
                3.99,
                -4.85 - (r - 4.85) * j as f32 * 0.25,
                6.4,
                0.15,
                0.16,
                BASE,
            );
        }
        // Threshold sits at the head of the covered walk, not at the
        // far end of the west return. The common door and sign are added later.
        s.cube(-0.62, 1.72, -r - 2.06, 8.92, 3.44, 4.12, WALL);
        local_wall(s, -0.62, -r - 2.06, 8.92, 4.12);
        s.cube(-0.62, 3.63, -r - 2.06, 9.37, 0.44, 4.53, FRAME);
        s.cube(-0.62, 3.92, -r - 2.06, 9.51, 0.16, 4.68, BASE);
        for k in [-1., 1.] {
            s.origin.y = 0.;
            s.cube(k * 3.09, 1.84, -r + 0.04, 1.19, 2.17, 0.17, GLASS);
            let z = -r - 7.91;
            let x = self.offset + k * (gap * 0.5 - 3.65);
            s.origin.y = COURT;
            s.cube(x, 0.22, z, 2.24, 0.44, 5.2, WALL);
            local_wall(s, x, z, 2.24, 5.2);
            s.cube(x, 0.53, z, 1.95, 0.28, 4.87, 0x4b652f);
            local_wall(s, x - k * 1.47, z, 0.64, 3.90);
            for m in [-1., 1.] {
                s.cube(x - k * 1.47, 0.2, z + 1.44 * m, 0.47, 0.4, 0.19, BASE);
            }
            for j in -1..=1 {
                s.cube(
                    x - k * 1.47,
                    0.45,
                    z + 1.32 * j as f32,
                    0.64,
                    0.15,
                    1.25,
                    BRONZE,
                );
            }
        }
        s.origin.y = 0.;
        // Recess on the north edge of the entrance, visible from the road.
        let bed = pt(self.offset + gap * 0.5 - 2.5, 3.73);
        s.floor(bed.x, bed.y, 4.3, 4.8, 0.062, 0x759459);
        let tree = e.point(bed.x, bed.y);
        reset(s);
        if clear(&s.walls, tree, 1.5) {
            s.scaled_tree(tree.x, tree.y, self.id as i32, 0.68);
        }
    }
}

impl Wing {
    fn build(self, s: &mut Scene, floors: i32, south: bool, spine: f32) {
        let top = floors as f32 * 3.6;
        let (w, d) = (self.w, self.d);
        s.origin = xyz(self.p, 0.);
        s.yaw = 0.;
        s.cube(0., top * 0.5, 0., w, top, d, WALL);
        s.cube(0., 1.68, 0., w + 0.05, 3.36, d + 0.06, BASE);
        local_wall(s, 0., 0., w, d);
        for side in [-1., 1.] {
            let inward = (side < 0.) == south;
            let skip = if inward { spine } else { 0. };
            let span = w - skip;
            s.origin = xyz(self.p + pt(skip * 0.5, side * d * 0.5), 0.);
            s.yaw = if side > 0. { 0. } else { PI };
            let count = if inward { 10 } else { 13 };
            let pitch = (span - 0.47) / count as f32;
            let depth = if inward { 1.39 } else { 0.98 };
            for j in 0..=count {
                let x = pitch * (j as f32 - count as f32 * 0.5);
                s.cube(
                    x,
                    top * 0.5,
                    depth * 0.49,
                    if j % 3 == 0 { 0.32 } else { 0.19 },
                    top,
                    depth,
                    FRAME,
                );
                if j == count {
                    continue;
                }
                let x = x + pitch * 0.5;
                for row in 0..floors {
                    let y = row as f32 * 3.6;
                    pane(s, x, y + 1.86, 0.064, pitch - 0.54, 2.65, GLASS);
                    pane(s, x - 0.38, y + 1.86, 0.08, 0.079, 2.66, IVORY);
                    pane(s, x, y + 2.63, 0.082, pitch - 0.53, 0.073, IVORY);
                    if row != 0 && !inward && j % 2 == 0 {
                        s.cube(x + 0.85, y + 0.54, 0.61, 0.79, 0.52, 0.66, FRAME);
                        pane(s, x + 0.85, y + 0.54, 0.96, 0.65, 0.38, METAL);
                    }
                }
            }
            for row in 1..=floors {
                let y = row as f32 * 3.6;
                s.cube(0., y - 0.15, depth * 0.5, span, 0.32, depth + 0.16, FRAME);
                if row == floors {
                    continue;
                }
                s.cube(
                    0.,
                    y + 0.39,
                    depth,
                    span,
                    if inward { 0.74 } else { 0.34 },
                    0.14,
                    IVORY,
                );
                s.cube(0., y + 1.08, depth, span, 0.074, 0.15, METAL);
                s.cube(0., y + 0.81, depth, span, 0.045, 0.065, METAL);
            }
            // Split gables flanking a recessed stair slot.
            s.origin = xyz(self.p + pt(side * w * 0.5, 0.), 0.);
            s.yaw = -side * FRAC_PI_2;
            for k in [-1., 1.] {
                let wide = d * 0.5 - 1.14;
                let x = k * (1.14 + wide * 0.5);
                s.cube(
                    x,
                    top * 0.5,
                    0.32,
                    wide,
                    top,
                    0.65,
                    if k > 0. { 0xe2dac6 } else { 0xd2c7af },
                );
                s.cube(x, top + 0.19, 0.32, wide + 0.08, 0.46, 0.75, FRAME);
                s.cube(k * 1.16, top * 0.5, 0.39, 0.19, top, 0.74, IVORY);
                for j in 1..4 {
                    s.cube(x, top * j as f32 * 0.25, 0.658, wide, 0.053, 0.039, BASE);
                }
            }
            for row in 0..floors {
                let y = row as f32 * 3.6;
                pane(s, 0., y + 1.85, 0.101, 2.18, 2.56, GLASS);
                pane(s, 0., y + 1.85, 0.11, 0.074, 2.56, IVORY);
                s.cube(0., y + 0.53, 0.33, 2.22, 0.15, 0.67, IVORY);
            }
        }
        s.origin = xyz(self.p, 0.);
        s.yaw = 0.;
        s.cube(0., top + 0.13, 0., w + 0.42, 0.32, d + 0.47, IVORY);
        s.floor(0., 0., w, d, top + 0.306, ROOF);
        for k in [-1., 1.] {
            s.cube(0., top + 0.52, k * d * 0.5, w, 0.61, 0.22, FRAME);
            s.cube(k * w * 0.5, top + 0.52, 0., 0.22, 0.61, d, FRAME);
        }
        if !south {
            s.cube(w * 0.29, top + 0.74, -d * 0.23, 3.97, 0.96, 6.61, WALL);
            for j in -3..=3 {
                s.cube(
                    w * 0.29,
                    top + 1.25,
                    -d * 0.23 + j as f32 * 0.8,
                    3.5,
                    0.12,
                    0.19,
                    BASE,
                );
            }
            return;
        }
        // South roofs have one long strip, two shorter banks and a
        // cluster of pale circular features near the west return.
        for (x, z, n) in [(5.8, 4.28, 16), (-2.23, -3.67, 5), (13.82, -3.67, 5)] {
            for j in 0..n {
                let cx = x + 1.96 * (j as f32 - (n - 1) as f32 * 0.5);
                s.cube(cx, top + 0.62, z, 1.79, 0.25, 4.32, BLUE);
                s.cube(cx, top + 0.76, z, 0.045, 0.064, 4.34, BASE);
            }
        }
        s.cube(5.6, top + 0.87, -3.49, 3.94, 1.14, 4.71, BASE);
        for (x, z) in [(-15., -4.4), (-11.8, -4.4), (-13.4, -1.54)] {
            s.rod(
                vec3(x, top + 0.34, z),
                vec3(x, top + 2.02, z),
                1.22,
                1.22,
                IVORY,
                12,
            );
            s.oval(x, top + 2.04, z, 1.22, 1.22, FRAME);
        }
    }
}
