pub mod asset_downloader;
pub mod datamodel;
pub mod instance;
pub mod luau;
pub mod physics_report;
pub mod place_launcher;
pub mod player_controller;
pub mod services;
pub mod signal;
pub mod types;
pub mod ui_renderer;

pub use asset_downloader::{
    detect_roblox_asset_type, extract_asset_id, extract_nested_asset_references,
    get_file_extension, AssetCategory, AssetDownloader, AssetHistoryEntry, AssetRateLimiter,
    DetectedAssetInfo, DownloadedAsset, NestedAssetReference, RobloxAuthConfig, MAX_HISTORY_ITEMS,
};
pub use datamodel::DataModel;
pub use instance::{Instance, InstanceTree};
pub use luau::{LuaValue, LuauRuntime};
pub use physics_report::{PhysicsParitySummary, StudioPhysicsReport};
pub use place_launcher::{
    default_place_path, discover_place_files, handle_window_or_ui_click, load_and_play_place,
    open_native_file_dialog, DiscoveredPlace, LauncherAction, LoadedPlaceSummary, PlaceLauncher,
};
pub use player_controller::{
    build_r15_character_rig, HumanoidControllerState, CAMERA_MODULE_SOURCE, CLASSIC_CAMERA_SOURCE,
    CLICK_TO_MOVE_SOURCE, CONTROL_MODULE_SOURCE, GAMEPAD_CONTROLLER_SOURCE, HEALTH_SCRIPT_SOURCE,
    KEYBOARD_CONTROLLER_SOURCE, MOUSE_LOCK_SOURCE, PLAYERMODULES_XML, PLAYER_MODULE_SOURCE,
    PLAYER_SCRIPTS_LOADER_SOURCE, POPPERCAM_SOURCE, RBX_CHARACTER_SOUNDS_SOURCE, TOUCH_JUMP_SOURCE,
    VEHICLE_CONTROLLER_SOURCE, ZOOM_CONTROLLER_SOURCE,
};
pub use services::*;
pub use signal::{RBXScriptConnection, RBXScriptSignal};
pub use types::*;
pub use ui_renderer::{
    ClipRect, GuiInteractiveSignals, ResolvedGuiNode, SoftwareFramebuffer, TextXAlignment,
    TextYAlignment, UiDrawCommand, UiRenderer, ZIndexBehavior,
};

#[cfg(test)]
mod tests {
    use super::*;
    use derblx_parser::RbxlxParser;
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    #[test]
    fn test_all_services_registered_in_datamodel() {
        let mut game = DataModel::new();
        for &svc_name in ALL_SERVICE_NAMES {
            let svc_id = game.get_service(svc_name);
            assert!(
                svc_id.is_some(),
                "Expected service '{}' to be available via GetService",
                svc_name
            );
            let id = svc_id.unwrap();
            assert!(game.tree.contains(id));
        }
    }

    #[test]
    fn test_workspace_physics_and_raycast() {
        let mut game = DataModel::new();
        let ws_id = game.workspace.instance_id;

        let baseplate = game.instance_new("Part", Some(ws_id));
        game.set_property(baseplate, "Name", PropertyValue::from("Baseplate"));
        game.set_property(baseplate, "Anchored", PropertyValue::Bool(true));
        game.set_property(
            baseplate,
            "Position",
            PropertyValue::Vector3(Vector3::new(0.0, 0.0, 0.0)),
        );
        game.set_property(
            baseplate,
            "Size",
            PropertyValue::Vector3(Vector3::new(100.0, 2.0, 100.0)),
        );

        let falling_box = game.instance_new("Part", Some(ws_id));
        game.set_property(falling_box, "Name", PropertyValue::from("Crate"));
        game.set_property(falling_box, "Anchored", PropertyValue::Bool(false));
        game.set_property(
            falling_box,
            "Position",
            PropertyValue::Vector3(Vector3::new(0.0, 10.0, 0.0)),
        );
        game.set_property(
            falling_box,
            "Size",
            PropertyValue::Vector3(Vector3::new(2.0, 2.0, 2.0)),
        );

        let hit = game.workspace.raycast(
            Vector3::new(0.0, 25.0, 0.0),
            Vector3::new(0.0, -30.0, 0.0),
            &RaycastParams::default(),
        );
        assert!(hit.is_some());
        assert_eq!(hit.unwrap().instance_id, falling_box);

        for _ in 0..60 {
            game.step(1.0 / 60.0);
        }

        let final_pos = game
            .get_property(falling_box, "Position")
            .and_then(|v| v.as_vector3())
            .unwrap();
        assert!(
            final_pos.y >= 1.9 && final_pos.y <= 2.1,
            "Crate should rest on top of Baseplate (y=2.0), got {}",
            final_pos.y
        );
    }

    #[test]
    fn test_players_and_teams_service() {
        let mut game = DataModel::new();
        let ws_id = game.workspace.instance_id;
        let p1_id = game
            .players
            .add_player(&mut game.tree, ws_id, 1001, "Builderman", "Builderman")
            .unwrap();
        assert!(game.tree.contains(p1_id));
        assert_eq!(game.players.get_players().len(), 1);

        let red_team = game.teams.create_team(
            &mut game.tree,
            "Red",
            BrickColor::from_name("Bright red"),
            true,
        );
        assert!(game.teams.assign_player_to_team(1001, red_team));
        assert_eq!(game.teams.teams.get(&red_team).unwrap().get_players(), &[1001]);

        game.players.remove_player(&mut game.tree, 1001);
        assert_eq!(game.players.get_players().len(), 0);
    }

    #[test]
    fn test_tween_service_and_debris() {
        let mut game = DataModel::new();
        let ws_id = game.workspace.instance_id;
        let part = game.instance_new("Part", Some(ws_id));
        game.set_property(
            part,
            "Position",
            PropertyValue::Vector3(Vector3::new(0.0, 0.0, 0.0)),
        );
        game.set_property(part, "Anchored", PropertyValue::Bool(true));

        let mut goals = HashMap::new();
        goals.insert(
            "Position".to_string(),
            PropertyValue::Vector3(Vector3::new(0.0, 20.0, 0.0)),
        );
        let tween_id = game.tween_service.create(
            &game.tree,
            part,
            TweenInfo::new(1.0, EasingStyle::Linear, EasingDirection::Out, 0, false, 0.0),
            goals,
        );
        game.tween_service.play_tween(tween_id);

        game.step(0.5);
        let mid_pos = game
            .get_property(part, "Position")
            .and_then(|v| v.as_vector3())
            .unwrap();
        assert!((mid_pos.y - 10.0).abs() < 0.1);

        game.step(0.5);
        let end_pos = game
            .get_property(part, "Position")
            .and_then(|v| v.as_vector3())
            .unwrap();
        assert!((end_pos.y - 20.0).abs() < 0.1);

        game.debris.add_item(part, Some(0.25));
        game.step(0.3);
        assert!(!game.tree.contains(part));
    }

    #[test]
    fn test_collection_datastore_and_http_services() {
        let mut game = DataModel::new();
        let ws_id = game.workspace.instance_id;
        let lava = game.instance_new("Part", Some(ws_id));
        game.collection_service.add_tag(lava, "Lava");
        assert!(game.collection_service.has_tag(lava, "Lava"));
        assert_eq!(game.collection_service.get_tagged("Lava"), vec![lava]);

        let ds = game.data_store_service.get_data_store("PlayerStats", None);
        ds.set_async("User_1001", PropertyValue::Int(500), vec![1001]);
        assert_eq!(ds.get_async("User_1001"), Some(PropertyValue::Int(500)));
        assert_eq!(ds.increment_async("User_1001", 250).unwrap(), 750);

        let guid = game.http_service.generate_guid(true);
        assert!(guid.starts_with('{') && guid.ends_with('}'));
        assert_eq!(guid.len(), 38);
    }

    #[test]
    fn test_luau_runtime_script_execution() {
        let dm = Arc::new(Mutex::new(DataModel::new()));
        let mut luau = LuauRuntime::new(Arc::clone(&dm));

        let script = r#"
            local Workspace = game:GetService("Workspace")
            local Lighting = game:GetService("Lighting")
            local CollectionService = game:GetService("CollectionService")
            local PhysicsService = game:GetService("PhysicsService")
            local DataStoreService = game:GetService("DataStoreService")
            local TweenService = game:GetService("TweenService")

            Workspace.Gravity = 120.5
            Lighting.ClockTime = 6.5

            local part = Instance.new("Part", Workspace)
            part.Name = "FloatingPad"
            part.Anchored = true
            part.Position = Vector3.new(0, 10, 0)
            part:SetAttribute("MaterialTier", 3)

            CollectionService:AddTag(part, "Interactive")
            PhysicsService:RegisterCollisionGroup("Pads")

            local store = DataStoreService:GetDataStore("Progression")
            store:SetAsync("Stage", 4)
            store:IncrementAsync("Stage", 1)

            local tween = TweenService:Create(part, TweenInfo.new(1.0), { Position = Vector3.new(0, 30, 0) })
            tween:Play()
            task.wait(0.5)

            print("Luau script completed!")
            return store:GetAsync("Stage")
        "#;

        let result = luau.execute(script).unwrap();
        assert_eq!(result, LuaValue::Number(5.0));

        let dm_guard = dm.lock().unwrap();
        assert!((dm_guard.workspace.gravity - 120.5).abs() < 1e-3);
        assert!((dm_guard.lighting.clock_time - 6.5).abs() < 1e-3);
        assert!(dm_guard.physics_service.is_collision_group_registered("Pads"));
        assert_eq!(dm_guard.log_service.get_log_history().len(), 1);

        let pad_id = dm_guard
            .tree
            .find_first_child(dm_guard.workspace.instance_id, "FloatingPad", false)
            .unwrap();
        assert!(dm_guard.collection_service.has_tag(pad_id, "Interactive"));
        let pos = dm_guard
            .get_property(pad_id, "Position")
            .and_then(|v| v.as_vector3())
            .unwrap();
        assert!(pos.y > 15.0);
    }

    #[test]
    fn test_load_rbxlx_into_datamodel() {
        let xml = r#"
        <roblox version="4">
            <Item class="Workspace" referent="RBX0">
                <Properties>
                    <float name="Gravity">150.0</float>
                </Properties>
                <Item class="Part" referent="RBX1">
                    <Properties>
                        <string name="Name">SpawnPad</string>
                        <bool name="Anchored">true</bool>
                        <Vector3 name="Position"><X>0</X><Y>2</Y><Z>0</Z></Vector3>
                    </Properties>
                </Item>
            </Item>
        </roblox>
        "#;
        let doc = RbxlxParser::parse_str(xml).unwrap();
        let mut game = DataModel::new();
        game.load_rbxlx(&doc);

        assert!((game.workspace.gravity - 150.0).abs() < 1e-3);
        let pad = game
            .tree
            .find_first_child(game.workspace.instance_id, "SpawnPad", false);
        assert!(pad.is_some());
    }

    #[test]
    fn test_pgs_physical_properties_mass_impulse_and_spring() {
        // 1. Weighted friction & elasticity formulas
        let p1 = PhysicalProperties::new(1.0, 0.8, 0.8, 1.0, 1.0);
        let p2 = PhysicalProperties::new(1.0, 0.2, 0.2, 3.0, 3.0);
        assert!((p1.combine_friction(&p2) - 0.35).abs() < 1e-5);
        assert!((p1.combine_elasticity(&p2) - 0.35).abs() < 1e-5);

        // 2. Shape mass & inertia tensor (4x2x8 block at density 1.0 => mass = 64)
        let mut part = SimulatedPart::new(9001, "ImpulseProbe");
        part.size = Vector3::new(4.0, 2.0, 8.0);
        part.custom_physical_properties = Some(PhysicalProperties::new(1.0, 0.3, 0.5, 1.0, 1.0));
        assert!((part.get_mass() - 64.0).abs() < 1e-4);

        part.apply_impulse(Vector3::new(320.0, 0.0, -160.0));
        assert!((part.velocity.x - 5.0).abs() < 1e-4);
        assert!((part.velocity.z + 2.5).abs() < 1e-4);

        // Eccentric impulse at lever arm (0, 0, 3) with F = (200, 0, 0) => torque = r x J = (0, 600, 0)
        let mut body = SimulatedPart::new(9002, "TorqueProbe");
        body.size = Vector3::new(4.0, 2.0, 8.0);
        body.custom_physical_properties = Some(PhysicalProperties::new(1.0, 0.3, 0.5, 1.0, 1.0));
        body.apply_impulse_at_position(
            Vector3::new(200.0, 0.0, 0.0),
            body.position + Vector3::new(0.0, 0.0, 3.0),
        );
        // I_yy = (1/12) * 64 * (4^2 + 8^2) = (64 / 12) * 80 = 426.6667
        // omega_y = 600 / 426.6667 = 1.40625 rad/s
        assert!((body.angular_velocity.y - 1.40625).abs() < 1e-3);
    }

    #[test]
    fn test_studio_physics_report_1_to_1_parity() {
        let json = include_str!("../../physics_report_studio.json");
        let report = StudioPhysicsReport::from_probe_str(json).unwrap();
        let summary = report.verify_against_rust_engine();
        assert_eq!(summary.materials_matched, 45);
        assert_eq!(summary.materials_total, 45);
        assert!(
            summary.all_within_tolerance,
            "Parity summary exceeded tolerance: {:?}",
            summary
        );
    }

    #[test]
    fn test_ui_layout_list_grid_padding_hit_test_and_framebuffer() {
        let mut game = DataModel::new();
        let sgui_service = game.starter_gui.instance_id;

        // Create ScreenGui (IgnoreGuiInset = true for 1920x1080 full screen)
        let screen_gui = game.instance_new("ScreenGui", Some(sgui_service));
        game.set_property(screen_gui, "IgnoreGuiInset", PropertyValue::Bool(true));

        // Create centered 400x300 Frame using AnchorPoint (0.5, 0.5) at scale (0.5, 0.5)
        let panel = game.instance_new("Frame", Some(screen_gui));
        game.set_property(panel, "Name", PropertyValue::from("MainPanel"));
        game.set_property(
            panel,
            "AnchorPoint",
            PropertyValue::Vector2(Vector2::new(0.5, 0.5)),
        );
        game.set_property(
            panel,
            "Position",
            PropertyValue::UDim2(UDim2::from_scale(0.5, 0.5)),
        );
        game.set_property(
            panel,
            "Size",
            PropertyValue::UDim2(UDim2::from_offset(400, 300)),
        );
        game.set_property(
            panel,
            "BackgroundColor3",
            PropertyValue::Color3(Color3::from_rgb(35, 39, 46)),
        );

        // Attach UICorner (12px), UIStroke (2px), and UIPadding (10px all around)
        let corner = game.instance_new("UICorner", Some(panel));
        game.set_property(corner, "CornerRadius", PropertyValue::UDim(UDim::new(0.0, 12)));
        let stroke = game.instance_new("UIStroke", Some(panel));
        game.set_property(stroke, "Thickness", PropertyValue::Float(2.0));
        game.set_property(
            stroke,
            "Color",
            PropertyValue::Color3(Color3::from_rgb(88, 166, 255)),
        );
        let padding = game.instance_new("UIPadding", Some(panel));
        game.set_property(padding, "PaddingTop", PropertyValue::UDim(UDim::new(0.0, 10)));
        game.set_property(padding, "PaddingLeft", PropertyValue::UDim(UDim::new(0.0, 10)));
        game.set_property(padding, "PaddingRight", PropertyValue::UDim(UDim::new(0.0, 10)));
        game.set_property(
            padding,
            "PaddingBottom",
            PropertyValue::UDim(UDim::new(0.0, 10)),
        );

        // Attach UIListLayout with 8px vertical padding
        let list_layout = game.instance_new("UIListLayout", Some(panel));
        game.set_property(list_layout, "Padding", PropertyValue::UDim(UDim::new(0.0, 8)));

        // Add Title TextLabel (LayoutOrder = 1) and Play TextButton (LayoutOrder = 2)
        let title = game.instance_new("TextLabel", Some(panel));
        game.set_property(title, "LayoutOrder", PropertyValue::Int(1));
        game.set_property(
            title,
            "Size",
            PropertyValue::UDim2(UDim2::new(1.0, 0, 0.0, 40)),
        );
        game.set_property(title, "Text", PropertyValue::from("DERBLX STUDIO"));
        game.set_property(
            title,
            "TextColor3",
            PropertyValue::Color3(Color3::from_rgb(255, 255, 255)),
        );

        let play_btn = game.instance_new("TextButton", Some(panel));
        game.set_property(play_btn, "LayoutOrder", PropertyValue::Int(2));
        game.set_property(
            play_btn,
            "Size",
            PropertyValue::UDim2(UDim2::new(1.0, 0, 0.0, 50)),
        );
        game.set_property(play_btn, "Text", PropertyValue::from("PLAY"));
        game.set_property(
            play_btn,
            "BackgroundColor3",
            PropertyValue::Color3(Color3::from_rgb(0, 162, 255)),
        );

        // Step UI layout solver
        game.step_ui();

        // Panel should be at (960 - 200, 540 - 150) = (760, 390) with size (400, 300)
        let panel_pos = game
            .get_property(panel, "AbsolutePosition")
            .and_then(|v| v.as_vector2())
            .unwrap();
        let panel_size = game
            .get_property(panel, "AbsoluteSize")
            .and_then(|v| v.as_vector2())
            .unwrap();
        assert_eq!(panel_pos, Vector2::new(760.0, 390.0));
        assert_eq!(panel_size, Vector2::new(400.0, 300.0));

        // Title should start at inner origin (760 + 10, 390 + 10) = (770, 400), size (380, 40)
        let title_pos = game
            .get_property(title, "AbsolutePosition")
            .and_then(|v| v.as_vector2())
            .unwrap();
        let title_size = game
            .get_property(title, "AbsoluteSize")
            .and_then(|v| v.as_vector2())
            .unwrap();
        assert_eq!(title_pos, Vector2::new(770.0, 400.0));
        assert_eq!(title_size, Vector2::new(380.0, 40.0));

        // Play button should be placed after Title + 8px padding: (770, 448), size (380, 50)
        let btn_pos = game
            .get_property(play_btn, "AbsolutePosition")
            .and_then(|v| v.as_vector2())
            .unwrap();
        assert_eq!(btn_pos, Vector2::new(770.0, 448.0));

        // UIListLayout AbsoluteContentSize should be (380, 40 + 8 + 50) = (380, 98)
        let content_size = game
            .get_property(list_layout, "AbsoluteContentSize")
            .and_then(|v| v.as_vector2())
            .unwrap();
        assert_eq!(content_size, Vector2::new(380.0, 98.0));

        // Hit-testing at (960, 470) should hit PlayButton on top of MainPanel
        let hits = game.get_gui_objects_at_position(960.0, 470.0);
        assert_eq!(hits.first().copied(), Some(play_btn));
        assert!(hits.contains(&panel));

        // Connect Activated signal on PlayButton and simulate click
        let clicked = Arc::new(Mutex::new(false));
        let clicked_clone = Arc::clone(&clicked);
        game.ui_renderer
            .signals_for(play_btn)
            .activated
            .connect(move |_| {
                *clicked_clone.lock().unwrap() = true;
            });
        let target = game.click_ui(960.0, 470.0);
        assert_eq!(target, Some(play_btn));
        assert!(*clicked.lock().unwrap());

        // Render to SoftwareFramebuffer and verify pixels are drawn
        let fb = game.render_ui_framebuffer(1920, 1080);
        assert!(fb.non_transparent_pixel_count() > 50_000);
        let center_px = fb.get_pixel(960, 470).unwrap();
        assert_eq!(center_px[3], 255);
    }

    #[test]
    fn test_asset_downloader_id_extraction_magic_signatures_and_nested_refs() {
        // 1. Asset ID extraction from rbxassetid://, ?id=, OpenCloud URL, and plain numbers
        assert_eq!(
            extract_asset_id("rbxassetid://1818"),
            Some(1818)
        );
        assert_eq!(
            extract_asset_id("https://assetdelivery.roblox.com/v1/asset/?id=987654321"),
            Some(987654321)
        );
        assert_eq!(
            extract_asset_id("https://apis.roblox.com/asset-delivery-api/v1/assetId/12345678"),
            Some(12345678)
        );
        assert_eq!(extract_asset_id("123456789"), Some(123456789));
        assert_eq!(extract_asset_id("not_an_id"), None);

        // 2. Magic-byte signature detection (PNG, JPEG, WebP, WAV, MP3, OGG, MP4, M3U8, Mesh, RBXM, RBXL)
        let png = detect_roblox_asset_type(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A], None);
        assert_eq!(png.category, AssetCategory::Image);
        assert_eq!(png.format, "png");
        assert_eq!(png.mime_type, "image/png");

        let jpg = detect_roblox_asset_type(&[0xFF, 0xD8, 0xFF, 0xE0], None);
        assert_eq!(jpg.category, AssetCategory::Image);
        assert_eq!(jpg.format, "jpg");

        let webp = detect_roblox_asset_type(b"RIFF\x00\x00\x00\x00WEBPvp8 ", None);
        assert_eq!(webp.category, AssetCategory::Image);
        assert_eq!(webp.format, "webp");

        let wav = detect_roblox_asset_type(b"RIFF\x00\x00\x00\x00WAVEfmt ", None);
        assert_eq!(wav.category, AssetCategory::Audio);
        assert_eq!(wav.format, "wav");

        let mp3 = detect_roblox_asset_type(b"ID3\x04\x00\x00", None);
        assert_eq!(mp3.category, AssetCategory::Audio);
        assert_eq!(mp3.format, "mp3");

        let ogg = detect_roblox_asset_type(b"OggS\x00\x02", None);
        assert_eq!(ogg.category, AssetCategory::Audio);
        assert_eq!(ogg.format, "ogg");

        let m3u8 = detect_roblox_asset_type(b"#EXTM3U\n#EXT-X-VERSION:3", None);
        assert_eq!(m3u8.category, AssetCategory::Video);
        assert_eq!(m3u8.format, "m3u8");

        let mesh = detect_roblox_asset_type(b"version 4.00\n", None);
        assert_eq!(mesh.category, AssetCategory::Roblox);
        assert_eq!(mesh.format, "mesh");
        assert_eq!(mesh.placeholder_badge().0, "MESH");

        let rbxm = detect_roblox_asset_type(b"<roblox!\x89\xff\r\n\x1a\n", None);
        assert_eq!(rbxm.category, AssetCategory::Roblox);
        assert_eq!(rbxm.format, "rbxm");
        assert_eq!(rbxm.placeholder_badge().0, "MODEL");

        let rbxl = detect_roblox_asset_type(b"<roblox version=\"4\">", None);
        assert_eq!(rbxl.category, AssetCategory::Roblox);
        assert_eq!(rbxl.format, "rbxl");
        assert_eq!(rbxl.placeholder_badge().0, "PLACE");

        // 3. Nested asset reference extraction from XML Decal/Model wrapper
        let decal_xml = br#"
        <roblox version="4">
            <Item class="Decal" referent="RBX0">
                <Properties>
                    <Content name="Texture"><url>http://www.roblox.com/asset/?id=144075659</url></Content>
                    <string name="Fallback">rbxassetid://77889900</string>
                </Properties>
            </Item>
        </roblox>
        "#;
        let refs = extract_nested_asset_references(decal_xml);
        assert_eq!(refs.len(), 2);
        assert_eq!(refs[0].asset_id, Some(144075659));
        assert_eq!(refs[1].asset_id, Some(77889900));

        // 4. Sliding-window rate limiter (10 requests per 60s)
        let mut limiter = AssetRateLimiter::new(3, 60_000);
        assert!(!limiter.is_rate_limited_at(1000));
        assert!(!limiter.is_rate_limited_at(2000));
        assert!(!limiter.is_rate_limited_at(3000));
        assert!(limiter.is_rate_limited_at(4000));
        assert!(!limiter.is_rate_limited_at(62_000));
    }

    #[test]
    fn test_one_click_place_launcher_and_playbar() {
        let mut game = DataModel::new();
        game.rebuild_launcher_ui();
        game.step_ui();

        assert!(game.place_launcher.screen_gui_id.is_some());
        assert!(game.place_launcher.btn_open_file_id.is_some());
        assert!(game.place_launcher.btn_play_pause_id.is_some());
        assert!(game.place_launcher.btn_restart_id.is_some());
        assert!(game.place_launcher.btn_toggle_modal_id.is_some());
    }

    #[test]
    fn test_playermodules_animate_and_humanoid_control_scripts() {
        let mut game = DataModel::new();
        game.bootstrap_place();

        // 1. Verify StarterCharacterScripts contains Animate (from playermodules.xml) + Health
        let scs_id = game.starter_character_scripts.instance_id;
        let animate_id = game
            .tree
            .find_first_child(scs_id, "Animate", false)
            .expect("Animate LocalScript should be populated from playermodules.xml");
        let animate_src = game
            .get_property(animate_id, "Source")
            .and_then(|v| v.into_string())
            .unwrap_or_default();
        assert!(animate_src.len() > 28000);
        assert!(game.tree.find_first_child(animate_id, "idle", false).is_some());
        assert!(game.tree.find_first_child(animate_id, "walk", false).is_some());
        assert!(game.tree.find_first_child(animate_id, "run", false).is_some());
        assert!(game.tree.find_first_child(animate_id, "jump", false).is_some());
        assert!(game.tree.find_first_child(animate_id, "fall", false).is_some());
        assert!(game.tree.find_first_child(animate_id, "PlayEmote", false).is_some());

        // 2. Verify StarterPlayerScripts contains PlayerModule -> ControlModule & CameraModule
        let sps_id = game.starter_player_scripts.instance_id;
        let pm_id = game
            .tree
            .find_first_child(sps_id, "PlayerModule", false)
            .expect("PlayerModule should exist in StarterPlayerScripts");
        let cm_id = game
            .tree
            .find_first_child(pm_id, "ControlModule", false)
            .expect("ControlModule should exist in PlayerModule");
        assert!(game.tree.find_first_child(cm_id, "Keyboard", false).is_some());
        assert!(game.tree.find_first_child(cm_id, "Gamepad", false).is_some());
        assert!(game.tree.find_first_child(cm_id, "TouchJump", false).is_some());

        // 3. Verify Character rig has all 15 R15 parts + Humanoid + cloned Animate & Health scripts
        let char_id = game
            .humanoid_controller
            .character_id
            .expect("LocalPlayer Character should be spawned");
        assert!(game.tree.find_first_child(char_id, "HumanoidRootPart", false).is_some());
        assert!(game.tree.find_first_child(char_id, "UpperTorso", false).is_some());
        assert!(game.tree.find_first_child(char_id, "Head", false).is_some());
        assert!(game.tree.find_first_child(char_id, "Animate", false).is_some());
        assert!(game.tree.find_first_child(char_id, "Health", false).is_some());

        // 4. Simulate W key movement and Space jump
        let initial_z = game.humanoid_controller.position.z;
        game.user_input_service.simulate_key_press(KeyCode::W, false);
        for _ in 0..10 {
            game.step(1.0 / 60.0);
        }
        assert!(game.humanoid_controller.position.z < initial_z);
        assert_eq!(game.humanoid_controller.active_pose, "Running");
    }
}
