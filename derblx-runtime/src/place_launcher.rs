use crate::datamodel::DataModel;
use crate::luau::LuauRuntime;
use crate::types::{Color3, InstanceId, PropertyValue, UDim, UDim2};
use derblx_parser::RbxlxParser;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

/// Metadata about a discovered `.rbxl`, `.rbxlx`, `.rbxm`, or `.rbxmx` file on disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveredPlace {
    pub name: String,
    pub path: String,
    pub format: String,
    pub size_bytes: u64,
}

/// Summary returned after loading and starting a `.rbxl` or `.rbxlx` place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoadedPlaceSummary {
    pub path: String,
    pub name: String,
    pub format: String,
    pub top_level_items: usize,
    pub total_instances: usize,
    pub part_count: usize,
    pub scripts_executed: usize,
    pub script_errors: Vec<String>,
}

/// High-level action triggered when the user clicks a button in the CoreGui Playbar or Launcher Modal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LauncherAction {
    None,
    ToggledPause { paused: bool },
    ToggledMenu { open: bool },
    LoadPlace { path: String },
    OpenNativeFileDialog,
}

/// Built-in CoreGui Playbar & One-Click Place Launcher state attached to `DataModel`.
#[derive(Debug, Clone)]
pub struct PlaceLauncher {
    pub active_place_path: Option<String>,
    pub simulation_paused: bool,
    pub launcher_modal_open: bool,
    pub discovered_places: Vec<DiscoveredPlace>,
    pub status_message: String,

    // CoreGui InstanceIds for hit-testing one-click buttons
    pub screen_gui_id: Option<InstanceId>,
    pub btn_open_file_id: Option<InstanceId>,
    pub btn_play_pause_id: Option<InstanceId>,
    pub btn_restart_id: Option<InstanceId>,
    pub btn_toggle_modal_id: Option<InstanceId>,
    pub modal_frame_id: Option<InstanceId>,
    pub modal_browse_btn_id: Option<InstanceId>,
    pub modal_close_btn_id: Option<InstanceId>,
    pub place_card_buttons: Vec<(InstanceId, String)>,
}

impl Default for PlaceLauncher {
    fn default() -> Self {
        Self::new()
    }
}

impl PlaceLauncher {
    pub fn new() -> Self {
        let discovered = discover_place_files();
        Self {
            active_place_path: None,
            simulation_paused: false,
            launcher_modal_open: false,
            discovered_places: discovered,
            status_message: "READY - CLICK A PLACE OR DROP .RBXL/.RBXLX".to_string(),
            screen_gui_id: None,
            btn_open_file_id: None,
            btn_play_pause_id: None,
            btn_restart_id: None,
            btn_toggle_modal_id: None,
            modal_frame_id: None,
            modal_browse_btn_id: None,
            modal_close_btn_id: None,
            place_card_buttons: Vec::new(),
        }
    }

    /// Refreshes the list of `.rbxl` / `.rbxlx` files in the workspace and `assets_cache/`.
    pub fn refresh_places(&mut self) {
        self.discovered_places = discover_place_files();
    }
}

/// Scans the current directory, `./places`, and `./assets_cache` for `.rbxl`, `.rbxlx`, `.rbxm`, and `.rbxmx` files.
pub fn discover_place_files() -> Vec<DiscoveredPlace> {
    let mut results = Vec::new();
    let search_dirs = [".", "places", "assets_cache"];

    for dir in search_dirs {
        let dir_path = Path::new(dir);
        let Ok(entries) = fs::read_dir(dir_path) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
                continue;
            };
            let ext_lower = ext.to_ascii_lowercase();
            if !matches!(ext_lower.as_str(), "rbxl" | "rbxlx" | "rbxm" | "rbxmx") {
                continue;
            }
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Place.rbxlx")
                .to_string();
            let display_path = if dir == "." {
                name.clone()
            } else {
                path.to_string_lossy().replace('\\', "/")
            };
            let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
            let format = ext_lower.to_ascii_uppercase();

            if !results.iter().any(|p: &DiscoveredPlace| p.path == display_path) {
                results.push(DiscoveredPlace {
                    name,
                    path: display_path,
                    format,
                    size_bytes,
                });
            }
        }
    }

    // Also ensure that if DemoPlace.rbxlx exists and DemoPlace.rbxl does not exist yet,
    // we synthesize DemoPlace.rbxl automatically so both binary (.rbxl) and XML (.rbxlx)
    // places are ready to click and play out of the box!
    if Path::new("DemoPlace.rbxlx").exists() && !Path::new("DemoPlace.rbxl").exists() {
        if let Ok(doc) = RbxlxParser::parse_file("DemoPlace.rbxlx") {
            if let Ok(bytes) = RbxlxParser::to_rbxl_bytes(&doc) {
                if fs::write("DemoPlace.rbxl", &bytes).is_ok() {
                    results.push(DiscoveredPlace {
                        name: "DemoPlace.rbxl".to_string(),
                        path: "DemoPlace.rbxl".to_string(),
                        format: "RBXL".to_string(),
                        size_bytes: bytes.len() as u64,
                    });
                }
            }
        }
    }

    results.sort_by(|a, b| {
        let a_is_place = a.format == "RBXL" || a.format == "RBXLX";
        let b_is_place = b.format == "RBXL" || b.format == "RBXLX";
        b_is_place.cmp(&a_is_place).then_with(|| a.name.cmp(&b.name))
    });
    results
}

/// Opens a native OS file picker dialog (`OpenFileDialog` on Windows, `osascript` on macOS,
/// `zenity`/`kdialog` on Linux) filtered to `.rbxl` / `.rbxlx` / `.rbxm` / `.rbxmx` files.
pub fn open_native_file_dialog() -> Option<String> {
    if cfg!(target_os = "windows") {
        let ps_script = r#"
Add-Type -AssemblyName System.Windows.Forms
$dlg = New-Object System.Windows.Forms.OpenFileDialog
$dlg.Title = 'DeRBLX - Select a Roblox Place (.rbxl / .rbxlx) to Play'
$dlg.Filter = 'Roblox Place & Model Files (*.rbxl;*.rbxlx;*.rbxm;*.rbxmx)|*.rbxl;*.rbxlx;*.rbxm;*.rbxmx|All Files (*.*)|*.*'
$dlg.InitialDirectory = (Get-Location).Path
if ($dlg.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {
    Write-Output $dlg.FileName
}
"#;
        if let Ok(out) = Command::new("powershell")
            .args(["-NoProfile", "-Sta", "-Command", ps_script])
            .output()
        {
            let selected = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !selected.is_empty() && Path::new(&selected).exists() {
                return Some(selected);
            }
        }
    } else if cfg!(target_os = "macos") {
        let script = r#"POSIX path of (choose file with prompt "DeRBLX - Select a .rbxl or .rbxlx Place to Play")"#;
        if let Ok(out) = Command::new("osascript").args(["-e", script]).output() {
            let selected = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !selected.is_empty() && Path::new(&selected).exists() {
                return Some(selected);
            }
        }
    } else {
        if let Ok(out) = Command::new("zenity")
            .args([
                "--file-selection",
                "--title=DeRBLX - Select a .rbxl or .rbxlx Place to Play",
                "--file-filter=Roblox Places (*.rbxl *.rbxlx *.rbxm *.rbxmx) | *.rbxl *.rbxlx *.rbxm *.rbxmx",
            ])
            .output()
        {
            let selected = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !selected.is_empty() && Path::new(&selected).exists() {
                return Some(selected);
            }
        }
        if let Ok(out) = Command::new("kdialog")
            .args([
                "--getopenfilename",
                ".",
                "*.rbxl *.rbxlx *.rbxm *.rbxmx | Roblox Places",
            ])
            .output()
        {
            let selected = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !selected.is_empty() && Path::new(&selected).exists() {
                return Some(selected);
            }
        }
    }
    None
}

/// One-click helper: parses any `.rbxl`, `.rbxlx`, `.rbxm`, or `.rbxmx` file from disk,
/// resets and populates the `DataModel`, builds the interactive CoreGui Playbar & Place Launcher,
/// executes all place Luau scripts, and starts the live simulation immediately.
pub fn load_and_play_place<P: AsRef<Path>>(
    datamodel: &Arc<Mutex<DataModel>>,
    path: P,
) -> Result<LoadedPlaceSummary, String> {
    let path_ref = path.as_ref();
    let path_str = path_ref.to_string_lossy().to_string();
    let doc = RbxlxParser::parse_file(path_ref)
        .map_err(|e| format!("Failed to parse '{}': {}", path_str, e))?;

    let file_name = path_ref
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(&path_str)
        .to_string();
    let format = path_ref
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("rbxlx")
        .to_ascii_uppercase();

    let (top_level_items, total_instances, part_count) = {
        let mut dm = datamodel.lock().map_err(|e| e.to_string())?;
        let preserved_auth = dm.asset_downloader.clone();
        let mut fresh_dm = DataModel::new();
        fresh_dm.asset_downloader = preserved_auth;
        let top_ids = fresh_dm.load_rbxlx(&doc);
        fresh_dm.place_launcher.active_place_path = Some(path_str.clone());
        fresh_dm.place_launcher.simulation_paused = false;
        fresh_dm.place_launcher.launcher_modal_open = false;
        fresh_dm.place_launcher.refresh_places();
        fresh_dm.place_launcher.status_message = format!(
            "PLAYING: {} ({} PARTS)",
            file_name.to_ascii_uppercase(),
            fresh_dm.workspace.parts.len()
        );
        fresh_dm.rebuild_launcher_ui();
        let summary_counts = (
            top_ids.len(),
            fresh_dm.tree.len(),
            fresh_dm.workspace.parts.len(),
        );
        *dm = fresh_dm;
        summary_counts
    };

    let mut vm = LuauRuntime::new(Arc::clone(datamodel));
    let script_results = vm.run_place_scripts();
    let mut scripts_executed = 0usize;
    let mut script_errors = Vec::new();

    for (script_name, res) in script_results {
        match res {
            Ok(_) => scripts_executed += 1,
            Err(err) => script_errors.push(format!("{}: {}", script_name, err)),
        }
    }

    if let Ok(mut dm) = datamodel.lock() {
        dm.rebuild_launcher_ui();
        dm.step_ui();
    }

    Ok(LoadedPlaceSummary {
        path: path_str,
        name: file_name,
        format,
        top_level_items,
        total_instances,
        part_count,
        scripts_executed,
        script_errors,
    })
}

/// Processes a UI click at `(x, y)` on `datamodel`, automatically executing any triggered
/// CoreGui Playbar / Place Launcher button action (Play/Pause, Restart, Place Switch, or Native File Dialog).
pub fn handle_window_or_ui_click(
    datamodel: &Arc<Mutex<DataModel>>,
    x: f32,
    y: f32,
) -> (Option<InstanceId>, LauncherAction, Option<Result<LoadedPlaceSummary, String>>) {
    let (clicked_id, action) = {
        let Ok(mut dm) = datamodel.lock() else {
            return (None, LauncherAction::None, None);
        };
        dm.click_ui_with_launcher(x, y)
    };

    match &action {
        LauncherAction::LoadPlace { path } => {
            let res = load_and_play_place(datamodel, path);
            (clicked_id, action, Some(res))
        }
        LauncherAction::OpenNativeFileDialog => {
            if let Some(chosen_path) = open_native_file_dialog() {
                let load_action = LauncherAction::LoadPlace {
                    path: chosen_path.clone(),
                };
                let res = load_and_play_place(datamodel, &chosen_path);
                (clicked_id, load_action, Some(res))
            } else {
                // If native dialog was canceled or unavailable in headless mode, open the in-window Place Menu
                if let Ok(mut dm) = datamodel.lock() {
                    dm.place_launcher.refresh_places();
                    dm.place_launcher.launcher_modal_open = true;
                    dm.rebuild_launcher_ui();
                    dm.step_ui();
                }
                (
                    clicked_id,
                    LauncherAction::ToggledMenu { open: true },
                    None,
                )
            }
        }
        _ => (clicked_id, action, None),
    }
}

impl DataModel {
    /// Builds or refreshes the CoreGui Top-Right Playbar & One-Click Place Launcher modal inside `InstanceTree`.
    pub fn rebuild_launcher_ui(&mut self) {
        if let Some(old_sg) = self.place_launcher.screen_gui_id.take() {
            self.tree.destroy_instance(old_sg);
        }
        self.place_launcher.btn_open_file_id = None;
        self.place_launcher.btn_play_pause_id = None;
        self.place_launcher.btn_restart_id = None;
        self.place_launcher.btn_toggle_modal_id = None;
        self.place_launcher.modal_frame_id = None;
        self.place_launcher.modal_browse_btn_id = None;
        self.place_launcher.modal_close_btn_id = None;
        self.place_launcher.place_card_buttons.clear();

        let root_id = self.tree.root_id();
        let sg_id = self
            .tree
            .create_instance("ScreenGui", "DeRBLXCoreLauncherGui", Some(root_id));
        self.set_property(sg_id, "Enabled", PropertyValue::Bool(true));
        self.set_property(sg_id, "IgnoreGuiInset", PropertyValue::Bool(true));
        self.set_property(sg_id, "DisplayOrder", PropertyValue::Int(10000));
        self.place_launcher.screen_gui_id = Some(sg_id);

        // 1. Top-Right One-Click Playbar Dock
        let bar_id = self.tree.create_instance("Frame", "TopPlaybar", Some(sg_id));
        self.set_property(
            bar_id,
            "Position",
            PropertyValue::UDim2(UDim2::new(1.0, -652, 0.0, 10)),
        );
        self.set_property(
            bar_id,
            "Size",
            PropertyValue::UDim2(UDim2::new(0.0, 640, 0.0, 44)),
        );
        self.set_property(
            bar_id,
            "BackgroundColor3",
            PropertyValue::Color3(Color3::from_rgb(17, 24, 39)),
        );
        self.set_property(bar_id, "BackgroundTransparency", PropertyValue::Float(0.08));
        self.set_property(bar_id, "ZIndex", PropertyValue::Int(100));

        let bar_corner = self.tree.create_instance("UICorner", "UICorner", Some(bar_id));
        self.set_property(bar_corner, "CornerRadius", PropertyValue::UDim(UDim::new(0.0, 8)));

        let bar_stroke = self.tree.create_instance("UIStroke", "UIStroke", Some(bar_id));
        self.set_property(bar_stroke, "Thickness", PropertyValue::Float(1.5));
        self.set_property(
            bar_stroke,
            "Color",
            PropertyValue::Color3(Color3::from_rgb(59, 130, 246)),
        );

        // Button 1: OPEN .RBXL / .RBXLX
        let btn_open = self
            .tree
            .create_instance("TextButton", "BtnOpenPlaceFile", Some(bar_id));
        self.set_property(
            btn_open,
            "Position",
            PropertyValue::UDim2(UDim2::new(0.0, 8, 0.0, 6)),
        );
        self.set_property(
            btn_open,
            "Size",
            PropertyValue::UDim2(UDim2::new(0.0, 180, 0.0, 32)),
        );
        self.set_property(
            btn_open,
            "BackgroundColor3",
            PropertyValue::Color3(Color3::from_rgb(37, 99, 235)),
        );
        self.set_property(
            btn_open,
            "Text",
            PropertyValue::String("OPEN .RBXL/.RBXLX".to_string()),
        );
        self.set_property(
            btn_open,
            "TextColor3",
            PropertyValue::Color3(Color3::WHITE),
        );
        self.set_property(btn_open, "TextSize", PropertyValue::Float(11.0));
        self.set_property(btn_open, "ZIndex", PropertyValue::Int(101));
        let c1 = self
            .tree
            .create_instance("UICorner", "UICorner", Some(btn_open));
        self.set_property(c1, "CornerRadius", PropertyValue::UDim(UDim::new(0.0, 6)));
        self.place_launcher.btn_open_file_id = Some(btn_open);

        // Button 2: PLAY / PAUSE
        let is_paused = self.place_launcher.simulation_paused;
        let btn_play = self
            .tree
            .create_instance("TextButton", "BtnPlayPause", Some(bar_id));
        self.set_property(
            btn_play,
            "Position",
            PropertyValue::UDim2(UDim2::new(0.0, 196, 0.0, 6)),
        );
        self.set_property(
            btn_play,
            "Size",
            PropertyValue::UDim2(UDim2::new(0.0, 136, 0.0, 32)),
        );
        self.set_property(
            btn_play,
            "BackgroundColor3",
            PropertyValue::Color3(if is_paused {
                Color3::from_rgb(217, 119, 6)
            } else {
                Color3::from_rgb(16, 185, 129)
            }),
        );
        self.set_property(
            btn_play,
            "Text",
            PropertyValue::String(if is_paused {
                "> PLAY PLACE".to_string()
            } else {
                "|| PAUSE".to_string()
            }),
        );
        self.set_property(
            btn_play,
            "TextColor3",
            PropertyValue::Color3(Color3::WHITE),
        );
        self.set_property(btn_play, "TextSize", PropertyValue::Float(11.0));
        self.set_property(btn_play, "ZIndex", PropertyValue::Int(101));
        let c2 = self
            .tree
            .create_instance("UICorner", "UICorner", Some(btn_play));
        self.set_property(c2, "CornerRadius", PropertyValue::UDim(UDim::new(0.0, 6)));
        self.place_launcher.btn_play_pause_id = Some(btn_play);

        // Button 3: RESTART PLACE
        let btn_restart = self
            .tree
            .create_instance("TextButton", "BtnRestartPlace", Some(bar_id));
        self.set_property(
            btn_restart,
            "Position",
            PropertyValue::UDim2(UDim2::new(0.0, 340, 0.0, 6)),
        );
        self.set_property(
            btn_restart,
            "Size",
            PropertyValue::UDim2(UDim2::new(0.0, 130, 0.0, 32)),
        );
        self.set_property(
            btn_restart,
            "BackgroundColor3",
            PropertyValue::Color3(Color3::from_rgb(51, 65, 85)),
        );
        self.set_property(
            btn_restart,
            "Text",
            PropertyValue::String("RESTART".to_string()),
        );
        self.set_property(
            btn_restart,
            "TextColor3",
            PropertyValue::Color3(Color3::WHITE),
        );
        self.set_property(btn_restart, "TextSize", PropertyValue::Float(11.0));
        self.set_property(btn_restart, "ZIndex", PropertyValue::Int(101));
        let c3 = self
            .tree
            .create_instance("UICorner", "UICorner", Some(btn_restart));
        self.set_property(c3, "CornerRadius", PropertyValue::UDim(UDim::new(0.0, 6)));
        self.place_launcher.btn_restart_id = Some(btn_restart);

        // Button 4: PLACES MENU (One-Click Place Switcher)
        let places_count = self.place_launcher.discovered_places.len();
        let modal_open = self.place_launcher.launcher_modal_open;
        let btn_menu = self
            .tree
            .create_instance("TextButton", "BtnPlacesMenu", Some(bar_id));
        self.set_property(
            btn_menu,
            "Position",
            PropertyValue::UDim2(UDim2::new(0.0, 478, 0.0, 6)),
        );
        self.set_property(
            btn_menu,
            "Size",
            PropertyValue::UDim2(UDim2::new(0.0, 154, 0.0, 32)),
        );
        self.set_property(
            btn_menu,
            "BackgroundColor3",
            PropertyValue::Color3(if modal_open {
                Color3::from_rgb(220, 38, 38)
            } else {
                Color3::from_rgb(99, 102, 241)
            }),
        );
        self.set_property(
            btn_menu,
            "Text",
            PropertyValue::String(if modal_open {
                "CLOSE MENU".to_string()
            } else {
                format!("PLACES ({})", places_count)
            }),
        );
        self.set_property(
            btn_menu,
            "TextColor3",
            PropertyValue::Color3(Color3::WHITE),
        );
        self.set_property(btn_menu, "TextSize", PropertyValue::Float(11.0));
        self.set_property(btn_menu, "ZIndex", PropertyValue::Int(101));
        let c4 = self
            .tree
            .create_instance("UICorner", "UICorner", Some(btn_menu));
        self.set_property(c4, "CornerRadius", PropertyValue::UDim(UDim::new(0.0, 6)));
        self.place_launcher.btn_toggle_modal_id = Some(btn_menu);

        // 2. Centered One-Click Place Selector Modal (when `launcher_modal_open == true`)
        if modal_open {
            let places = self.place_launcher.discovered_places.clone();
            let modal_h = (150 + (places.len().min(6) as i32) * 46).max(240);
            let modal_id =
                self.tree
                    .create_instance("Frame", "PlaceLauncherModal", Some(sg_id));
            self.set_property(
                modal_id,
                "Position",
                PropertyValue::UDim2(UDim2::new(0.5, -260, 0.5, -(modal_h / 2))),
            );
            self.set_property(
                modal_id,
                "Size",
                PropertyValue::UDim2(UDim2::new(0.0, 520, 0.0, modal_h)),
            );
            self.set_property(
                modal_id,
                "BackgroundColor3",
                PropertyValue::Color3(Color3::from_rgb(15, 23, 42)),
            );
            self.set_property(
                modal_id,
                "BackgroundTransparency",
                PropertyValue::Float(0.04),
            );
            self.set_property(modal_id, "ZIndex", PropertyValue::Int(110));

            let mc = self
                .tree
                .create_instance("UICorner", "UICorner", Some(modal_id));
            self.set_property(mc, "CornerRadius", PropertyValue::UDim(UDim::new(0.0, 12)));

            let ms = self
                .tree
                .create_instance("UIStroke", "UIStroke", Some(modal_id));
            self.set_property(ms, "Thickness", PropertyValue::Float(2.0));
            self.set_property(
                ms,
                "Color",
                PropertyValue::Color3(Color3::from_rgb(99, 102, 241)),
            );

            let header_id =
                self.tree
                    .create_instance("TextLabel", "LauncherHeader", Some(modal_id));
            self.set_property(
                header_id,
                "Position",
                PropertyValue::UDim2(UDim2::new(0.0, 16, 0.0, 12)),
            );
            self.set_property(
                header_id,
                "Size",
                PropertyValue::UDim2(UDim2::new(1.0, -32, 0.0, 28)),
            );
            self.set_property(
                header_id,
                "BackgroundTransparency",
                PropertyValue::Float(1.0),
            );
            self.set_property(
                header_id,
                "Text",
                PropertyValue::String("ONE-CLICK PLACE LAUNCHER (.RBXL / .RBXLX)".to_string()),
            );
            self.set_property(
                header_id,
                "TextColor3",
                PropertyValue::Color3(Color3::WHITE),
            );
            self.set_property(header_id, "TextSize", PropertyValue::Float(14.0));
            self.set_property(header_id, "ZIndex", PropertyValue::Int(111));

            let sub_id =
                self.tree
                    .create_instance("TextLabel", "LauncherSubHeader", Some(modal_id));
            self.set_property(
                sub_id,
                "Position",
                PropertyValue::UDim2(UDim2::new(0.0, 16, 0.0, 40)),
            );
            self.set_property(
                sub_id,
                "Size",
                PropertyValue::UDim2(UDim2::new(1.0, -32, 0.0, 20)),
            );
            self.set_property(sub_id, "BackgroundTransparency", PropertyValue::Float(1.0));
            self.set_property(
                sub_id,
                "Text",
                PropertyValue::String(
                    "CLICK ANY PLACE BELOW OR DRAG & DROP A FILE INTO WINDOW".to_string(),
                ),
            );
            self.set_property(
                sub_id,
                "TextColor3",
                PropertyValue::Color3(Color3::from_rgb(148, 163, 184)),
            );
            self.set_property(sub_id, "TextSize", PropertyValue::Float(10.0));
            self.set_property(sub_id, "ZIndex", PropertyValue::Int(111));

            for (idx, place) in places.iter().take(6).enumerate() {
                let y_offset = 68 + (idx as i32) * 46;
                let is_current = self
                    .place_launcher
                    .active_place_path
                    .as_deref()
                    .map(|p| p == place.path)
                    .unwrap_or(false);

                let card_btn = self.tree.create_instance(
                    "TextButton",
                    &format!("PlayPlaceBtn_{idx}"),
                    Some(modal_id),
                );
                self.set_property(
                    card_btn,
                    "Position",
                    PropertyValue::UDim2(UDim2::new(0.0, 16, 0.0, y_offset)),
                );
                self.set_property(
                    card_btn,
                    "Size",
                    PropertyValue::UDim2(UDim2::new(1.0, -32, 0.0, 38)),
                );
                self.set_property(
                    card_btn,
                    "BackgroundColor3",
                    PropertyValue::Color3(if is_current {
                        Color3::from_rgb(16, 185, 129)
                    } else if place.format == "RBXL" {
                        Color3::from_rgb(37, 99, 235)
                    } else {
                        Color3::from_rgb(79, 70, 229)
                    }),
                );
                let label = format!(
                    "> PLAY {} [{}]",
                    place.name.to_ascii_uppercase(),
                    place.format
                );
                self.set_property(card_btn, "Text", PropertyValue::String(label));
                self.set_property(
                    card_btn,
                    "TextColor3",
                    PropertyValue::Color3(Color3::WHITE),
                );
                self.set_property(card_btn, "TextSize", PropertyValue::Float(12.0));
                self.set_property(card_btn, "ZIndex", PropertyValue::Int(112));

                let cc = self
                    .tree
                    .create_instance("UICorner", "UICorner", Some(card_btn));
                self.set_property(cc, "CornerRadius", PropertyValue::UDim(UDim::new(0.0, 8)));

                self.place_launcher
                    .place_card_buttons
                    .push((card_btn, place.path.clone()));
            }

            let browse_y = modal_h - 52;
            let browse_btn = self.tree.create_instance(
                "TextButton",
                "BtnBrowseComputer",
                Some(modal_id),
            );
            self.set_property(
                browse_btn,
                "Position",
                PropertyValue::UDim2(UDim2::new(0.0, 16, 0.0, browse_y)),
            );
            self.set_property(
                browse_btn,
                "Size",
                PropertyValue::UDim2(UDim2::new(1.0, -32, 0.0, 38)),
            );
            self.set_property(
                browse_btn,
                "BackgroundColor3",
                PropertyValue::Color3(Color3::from_rgb(30, 41, 59)),
            );
            self.set_property(
                browse_btn,
                "Text",
                PropertyValue::String("BROWSE COMPUTER FOR .RBXL / .RBXLX...".to_string()),
            );
            self.set_property(
                browse_btn,
                "TextColor3",
                PropertyValue::Color3(Color3::from_rgb(96, 165, 250)),
            );
            self.set_property(browse_btn, "TextSize", PropertyValue::Float(11.0));
            self.set_property(browse_btn, "ZIndex", PropertyValue::Int(112));
            let bc = self
                .tree
                .create_instance("UICorner", "UICorner", Some(browse_btn));
            self.set_property(bc, "CornerRadius", PropertyValue::UDim(UDim::new(0.0, 8)));

            self.place_launcher.modal_frame_id = Some(modal_id);
            self.place_launcher.modal_browse_btn_id = Some(browse_btn);
        }
    }

    /// Dispatches a pointer click at `(x, y)` and also evaluates whether any CoreGui Playbar /
    /// One-Click Place Launcher button (or a place's `"PLAY SIMULATION"` button) was clicked.
    pub fn click_ui_with_launcher(&mut self, x: f32, y: f32) -> (Option<InstanceId>, LauncherAction) {
        let clicked = self.click_ui(x, y);
        let Some(hit_id) = clicked else {
            return (None, LauncherAction::None);
        };

        if Some(hit_id) == self.place_launcher.btn_open_file_id
            || Some(hit_id) == self.place_launcher.modal_browse_btn_id
        {
            return (clicked, LauncherAction::OpenNativeFileDialog);
        }

        if Some(hit_id) == self.place_launcher.btn_play_pause_id {
            self.place_launcher.simulation_paused = !self.place_launcher.simulation_paused;
            let paused = self.place_launcher.simulation_paused;
            self.rebuild_launcher_ui();
            self.step_ui();
            return (clicked, LauncherAction::ToggledPause { paused });
        }

        if Some(hit_id) == self.place_launcher.btn_restart_id {
            let path = self
                .place_launcher
                .active_place_path
                .clone()
                .or_else(|| {
                    self.place_launcher
                        .discovered_places
                        .first()
                        .map(|p| p.path.clone())
                });
            if let Some(target_path) = path {
                return (clicked, LauncherAction::LoadPlace { path: target_path });
            }
        }

        if Some(hit_id) == self.place_launcher.btn_toggle_modal_id
            || Some(hit_id) == self.place_launcher.modal_close_btn_id
        {
            self.place_launcher.refresh_places();
            self.place_launcher.launcher_modal_open = !self.place_launcher.launcher_modal_open;
            let open = self.place_launcher.launcher_modal_open;
            self.rebuild_launcher_ui();
            self.step_ui();
            return (clicked, LauncherAction::ToggledMenu { open });
        }

        for (btn_id, place_path) in &self.place_launcher.place_card_buttons {
            if *btn_id == hit_id {
                return (
                    clicked,
                    LauncherAction::LoadPlace {
                        path: place_path.clone(),
                    },
                );
            }
        }

        // Also support clicking any in-place "PLAY SIMULATION" button (such as in DemoPlace.rbxlx)
        if let Some(inst) = self.tree.get(hit_id) {
            if inst.class_name == "TextButton" {
                let text = inst
                    .get_property("Text")
                    .and_then(|v| v.into_string())
                    .unwrap_or_default();
                if text.eq_ignore_ascii_case("PLAY SIMULATION") {
                    self.place_launcher.simulation_paused = false;
                    self.rebuild_launcher_ui();
                    self.step_ui();
                    return (clicked, LauncherAction::ToggledPause { paused: false });
                }
            }
        }

        (clicked, LauncherAction::None)
    }
}

/// Ensures `DemoPlace.rbxl` exists alongside `DemoPlace.rbxlx` and returns the best default
/// place path in the current workspace if one exists.
pub fn default_place_path() -> Option<PathBuf> {
    let places = discover_place_files();
    places.first().map(|p| PathBuf::from(&p.path))
}
