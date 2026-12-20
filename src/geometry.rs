use super::*;
use light::Seed;

pub fn surface(n: u32) -> f32 {
    match n {
        0xfff4cb => 15.,
        0xb46f45 => 22.,
        0xe6d7be | 0xe9deca | 0xd5d7cc | 0xffeac2 | 0xf2debd => 1.,
        0x94c876 | 0x69b876 => 2.,
        0x8cb451 => 25.,
        0x788698 => 3.,
        0x44b7c4 => 4.,
        0x45748a | 0x83b9c2 | 0x36637a | 0x58849a | 0x244860 | 0x9bbdcd => 5.,
        0xebe9df | 0xc7c0b1 | 0xe1d9cc | 0xd29465 | 0xffdb9c | 0xb37956 | 0xbe6848 | 0xc77856
        | 0xce8063 | 0xcc8661 | 0xe3c19a | 0xd9c3aa | 0xcfb69b | 0xe3d1a8 | 0xf2d4b5 | 0xd7b997 => {
            7.
        }
        0x795443 | 0xe19052 | 0xbf6841 => 8.,
        0x4b652f => 13.,
        0xc6bfac | 0xb9b3aa | 0xaba69e | 0xb39580 => 14.,
        _ => 0.,
    }
}
impl Scene {
    pub fn quad(&mut self, v: [Vec3; 4], col: Color, kind: f32) {
        if self.parts.last().is_none_or(|m| m.vertices.len() >= 3200) {
            self.parts.push(Mesh {
                vertices: vec![],
                indices: vec![],
                texture: None,
            });
        }
        let m = self.parts.last_mut().unwrap();
        let i = m.vertices.len() as u16;
        let (s, t) = self.yaw.sin_cos();
        let rotate = |p: Vec3| vec3(p.x * t - p.z * s, p.y, p.x * s + p.z * t);
        let normal = rotate((v[1] - v[0]).cross(v[2] - v[0]).normalize_or_zero()).extend(kind);
        for (p, uv) in v.into_iter().zip([Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y]) {
            let mut vertex = Vertex::new2(self.origin + rotate(p), uv, col);
            vertex.normal = normal;
            m.vertices.push(vertex);
        }
        m.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    pub fn rod(&mut self, p: Vec3, q: Vec3, r: f32, top: f32, n: u32, sides: i32) {
        if r >= 0.053
            && (p.y - q.y).abs() > 0.65
            && p.xz().distance(q.xz()) < 0.5
            && p.y.min(q.y) < 2.
        {
            self.collider((p + q) * 0.5, vec3(r * 1.8, (p.y - q.y).abs(), r * 1.8));
        }
        let d = (q - p).normalize_or_zero();
        let a = d.any_orthonormal_vector();
        let b = d.cross(a);
        let f = |i: i32| {
            let u = i as f32 * TAU / sides as f32;
            a * u.sin() + b * u.cos()
        };
        for i in 0..sides {
            let u = f(i);
            let v = f(i + 1);
            let k = 0.77 + 0.23 * ((u + v) * 0.5).dot(vec3(-0.6, 0.65, 0.45));
            self.quad(
                [p + u * r, p + v * r, q + v * top, q + u * top],
                shade(n, k),
                surface(n),
            );
        }
    }
    // Layered crowns with alternating light and shade. Use fewer branch
    // segments off the central walk so the whole map fits WebAssembly.
    pub fn tree(&mut self, x: f32, z: f32, i: i32) {
        self.scaled_tree(x, z, i, 1.);
    }
    pub fn scaled_tree(&mut self, x: f32, z: f32, i: i32, scale: f32) {
        let mut rng = Seed(x.to_bits().rotate_left(11) ^ z.to_bits() ^ i as u32);
        let tall = i % 6 == 0;
        let h = (if tall { 11. } else { 7.8 } + rng.unit() * 4.) * scale;
        let w = (if tall { 2.6 } else { 3.45 } + rng.unit() * 0.93) * scale.sqrt();
        self.trees.push((pt(x, z), w));
        let o = vec3(x, 0., z);
        let trunk = o + vec3(rng.signed() * 0.34, h * 0.54, rng.signed() * 0.34);
        let detail = x.abs() < 90. && (-310. ..220.).contains(&z);
        self.wall(x, z, 0.46, 0.46);
        self.rod(o, trunk, 0.235, 0.08, 0x795443, if detail { 7 } else { 4 });
        if detail {
            self.rod(o, o + Vec3::Y * 1.22, 0.24, 0.208, 0xc3bfb1, 7);
        }
        let hue = [
            0x516438, 0x48562b, 0x84843d, 0xb19745, 0x435c37, 0x74843d, 0x546337, 0x4c5932,
        ][i as usize % 8];
        // Add inclined upper leaf clusters where the aerial views of the
        // plaza and lake would otherwise see the vertical sprays edge-on.
        let canopy = (-217. ..235.).contains(&x) && (-525. ..-65.).contains(&z);
        let count = if detail { 9 } else { 5 };
        for j in 0..count {
            let t = j as f32 / (count - 1) as f32;
            let a = dir(j as f32 * 2.4 + rng.signed() * 0.58 + i as f32);
            let end = o + xyz(
                a * w * (0.58 - t * 0.55),
                h * (0.56 + 0.36 * t) + rng.signed() * 0.54,
            );
            if detail || j < 3 {
                let root = o.lerp(trunk, 0.52 + t * 0.37);
                self.rod(
                    root,
                    end,
                    0.105 - 0.048 * t,
                    0.018,
                    0x795443,
                    if detail { 5 } else { 3 },
                );
                if detail {
                    let twig = root.lerp(end, 0.62);
                    self.rod(
                        twig,
                        twig + xyz(a.perp() * 1.1, 1.4),
                        0.057,
                        0.012,
                        0x795443,
                        3,
                    );
                }
            }
            if canopy || j % 2 == 0 {
                let u = xyz(a, 0.37) * w * 0.83;
                let v = xyz(a.perp(), 0.11) * w * 0.73;
                let center = end + Vec3::Y * h * 0.039;
                self.quad(
                    [
                        center - u - v,
                        center + u - v,
                        center + u + v,
                        center - u + v,
                    ],
                    shade(hue, 0.79 + 0.31 * t),
                    6.,
                );
            }
            for k in 0..if detail {
                4
            } else if canopy {
                3
            } else {
                2
            } {
                let mid = end + vec3(rng.signed(), rng.signed(), rng.signed()) * 0.49;
                let angle = i as f32 + j as f32 * 1.21 + k as f32 * 1.63;
                let u = xyz(dir(angle), rng.signed() * 0.31) * w * (0.56 + 0.27 * rng.unit());
                let v = if k == 3 {
                    xyz(a.perp(), 0.25) * 2.15
                } else {
                    vec3(rng.signed(), h * 0.22, rng.signed())
                };
                self.quad(
                    [mid - u - v, mid + u - v, mid + u + v, mid - u + v],
                    shade(hue, 0.67 + 0.43 * t + rng.unit() * 0.26),
                    6.,
                );
            }
        }
    }
}

// Group static quads by campus block so off-screen buildings need not be streamed
// back to WebGL every frame. Keep bounds for faces spanning multiple blocks.
impl Scene {
    pub fn cluster(&mut self) {
        let mut bins = std::collections::BTreeMap::new();
        for part in self.parts.drain(..) {
            for face in part.vertices.as_chunks::<4>().0 {
                let p = (face[0].position + face[2].position) * 0.5;
                let key = ((p.x / 32.).floor() as i32, (p.z / 32.).floor() as i32);
                let bucket: &mut Vec<Mesh> = bins.entry(key).or_default();
                if bucket.last().is_none_or(|m| m.vertices.len() >= 3200) {
                    bucket.push(Mesh {
                        vertices: Vec::new(),
                        indices: Vec::new(),
                        texture: None,
                    });
                }
                let m = bucket.last_mut().unwrap();
                let i = m.vertices.len() as u16;
                m.vertices.extend_from_slice(face);
                m.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
            }
        }
        self.parts = bins.into_values().flatten().collect();
        self.bounds = self
            .parts
            .iter()
            .map(|m| {
                let mut min = Vec3::splat(f32::MAX);
                let mut max = Vec3::splat(f32::MIN);
                for v in &m.vertices {
                    min = min.min(v.position);
                    max = max.max(v.position);
                }
                ((max + min) * 0.5, (max - min) * 0.5)
            })
            .collect();
    }
    pub fn visible(&self, cam: &Camera3D) {
        use macroquad::camera::Camera;
        let mat = cam.matrix().transpose();
        let planes = [
            mat.w_axis + mat.x_axis,
            mat.w_axis - mat.x_axis,
            mat.w_axis + mat.y_axis,
            mat.w_axis - mat.y_axis,
            mat.w_axis + mat.z_axis,
            mat.w_axis - mat.z_axis,
        ];
        for (m, (center, extent)) in self.parts.iter().zip(&self.bounds) {
            if planes.iter().all(|plane| {
                plane.dot(center.extend(1.)) + plane.truncate().abs().dot(*extent) >= 0.
            }) {
                draw_mesh(m);
            }
        }
    }
}
