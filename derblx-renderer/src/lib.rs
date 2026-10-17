pub mod camera;
pub mod gpu_pipeline;
pub mod mesh;
pub mod software_3d;
pub mod window;

pub use camera::{CameraController, CameraUniform};
pub use gpu_pipeline::WgpuPlaceRenderer;
pub use mesh::{material_pbr_params, SceneMeshBatch, Vertex3D};
pub use software_3d::Software3dRenderer;
pub use window::{run_place_window, WindowConfig};

#[cfg(test)]
mod tests {
    use super::*;
    use derblx_parser::RbxlxParser;
    use derblx_runtime::DataModel;

    #[test]
    fn test_mesh_generation_and_software_3d_compositor_from_rbxlx() {
        let sample_place = r#"
        <roblox version="4">
            <Item class="Workspace" referent="RBX0">
                <Properties>
                    <Ref name="CurrentCamera">RBX_CAM</Ref>
                    <float name="Gravity">196.2</float>
                </Properties>
                <Item class="Camera" referent="RBX_CAM">
                    <Properties>
                        <CoordinateFrame name="CFrame">
                            <X>0</X><Y>14</Y><Z>28</Z>
                            <R00>1</R00><R01>0</R01><R02>0</R02>
                            <R10>0</R10><R11>0.95</R11><R12>0.31</R12>
                            <R20>0</R20><R21>-0.31</R21><R22>0.95</R22>
                        </CoordinateFrame>
                        <float name="FieldOfView">70</float>
                    </Properties>
                </Item>
                <Item class="Part" referent="RBX_BASE">
                    <Properties>
                        <string name="Name">Baseplate</string>
                        <bool name="Anchored">true</bool>
                        <Vector3 name="Size"><X>64</X><Y>2</Y><Z>64</Z></Vector3>
                        <CoordinateFrame name="CFrame">
                            <X>0</X><Y>0</Y><Z>0</Z>
                            <R00>1</R00><R01>0</R01><R02>0</R02>
                            <R10>0</R10><R11>1</R11><R12>0</R12>
                            <R20>0</R20><R21>0</R21><R22>1</R22>
                        </CoordinateFrame>
                        <Color3uint8 name="Color3uint8">4284702562</Color3uint8>
                        <token name="Material">256</token>
                    </Properties>
                </Item>
                <Item class="Part" referent="RBX_SPHERE">
                    <Properties>
                        <string name="Name">NeonOrb</string>
                        <bool name="Anchored">true</bool>
                        <token name="shape">0</token>
                        <token name="Material">288</token>
                        <Vector3 name="Size"><X>6</X><Y>6</Y><Z>6</Z></Vector3>
                        <CoordinateFrame name="CFrame">
                            <X>0</X><Y>5</Y><Z>0</Z>
                            <R00>1</R00><R01>0</R01><R02>0</R02>
                            <R10>0</R10><R11>1</R11><R12>0</R12>
                            <R20>0</R20><R21>0</R21><R22>1</R22>
                        </CoordinateFrame>
                    </Properties>
                </Item>
            </Item>
            <Item class="StarterGui" referent="RBX_SGUI">
                <Item class="ScreenGui" referent="RBX_HUD">
                    <Properties>
                        <bool name="IgnoreGuiInset">true</bool>
                    </Properties>
                    <Item class="TextLabel" referent="RBX_TITLE">
                        <Properties>
                            <UDim2 name="Size"><XS>0</XS><XO>220</XO><YS>0</YS><YO>40</YO></UDim2>
                            <UDim2 name="Position"><XS>0</XS><XO>20</XO><YS>0</YS><YO>20</YO></UDim2>
                            <string name="Text">READY</string>
                        </Properties>
                    </Item>
                </Item>
            </Item>
        </roblox>
        "#;

        let doc = RbxlxParser::parse_str(sample_place).unwrap();
        let mut game = DataModel::new();
        game.load_rbxlx(&doc);

        let batch = SceneMeshBatch::build_from_datamodel(&game);
        assert!(batch.total_triangles() > 20);

        let fb = Software3dRenderer::render_place(&mut game, 320, 180);
        assert_eq!(fb.non_transparent_pixel_count(), 320 * 180);
    }
}
