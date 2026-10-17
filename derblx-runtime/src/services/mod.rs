pub mod chat;
pub mod collection_service;
pub mod commerce;
pub mod datastore;
pub mod debris;
pub mod gameplay_and_utility;
pub mod http_service;
pub mod input;
pub mod lighting;
pub mod pathfinding;
pub mod physics_service;
pub mod players;
pub mod replicated;
pub mod run_service;
pub mod server;
pub mod sound_service;
pub mod starter;
pub mod teams;
pub mod teleport;
pub mod tween_service;
pub mod workspace;

pub use chat::{Chat, TextChannel, TextChatCommand, TextChatMessage, TextChatService};
pub use collection_service::CollectionService;
pub use commerce::{BadgeInfo, BadgeService, MarketplaceService, ProductInfo, PurchaseDecision};
pub use datastore::{
    DataStoreEntry, DataStoreService, GlobalDataStore, MemoryStoreService, OrderedDataStore,
};
pub use debris::Debris;
pub use gameplay_and_utility::{
    AnalyticsService, AssetService, ChangeHistoryService, GuiService, InsertService,
    LocalizationService, LogEntry, LogService, MessagingService, PolicyInfo, PolicyService,
    ProximityPromptData, ProximityPromptService, Selection,
};
pub use http_service::{HttpMethod, HttpRequest, HttpResponse, HttpService};
pub use input::{BoundAction, ContextActionService, UserInputService};
pub use lighting::{Atmosphere, Lighting, LightingTechnology, Sky};
pub use pathfinding::{AgentParameters, Path, PathfindingService};
pub use physics_service::PhysicsService;
pub use players::{Player, Players};
pub use replicated::{
    BindableEvent, BindableFunction, RemoteEvent, RemoteFunction, ReplicatedFirst,
    ReplicatedStorage,
};
pub use run_service::{RenderPriority, RunService};
pub use server::{ServerScriptService, ServerStorage};
pub use sound_service::{SoundData, SoundGroup, SoundService};
pub use starter::{
    StarterCharacterScripts, StarterGui, StarterPack, StarterPlayer, StarterPlayerScripts,
    ToolData,
};
pub use teams::{Team, Teams};
pub use teleport::{TeleportOptions, TeleportResult, TeleportService};
pub use tween_service::{Tween, TweenService};
pub use workspace::{
    PhysicsSteppingMethod, ROBLOX_INTERNAL_PHYSICS_HZ, ROBLOX_INTERNAL_SUBSTEP_DT,
    ROBLOX_RESTITUTION_VELOCITY_THRESHOLD, SimulatedPart, SpringConstraintSim, VectorForceSim,
    WeldConstraintSim, Workspace,
};

use crate::types::{InstanceId, PropertyValue};

pub trait RobloxService {
    fn service_name(&self) -> &'static str;
    fn instance_id(&self) -> InstanceId;
    fn get_service_property(&self, prop: &str) -> Option<PropertyValue>;
    fn set_service_property(&mut self, prop: &str, value: PropertyValue) -> bool;
}

pub const ALL_SERVICE_NAMES: &[&str] = &[
    "Workspace",
    "Players",
    "Lighting",
    "ReplicatedStorage",
    "ReplicatedFirst",
    "ServerScriptService",
    "ServerStorage",
    "StarterGui",
    "StarterPack",
    "StarterPlayer",
    "StarterPlayerScripts",
    "StarterCharacterScripts",
    "RunService",
    "TweenService",
    "UserInputService",
    "ContextActionService",
    "SoundService",
    "PhysicsService",
    "CollectionService",
    "Debris",
    "DataStoreService",
    "MemoryStoreService",
    "HttpService",
    "PathfindingService",
    "Teams",
    "TextChatService",
    "Chat",
    "MarketplaceService",
    "BadgeService",
    "TeleportService",
    "ProximityPromptService",
    "GuiService",
    "MessagingService",
    "LogService",
    "LocalizationService",
    "PolicyService",
    "AnalyticsService",
    "AssetService",
    "InsertService",
    "Selection",
    "ChangeHistoryService",
];

pub fn normalize_service_name(name: &str) -> &str {
    match name {
        "game.Workspace" | "workspace" => "Workspace",
        "Run Service" => "RunService",
        "UserInput" => "UserInputService",
        _ => name,
    }
}
