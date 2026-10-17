use crate::instance::InstanceTree;
use crate::services::*;
use crate::signal::RBXScriptSignal;
use crate::types::{CFrame, Color3, InstanceId, PropertyValue, Vector2, Vector3};
use crate::ui_renderer::{SoftwareFramebuffer, UiDrawCommand, UiRenderer};
use derblx_parser::{ParsedInstance, ParsedProperty, RbxlxDocument};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct DataModel {
    pub place_id: i64,
    pub game_id: i64,
    pub job_id: String,
    pub creator_id: i64,
    pub place_version: i32,
    pub private_server_id: String,
    pub private_server_owner_id: i64,
    pub is_loaded: bool,
    pub tree: InstanceTree,
    service_ids: HashMap<String, InstanceId>,

    // Core & Gameplay Services
    pub workspace: Workspace,
    pub players: Players,
    pub lighting: Lighting,
    pub replicated_storage: ReplicatedStorage,
    pub replicated_first: ReplicatedFirst,
    pub server_script_service: ServerScriptService,
    pub server_storage: ServerStorage,
    pub starter_gui: StarterGui,
    pub starter_pack: StarterPack,
    pub starter_player: StarterPlayer,
    pub starter_player_scripts: StarterPlayerScripts,
    pub starter_character_scripts: StarterCharacterScripts,
    pub run_service: RunService,
    pub tween_service: TweenService,
    pub user_input_service: UserInputService,
    pub context_action_service: ContextActionService,
    pub sound_service: SoundService,
    pub physics_service: PhysicsService,
    pub collection_service: CollectionService,
    pub debris: Debris,
    pub data_store_service: DataStoreService,
    pub memory_store_service: MemoryStoreService,
    pub http_service: HttpService,
    pub pathfinding_service: PathfindingService,
    pub teams: Teams,
    pub text_chat_service: TextChatService,
    pub chat: Chat,
    pub marketplace_service: MarketplaceService,
    pub badge_service: BadgeService,
    pub teleport_service: TeleportService,
    pub proximity_prompt_service: ProximityPromptService,
    pub gui_service: GuiService,
    pub messaging_service: MessagingService,
    pub log_service: LogService,
    pub localization_service: LocalizationService,
    pub policy_service: PolicyService,
    pub analytics_service: AnalyticsService,
    pub asset_service: AssetService,
    pub insert_service: InsertService,
    pub selection: Selection,
    pub change_history_service: ChangeHistoryService,
    pub ui_renderer: UiRenderer,

    pub loaded: RBXScriptSignal<()>,
    pub service_added: RBXScriptSignal<InstanceId>,
    close_callbacks: Vec<Arc<Mutex<Box<dyn FnMut() + Send + 'static>>>>,
}

impl std::fmt::Debug for DataModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DataModel")
            .field("place_id", &self.place_id)
            .field("game_id", &self.game_id)
            .field("job_id", &self.job_id)
            .field("services_count", &self.service_ids.len())
            .field("instances_count", &self.tree.len())
            .finish()
    }
}

impl Default for DataModel {
    fn default() -> Self {
        Self::new()
    }
}

impl DataModel {
    pub fn new() -> Self {
        let mut tree = InstanceTree::new();
        let root_id = tree.root_id();
        let mut service_ids = HashMap::new();

        let mut make_svc = |tree: &mut InstanceTree, name: &str, parent: InstanceId| -> InstanceId {
            let id = tree.create_instance(name, name, Some(parent));
            service_ids.insert(name.to_string(), id);
            id
        };

        let ws_id = make_svc(&mut tree, "Workspace", root_id);
        let cam_id = tree.create_instance("Camera", "Camera", Some(ws_id));
        if let Some(ws_inst) = tree.get_mut(ws_id) {
            ws_inst.set_property("CurrentCamera", PropertyValue::InstanceRef(Some(cam_id)));
            ws_inst.set_property("Gravity", PropertyValue::Float(196.2));
        }

        let players_id = make_svc(&mut tree, "Players", root_id);
        let lighting_id = make_svc(&mut tree, "Lighting", root_id);
        let rep_storage_id = make_svc(&mut tree, "ReplicatedStorage", root_id);
        let rep_first_id = make_svc(&mut tree, "ReplicatedFirst", root_id);
        let sss_id = make_svc(&mut tree, "ServerScriptService", root_id);
        let ss_id = make_svc(&mut tree, "ServerStorage", root_id);
        let sgui_id = make_svc(&mut tree, "StarterGui", root_id);
        let spack_id = make_svc(&mut tree, "StarterPack", root_id);
        let splayer_id = make_svc(&mut tree, "StarterPlayer", root_id);
        let sps_id = make_svc(&mut tree, "StarterPlayerScripts", splayer_id);
        let scs_id = make_svc(&mut tree, "StarterCharacterScripts", splayer_id);
        let run_id = make_svc(&mut tree, "RunService", root_id);
        let tween_id = make_svc(&mut tree, "TweenService", root_id);
        let uis_id = make_svc(&mut tree, "UserInputService", root_id);
        let cas_id = make_svc(&mut tree, "ContextActionService", root_id);
        let sound_id = make_svc(&mut tree, "SoundService", root_id);
        let physics_id = make_svc(&mut tree, "PhysicsService", root_id);
        let collection_id = make_svc(&mut tree, "CollectionService", root_id);
        let debris_id = make_svc(&mut tree, "Debris", root_id);
        let ds_id = make_svc(&mut tree, "DataStoreService", root_id);
        let ms_id = make_svc(&mut tree, "MemoryStoreService", root_id);
        let http_id = make_svc(&mut tree, "HttpService", root_id);
        let path_id = make_svc(&mut tree, "PathfindingService", root_id);
        let teams_id = make_svc(&mut tree, "Teams", root_id);
        let tcs_id = make_svc(&mut tree, "TextChatService", root_id);
        let chat_id = make_svc(&mut tree, "Chat", root_id);
        let mps_id = make_svc(&mut tree, "MarketplaceService", root_id);
        let badge_id = make_svc(&mut tree, "BadgeService", root_id);
        let tp_id = make_svc(&mut tree, "TeleportService", root_id);
        let pps_id = make_svc(&mut tree, "ProximityPromptService", root_id);
        let gui_id = make_svc(&mut tree, "GuiService", root_id);
        let msg_id = make_svc(&mut tree, "MessagingService", root_id);
        let log_id = make_svc(&mut tree, "LogService", root_id);
        let loc_id = make_svc(&mut tree, "LocalizationService", root_id);
        let policy_id = make_svc(&mut tree, "PolicyService", root_id);
        let analytics_id = make_svc(&mut tree, "AnalyticsService", root_id);
        let asset_id = make_svc(&mut tree, "AssetService", root_id);
        let insert_id = make_svc(&mut tree, "InsertService", root_id);
        let sel_id = make_svc(&mut tree, "Selection", root_id);
        let chs_id = make_svc(&mut tree, "ChangeHistoryService", root_id);

        Self {
            place_id: 1818,
            game_id: 1001,
            job_id: "derblx-local-server-0001".to_string(),
            creator_id: 1,
            place_version: 1,
            private_server_id: String::new(),
            private_server_owner_id: 0,
            is_loaded: true,
            tree,
            service_ids,
            workspace: Workspace::new(ws_id, Some(cam_id)),
            players: Players::new(players_id),
            lighting: Lighting::new(lighting_id),
            replicated_storage: ReplicatedStorage::new(rep_storage_id),
            replicated_first: ReplicatedFirst::new(rep_first_id),
            server_script_service: ServerScriptService::new(sss_id),
            server_storage: ServerStorage::new(ss_id),
            starter_gui: StarterGui::new(sgui_id),
            starter_pack: StarterPack::new(spack_id),
            starter_player: StarterPlayer::new(splayer_id, sps_id, scs_id),
            starter_player_scripts: StarterPlayerScripts::new(sps_id),
            starter_character_scripts: StarterCharacterScripts::new(scs_id),
            run_service: RunService::new(run_id),
            tween_service: TweenService::new(tween_id),
            user_input_service: UserInputService::new(uis_id),
            context_action_service: ContextActionService::new(cas_id),
            sound_service: SoundService::new(sound_id),
            physics_service: PhysicsService::new(physics_id),
            collection_service: CollectionService::new(collection_id),
            debris: Debris::new(debris_id),
            data_store_service: DataStoreService::new(ds_id),
            memory_store_service: MemoryStoreService::new(ms_id),
            http_service: HttpService::new(http_id),
            pathfinding_service: PathfindingService::new(path_id),
            teams: Teams::new(teams_id),
            text_chat_service: TextChatService::new(tcs_id),
            chat: Chat::new(chat_id),
            marketplace_service: MarketplaceService::new(mps_id),
            badge_service: BadgeService::new(badge_id),
            teleport_service: TeleportService::new(tp_id),
            proximity_prompt_service: ProximityPromptService::new(pps_id),
            gui_service: GuiService::new(gui_id),
            messaging_service: MessagingService::new(msg_id),
            log_service: LogService::new(log_id),
            localization_service: LocalizationService::new(loc_id),
            policy_service: PolicyService::new(policy_id),
            analytics_service: AnalyticsService::new(analytics_id),
            asset_service: AssetService::new(asset_id),
            insert_service: InsertService::new(insert_id),
            selection: Selection::new(sel_id),
            change_history_service: ChangeHistoryService::new(chs_id),
            ui_renderer: UiRenderer::default(),
            loaded: RBXScriptSignal::new("Loaded"),
            service_added: RBXScriptSignal::new("ServiceAdded"),
            close_callbacks: Vec::new(),
        }
    }

    pub fn root_id(&self) -> InstanceId {
        self.tree.root_id()
    }

    pub fn is_loaded(&self) -> bool {
        self.is_loaded
    }

    pub fn get_service(&mut self, service_name: &str) -> Option<InstanceId> {
        let canonical = normalize_service_name(service_name);
        if let Some(&id) = self.service_ids.get(canonical) {
            return Some(id);
        }
        if ALL_SERVICE_NAMES.contains(&canonical) {
            let root = self.tree.root_id();
            let id = self.tree.create_instance(canonical, canonical, Some(root));
            self.service_ids.insert(canonical.to_string(), id);
            self.service_added.fire(id);
            return Some(id);
        }
        None
    }

    pub fn find_service(&self, service_name: &str) -> Option<InstanceId> {
        let canonical = normalize_service_name(service_name);
        self.service_ids.get(canonical).copied()
    }

    pub fn service_names(&self) -> Vec<&'static str> {
        ALL_SERVICE_NAMES.to_vec()
    }

    pub fn instance_new(&mut self, class_name: &str, parent: Option<InstanceId>) -> InstanceId {
        let id = self.tree.create_instance(class_name, class_name, parent);
        match class_name {
            "RemoteEvent" => {
                self.replicated_storage.register_remote_event(id, class_name);
            }
            "RemoteFunction" => {
                self.replicated_storage
                    .register_remote_function(id, class_name);
            }
            "BindableEvent" => {
                self.replicated_storage
                    .register_bindable_event(id, class_name);
            }
            "BindableFunction" => {
                self.replicated_storage
                    .register_bindable_function(id, class_name);
            }
            "Sound" => {
                self.sound_service.register_sound(id, class_name, "");
            }
            "ProximityPrompt" => {
                self.proximity_prompt_service.register_prompt(id, "Interact");
            }
            _ => {}
        }
        if self.tree.is_a(id, "BasePart")
            && parent
                .map(|p| p == self.workspace.instance_id || self.tree.is_descendant_of(p, self.workspace.instance_id))
                .unwrap_or(false)
        {
            self.workspace.sync_from_tree(&self.tree);
        }
        id
    }

    pub fn get_property(&self, instance_id: InstanceId, prop: &str) -> Option<PropertyValue> {
        if instance_id == self.tree.root_id() {
            match prop {
                "PlaceId" => return Some(PropertyValue::Int(self.place_id)),
                "GameId" => return Some(PropertyValue::Int(self.game_id)),
                "JobId" => return Some(PropertyValue::String(self.job_id.clone())),
                "CreatorId" => return Some(PropertyValue::Int(self.creator_id)),
                "PlaceVersion" => return Some(PropertyValue::Int(self.place_version as i64)),
                "Workspace" => return Some(PropertyValue::InstanceRef(Some(self.workspace.instance_id))),
                _ => {}
            }
        }
        if let Some(val) = self.get_service_property_by_id(instance_id, prop) {
            return Some(val);
        }
        self.tree.get(instance_id)?.get_property(prop)
    }

    pub fn set_property(
        &mut self,
        instance_id: InstanceId,
        prop: &str,
        value: PropertyValue,
    ) -> bool {
        if prop == "Parent" {
            if let PropertyValue::InstanceRef(new_parent) = value {
                let ok = self.tree.set_parent(instance_id, new_parent);
                self.workspace.sync_from_tree(&self.tree);
                return ok;
            }
        }
        let handled_by_service = self.set_service_property_by_id(instance_id, prop, value.clone());
        if let Some(inst) = self.tree.get_mut(instance_id) {
            inst.set_property(prop, value);
            if self.tree.is_a(instance_id, "BasePart") {
                self.workspace.sync_from_tree(&self.tree);
            }
            return true;
        }
        handled_by_service
    }

    fn get_service_property_by_id(&self, id: InstanceId, prop: &str) -> Option<PropertyValue> {
        let services: [&dyn RobloxService; 33] = [
            &self.workspace,
            &self.players,
            &self.lighting,
            &self.replicated_storage,
            &self.replicated_first,
            &self.server_script_service,
            &self.server_storage,
            &self.starter_gui,
            &self.starter_pack,
            &self.starter_player,
            &self.starter_player_scripts,
            &self.starter_character_scripts,
            &self.run_service,
            &self.tween_service,
            &self.user_input_service,
            &self.context_action_service,
            &self.sound_service,
            &self.physics_service,
            &self.collection_service,
            &self.debris,
            &self.data_store_service,
            &self.memory_store_service,
            &self.http_service,
            &self.pathfinding_service,
            &self.teams,
            &self.text_chat_service,
            &self.chat,
            &self.marketplace_service,
            &self.badge_service,
            &self.teleport_service,
            &self.proximity_prompt_service,
            &self.gui_service,
            &self.localization_service,
        ];
        for svc in services {
            if svc.instance_id() == id {
                return svc.get_service_property(prop);
            }
        }
        None
    }

    fn set_service_property_by_id(
        &mut self,
        id: InstanceId,
        prop: &str,
        value: PropertyValue,
    ) -> bool {
        if id == self.workspace.instance_id {
            return self.workspace.set_service_property(prop, value);
        }
        if id == self.players.instance_id {
            return self.players.set_service_property(prop, value);
        }
        if id == self.lighting.instance_id {
            return self.lighting.set_service_property(prop, value);
        }
        if id == self.server_script_service.instance_id {
            return self.server_script_service.set_service_property(prop, value);
        }
        if id == self.starter_gui.instance_id {
            return self.starter_gui.set_service_property(prop, value);
        }
        if id == self.starter_player.instance_id {
            return self.starter_player.set_service_property(prop, value);
        }
        if id == self.user_input_service.instance_id {
            return self.user_input_service.set_service_property(prop, value);
        }
        if id == self.sound_service.instance_id {
            return self.sound_service.set_service_property(prop, value);
        }
        if id == self.debris.instance_id {
            return self.debris.set_service_property(prop, value);
        }
        if id == self.data_store_service.instance_id {
            return self.data_store_service.set_service_property(prop, value);
        }
        if id == self.http_service.instance_id {
            return self.http_service.set_service_property(prop, value);
        }
        if id == self.pathfinding_service.instance_id {
            return self.pathfinding_service.set_service_property(prop, value);
        }
        if id == self.text_chat_service.instance_id {
            return self.text_chat_service.set_service_property(prop, value);
        }
        if id == self.chat.instance_id {
            return self.chat.set_service_property(prop, value);
        }
        if id == self.proximity_prompt_service.instance_id {
            return self.proximity_prompt_service.set_service_property(prop, value);
        }
        if id == self.gui_service.instance_id {
            return self.gui_service.set_service_property(prop, value);
        }
        if id == self.localization_service.instance_id {
            return self.localization_service.set_service_property(prop, value);
        }
        false
    }

    pub fn step(&mut self, dt: f64) {
        self.run_service.step_pre_physics(dt);
        self.workspace
            .step_physics_with_service(dt, &mut self.tree, Some(&self.physics_service));
        self.tween_service.step_tweens(dt, &mut self.tree);
        self.debris.step_debris(dt, &mut self.tree);
        self.sound_service.step_sounds(dt);
        self.step_ui();
        self.run_service.step_post_physics(dt);
    }

    /// Runs the 2D/3D-projected UI layout solver across all `ScreenGui`, `BillboardGui`, and
    /// `SurfaceGui` containers, updating `AbsolutePosition`, `AbsoluteSize`, `AbsoluteRotation`,
    /// and `AbsoluteContentSize` on the `InstanceTree` and rebuilding the draw command list.
    pub fn step_ui(&mut self) -> &[UiDrawCommand] {
        let (cam_cf, cam_fov, viewport) = self
            .workspace
            .current_camera
            .and_then(|cid| self.tree.get(cid))
            .map(|c| {
                let cf = c
                    .get_property("CFrame")
                    .and_then(|v| v.as_cframe())
                    .unwrap_or(CFrame::new(0.0, 10.0, 20.0));
                let fov = c
                    .get_property("FieldOfView")
                    .and_then(|v| v.as_f32())
                    .unwrap_or(70.0);
                let vp = c
                    .get_property("ViewportSize")
                    .and_then(|v| v.as_vector2())
                    .unwrap_or(Vector2::new(1920.0, 1080.0));
                (cf, fov, vp)
            })
            .unwrap_or((
                CFrame::new(0.0, 10.0, 20.0),
                70.0,
                Vector2::new(1920.0, 1080.0),
            ));

        let (top_inset, _) = self.gui_service.get_gui_inset();
        self.ui_renderer.viewport_size = viewport;
        self.ui_renderer.topbar_inset = top_inset;
        self.ui_renderer
            .layout_and_build_draw_list(&mut self.tree, cam_cf, cam_fov)
    }

    /// Returns all visible `GuiObject` instances at `(x, y)` in front-to-back Z-order.
    pub fn get_gui_objects_at_position(&mut self, x: f32, y: f32) -> Vec<InstanceId> {
        self.step_ui();
        self.ui_renderer.get_gui_objects_at_position(x, y)
    }

    /// Dispatches a pointer click at `(x, y)` to the top-most interactive `GuiButton` or `TextBox`.
    pub fn click_ui(&mut self, x: f32, y: f32) -> Option<InstanceId> {
        self.step_ui();
        self.ui_renderer.process_click(&self.tree, x, y)
    }

    /// Rasterizes the current UI draw list into an RGBA8 `SoftwareFramebuffer`.
    pub fn render_ui_framebuffer(&mut self, width: u32, height: u32) -> SoftwareFramebuffer {
        self.step_ui();
        self.ui_renderer.render_to_framebuffer(width, height)
    }

    pub fn bind_to_close<F>(&mut self, callback: F)
    where
        F: FnMut() + Send + 'static,
    {
        self.close_callbacks
            .push(Arc::new(Mutex::new(Box::new(callback))));
    }

    pub fn shutdown(&mut self) {
        self.run_service.stop();
        for cb in &self.close_callbacks {
            if let Ok(mut guard) = cb.lock() {
                (guard)();
            }
        }
    }

    pub fn load_rbxlx(&mut self, doc: &RbxlxDocument) -> Vec<InstanceId> {
        let mut top_ids = Vec::new();
        for item in &doc.items {
            let id = self.import_parsed_item(item, self.tree.root_id());
            top_ids.push(id);
        }
        self.workspace.sync_from_tree(&self.tree);
        self.is_loaded = true;
        self.loaded.fire(());
        top_ids
    }

    fn import_parsed_item(&mut self, parsed: &ParsedInstance, parent_id: InstanceId) -> InstanceId {
        let target_id = if parent_id == self.tree.root_id() {
            if let Some(existing_svc) = self.find_service(&parsed.class_name) {
                existing_svc
            } else {
                self.instance_new(&parsed.class_name, Some(parent_id))
            }
        } else {
            self.instance_new(&parsed.class_name, Some(parent_id))
        };

        for (prop_name, parsed_val) in &parsed.properties {
            let val = convert_parsed_property(parsed_val);
            self.set_property(target_id, prop_name, val);
        }

        if parsed.class_name == "Script" && parent_id == self.server_script_service.instance_id {
            let name = self
                .tree
                .get(target_id)
                .map(|i| i.name.clone())
                .unwrap_or_else(|| "Script".to_string());
            let source = self
                .tree
                .get(target_id)
                .and_then(|i| i.get_property("Source"))
                .and_then(|v| v.as_str().map(|s| s.to_string()))
                .unwrap_or_default();
            let disabled = self
                .tree
                .get(target_id)
                .and_then(|i| i.get_property("Disabled"))
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            self.server_script_service.scripts.insert(
                target_id,
                crate::services::server::ServerScriptEntry {
                    instance_id: target_id,
                    name,
                    source,
                    enabled: !disabled,
                    run_count: 0,
                },
            );
        }

        for child in &parsed.children {
            self.import_parsed_item(child, target_id);
        }

        target_id
    }
}

fn convert_parsed_property(prop: &ParsedProperty) -> PropertyValue {
    match prop {
        ParsedProperty::String(s) | ParsedProperty::ProtectedString(s) => {
            PropertyValue::String(s.clone())
        }
        ParsedProperty::Bool(b) => PropertyValue::Bool(*b),
        ParsedProperty::Int(i) => PropertyValue::Int(*i),
        ParsedProperty::Float(f) => PropertyValue::Float(*f),
        ParsedProperty::Token(t) => PropertyValue::Int(*t as i64),
        ParsedProperty::Ref(_) => PropertyValue::Nil,
        ParsedProperty::Vector2(x, y) => PropertyValue::Vector2(Vector2::new(*x, *y)),
        ParsedProperty::Vector3(x, y, z) => PropertyValue::Vector3(Vector3::new(*x, *y, *z)),
        ParsedProperty::Color3(r, g, b) => PropertyValue::Color3(Color3::new(*r, *g, *b)),
        ParsedProperty::CFrame { position, rotation } => PropertyValue::CFrame(CFrame {
            position: Vector3::new(position.0, position.1, position.2),
            rotation: *rotation,
        }),
    }
}
