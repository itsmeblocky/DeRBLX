use bytemuck::{Pod, Zeroable};
use derblx_runtime::{CFrame, DataModel, Material, PartType, SimulatedPart, Vector3};

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
pub struct Vertex3D {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 4],
    /// `[roughness, metallic, emissive, reflectance]`
    pub material_params: [f32; 4],
}

#[derive(Debug, Clone, Default)]
pub struct SceneMeshBatch {
    pub opaque_vertices: Vec<Vertex3D>,
    pub opaque_indices: Vec<u32>,
    pub transparent_vertices: Vec<Vertex3D>,
    pub transparent_indices: Vec<u32>,
}

impl SceneMeshBatch {
    pub fn build_from_datamodel(game: &DataModel) -> Self {
        let mut batch = Self::default();

        // Sort parts stably by InstanceId for deterministic rendering
        let mut parts: Vec<&SimulatedPart> = game.workspace.parts.values().collect();
        parts.sort_by_key(|p| p.instance_id);

        for part in parts {
            let alpha = (1.0 - part.transparency).clamp(0.0, 1.0);
            if alpha <= 0.001 {
                continue;
            }
            if alpha >= 0.999 {
                append_part_geometry(
                    part,
                    alpha,
                    &mut batch.opaque_vertices,
                    &mut batch.opaque_indices,
                );
            } else {
                append_part_geometry(
                    part,
                    alpha,
                    &mut batch.transparent_vertices,
                    &mut batch.transparent_indices,
                );
            }
        }

        batch
    }

    pub fn total_triangles(&self) -> usize {
        (self.opaque_indices.len() + self.transparent_indices.len()) / 3
    }
}

pub fn material_pbr_params(mat: Material, reflectance: f32) -> [f32; 4] {
    let (roughness, metallic, emissive) = match mat {
        Material::Neon => (0.15, 0.0, 1.0),
        Material::ForceField => (0.10, 0.1, 0.5),
        Material::Glass | Material::Ice | Material::Glacier => (0.08, 0.05, 0.0),
        Material::SmoothPlastic => (0.22, 0.02, 0.0),
        Material::Plastic => (0.45, 0.02, 0.0),
        Material::Metal | Material::Foil => (0.25, 0.90, 0.0),
        Material::DiamondPlate => (0.35, 0.85, 0.0),
        Material::CorrodedMetal => (0.75, 0.45, 0.0),
        Material::Marble | Material::Granite => (0.30, 0.05, 0.0),
        Material::Wood | Material::WoodPlanks => (0.68, 0.0, 0.0),
        Material::Concrete
        | Material::Slate
        | Material::Brick
        | Material::Cobblestone
        | Material::Pavement
        | Material::Asphalt
        | Material::Basalt
        | Material::Limestone => (0.82, 0.0, 0.0),
        Material::CrackedLava => (0.75, 0.0, 0.35),
        Material::Grass
        | Material::LeafyGrass
        | Material::Sand
        | Material::Snow
        | Material::Mud
        | Material::Ground
        | Material::Fabric => (0.88, 0.0, 0.0),
        _ => (0.50, 0.04, 0.0),
    };
    [
        roughness,
        metallic,
        emissive,
        reflectance.clamp(0.0, 1.0),
    ]
}

fn append_part_geometry(
    part: &SimulatedPart,
    alpha: f32,
    out_verts: &mut Vec<Vertex3D>,
    out_indices: &mut Vec<u32>,
) {
    let cf = CFrame {
        position: part.position,
        rotation: part.cframe.rotation,
    };
    let color = [part.color.r, part.color.g, part.color.b, alpha];
    let mat_params = material_pbr_params(part.material, part.reflectance);

    match part.shape {
        PartType::Block => {
            append_block(&cf, part.size, color, mat_params, out_verts, out_indices);
        }
        PartType::Ball => {
            let r = 0.5 * part.size.x.min(part.size.y).min(part.size.z).max(0.05);
            append_sphere(&cf, r, 14, 10, color, mat_params, out_verts, out_indices);
        }
        PartType::Cylinder => {
            append_cylinder(&cf, part.size, 16, color, mat_params, out_verts, out_indices);
        }
        PartType::Wedge => {
            append_wedge(&cf, part.size, color, mat_params, out_verts, out_indices);
        }
        PartType::CornerWedge => {
            append_corner_wedge(&cf, part.size, color, mat_params, out_verts, out_indices);
        }
    }
}

fn emit_quad(
    cf: &CFrame,
    p0: Vector3,
    p1: Vector3,
    p2: Vector3,
    p3: Vector3,
    local_normal: Vector3,
    color: [f32; 4],
    material_params: [f32; 4],
    out_verts: &mut Vec<Vertex3D>,
    out_indices: &mut Vec<u32>,
) {
    let base = out_verts.len() as u32;
    let wn = cf.vector_to_world_space(local_normal).unit();
    let n = [wn.x, wn.y, wn.z];

    for lp in [p0, p1, p2, p3] {
        let wp = cf.point_to_world_space(lp);
        out_verts.push(Vertex3D {
            position: [wp.x, wp.y, wp.z],
            normal: n,
            color,
            material_params,
        });
    }
    out_indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

fn emit_tri(
    cf: &CFrame,
    p0: Vector3,
    p1: Vector3,
    p2: Vector3,
    local_normal: Vector3,
    color: [f32; 4],
    material_params: [f32; 4],
    out_verts: &mut Vec<Vertex3D>,
    out_indices: &mut Vec<u32>,
) {
    let base = out_verts.len() as u32;
    let wn = cf.vector_to_world_space(local_normal).unit();
    let n = [wn.x, wn.y, wn.z];

    for lp in [p0, p1, p2] {
        let wp = cf.point_to_world_space(lp);
        out_verts.push(Vertex3D {
            position: [wp.x, wp.y, wp.z],
            normal: n,
            color,
            material_params,
        });
    }
    out_indices.extend_from_slice(&[base, base + 1, base + 2]);
}

fn append_block(
    cf: &CFrame,
    size: Vector3,
    color: [f32; 4],
    mat: [f32; 4],
    out_verts: &mut Vec<Vertex3D>,
    out_indices: &mut Vec<u32>,
) {
    let hx = size.x * 0.5;
    let hy = size.y * 0.5;
    let hz = size.z * 0.5;

    // +Y Top
    emit_quad(
        cf,
        Vector3::new(-hx, hy, -hz),
        Vector3::new(-hx, hy, hz),
        Vector3::new(hx, hy, hz),
        Vector3::new(hx, hy, -hz),
        Vector3::new(0.0, 1.0, 0.0),
        color,
        mat,
        out_verts,
        out_indices,
    );
    // -Y Bottom
    emit_quad(
        cf,
        Vector3::new(-hx, -hy, hz),
        Vector3::new(-hx, -hy, -hz),
        Vector3::new(hx, -hy, -hz),
        Vector3::new(hx, -hy, hz),
        Vector3::new(0.0, -1.0, 0.0),
        color,
        mat,
        out_verts,
        out_indices,
    );
    // +Z Back
    emit_quad(
        cf,
        Vector3::new(-hx, -hy, hz),
        Vector3::new(hx, -hy, hz),
        Vector3::new(hx, hy, hz),
        Vector3::new(-hx, hy, hz),
        Vector3::new(0.0, 0.0, 1.0),
        color,
        mat,
        out_verts,
        out_indices,
    );
    // -Z Front
    emit_quad(
        cf,
        Vector3::new(hx, -hy, -hz),
        Vector3::new(-hx, -hy, -hz),
        Vector3::new(-hx, hy, -hz),
        Vector3::new(hx, hy, -hz),
        Vector3::new(0.0, 0.0, -1.0),
        color,
        mat,
        out_verts,
        out_indices,
    );
    // +X Right
    emit_quad(
        cf,
        Vector3::new(hx, -hy, hz),
        Vector3::new(hx, -hy, -hz),
        Vector3::new(hx, hy, -hz),
        Vector3::new(hx, hy, hz),
        Vector3::new(1.0, 0.0, 0.0),
        color,
        mat,
        out_verts,
        out_indices,
    );
    // -X Left
    emit_quad(
        cf,
        Vector3::new(-hx, -hy, -hz),
        Vector3::new(-hx, -hy, hz),
        Vector3::new(-hx, hy, hz),
        Vector3::new(-hx, hy, -hz),
        Vector3::new(-1.0, 0.0, 0.0),
        color,
        mat,
        out_verts,
        out_indices,
    );
}

#[allow(clippy::too_many_arguments)]
fn append_sphere(
    cf: &CFrame,
    radius: f32,
    sectors: u32,
    stacks: u32,
    color: [f32; 4],
    mat: [f32; 4],
    out_verts: &mut Vec<Vertex3D>,
    out_indices: &mut Vec<u32>,
) {
    let base = out_verts.len() as u32;
    for i in 0..=stacks {
        let v = (i as f32) / (stacks as f32);
        let phi = std::f32::consts::PI * (v - 0.5);
        let cos_phi = phi.cos();
        let sin_phi = phi.sin();

        for j in 0..=sectors {
            let u = (j as f32) / (sectors as f32);
            let theta = 2.0 * std::f32::consts::PI * u;
            let nx = cos_phi * theta.cos();
            let ny = sin_phi;
            let nz = cos_phi * theta.sin();

            let local_pos = Vector3::new(nx * radius, ny * radius, nz * radius);
            let world_pos = cf.point_to_world_space(local_pos);
            let world_norm = cf.vector_to_world_space(Vector3::new(nx, ny, nz)).unit();

            out_verts.push(Vertex3D {
                position: [world_pos.x, world_pos.y, world_pos.z],
                normal: [world_norm.x, world_norm.y, world_norm.z],
                color,
                material_params: mat,
            });
        }
    }

    let ring = sectors + 1;
    for i in 0..stacks {
        for j in 0..sectors {
            let k1 = base + i * ring + j;
            let k2 = k1 + ring;
            out_indices.extend_from_slice(&[k1, k2, k1 + 1, k1 + 1, k2, k2 + 1]);
        }
    }
}

fn append_cylinder(
    cf: &CFrame,
    size: Vector3,
    segments: u32,
    color: [f32; 4],
    mat: [f32; 4],
    out_verts: &mut Vec<Vertex3D>,
    out_indices: &mut Vec<u32>,
) {
    // Roblox Cylinders have their axis along local X, radius = 0.5 * min(size.y, size.z)
    let hx = size.x * 0.5;
    let r = 0.5 * size.y.min(size.z).max(0.05);

    for i in 0..segments {
        let a0 = 2.0 * std::f32::consts::PI * (i as f32) / (segments as f32);
        let a1 = 2.0 * std::f32::consts::PI * ((i + 1) as f32) / (segments as f32);
        let (y0, z0) = (a0.cos() * r, a0.sin() * r);
        let (y1, z1) = (a1.cos() * r, a1.sin() * r);
        let mid = (a0 + a1) * 0.5;
        let n_mid = Vector3::new(0.0, mid.cos(), mid.sin()).unit();

        emit_quad(
            cf,
            Vector3::new(-hx, y0, z0),
            Vector3::new(hx, y0, z0),
            Vector3::new(hx, y1, z1),
            Vector3::new(-hx, y1, z1),
            n_mid,
            color,
            mat,
            out_verts,
            out_indices,
        );

        // +X cap triangle
        emit_tri(
            cf,
            Vector3::new(hx, 0.0, 0.0),
            Vector3::new(hx, y1, z1),
            Vector3::new(hx, y0, z0),
            Vector3::new(1.0, 0.0, 0.0),
            color,
            mat,
            out_verts,
            out_indices,
        );
        // -X cap triangle
        emit_tri(
            cf,
            Vector3::new(-hx, 0.0, 0.0),
            Vector3::new(-hx, y0, z0),
            Vector3::new(-hx, y1, z1),
            Vector3::new(-1.0, 0.0, 0.0),
            color,
            mat,
            out_verts,
            out_indices,
        );
    }
}

fn append_wedge(
    cf: &CFrame,
    size: Vector3,
    color: [f32; 4],
    mat: [f32; 4],
    out_verts: &mut Vec<Vertex3D>,
    out_indices: &mut Vec<u32>,
) {
    let hx = size.x * 0.5;
    let hy = size.y * 0.5;
    let hz = size.z * 0.5;

    // Sloped top face from (-hy, -hz) up to (+hy, +hz)
    let slope_normal = Vector3::new(0.0, size.z, -size.y).unit();
    emit_quad(
        cf,
        Vector3::new(-hx, -hy, -hz),
        Vector3::new(-hx, hy, hz),
        Vector3::new(hx, hy, hz),
        Vector3::new(hx, -hy, -hz),
        slope_normal,
        color,
        mat,
        out_verts,
        out_indices,
    );
    // Bottom face (-Y)
    emit_quad(
        cf,
        Vector3::new(-hx, -hy, hz),
        Vector3::new(-hx, -hy, -hz),
        Vector3::new(hx, -hy, -hz),
        Vector3::new(hx, -hy, hz),
        Vector3::new(0.0, -1.0, 0.0),
        color,
        mat,
        out_verts,
        out_indices,
    );
    // Back face (+Z)
    emit_quad(
        cf,
        Vector3::new(-hx, -hy, hz),
        Vector3::new(hx, -hy, hz),
        Vector3::new(hx, hy, hz),
        Vector3::new(-hx, hy, hz),
        Vector3::new(0.0, 0.0, 1.0),
        color,
        mat,
        out_verts,
        out_indices,
    );
    // Right triangle (+X)
    emit_tri(
        cf,
        Vector3::new(hx, -hy, hz),
        Vector3::new(hx, -hy, -hz),
        Vector3::new(hx, hy, hz),
        Vector3::new(1.0, 0.0, 0.0),
        color,
        mat,
        out_verts,
        out_indices,
    );
    // Left triangle (-X)
    emit_tri(
        cf,
        Vector3::new(-hx, -hy, -hz),
        Vector3::new(-hx, -hy, hz),
        Vector3::new(-hx, hy, hz),
        Vector3::new(-1.0, 0.0, 0.0),
        color,
        mat,
        out_verts,
        out_indices,
    );
}

fn append_corner_wedge(
    cf: &CFrame,
    size: Vector3,
    color: [f32; 4],
    mat: [f32; 4],
    out_verts: &mut Vec<Vertex3D>,
    out_indices: &mut Vec<u32>,
) {
    let hx = size.x * 0.5;
    let hy = size.y * 0.5;
    let hz = size.z * 0.5;
    let apex = Vector3::new(hx, hy, -hz);

    // Bottom (-Y)
    emit_quad(
        cf,
        Vector3::new(-hx, -hy, hz),
        Vector3::new(-hx, -hy, -hz),
        Vector3::new(hx, -hy, -hz),
        Vector3::new(hx, -hy, hz),
        Vector3::new(0.0, -1.0, 0.0),
        color,
        mat,
        out_verts,
        out_indices,
    );
    // Right vertical triangle (+X)
    emit_tri(
        cf,
        Vector3::new(hx, -hy, hz),
        Vector3::new(hx, -hy, -hz),
        apex,
        Vector3::new(1.0, 0.0, 0.0),
        color,
        mat,
        out_verts,
        out_indices,
    );
    // Front vertical triangle (-Z)
    emit_tri(
        cf,
        Vector3::new(hx, -hy, -hz),
        Vector3::new(-hx, -hy, -hz),
        apex,
        Vector3::new(0.0, 0.0, -1.0),
        color,
        mat,
        out_verts,
        out_indices,
    );
    // Sloped face 1 (-X slope)
    emit_tri(
        cf,
        Vector3::new(-hx, -hy, -hz),
        Vector3::new(-hx, -hy, hz),
        apex,
        Vector3::new(-size.y, size.x, 0.0).unit(),
        color,
        mat,
        out_verts,
        out_indices,
    );
    // Sloped face 2 (+Z slope)
    emit_tri(
        cf,
        Vector3::new(-hx, -hy, hz),
        Vector3::new(hx, -hy, hz),
        apex,
        Vector3::new(0.0, size.z, size.y).unit(),
        color,
        mat,
        out_verts,
        out_indices,
    );
}
