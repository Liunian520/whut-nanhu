use super::*;
use macroquad::miniquad::{Comparison, PipelineParams, UniformDesc, UniformType};
use macroquad::texture::{RenderTargetParams, render_target_ex};

pub struct Light {
    material: Material,
    _shadow: RenderTarget,
    silhouettes: RenderTarget,
    projection: Material,
    reflection: RenderTarget,
    mirror: Material,
    _textures: [Texture2D; 2],
}
pub struct Seed(pub u32);
impl Seed {
    pub fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16777216.
    }
    pub fn signed(&mut self) -> f32 {
        self.unit() * 2. - 1.
    }
}
fn grain() -> Texture2D {
    let mut rng = Seed(518);
    let mut pixels = vec![255; 512 * 512 * 4];
    let grid: Vec<_> = (0..512 * 512).map(|_| rng.unit()).collect();
    for y in 0..512 {
        for x in 0..512 {
            let mut result = 0.;
            for (k, weight) in [
                (64, 0.4),
                (32, 0.25),
                (16, 0.17),
                (8, 0.1),
                (4, 0.05),
                (2, 0.03),
            ] {
                let sample = |a: usize, b: usize| grid[(b % 512) * 512 + a % 512];
                let ease = |n: usize| {
                    let f = (n % k) as f32 / k as f32;
                    f * f * (3. - 2. * f)
                };
                let a = x / k * k;
                let b = y / k * k;
                let row = |v| sample(a, v) * (1. - ease(x)) + sample(a + k, v) * ease(x);
                result += weight * (row(b) * (1. - ease(y)) + row(b + k) * ease(y));
            }
            let i = (y * 512 + x) * 4;
            pixels[i] = (rng.unit() * 255.) as u8;
            pixels[i + 1] = (result * 255.) as u8;
        }
    }
    Texture2D::from_rgba8(512, 512, &pixels)
}
// Rasterise a branching twig into an alpha cutout, shared by all tree crowns.
fn leaves() -> Texture2D {
    let mut rng = Seed(421);
    let mut pixels = vec![0; 512 * 512 * 4];
    for _ in 0..58 {
        let a = rng.unit() * TAU;
        let center = pt(256., 256.) + dir(a) * rng.unit().sqrt() * 186.;
        let light = rng.unit() * 0.42 + 0.28;
        for _ in 0..75 {
            let p = center + dir(rng.unit() * TAU) * rng.unit() * 61.;
            let b = dir(rng.signed() * PI);
            let l = 4. + rng.unit() * 8.;
            let v = ((light + rng.unit() * 0.34) * 255.) as u8;
            for y in -12..=12 {
                for x in -12..=12 {
                    let d = pt(x as f32, y as f32);
                    if (d.dot(b) / l).powi(2) + (d.perp_dot(b) / (l * 0.47)).powi(2) < 1. {
                        let u = p.x as i32 + x;
                        let w = p.y as i32 + y;
                        if (0..512).contains(&u) && (0..512).contains(&w) {
                            let i = (w * 512 + u) as usize * 4;
                            pixels[i] = v;
                            pixels[i + 3] = 255;
                        }
                    }
                }
            }
        }
    }
    // The unused green and blue channels store blossom coverage and
    // highlights. Plum branches share the normal leaf sampler and shadow pass.
    for _ in 0..42 {
        let a = rng.unit() * TAU;
        let center = Vec2::splat(256.) + dir(a) * rng.unit().sqrt() * 193.;
        for _ in 0..25 {
            let p = center + dir(rng.unit() * TAU) * rng.unit().sqrt() * 43.;
            let r = 4. + rng.unit() * 5.;
            let l = (135. + rng.unit() * 120.) as u8;
            let rot = rng.unit() * TAU;
            for y in -10..=10 {
                for x in -10..=10 {
                    let d = pt(x as f32, y as f32);
                    let v = d.length() / r;
                    if v > 1. || v > 0.84 + 0.16 * (d.y.atan2(d.x) * 5. + rot).cos() {
                        continue;
                    }
                    let u = p.x as i32 + x;
                    let w = p.y as i32 + y;
                    if (0..512).contains(&u) && (0..512).contains(&w) {
                        let i = (w * 512 + u) as usize * 4;
                        pixels[i + 1] = 255;
                        pixels[i + 2] = if v < 0.29 { 54 } else { l };
                    }
                }
            }
        }
    }
    Texture2D::from_rgba8(512, 512, &pixels)
}
impl Light {
    pub fn bake(scene: &Scene) -> Self {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: include_str!("campus.vert"),
                fragment: include_str!("campus.frag"),
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_write: true,
                    depth_test: Comparison::LessOrEqual,
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("View", UniformType::Float4),
                    UniformDesc::new("Player", UniformType::Float4),
                    UniformDesc::new("WakeA", UniformType::Float4),
                    UniformDesc::new("WakeB", UniformType::Float4),
                    UniformDesc::new("WakeC", UniformType::Float4),
                    UniformDesc::new("Flow", UniformType::Float4),
                    UniformDesc::new("Entry", UniformType::Float4),
                ],
                textures: vec![
                    "Grain".into(),
                    "Leaves".into(),
                    "Shadow".into(),
                    "Dynamic".into(),
                    "Reflection".into(),
                ],
            },
        )
        .unwrap();
        let textures = [grain(), leaves()];
        material.set_texture("Grain", textures[0].clone());
        material.set_texture("Leaves", textures[1].clone());
        let target = render_target_ex(
            2048,
            2048,
            RenderTargetParams {
                depth: true,
                sample_count: 1,
            },
        );
        set_camera(&Camera3D {
            render_target: Some(target.clone()),
            ..Default::default()
        });
        clear_background(BLACK);
        gl_use_material(&material);
        material.set_uniform("View", vec4(0., 0., 0., -1.));
        scene.draw();
        set_default_camera();
        gl_use_default_material();
        material.set_texture("Shadow", target.texture.clone());
        let silhouettes = render_target(1024, 1024);
        material.set_texture("Dynamic", silhouettes.texture.clone());
        let reflection = render_target_ex(
            640,
            360,
            RenderTargetParams {
                depth: true,
                sample_count: 1,
            },
        );
        let mirror = load_material(
            ShaderSource::Glsl {
                vertex: include_str!("campus.vert"),
                fragment: include_str!("reflection.frag"),
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_write: true,
                    depth_test: Comparison::LessOrEqual,
                    ..Default::default()
                },
                uniforms: vec![UniformDesc::new("View", UniformType::Float4)],
                textures: vec!["Leaves".into()],
            },
        )
        .unwrap();
        mirror.set_texture("Leaves", textures[1].clone());
        material.set_texture("Reflection", reflection.texture.clone());
        let projection=load_material(ShaderSource::Glsl{
            vertex:"#version 100\nprecision highp float; attribute vec3 position;uniform vec3 Origin;void main(){gl_Position=vec4((position.xz+position.y*vec2(1.08,-0.64)-Origin.xy)/Origin.z,0.,1.);}",
            fragment:"#version 100\nprecision mediump float;void main(){gl_FragColor=vec4(1.);}"
        },MaterialParams{uniforms:vec![UniformDesc::new("Origin",UniformType::Float3)],..Default::default()}).unwrap();
        Self {
            material,
            silhouettes,
            reflection,
            mirror,
            projection,
            _shadow: target,
            _textures: textures,
        }
    }
    pub fn render(&self, cam: &Camera3D, g: &Game, scene: &Scene) {
        let moving = actors(g, cam);
        let origin = cam.target.xz();
        // Bird's-eye mode has no actors. Omit the empty off-screen pass and
        // tell the scene shader not to sample the previous ground-level frame.
        let dynamic_shadows = !g.bird;
        if dynamic_shadows {
            set_camera(&Camera2D {
                render_target: Some(self.silhouettes.clone()),
                ..Default::default()
            });
            clear_background(BLACK);
            gl_use_material(&self.projection);
            self.projection.set_uniform(
                "Origin",
                origin.extend(if g.wildlife.watching { 3. } else { 26. }),
            );
            moving.draw();
        }
        // Only submit a second view near the water. The mirrored camera
        // keeps world up, so the pond shader inverts screen Y when sampling.
        let wakes = if g.bird {
            None
        } else {
            g.wildlife.water_view(origin, g.time)
        };
        if wakes.is_some() {
            let flip = |v: Vec3| vec3(v.x, 0.048 - v.y, v.z);
            let reflected = Camera3D {
                position: flip(cam.position),
                target: flip(cam.target),
                up: Vec3::Y,
                fovy: cam.fovy,
                aspect: Some(screen_width() / screen_height()),
                z_near: cam.z_near,
                z_far: 150.,
                render_target: Some(self.reflection.clone()),
                ..Default::default()
            };
            set_camera(&reflected);
            clear_background(c(0xb3c2ce));
            gl_use_material(&self.mirror);
            self.mirror
                .set_uniform("View", reflected.position.extend(g.time));
            scene.visible(&reflected);
            moving.draw();
        }
        set_camera(cam);
        gl_use_material(&self.material);
        for (name, pos) in ["WakeA", "WakeB", "WakeC"]
            .into_iter()
            .zip(wakes.unwrap_or_default())
        {
            self.material.set_uniform(name, pos);
        }
        self.material.set_uniform(
            "Flow",
            vec4(
                g.velocity.x,
                g.velocity.y,
                g.motion.water,
                if g.driving {
                    1.05
                } else if g.bike {
                    0.39
                } else {
                    0.23
                },
            ),
        );
        self.material.set_uniform("Entry", g.motion.fx.ring());
        self.material
            .set_uniform("View", cam.position.extend(g.time));
        self.material.set_uniform(
            "Player",
            vec4(
                origin.x,
                origin.y,
                if dynamic_shadows { 1. } else { 0. },
                if g.wildlife.watching || g.bird {
                    -1.
                } else if g.driving {
                    1.18
                } else {
                    0.29
                },
            ),
        );
        let mut dome = Scene {
            origin: cam.position,
            ..Default::default()
        };
        dome.cube(0., 0., 0., 3200., 3200., 3200., 0x123456);
        for v in &mut dome.parts[0].vertices {
            v.normal.w = 9.;
        }
        dome.draw();
        scene.visible(cam);
        moving.draw();
        gl_use_default_material();
    }
}
