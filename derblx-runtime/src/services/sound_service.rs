use crate::services::RobloxService;
use crate::signal::RBXScriptSignal;
use crate::types::{CFrame, InstanceId, PropertyValue, ReverbType};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct SoundGroup {
    pub instance_id: InstanceId,
    pub name: String,
    pub volume: f32,
    pub muted: bool,
}

#[derive(Debug, Clone)]
pub struct SoundData {
    pub instance_id: InstanceId,
    pub name: String,
    pub sound_id: String,
    pub volume: f32,
    pub playback_speed: f32,
    pub looped: bool,
    pub playing: bool,
    pub is_loaded: bool,
    pub time_position: f64,
    pub time_length: f64,
    pub rolloff_max_distance: f32,
    pub rolloff_min_distance: f32,
    pub sound_group: Option<InstanceId>,
    pub ended: RBXScriptSignal<String>,
    pub did_loop: RBXScriptSignal<(String, i32)>,
    pub loop_count: i32,
}

impl SoundData {
    pub fn new(
        instance_id: InstanceId,
        name: impl Into<String>,
        sound_id: impl Into<String>,
    ) -> Self {
        Self {
            instance_id,
            name: name.into(),
            sound_id: sound_id.into(),
            volume: 0.5,
            playback_speed: 1.0,
            looped: false,
            playing: false,
            is_loaded: true,
            time_position: 0.0,
            time_length: 10.0,
            rolloff_max_distance: 10000.0,
            rolloff_min_distance: 10.0,
            sound_group: None,
            ended: RBXScriptSignal::new("Ended"),
            did_loop: RBXScriptSignal::new("DidLoop"),
            loop_count: 0,
        }
    }

    pub fn play(&mut self) {
        self.time_position = 0.0;
        self.playing = true;
    }

    pub fn resume(&mut self) {
        self.playing = true;
    }

    pub fn pause(&mut self) {
        self.playing = false;
    }

    pub fn stop(&mut self) {
        self.playing = false;
        self.time_position = 0.0;
    }
}

#[derive(Debug, Clone)]
pub struct SoundService {
    pub instance_id: InstanceId,
    pub ambient_reverb: ReverbType,
    pub distance_factor: f32,
    pub doppler_scale: f32,
    pub rolloff_scale: f32,
    pub respect_filtering_enabled: bool,
    pub listener_cframe: CFrame,
    pub sounds: HashMap<InstanceId, SoundData>,
    pub sound_groups: HashMap<InstanceId, SoundGroup>,
}

impl SoundService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            ambient_reverb: ReverbType::NoReverb,
            distance_factor: 3.33,
            doppler_scale: 1.0,
            rolloff_scale: 1.0,
            respect_filtering_enabled: true,
            listener_cframe: CFrame::IDENTITY,
            sounds: HashMap::new(),
            sound_groups: HashMap::new(),
        }
    }

    pub fn register_sound(
        &mut self,
        instance_id: InstanceId,
        name: impl Into<String>,
        sound_id: impl Into<String>,
    ) -> &mut SoundData {
        self.sounds
            .entry(instance_id)
            .or_insert_with(|| SoundData::new(instance_id, name, sound_id))
    }

    pub fn play_local_sound(&mut self, sound_instance_id: InstanceId) -> bool {
        if let Some(sound) = self.sounds.get_mut(&sound_instance_id) {
            sound.play();
            true
        } else {
            false
        }
    }

    pub fn set_listener(&mut self, cframe: CFrame) {
        self.listener_cframe = cframe;
    }

    pub fn get_listener(&self) -> CFrame {
        self.listener_cframe
    }

    pub fn step_sounds(&mut self, dt: f64) {
        for sound in self.sounds.values_mut() {
            if !sound.playing {
                continue;
            }
            sound.time_position += dt * (sound.playback_speed as f64);
            if sound.time_length > 0.0 && sound.time_position >= sound.time_length {
                if sound.looped {
                    sound.time_position %= sound.time_length;
                    sound.loop_count += 1;
                    sound
                        .did_loop
                        .fire((sound.sound_id.clone(), sound.loop_count));
                } else {
                    sound.playing = false;
                    sound.time_position = 0.0;
                    sound.ended.fire(sound.sound_id.clone());
                }
            }
        }
    }
}

impl RobloxService for SoundService {
    fn service_name(&self) -> &'static str {
        "SoundService"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, prop: &str) -> Option<PropertyValue> {
        match prop {
            "AmbientReverb" => Some(PropertyValue::String(format!("{:?}", self.ambient_reverb))),
            "DistanceFactor" => Some(PropertyValue::Float(self.distance_factor as f64)),
            "DopplerScale" => Some(PropertyValue::Float(self.doppler_scale as f64)),
            "RolloffScale" => Some(PropertyValue::Float(self.rolloff_scale as f64)),
            "RespectFilteringEnabled" => {
                Some(PropertyValue::Bool(self.respect_filtering_enabled))
            }
            _ => None,
        }
    }

    fn set_service_property(&mut self, prop: &str, value: PropertyValue) -> bool {
        match prop {
            "DistanceFactor" => {
                if let Some(f) = value.as_f32() {
                    self.distance_factor = f;
                    return true;
                }
            }
            "DopplerScale" => {
                if let Some(f) = value.as_f32() {
                    self.doppler_scale = f;
                    return true;
                }
            }
            "RolloffScale" => {
                if let Some(f) = value.as_f32() {
                    self.rolloff_scale = f;
                    return true;
                }
            }
            "RespectFilteringEnabled" => {
                if let Some(b) = value.as_bool() {
                    self.respect_filtering_enabled = b;
                    return true;
                }
            }
            _ => {}
        }
        false
    }
}
