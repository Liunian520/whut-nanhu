//! Wing outlines, gables and facade bays, in metres relative to each bar.
use super::*;

const GLASS: u32 = 0x45748a;
const SILL: u32 = 0xe1d9cc;
const WARM: u32 = 0xdcc295;
pub(super) const HUI_RETURN: f32 = 4.;
const LIGHT: u32 = 0xefebe0;

#[derive(Clone, Copy, PartialEq)]
enum Style {
    West,
    Red,
    Hui,
    Yue,
    Tower,
    Court,
}
impl Style {
    fn of(i: usize) -> Self {
        match i {
            1..=8 => Self::West,
            9..=11 => Self::Red,
            14..=19 => Self::Hui,
            20..=26 => Self::Yue,
            27..=31 => Self::Tower,
            _ => Self::Court,
        }
    }
    fn plaster(self) -> u32 {
        match self {
            Self::Hui | Self::West => 0xdac8a7,
            Self::Tower => 0x99968f,
            Self::Court => 0xd5cdc1,
            _ => LIGHT,
        }
    }
}

// Small end lights and balcony openings are single surfaces. Solids are
// reserved for actual projections and accessible ledges.
pub(super) fn pane(s: &mut Scene, x: f32, y: f32, z: f32, w: f32, h: f32, tint: u32) {
    let a = Vec3::X * w * 0.5;
    let b = Vec3::Y * h * 0.5;
    let p = vec3(x, y, z);
    s.quad(
        [p - a - b, p + a - b, p + a + b, p - a + b],
        c(tint),
        geometry::surface(tint),
    );
}

struct Bar {
    id: usize,
    center: Vec2,
    width: f32,
    depth: f32,
    angle: f32,
}
impl Bar {
    fn draw(&self, s: &mut Scene) {
        let Self {
            id: i,
            center,
            width: w,
            depth: d,
            angle,
        } = *self;
        let style = Style::of(i);
        let levels = buildings::levels(i);
        let h = 3.6 * levels as f32;
        let plaster = style.plaster();
        let foot = match style {
            Style::West | Style::Hui => 0x9c5841,
            Style::Red => 0xc56343,
            _ => 0x8c8780,
        };
        // (length of end bay, setback from north, setback from south).
        // The third wing on each side of the old west courts remains square.
        let ends = match i {
            2 | 4 | 6 => [(6.4, 2.2, 0.), (3.8, 0., 0.)],
            9..=11 => [(4., 0., 0.), (4.6, 3.5, 0.)],
            // On the four R-face gables the two halves project in
            // opposite directions on either side of each courtyard.
            14 => [(4., 0., 0.), (4.1, d * 0.5 + 2., 0.)],
            15 | 17 => [(3.6, 5., 0.), (3.8, 0., d * 0.5)],
            16 => [(3.6, 5., 0.), (4.1, d * 0.5, 0.)],
            18 => [(4.1, 6., 0.), (5.2, 0., 0.)],
            22..=26 => [(4., 0., 0.), (4.5, 1.2, 1.2)],
            27..=31 => [(5., 0., 0.), (6.3, 0., 1.3)],
            _ => [(3.5, 0., 0.); 2],
        };
        s.origin = xyz(center, 0.);
        s.yaw = angle;
        let section = |s: &mut Scene, x: f32, z: f32, width: f32, depth: f32| {
            s.cube(x, h * 0.5, z, width, h, depth, plaster);
            s.cube(x, 1.64, z, width, 3.28, depth + 0.055, foot);
            s.cube(x, h, z, width, 0.42, depth + 0.38, LIGHT);
            s.floor(
                x,
                z,
                width - 0.05,
                depth - 0.52,
                h + 0.225,
                if style == Style::Tower {
                    0x798374
                } else {
                    0x969185
                },
            );
            s.oriented_wall(
                center + Vec2::from_angle(angle).rotate(pt(x, z)),
                angle,
                width,
                depth,
            );
        };
        let cut = ends.map(|(width, north, south)| if north + south > 0. { width } else { 0. });
        let mid = (cut[0] - cut[1]) * 0.5;
        section(s, mid, 0., w - cut[0] - cut[1], d);
        for (j, (ew, north, south)) in ends.into_iter().enumerate() {
            let side = 2. * j as f32 - 1.;
            let (z, depth) = ((north - south) * 0.5, d - north - south);
            if cut[j] > 0. {
                section(s, side * (w - ew) * 0.5, z, ew, depth);
                s.cube(
                    side * (w - ew) * 0.5,
                    h + 0.35,
                    z,
                    ew,
                    0.4,
                    depth + 0.1,
                    LIGHT,
                );
            }
            let x = side * w * 0.5;
            s.cube(x, h + 0.38, z, 0.32, 0.76, depth + 0.45, LIGHT);
            s.origin = xyz(center + Vec2::from_angle(angle).rotate(pt(x, z)), 0.);
            s.yaw = angle - side * FRAC_PI_2;
            if j == 1 && matches!(i, 14..=17) {
                // Leave the outer wall blank. Small stair windows look
                // out from the recessed seam, not the projecting half.
                let offset = if i == 14 { HUI_RETURN * 0.5 } else { 0. };
                let half = d - depth;
                let step = if north > 0. { -1. } else { 1. };
                let reveal = offset + step * 0.5;
                let recessed = if north > 0. {
                    -d * 0.5 + half * 0.5
                } else {
                    d * 0.5 - half * 0.5
                };
                s.cube(recessed, h + 0.37, -ew, half, 0.74, 0.24, LIGHT);
                s.cube(reveal, h * 0.5, -ew + 0.04, 1.17, h, 0.105, 0xc1b798);
                for row in 0..levels {
                    pane(
                        s,
                        reveal,
                        row as f32 * 3.6 + 1.93,
                        -ew + 0.117,
                        0.72,
                        1.54,
                        GLASS,
                    );
                }
                s.cube(offset, h + 0.35, -ew * 0.5, 0.22, 0.69, ew, LIGHT);
                s.origin = xyz(center, 0.);
                s.yaw = angle;
                continue;
            }
            if style == Style::Yue {
                for k in [-1., 1.] {
                    s.cube(
                        k * depth * 0.233,
                        h * 0.5,
                        0.09,
                        depth * 0.346,
                        h,
                        0.17,
                        if matches!(i, 20 | 21) { 0xedcf89 } else { WARM },
                    );
                }
            }
            let lights: &[f32] = match style {
                Style::Yue => &[-0.45, 0., 0.45],
                Style::Tower | Style::Red => &[-0.33, 0.33],
                _ => &[0.],
            };
            for &pos in lights {
                let x = pos * depth;
                let wide = style == Style::Court;
                let light = if wide {
                    4.9
                } else if style == Style::Tower {
                    1.6
                } else {
                    0.98
                };
                s.cube(
                    x,
                    h * 0.5,
                    0.066,
                    light + 0.36,
                    h,
                    0.13,
                    if wide { SILL } else { plaster },
                );
                for row in 0..levels {
                    let y = 3.6 * row as f32;
                    let height = if wide {
                        3.25
                    } else if style == Style::Yue && pos == 0. {
                        1.21
                    } else if style == Style::Yue {
                        2.89
                    } else if style == Style::Hui && i >= 18 {
                        1.45
                    } else {
                        2.3
                    };
                    pane(s, x, y + 1.83, 0.155, light, height, GLASS);
                    if matches!(i, 20 | 21) {
                        pane(s, x, y + 1.83, 0.165, 0.055, height, IVORY);
                        if pos != 0. {
                            pane(s, x, y + 2.34, 0.17, light, 0.084, IVORY);
                        }
                    }
                }
            }
            for k in [-1., 1.] {
                s.cube(k * (depth * 0.5 - 0.13), h * 0.5, 0.1, 0.29, h, 0.4, LIGHT);
            }
            s.origin = xyz(center, 0.);
            s.yaw = angle;
        }
        // Western stairs project into alternating alleys. Hui 1 has a
        // wider return on the east, set several metres south of the long bay.
        if matches!(i, 2 | 4 | 6 | 14) {
            let (x, z, rw, rd) = if i == 14 {
                (w * 0.5 - 10.1, (d + HUI_RETURN) * 0.5, 20.2, HUI_RETURN)
            } else {
                (-w * 0.5 - 2.5, 5.8, 5., 16.6)
            };
            section(s, x, z, rw, rd);
            s.cube(x, h + 0.42, z, rw + 0.24, 0.34, rd + 0.22, LIGHT);
            for j in 0..levels {
                let y = j as f32 * 3.6 + 1.82;
                for k in 0..(rw / 3.2) as i32 {
                    pane(
                        s,
                        x - rw * 0.5 + 2. + k as f32 * 3.2,
                        y,
                        z + rd * 0.5 + 0.06,
                        1.52,
                        1.85,
                        GLASS,
                    );
                }
            }
        }
        // Recessed end bays still have windows on their long elevations.
        for (j, (ew, north, south)) in ends.into_iter().enumerate() {
            if cut[j] == 0. {
                continue;
            }
            for sign in [-1., 1.] {
                // Only the exterior face of a cut end receives windows.
                if (i == 14 && sign > 0.)
                    || (matches!(i, 14..=17)
                        && j == 1
                        && ((sign < 0. && north > 0.) || (sign > 0. && south > 0.)))
                {
                    continue;
                }
                let side = 2. * j as f32 - 1.;
                let end_center = pt(
                    side * (w - ew) * 0.5,
                    sign * (d * 0.5 - if sign > 0. { south } else { north }),
                );
                s.origin = xyz(center + Vec2::from_angle(angle).rotate(end_center), 0.);
                s.yaw = angle + if sign < 0. { PI } else { 0. };
                let count = (ew / 3.8).round().max(1.) as i32;
                for row in 0..levels {
                    for k in 0..count {
                        let x = ew * ((k as f32 + 0.5) / count as f32 - 0.5);
                        pane(s, x, row as f32 * 3.6 + 1.9, 0.06, 1.56, 1.94, GLASS);
                    }
                }
            }
        }
        for sign in [-1., 1.] {
            let left = cut[0];
            let right = if i == 14 && sign > 0. { 20.2 } else { cut[1] };
            let front = center + self.axis_z() * sign * d * 0.5;
            s.origin = xyz(front, 0.);
            s.yaw = angle + if sign < 0. { PI } else { 0. };
            let open = lobby(i).unwrap_or_else(|| entry(i));
            let door = if (open.center - front).dot(self.axis_z()).abs() < 0.1
                && dir(open.yaw).dot(dir(s.yaw)) > 0.98
            {
                Some((open.center - front).dot(Vec2::from_angle(s.yaw)))
            } else {
                None
            };
            let l = if sign > 0. { left } else { right };
            let span = w - left - right;
            self.bays(s, style, l - w * 0.5, span, sign > 0., door);
        }
        s.origin = xyz(center, 0.);
        s.yaw = angle;
        roof(s, i, w, d, h, style);
        reset(s);
    }
    fn axis_z(&self) -> Vec2 {
        Vec2::from_angle(self.angle).perp()
    }

    fn bays(
        &self,
        s: &mut Scene,
        style: Style,
        start: f32,
        w: f32,
        south: bool,
        door: Option<f32>,
    ) {
        let levels = buildings::levels(self.id);
        let h = levels as f32 * 3.6;
        let n = (w / match style {
            Style::West => 3.49,
            Style::Yue => 3.92,
            _ => 3.62,
        })
        .round() as i32;
        // The two seven-storey bars have two runs of paired loggias
        // separated by a full-height stair bay. The outside reveals carry
        // small square lights rather than another column of balconies.
        let yue_pair = matches!(self.id, 20 | 21);
        let n = match self.id {
            20 => 21,
            21 => 19,
            _ => n,
        };
        let pitch = (w - 0.72) / n as f32;
        let mid = start + w * 0.5;
        let balcony = match style {
            Style::West => false,
            Style::Hui | Style::Red => south,
            _ => true,
        };
        let depth = match style {
            Style::Tower => 1.22,
            Style::Yue => 1.03,
            Style::Hui => 0.81,
            Style::West => 0.24,
            _ => 0.71,
        };
        let rail = match style {
            Style::Red => 0xb94c35,
            Style::Yue => LIGHT,
            Style::Hui => 0x967e70,
            Style::Tower => 0x68737c,
            _ => SILL,
        };
        let doorway = if matches!(self.id, 1 | 8..=11 | 42) {
            5.2
        } else {
            2.63
        };
        let piers = if style == Style::Hui { 2 } else { 1 };
        for j in 0..=n {
            let x = start + 0.36 + pitch * j as f32;
            let above = if door.is_some_and(|a| (x - a).abs() < doorway) {
                3.52
            } else {
                0.
            };
            if j % piers == 0 || j == n {
                let width = match style {
                    Style::West => 0.18,
                    Style::Red => 0.54,
                    Style::Hui => 0.47,
                    _ => 0.26,
                };
                s.cube(
                    x,
                    (h + above) * 0.5,
                    depth * 0.48,
                    width,
                    h - above,
                    depth,
                    if style == Style::West {
                        0xb9a386
                    } else {
                        LIGHT
                    },
                );
            }
            if j == n {
                continue;
            }
            let x = x + pitch * 0.5;
            if yue_pair && j == n / 2 {
                s.cube(x, h * 0.5, depth * 0.58, pitch, h, depth * 1.18, LIGHT);
                for row in 0..levels {
                    let y = row as f32 * 3.6 + 1.88;
                    pane(s, x, y, depth * 1.19, 1.05, 1.21, GLASS);
                    pane(s, x, y, depth * 1.20, 0.065, 1.21, IVORY);
                }
                continue;
            }
            for row in 0..levels {
                if row == 0 && door.is_some_and(|a| (x - a).abs() < doorway + 0.65) {
                    continue;
                }
                let y = row as f32 * 3.6;
                if style == Style::West {
                    pane(s, x - 0.62, y + 1.91, 0.052, 1.19, 1.74, GLASS);
                    pane(s, x + 0.76, y + 1.91, 0.052, 0.67, 1.39, GLASS);
                } else {
                    pane(
                        s,
                        x,
                        y + 1.86,
                        0.051,
                        pitch * 0.81,
                        if balcony { 2.86 } else { 1.87 },
                        GLASS,
                    );
                }
                if yue_pair {
                    // Paired recesses are read as long horizontal slots.
                    pane(s, x, y + 1.85, 0.07, 0.09, 2.83, SILL);
                    pane(s, x, y + 2.71, 0.072, pitch * 0.82, 0.075, SILL);
                    continue;
                }
                if row == 0 || !south {
                    continue;
                }
                if j % 2 == 0 && style == Style::West {
                    s.cube(x + 0.73, y + 0.51, 0.27, 0.84, 0.48, 0.48, 0xe6dfd0);
                    pane(s, x + 0.73, y + 0.51, 0.519, 0.64, 0.31, 0x747b7a);
                } else if j % 2 == 0 {
                    let z = if balcony { depth - 0.2 } else { 0.26 };
                    s.cube(x + 0.76, y + 2.05, z, 0.86, 0.52, 0.45, 0xe6dfd0);
                    pane(s, x + 0.76, y + 2.05, z + 0.235, 0.67, 0.36, 0x787e7c);
                }
                if balcony && (row * 5 + j + self.id as i32) % 8 == 3 {
                    pane(
                        s,
                        x - 0.42,
                        y + 2.21,
                        depth - 0.075,
                        1.,
                        1.22,
                        [0xb6c7cd, 0xa85b4a, 0xdcc9ac][j as usize % 3],
                    );
                }
            }
            if !yue_pair && j % 4 == 1 && !door.is_some_and(|a| (x - 1.3 - a).abs() < doorway) {
                s.cube(
                    x - 1.3,
                    (h + above) * 0.5,
                    depth + 0.025,
                    0.082,
                    h - above,
                    0.082,
                    0xada99d,
                );
            }
        }
        for row in 1..=levels {
            let y = 3.6 * row as f32;
            s.cube(
                mid,
                y,
                depth * 0.47,
                w,
                if style == Style::Yue { 0.41 } else { 0.19 },
                depth + 0.15,
                LIGHT,
            );
            if row == levels || !balcony {
                continue;
            }
            s.cube(
                mid,
                y + 0.49,
                depth,
                w,
                if style == Style::Yue { 0.89 } else { 0.75 },
                0.105,
                rail,
            );
            s.cube(
                mid,
                y + 1.07,
                depth,
                w,
                0.074,
                0.13,
                if yue_pair { SILL } else { 0x475764 },
            );
            if south && !yue_pair {
                s.cube(mid, y + 2.86, depth - 0.075, w, 0.045, 0.05, 0x55616a);
            }
        }
        s.cube(mid, h + 0.41, 0., w, 0.52, 0.2, LIGHT);
    }
}
// The 56889 L face shows four T-shaped landings. The open wells
// alongside the stems must still expose the roof slab from above.
fn yue_roof(s: &mut Scene, w: f32, d: f32, h: f32) {
    s.floor(0., 0., w - 0.53, d - 0.58, h + 0.24, 0xd4d4c8);
    for side in [-1., 1.] {
        let end = side * w * 0.5;
        let head = end - side * 11.35;
        let stem = end - side * 4.55;
        s.cube(stem, h + 1.06, 0., 8.63, 1.72, 4.66, LIGHT);
        s.cube(stem, h + 1.99, 0., 8.85, 0.19, 4.99, LIGHT);
        s.cube(head, h + 0.97, 0., 6.3, 1.62, d - 2.21, LIGHT);
        s.cube(head, h + 1.91, 0., 6.84, 0.31, d - 1.54, IVORY);
        for k in [-1., 1.] {
            let z = k * (d * 0.5 - 0.86);
            s.cube(stem, h + 1.12, z, 7.78, 1.86, 0.37, LIGHT);
            s.cube(
                end - side * 0.28,
                h + 1.07,
                k * 5.1,
                0.34,
                1.74,
                5.85,
                LIGHT,
            );
            s.cube(stem, h + 0.89, k * 2.34, 3.85, 0.96, 0.12, 0x637777);
            s.cube(
                head - side * 3.15,
                h + 1.26,
                k * 4.6,
                0.15,
                0.97,
                3.61,
                GLASS,
            );
            s.floor(head, k * 4.18, 4.61, 4.32, h + 2.075, 0x7c8b8b);
            for j in -3..=3 {
                s.cube(
                    head + j as f32 * 0.68,
                    h + 2.15,
                    k * 4.18,
                    0.22,
                    0.18,
                    4.46,
                    IVORY,
                );
            }
        }
        s.cube(side * w * 0.162, h + 0.54, 0., 0.28, 0.68, d - 0.36, SILL);
        for j in -1..=1 {
            s.cube(
                side * (w * 0.23 + j as f32 * 2.38),
                h + 0.55,
                -2.53,
                0.51,
                0.68,
                0.57,
                SILL,
            );
        }
    }
}

fn roof(s: &mut Scene, i: usize, w: f32, d: f32, h: f32, style: Style) {
    if matches!(i, 20 | 21) {
        yue_roof(s, w, d, h);
        return;
    }
    let x = w * 0.5 - 5.3;
    let (rw, rd, high) = match style {
        Style::West | Style::Hui => (3.7, 6.8, 2.35),
        Style::Red => (4.8, 4.9, 1.4),
        Style::Yue => (6.6, d - 2.9, 1.83),
        Style::Tower => (4.9, 8.2, 3.31),
        Style::Court => (5.7, 5., 1.58),
    };
    for k in [-1., 1.] {
        let stepped = k > 0. && matches!(i, 14..=17);
        let a = if k > 0. && matches!(i,1..=8|14..=19) {
            w * 0.5 - 2.83
        } else {
            k * x
        };
        let z = match (i, stepped) {
            (14, true) => d * 0.25 + HUI_RETURN * 0.6,
            (16, true) => d * 0.25,
            (_, true) => -d * 0.25,
            (18, _) if k > 0. => -d * 0.25,
            (1..=8 | 14..=19, _) => -2.2,
            _ => 0.,
        };
        let high = match i {
            18 if k > 0. => 2.56,
            1..=8 | 14..=19 => 1.77,
            _ => high,
        };
        s.cube(a, h + high * 0.5, z, rw, high, rd, SILL);
        s.cube(a, h + high, z, rw + 0.26, 0.19, rd + 0.34, LIGHT);
        s.cube(a, h + high + 0.12, z, rw - 0.5, 0.08, rd - 0.5, 0x86877c);
        for side in [-1., 1.] {
            s.cube(
                a,
                h + high * 0.58,
                z + side * rd * 0.5,
                rw * 0.46,
                0.72,
                0.09,
                0x535c61,
            );
        }
    }
    if matches!(i,1..=8|14..=19) {
        let len = if i == 14 { w - 21. } else { w - 0.48 };
        // Narrow plant/service strip distinct from the larger open slab.
        s.cube((len - w) * 0.5, h + 0.46, -d * 0.17, len, 0.51, 0.23, SILL);
        for j in 0..5 {
            s.cube(
                -w * 0.5 + 9.3 + j as f32 * 2.73,
                h + 0.56,
                -d * 0.31,
                0.71,
                0.7,
                0.71,
                SILL,
            );
        }
        if i >= 14 {
            s.floor(0., 2.68, w * 0.68, 7.47, h + 0.246, 0xc7bb9f);
            for j in 0..7 {
                let x = w * 0.28 - j as f32 * 2.61;
                s.cube(x, h + 0.48, d * 0.29, 2.41, 0.42, 2.96, 0xded9cf);
                s.cube(x, h + 0.79, d * 0.29 + 0.94, 2.23, 0.32, 0.43, IVORY);
            }
            if i == 14 {
                s.cube(
                    w * 0.5 - 10.1,
                    h + 0.43,
                    d * 0.5 + HUI_RETURN,
                    20.2,
                    0.76,
                    0.25,
                    LIGHT,
                );
                for j in 0..4 {
                    s.cube(
                        w * 0.5 - 5.37,
                        h + 1.41,
                        -1.46 - j as f32 * 1.22,
                        0.31,
                        2.61,
                        0.31,
                        SILL,
                    );
                }
            }
        }
    }
    if matches!(i,9..=11|27..=31|42) {
        let solar = if style == Style::Tower {
            w - 22.
        } else {
            w - 25.
        };
        for sign in [-1., 1.] {
            let z = sign * d * 0.19;
            s.cube(-1., h + 0.62, z, solar, 0.24, 3.37, 0x344e5d);
            for j in 0..=(solar / 2.15) as i32 {
                s.cube(
                    -1. - solar * 0.5 + j as f32 * 2.15,
                    h + 0.76,
                    z,
                    0.085,
                    0.08,
                    3.42,
                    0xa5b2af,
                );
            }
        }
    }
    if style == Style::Red {
        for side in [-1., 1.] {
            let z = side * (d * 0.5 - 0.1);
            s.cube(0., h + 1.67, z, w - 0.4, 0.17, 0.3, LIGHT);
            for j in -6..=6 {
                s.cube(
                    j as f32 * (w - 1.) / 12.,
                    h + 0.98,
                    z,
                    0.19,
                    1.39,
                    0.23,
                    LIGHT,
                );
            }
        }
    }
}
pub(super) fn main_wing(s: &mut Scene, i: usize) {
    let p = PLACES[i];
    Bar {
        id: i,
        center: p.center,
        width: p.width,
        depth: p.depth,
        angle: p.angle,
    }
    .draw(s);
}

pub(super) fn eastern_link(s: &mut Scene, i: usize) {
    let a = PLACES[i];
    let b = PLACES[i + 1];
    let front = a.center.y + a.depth * 0.5;
    let d = b.center.y - b.depth * 0.5 - front;
    let z = front + d * 0.5;
    let x = match i {
        27 => 321.7,
        28 => 320.6,
        30 => 315.8,
        _ => unreachable!(),
    };
    let h = buildings::levels(i) as f32 * 3.6;
    // Narrow spine with a transverse landing projecting into each courtyard.
    for (cx, w, len) in [(x, 9.1, d), (x - 8.7, 8.3, 12.2)] {
        s.wall(cx, z, w, len);
        s.cube(cx, h * 0.5, z, w, h, len, 0x95948c);
        s.cube(cx, h, z, w + 0.3, 0.48, len + 0.22, LIGHT);
        s.floor(cx, z, w - 0.15, len - 0.3, h + 0.26, 0x637f56);
        for row in 0..buildings::levels(i) {
            let y = row as f32 * 3.6;
            let side = if cx == x { 1. } else { -1. };
            let face = cx + side * w * 0.5;
            s.cube(face, y + 1.88, z, 0.18, 2.77, len - 1.8, GLASS);
            s.cube(face, y + 3.34, z, 0.46, 0.17, len - 0.64, SILL);
        }
        for k in -2..=2 {
            s.cube(
                cx + if cx == x { w * 0.5 } else { -w * 0.5 },
                h * 0.5,
                z + k as f32 * (len - 1.73) / 4.,
                0.54,
                h,
                0.23,
                LIGHT,
            );
        }
    }
}
