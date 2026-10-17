use derblx_api_catalog::{ApiCatalog, importer::CatalogImporter};
use derblx_parser::RbxlxParser;
use derblx_runtime::{ALL_SERVICE_NAMES, DataModel, LuauRuntime, StudioPhysicsReport};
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
        println!(
            "Registered Roblox Services ({}): {}",
            ALL_SERVICE_NAMES.len(),
            ALL_SERVICE_NAMES.join(", ")
        );
        for _ in 0..10 {
            dm.step(1.0 / 60.0);
        }
        println!(
            "Simulation stepped 10 frames | DistributedGameTime={:.3}s | Instances={}",
            dm.workspace.distributed_game_time,
            dm.tree.len()
        );
    }
}
