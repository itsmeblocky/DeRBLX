pub mod datamodel;
pub mod instance;
pub mod luau;
pub mod physics_report;
pub mod services;
pub mod signal;
pub mod types;

pub use datamodel::DataModel;
pub use instance::{Instance, InstanceTree};
pub use luau::{LuaValue, LuauRuntime};
pub use physics_report::{PhysicsParitySummary, StudioPhysicsReport};
pub use services::*;
pub use signal::{RBXScriptConnection, RBXScriptSignal};
pub use types::*;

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
}
