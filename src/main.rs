use derblx_api_catalog::{ApiCatalog, importer::CatalogImporter};
use derblx_parser::RbxlxParser;
use derblx_runtime::{
    ALL_SERVICE_NAMES, Color3, DataModel, LuauRuntime, PropertyValue, StudioPhysicsReport, UDim,
    UDim2, Vector2,
};
use std::env;
use std::fs;
use std::sync::{Arc, Mutex};

fn main() {
    let args: Vec<String> = env::args().collect();

    let catalog = ApiCatalog::builtin_roblox_catalog();
    let report = CatalogImporter::validate(&catalog);
    println!(
        "DeRBLX Engine Runtime | API Catalog v{} ({} classes, {} services, valid={})",
        catalog.version, report.total_classes, report.total_services, report.is_valid
    );

    if let Ok(studio_report) = StudioPhysicsReport::from_file("physics_report_studio.json") {
        let parity = studio_report.verify_against_rust_engine();
        println!(
            "1:1 Roblox Studio PGS Physics Parity | Materials={}/{} | MaxFreeFallErr={:.6} | MaxShapeMassErr={:.6} | MaxImpulseAngErr={:.6} | MaxSpringErr={:.5} | AllPass={}",
            parity.materials_matched,
            parity.materials_total,
            parity.max_free_fall_pos_error,
            parity.max_shape_mass_error,
            parity.max_impulse_angular_error,
            parity.max_spring_pos_error,
            parity.all_within_tolerance
        );
    }

    let datamodel = Arc::new(Mutex::new(DataModel::new()));

    if let Some(path) = args.get(1) {
        if path.ends_with(".rbxlx") {
            match RbxlxParser::parse_file(path) {
                Ok(doc) => {
                    if let Ok(mut dm) = datamodel.lock() {
                        let loaded = dm.load_rbxlx(&doc);
                        println!(
                            "Loaded .rbxlx place '{}' ({} top-level items, {} total instances)",
                            path,
                            loaded.len(),
                            dm.tree.len()
                        );
                    }
                }
                Err(err) => {
                    eprintln!("Error loading {}: {}", path, err);
                }
            }
        } else if path.ends_with(".lua") || path.ends_with(".luau") {
            match fs::read_to_string(path) {
                Ok(source) => {
                    let mut vm = LuauRuntime::new(Arc::clone(&datamodel));
                    match vm.execute(&source) {
                        Ok(ret) => println!("Script '{}' returned: {}", path, ret.display_string()),
                        Err(err) => eprintln!("Script '{}' error: {}", path, err),
                    }
                }
                Err(err) => eprintln!("Failed to read script '{}': {}", path, err),
            }
        }
    } else if let Ok(source) = fs::read_to_string("PhysicsConfigurator.lua") {
        let mut vm = LuauRuntime::new(Arc::clone(&datamodel));
        if let Ok(ret) = vm.execute(&source) {
            println!(
                "Executed PhysicsConfigurator.lua (Gravity = {})",
                ret.display_string()
            );
        }
    }

    if let Ok(mut dm) = datamodel.lock() {
        let sgui_service = dm.starter_gui.instance_id;
        let hud = dm.instance_new("ScreenGui", Some(sgui_service));
        dm.set_property(hud, "Name", PropertyValue::from("MainHUD"));
        let panel = dm.instance_new("Frame", Some(hud));
        dm.set_property(
            panel,
            "AnchorPoint",
            PropertyValue::Vector2(Vector2::new(0.5, 0.5)),
        );
        dm.set_property(
            panel,
            "Position",
            PropertyValue::UDim2(UDim2::from_scale(0.5, 0.5)),
        );
        dm.set_property(
            panel,
            "Size",
            PropertyValue::UDim2(UDim2::from_offset(360, 220)),
        );
        let corner = dm.instance_new("UICorner", Some(panel));
        dm.set_property(corner, "CornerRadius", PropertyValue::UDim(UDim::new(0.0, 10)));
        let stroke = dm.instance_new("UIStroke", Some(panel));
        dm.set_property(stroke, "Thickness", PropertyValue::Float(2.0));
        let layout = dm.instance_new("UIListLayout", Some(panel));
        dm.set_property(layout, "Padding", PropertyValue::UDim(UDim::new(0.0, 6)));
        let label = dm.instance_new("TextLabel", Some(panel));
        dm.set_property(label, "Size", PropertyValue::UDim2(UDim2::new(1.0, 0, 0.0, 36)));
        dm.set_property(label, "Text", PropertyValue::from("DERBLX UI ENGINE"));
        let button = dm.instance_new("TextButton", Some(panel));
        dm.set_property(button, "Size", PropertyValue::UDim2(UDim2::new(1.0, 0, 0.0, 44)));
        dm.set_property(button, "Text", PropertyValue::from("START"));
        dm.set_property(
            button,
            "BackgroundColor3",
            PropertyValue::Color3(Color3::from_rgb(0, 162, 255)),
        );

        println!(
            "Registered Roblox Services ({}): {}",
            ALL_SERVICE_NAMES.len(),
            ALL_SERVICE_NAMES.join(", ")
        );
        for _ in 0..10 {
            dm.step(1.0 / 60.0);
        }
        let fb = dm.render_ui_framebuffer(1920, 1080);
        println!(
            "Simulation stepped 10 frames | DistributedGameTime={:.3}s | Instances={} | UI DrawCommands={} | UI RasterizedPixels={}",
            dm.workspace.distributed_game_time,
            dm.tree.len(),
            dm.ui_renderer.draw_commands.len(),
            fb.non_transparent_pixel_count()
        );
    }
}
