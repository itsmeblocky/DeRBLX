use crate::camera::{transform_vec4, CameraController, CameraUniform};
use crate::mesh::{SceneMeshBatch, Vertex3D};
use derblx_runtime::{Color3, DataModel, SoftwareFramebuffer, Vector2, Vector3};

pub struct Software3dRenderer;

impl Software3dRenderer {
    /// Renders both the 3D `Workspace` scene (with Z-buffering, sky gradient, and Blinn-Phong lighting)
    /// and the 2D `UiRenderer` HUD (`ScreenGui` / `BillboardGui` / `SurfaceGui`) into an RGBA8
    /// `SoftwareFramebuffer`.
    pub fn render_place(game: &mut DataModel, width: u32, height: u32) -> SoftwareFramebuffer {
        let width = width.max(1);
        let height = height.max(1);
        let mut cam = CameraController::from_datamodel(game);
        cam.step(0.0, game, Vector2::new(width as f32, height as f32));

        let aspect = (width as f32) / (height as f32);
        let uniform = cam.build_uniform(game, aspect);
        let batch = SceneMeshBatch::build_from_datamodel(game);

        let mut fb = SoftwareFramebuffer::new(width, height);
        let mut depth_buf = vec![1.0f32; (width as usize) * (height as usize)];

        // 1. Fill sky background gradient
        let clock = game.lighting.clock_time as f32;
        let daylight = (((clock - 6.0) / 12.0) * std::f32::consts::PI)
            .sin()
            .clamp(0.08, 1.0);
        for y in 0..height {
            let t = (y as f32) / (height as f32);
            let sky_r = (0.28 + 0.22 * t) * daylight;
            let sky_g = (0.52 + 0.24 * t) * daylight;
            let sky_b = (0.86 + 0.10 * t) * daylight;
            let row_rgba = [
                (sky_r.clamp(0.0, 1.0) * 255.0) as u8,
                (sky_g.clamp(0.0, 1.0) * 255.0) as u8,
                (sky_b.clamp(0.0, 1.0) * 255.0) as u8,
                255,
            ];
            let row_start = (y as usize) * (width as usize);
            for x in 0..width as usize {
                fb.pixels[row_start + x] = row_rgba;
            }
        }

        // 2. Rasterize opaque 3D triangles with Z-buffer write
        rasterize_indexed_mesh(
            &batch.opaque_vertices,
            &batch.opaque_indices,
            &uniform,
            width,
            height,
            true,
            &mut fb,
            &mut depth_buf,
        );

        // 3. Rasterize transparent 3D triangles with Z-test only
        rasterize_indexed_mesh(
            &batch.transparent_vertices,
            &batch.transparent_indices,
            &uniform,
            width,
            height,
            false,
            &mut fb,
            &mut depth_buf,
        );

        // 4. Execute 2D UI draw commands on top of the 3D scene framebuffer
        game.step_ui();
        let commands = game.ui_renderer.draw_commands.clone();
        fb.execute_draw_commands(&commands);

        fb
    }
}

#[allow(clippy::too_many_arguments)]
fn rasterize_indexed_mesh(
    vertices: &[Vertex3D],
    indices: &[u32],
    uniform: &CameraUniform,
    width: u32,
    height: u32,
    write_depth: bool,
    fb: &mut SoftwareFramebuffer,
    depth_buf: &mut [f32],
) {
    let w_f = width as f32;
    let h_f = height as f32;
    let light_dir = Vector3::new(
        uniform.light_dir[0],
        uniform.light_dir[1],
        uniform.light_dir[2],
    )
    .unit();
    let cam_pos = Vector3::new(
        uniform.camera_pos[0],
        uniform.camera_pos[1],
        uniform.camera_pos[2],
    );

    for tri in indices.chunks_exact(3) {
        let v0 = &vertices[tri[0] as usize];
        let v1 = &vertices[tri[1] as usize];
        let v2 = &vertices[tri[2] as usize];

        let Some((s0, z0)) = project_vertex(v0, &uniform.view_proj, w_f, h_f) else {
            continue;
        };
        let Some((s1, z1)) = project_vertex(v1, &uniform.view_proj, w_f, h_f) else {
            continue;
        };
        let Some((s2, z2)) = project_vertex(v2, &uniform.view_proj, w_f, h_f) else {
            continue;
        };

        let area = edge_fn(s0, s1, s2);
        if area.abs() < 1e-4 {
            continue;
        }
        let inv_area = 1.0 / area;

        let min_x = s0.x.min(s1.x).min(s2.x).floor().max(0.0) as u32;
        let min_y = s0.y.min(s1.y).min(s2.y).floor().max(0.0) as u32;
        let max_x = s0.x.max(s1.x).max(s2.x).ceil().min(w_f - 1.0) as u32;
        let max_y = s0.y.max(s1.y).max(s2.y).ceil().min(h_f - 1.0) as u32;

        // Per-triangle shading (flat/smooth normal average)
        let n = Vector3::new(
            (v0.normal[0] + v1.normal[0] + v2.normal[0]) / 3.0,
            (v0.normal[1] + v1.normal[1] + v2.normal[1]) / 3.0,
            (v0.normal[2] + v1.normal[2] + v2.normal[2]) / 3.0,
        )
        .unit();
        let world_center = Vector3::new(
            (v0.position[0] + v1.position[0] + v2.position[0]) / 3.0,
            (v0.position[1] + v1.position[1] + v2.position[1]) / 3.0,
            (v0.position[2] + v1.position[2] + v2.position[2]) / 3.0,
        );
        let view_dir = (cam_pos - world_center).unit();
        let half_vec = (light_dir + view_dir).unit();

        let ndotl = n.dot(light_dir).max(0.0);
        let hemi = 0.5 * (n.y + 1.0);
        let ambient = 0.32 + 0.22 * hemi;
        let diffuse = ndotl * 0.62;
        let roughness = v0.material_params[0].clamp(0.05, 1.0);
        let emissive = v0.material_params[2].clamp(0.0, 1.0);
        let spec = n
            .dot(half_vec)
            .max(0.0)
            .powf((2.0 / (roughness * roughness)).min(64.0))
            * (1.0 - roughness)
            * 0.35;

        let base_c = Color3::new(v0.color[0], v0.color[1], v0.color[2]);
        let mut shaded = Color3::new(
            (base_c.r * (ambient + diffuse) + spec).clamp(0.0, 1.0),
            (base_c.g * (ambient + diffuse) + spec).clamp(0.0, 1.0),
            (base_c.b * (ambient + diffuse) + spec).clamp(0.0, 1.0),
        );
        if emissive > 0.0 {
            shaded = shaded.lerp(base_c, emissive);
        }
        let alpha = v0.color[3];

        for py in min_y..=max_y {
            for px in min_x..=max_x {
                let p = Vector2::new(px as f32 + 0.5, py as f32 + 0.5);
                let w0 = edge_fn(s1, s2, p) * inv_area;
                let w1 = edge_fn(s2, s0, p) * inv_area;
                let w2 = edge_fn(s0, s1, p) * inv_area;

                if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                    let z = w0 * z0 + w1 * z1 + w2 * z2;
                    if z >= 0.0 && z <= 1.0 {
                        let idx = (py as usize) * (width as usize) + (px as usize);
                        if z <= depth_buf[idx] {
                            if write_depth {
                                depth_buf[idx] = z;
                            }
                            fb.blend_pixel(px, py, shaded, alpha);
                        }
                    }
                }
            }
        }
    }
}

fn project_vertex(
    v: &Vertex3D,
    view_proj: &[[f32; 4]; 4],
    width: f32,
    height: f32,
) -> Option<(Vector2, f32)> {
    let clip = transform_vec4(*view_proj, [v.position[0], v.position[1], v.position[2], 1.0]);
    if clip[3] <= 0.05 {
        return None;
    }
    let inv_w = 1.0 / clip[3];
    let ndc_x = clip[0] * inv_w;
    let ndc_y = clip[1] * inv_w;
    let ndc_z = clip[2] * inv_w;
    if ndc_z < 0.0 || ndc_z > 1.0 {
        return None;
    }
    let sx = (ndc_x * 0.5 + 0.5) * width;
    let sy = (0.5 - ndc_y * 0.5) * height;
    Some((Vector2::new(sx, sy), ndc_z))
}

fn edge_fn(a: Vector2, b: Vector2, c: Vector2) -> f32 {
    (c.x - a.x) * (b.y - a.y) - (c.y - a.y) * (b.x - a.x)
}
