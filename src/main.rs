use derblx_api_catalog::{importer::CatalogImporter, ApiCatalog};
use derblx_parser::RbxlxParser;
use derblx_renderer::{run_place_window, SceneMeshBatch, Software3dRenderer, WindowConfig};
use derblx_runtime::{ALL_SERVICE_NAMES, DataModel, LuauRuntime, StudioPhysicsReport};
use std::env;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

fn find_flag_value(args: &[String], flag: &str) -> Option<String> {
    args.windows(2)
        .find(|w| w[0] == flag)
        .map(|w| w[1].clone())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let headless = args.iter().any(|a| a == "--headless");

    let download_target = find_flag_value(&args, "--download")
        .or_else(|| find_flag_value(&args, "--download-asset"));
    let download_recursive = find_flag_value(&args, "--download-recursive");
    let api_key_arg = find_flag_value(&args, "--api-key");
    let cookie_arg = find_flag_value(&args, "--cookie");
    let place_id_arg = find_flag_value(&args, "--place-id").and_then(|s| s.parse::<u64>().ok());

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

    // Apply CLI authentication overrides if provided
    if let Ok(mut dm) = datamodel.lock() {
        if let Some(key) = api_key_arg {
            dm.asset_downloader = dm.asset_downloader.clone().with_open_cloud_api_key(key);
        }
        if let Some(cookie) = cookie_arg {
            dm.asset_downloader = dm.asset_downloader.clone().with_roblosecurity(cookie);
        }
        if let Some(pid) = place_id_arg {
            dm.asset_downloader = dm.asset_downloader.clone().with_place_id(pid);
        }
    }

    // Handle --download or --download-recursive CLI mode
    if let Some(target) = download_target.or(download_recursive.clone()) {
        let is_recursive = download_recursive.is_some();
        if let Ok(mut dm) = datamodel.lock() {
            let out_dir = dm.asset_downloader.cache_dir.clone();
            if is_recursive {
                match dm.asset_downloader.download_asset_with_dependencies(&target) {
                    Ok(assets) => {
                        for asset in assets {
                            let (badge, _) = asset.info.placeholder_badge();
                            let saved = asset
                                .save_to_dir(&out_dir)
                                .map(|p| p.display().to_string())
                                .unwrap_or_else(|e| format!("save error: {e}"));
                            println!(
                                "[{badge}] Asset {} | Format=.{} ({}) | Size={} bytes | NestedRefs={} | Saved -> {}",
                                asset.asset_id,
                                asset.info.format,
                                asset.info.mime_type,
                                asset.bytes.len(),
                                asset.nested_references.len(),
                                saved
                            );
                        }
                    }
                    Err(e) => eprintln!("Asset download error: {e}"),
                }
            } else {
                match dm.asset_downloader.download_asset(&target) {
                    Ok(asset) => {
                        let (badge, _) = asset.info.placeholder_badge();
                        let saved = asset
                            .save_to_dir(&out_dir)
                            .map(|p| p.display().to_string())
                            .unwrap_or_else(|e| format!("save error: {e}"));
                        println!(
                            "[{badge}] Asset {} | Format=.{} ({}) | Size={} bytes | NestedRefs={} | Saved -> {}",
                            asset.asset_id,
                            asset.info.format,
                            asset.info.mime_type,
                            asset.bytes.len(),
                            asset.nested_references.len(),
                            saved
                        );
                        if let Some(ref thumb) = asset.thumbnail_preview_url {
                            println!("  Thumbnail Preview URL: {thumb}");
                        }
                        for nref in &asset.nested_references {
                            println!("  Nested Asset Ref: {:?} ({})", nref.asset_id, nref.raw_url);
                        }
                    }
                    Err(e) => eprintln!("Asset download error: {e}"),
                }
            }
        }
        return;
    }

    let positional_args: Vec<&String> = args
        .iter()
        .skip(1)
        .filter(|a| !a.starts_with("--"))
        .collect();

    let mut loaded_place_name: Option<String> = None;

    let input_path = positional_args
        .first()
        .map(|s| s.as_str())
        .or_else(|| {
            if Path::new("DemoPlace.rbxlx").exists() {
                Some("DemoPlace.rbxlx")
            } else {
                None
            }
        });

    if let Some(path) = input_path {
        let lower = path.to_ascii_lowercase();
        if lower.ends_with(".rbxl")
            || lower.ends_with(".rbxlx")
            || lower.ends_with(".rbxm")
            || lower.ends_with(".rbxmx")
        {
            match RbxlxParser::parse_file(path) {
                Ok(doc) => {
                    if let Ok(mut dm) = datamodel.lock() {
                        let loaded = dm.load_rbxlx(&doc);
                        println!(
                            "Loaded Roblox place '{}' ({} top-level services/items, {} total instances, {} 3D parts)",
                            path,
                            loaded.len(),
                            dm.tree.len(),
                            dm.workspace.parts.len()
                        );
                    }
                    let mut vm = LuauRuntime::new(Arc::clone(&datamodel));
                    let script_results = vm.run_place_scripts();
                    for (script_name, res) in script_results {
                        match res {
                            Ok(_) => println!("Executed place script '{}'", script_name),
                            Err(err) => eprintln!("Error in place script '{}': {}", script_name, err),
                        }
                    }
                    loaded_place_name = Some(path.to_string());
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
    }

    if loaded_place_name.is_none() {
        if let Ok(source) = fs::read_to_string("PhysicsConfigurator.lua") {
            let mut vm = LuauRuntime::new(Arc::clone(&datamodel));
            if let Ok(ret) = vm.execute(&source) {
                println!(
                    "Executed PhysicsConfigurator.lua (Gravity = {})",
                    ret.display_string()
                );
            }
        }
    }

    if !headless {
        let title = match &loaded_place_name {
            Some(place) => format!("DeRBLX Player - {} (wgpu: DX12 / Metal / Vulkan)", place),
            None => "DeRBLX Player (wgpu: DX12 / Metal / Vulkan)".to_string(),
        };
        let config = WindowConfig {
            title,
            width: 1280,
            height: 720,
            target_fps: 60,
        };
        println!(
            "Opening native cross-platform 3D + 2D window ({}x{}) [WASD/QE move, Right-Click look, Scroll zoom, Left-Click UI]...",
            config.width, config.height
        );
        if let Err(window_err) = run_place_window(Arc::clone(&datamodel), config) {
            eprintln!(
                "Native window unavailable ({}); falling back to headless 3D + 2D software renderer...",
                window_err
            );
            run_headless_simulation(&datamodel);
        }
    } else {
        run_headless_simulation(&datamodel);
    }
}

fn run_headless_simulation(datamodel: &Arc<Mutex<DataModel>>) {
    if let Ok(mut dm) = datamodel.lock() {
        println!(
            "Registered Roblox Services ({}): {}",
            ALL_SERVICE_NAMES.len(),
            ALL_SERVICE_NAMES.join(", ")
        );
        for _ in 0..30 {
            dm.step(1.0 / 60.0);
        }
        let mesh_batch = SceneMeshBatch::build_from_datamodel(&dm);
        let fb = Software3dRenderer::render_place(&mut dm, 1280, 720);
        let out_file = "place_render.ppm";
        let _ = fb.save_ppm(out_file);
        println!(
            "Headless Simulation stepped 30 frames | DistributedGameTime={:.3}s | Instances={} | 3D Triangles={} | UI DrawCommands={} | Saved 3D+2D frame to '{}'",
            dm.workspace.distributed_game_time,
            dm.tree.len(),
            mesh_batch.total_triangles(),
            dm.ui_renderer.draw_commands.len(),
            out_file
        );
    }
}
