// DeRBLX wgpu 3D Scene + 2D UI Overlay Shaders (WGSL)

struct CameraUniform {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    light_dir: vec4<f32>,
    light_color: vec4<f32>,
    ambient_color: vec4<f32>,
    fog_params: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> u_camera: CameraUniform;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) material_params: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) material_params: vec4<f32>,
};

@vertex
fn vs_3d(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = u_camera.view_proj * vec4<f32>(in.position, 1.0);
    out.world_pos = in.position;
    out.world_normal = normalize(in.normal);
    out.color = in.color;
    out.material_params = in.material_params;
    return out;
}

@fragment
fn fs_3d(in: VertexOutput) -> @location(0) vec4<f32> {
    let n = normalize(in.world_normal);
    let l = normalize(u_camera.light_dir.xyz);
    let v = normalize(u_camera.camera_pos.xyz - in.world_pos);
    let h = normalize(l + v);

    let roughness = clamp(in.material_params.x, 0.04, 1.0);
    let metallic = clamp(in.material_params.y, 0.0, 1.0);
    let emissive = clamp(in.material_params.z, 0.0, 1.0);
    let reflectance = clamp(in.material_params.w, 0.0, 1.0);

    // Hemisphere ambient + diffuse sun lighting
    let hemi = 0.5 * (n.y + 1.0);
    let sky_tint = vec3<f32>(0.55, 0.72, 0.95);
    let ground_tint = vec3<f32>(0.25, 0.24, 0.22);
    let ambient = mix(ground_tint, sky_tint, hemi) * u_camera.ambient_color.rgb;

    let ndotl = max(dot(n, l), 0.0);
    let sun_strength = u_camera.light_color.w;
    let diffuse = ndotl * u_camera.light_color.rgb * (0.65 * sun_strength);

    // Blinn-Phong specular + metallic / reflectance boost
    let shininess = max(2.0 / (roughness * roughness) - 2.0, 2.0);
    let spec_pow = pow(max(dot(n, h), 0.0), min(shininess, 128.0));
    let spec_color = mix(vec3<f32>(0.04 + reflectance * 0.5), in.color.rgb, metallic);
    let specular = spec_color * spec_pow * ndotl * (1.2 - 0.8 * roughness);

    var lit_rgb = in.color.rgb * (ambient + diffuse) + specular;
    if (emissive > 0.0) {
        lit_rgb = mix(lit_rgb, in.color.rgb * 1.35, emissive);
    }

    // Distance fog
    let dist = length(u_camera.camera_pos.xyz - in.world_pos);
    let fog_end = max(u_camera.fog_params.w, 100.0);
    let fog_factor = clamp((dist - fog_end * 0.25) / (fog_end * 0.75), 0.0, 0.65);
    let final_rgb = mix(lit_rgb, u_camera.fog_params.rgb, fog_factor);

    return vec4<f32>(clamp(final_rgb, vec3<f32>(0.0), vec3<f32>(1.0)), in.color.a);
}

// -----------------------------------------------------------------------------
// Pass 2: 2D UI Overlay (Full-Screen Quad sampling UiRenderer RGBA8 Texture)
// -----------------------------------------------------------------------------

struct UiVertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@group(0) @binding(0)
var t_ui: texture_2d<f32>;
@group(0) @binding(1)
var s_ui: sampler;

@vertex
fn vs_ui(@builtin(vertex_index) vertex_idx: u32) -> UiVertexOutput {
    var pos = array<vec2<f32>, 6>(
        vec2<f32>(-1.0,  1.0),
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0, -1.0),
        vec2<f32>(-1.0,  1.0),
        vec2<f32>( 1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
    );
    var uvs = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(1.0, 0.0),
    );

    var out: UiVertexOutput;
    out.clip_position = vec4<f32>(pos[vertex_idx], 0.0, 1.0);
    out.uv = uvs[vertex_idx];
    return out;
}

@fragment
fn fs_ui(in: UiVertexOutput) -> @location(0) vec4<f32> {
    return textureSample(t_ui, s_ui, in.uv);
}
