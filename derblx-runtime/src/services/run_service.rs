use crate::services::RobloxService;
use crate::signal::RBXScriptSignal;
use crate::types::{InstanceId, PropertyValue};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RenderPriority {
    First = 0,
    Input = 100,
    Camera = 200,
    Character = 300,
    Last = 2000,
}

#[derive(Clone)]
struct RenderStepBinding {
    name: String,
    priority: i32,
    callback: Arc<Mutex<Box<dyn FnMut(f64) + Send + 'static>>>,
}

impl std::fmt::Debug for RenderStepBinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RenderStepBinding")
            .field("name", &self.name)
            .field("priority", &self.priority)
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct RunService {
    pub instance_id: InstanceId,
    pub is_running: bool,
    pub is_client: bool,
    pub is_server: bool,
    pub is_studio: bool,
    pub frame_count: u64,
    pub elapsed_time: f64,
    pub last_delta_time: f64,
    render_step_bindings: Vec<RenderStepBinding>,
    pub heartbeat: RBXScriptSignal<f64>,
    pub render_stepped: RBXScriptSignal<f64>,
    pub stepped: RBXScriptSignal<(f64, f64)>,
    pub pre_render: RBXScriptSignal<f64>,
    pub pre_animation: RBXScriptSignal<f64>,
    pub pre_simulation: RBXScriptSignal<f64>,
    pub post_simulation: RBXScriptSignal<f64>,
}

impl RunService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            is_running: true,
            is_client: true,
            is_server: true,
            is_studio: false,
            frame_count: 0,
            elapsed_time: 0.0,
            last_delta_time: 0.0,
            render_step_bindings: Vec::new(),
            heartbeat: RBXScriptSignal::new("Heartbeat"),
            render_stepped: RBXScriptSignal::new("RenderStepped"),
            stepped: RBXScriptSignal::new("Stepped"),
            pre_render: RBXScriptSignal::new("PreRender"),
            pre_animation: RBXScriptSignal::new("PreAnimation"),
            pre_simulation: RBXScriptSignal::new("PreSimulation"),
            post_simulation: RBXScriptSignal::new("PostSimulation"),
        }
    }

    pub fn is_client(&self) -> bool {
        self.is_client
    }

    pub fn is_server(&self) -> bool {
        self.is_server
    }

    pub fn is_studio(&self) -> bool {
        self.is_studio
    }

    pub fn is_running(&self) -> bool {
        self.is_running
    }

    pub fn is_run_mode(&self) -> bool {
        self.is_running && self.is_studio
    }

    pub fn run(&mut self) {
        self.is_running = true;
    }

    pub fn pause(&mut self) {
        self.is_running = false;
    }

    pub fn stop(&mut self) {
        self.is_running = false;
        self.frame_count = 0;
        self.elapsed_time = 0.0;
    }

    pub fn bind_to_render_step<F>(&mut self, name: impl Into<String>, priority: i32, callback: F)
    where
        F: FnMut(f64) + Send + 'static,
    {
        let name = name.into();
        self.unbind_from_render_step(&name);
        self.render_step_bindings.push(RenderStepBinding {
            name,
            priority,
            callback: Arc::new(Mutex::new(Box::new(callback))),
        });
        self.render_step_bindings.sort_by_key(|b| b.priority);
    }

    pub fn unbind_from_render_step(&mut self, name: &str) -> bool {
        let before = self.render_step_bindings.len();
        self.render_step_bindings.retain(|b| b.name != name);
        self.render_step_bindings.len() != before
    }

    pub fn bound_render_step_names(&self) -> Vec<String> {
        self.render_step_bindings
            .iter()
            .map(|b| b.name.clone())
            .collect()
    }

    pub fn step_pre_physics(&mut self, dt: f64) {
        if !self.is_running {
            return;
        }
        self.frame_count += 1;
        self.elapsed_time += dt;
        self.last_delta_time = dt;

        if self.is_client {
            for binding in &self.render_step_bindings {
                if let Ok(mut cb) = binding.callback.lock() {
                    (cb)(dt);
                }
            }
            self.pre_render.fire(dt);
            self.render_stepped.fire(dt);
        }

        self.pre_animation.fire(dt);
        self.pre_simulation.fire(dt);
        self.stepped.fire((self.elapsed_time, dt));
    }

    pub fn step_post_physics(&mut self, dt: f64) {
        if !self.is_running {
            return;
        }
        self.post_simulation.fire(dt);
        self.heartbeat.fire(dt);
    }
}

impl RobloxService for RunService {
    fn service_name(&self) -> &'static str {
        "RunService"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, prop: &str) -> Option<PropertyValue> {
        match prop {
            "IsRunning" => Some(PropertyValue::Bool(self.is_running)),
            "IsClient" => Some(PropertyValue::Bool(self.is_client)),
            "IsServer" => Some(PropertyValue::Bool(self.is_server)),
            "IsStudio" => Some(PropertyValue::Bool(self.is_studio)),
            _ => None,
        }
    }

    fn set_service_property(&mut self, _prop: &str, _value: PropertyValue) -> bool {
        false
    }
}
