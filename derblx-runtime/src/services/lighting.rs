use crate::services::RobloxService;
use crate::signal::RBXScriptSignal;
use crate::types::{Color3, InstanceId, PropertyValue, Vector3};
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LightingTechnology {
    Legacy,
    Voxel,
    Compatibility,
    ShadowMap,
    Future,
}

impl Default for LightingTechnology {
    fn default() -> Self {
        Self::ShadowMap
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Atmosphere {
    pub density: f32,
    pub offset: f32,
    pub color: Color3,
    pub decay: Color3,
    pub glare: f32,
    pub haze: f32,
}

impl Default for Atmosphere {
    fn default() -> Self {
        Self {
            density: 0.395,
            offset: 0.0,
            color: Color3::from_rgb(199, 170, 107),
            decay: Color3::from_rgb(92, 60, 13),
            glare: 0.0,
            haze: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sky {
    pub celestial_bodies_shown: bool,
    pub moon_angular_size: f32,
    pub sun_angular_size: f32,
    pub star_count: i32,
    pub skybox_bk: String,
    pub skybox_dn: String,
    pub skybox_ft: String,
    pub skybox_lf: String,
    pub skybox_rt: String,
    pub skybox_up: String,
}

impl Default for Sky {
    fn default() -> Self {
        Self {
            celestial_bodies_shown: true,
            moon_angular_size: 11.0,
            sun_angular_size: 21.0,
            star_count: 3000,
            skybox_bk: String::new(),
            skybox_dn: String::new(),
            skybox_ft: String::new(),
            skybox_lf: String::new(),
            skybox_rt: String::new(),
            skybox_up: String::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Lighting {
    pub instance_id: InstanceId,
    pub ambient: Color3,
    pub brightness: f32,
    pub color_shift_bottom: Color3,
    pub color_shift_top: Color3,
    pub environment_diffuse_scale: f32,
    pub environment_specular_scale: f32,
    pub global_shadows: bool,
    pub outdoor_ambient: Color3,
    pub shadow_softness: f32,
    pub clock_time: f32,
    pub time_of_day: String,
    pub geographic_latitude: f32,
    pub exposure_compensation: f32,
    pub fog_color: Color3,
    pub fog_end: f32,
    pub fog_start: f32,
    pub technology: LightingTechnology,
    pub atmosphere: Option<Atmosphere>,
    pub sky: Option<Sky>,
    pub lighting_changed: RBXScriptSignal<bool>,
}

impl Lighting {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            ambient: Color3::from_rgb(70, 70, 70),
            brightness: 2.0,
            color_shift_bottom: Color3::BLACK,
            color_shift_top: Color3::BLACK,
            environment_diffuse_scale: 1.0,
            environment_specular_scale: 1.0,
            global_shadows: true,
            outdoor_ambient: Color3::from_rgb(128, 128, 128),
            shadow_softness: 0.2,
            clock_time: 14.0,
            time_of_day: "14:00:00".to_string(),
            geographic_latitude: 41.733,
            exposure_compensation: 0.0,
            fog_color: Color3::from_rgb(192, 192, 192),
            fog_end: 100000.0,
            fog_start: 0.0,
            technology: LightingTechnology::ShadowMap,
            atmosphere: Some(Atmosphere::default()),
            sky: Some(Sky::default()),
            lighting_changed: RBXScriptSignal::new("LightingChanged"),
        }
    }

    pub fn set_clock_time(&mut self, hours: f32) {
        let clamped = hours.rem_euclid(24.0);
        self.clock_time = clamped;
        let total_secs = (clamped * 3600.0).round() as u32;
        let h = (total_secs / 3600) % 24;
        let m = (total_secs % 3600) / 60;
        let s = total_secs % 60;
        self.time_of_day = format!("{:02}:{:02}:{:02}", h, m, s);
        self.lighting_changed.fire(false);
    }

    pub fn set_time_of_day(&mut self, tod: &str) -> bool {
        let parts: Vec<&str> = tod.split(':').collect();
        if parts.len() != 3 {
            return false;
        }
        let Ok(h) = parts[0].parse::<f32>() else { return false };
        let Ok(m) = parts[1].parse::<f32>() else { return false };
        let Ok(s) = parts[2].parse::<f32>() else { return false };
        self.set_clock_time(h + m / 60.0 + s / 3600.0);
        true
    }

    pub fn get_minutes_after_midnight(&self) -> f64 {
        (self.clock_time as f64) * 60.0
    }

    pub fn set_minutes_after_midnight(&mut self, minutes: f64) {
        let hours = (minutes / 60.0) as f32;
        self.set_clock_time(hours);
    }

    pub fn get_sun_direction(&self) -> Vector3 {
        let angle = ((self.clock_time - 6.0) / 24.0) * 2.0 * PI;
        let lat_rad = self.geographic_latitude.to_radians();
        Vector3::new(
            angle.cos() * lat_rad.cos(),
            angle.sin(),
            angle.cos() * lat_rad.sin(),
        )
        .unit()
    }

    pub fn get_moon_direction(&self) -> Vector3 {
        -self.get_sun_direction()
    }

    pub fn get_moon_phase(&self) -> f32 {
        0.75
    }
}

impl RobloxService for Lighting {
    fn service_name(&self) -> &'static str {
        "Lighting"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, prop: &str) -> Option<PropertyValue> {
        match prop {
            "Ambient" => Some(PropertyValue::Color3(self.ambient)),
            "Brightness" => Some(PropertyValue::Float(self.brightness as f64)),
            "ColorShift_Bottom" => Some(PropertyValue::Color3(self.color_shift_bottom)),
            "ColorShift_Top" => Some(PropertyValue::Color3(self.color_shift_top)),
            "EnvironmentDiffuseScale" => {
                Some(PropertyValue::Float(self.environment_diffuse_scale as f64))
            }
            "EnvironmentSpecularScale" => {
                Some(PropertyValue::Float(self.environment_specular_scale as f64))
            }
            "GlobalShadows" => Some(PropertyValue::Bool(self.global_shadows)),
            "OutdoorAmbient" => Some(PropertyValue::Color3(self.outdoor_ambient)),
            "ShadowSoftness" => Some(PropertyValue::Float(self.shadow_softness as f64)),
            "ClockTime" => Some(PropertyValue::Float(self.clock_time as f64)),
            "TimeOfDay" => Some(PropertyValue::String(self.time_of_day.clone())),
            "GeographicLatitude" => Some(PropertyValue::Float(self.geographic_latitude as f64)),
            "ExposureCompensation" => {
                Some(PropertyValue::Float(self.exposure_compensation as f64))
            }
            "FogColor" => Some(PropertyValue::Color3(self.fog_color)),
            "FogEnd" => Some(PropertyValue::Float(self.fog_end as f64)),
            "FogStart" => Some(PropertyValue::Float(self.fog_start as f64)),
            _ => None,
        }
    }

    fn set_service_property(&mut self, prop: &str, value: PropertyValue) -> bool {
        match prop {
            "Ambient" => {
                if let Some(c) = value.as_color3() {
                    self.ambient = c;
                    self.lighting_changed.fire(false);
                    return true;
                }
            }
            "Brightness" => {
                if let Some(f) = value.as_f32() {
                    self.brightness = f;
                    self.lighting_changed.fire(false);
                    return true;
                }
            }
            "ClockTime" => {
                if let Some(f) = value.as_f32() {
                    self.set_clock_time(f);
                    return true;
                }
            }
            "TimeOfDay" => {
                if let Some(s) = value.as_str() {
                    return self.set_time_of_day(s);
                }
            }
            "GlobalShadows" => {
                if let Some(b) = value.as_bool() {
                    self.global_shadows = b;
                    self.lighting_changed.fire(false);
                    return true;
                }
            }
            "OutdoorAmbient" => {
                if let Some(c) = value.as_color3() {
                    self.outdoor_ambient = c;
                    self.lighting_changed.fire(false);
                    return true;
                }
            }
            "GeographicLatitude" => {
                if let Some(f) = value.as_f32() {
                    self.geographic_latitude = f;
                    self.lighting_changed.fire(false);
                    return true;
                }
            }
            "ExposureCompensation" => {
                if let Some(f) = value.as_f32() {
                    self.exposure_compensation = f;
                    self.lighting_changed.fire(false);
                    return true;
                }
            }
            "FogColor" => {
                if let Some(c) = value.as_color3() {
                    self.fog_color = c;
                    self.lighting_changed.fire(false);
                    return true;
                }
            }
            "FogEnd" => {
                if let Some(f) = value.as_f32() {
                    self.fog_end = f;
                    self.lighting_changed.fire(false);
                    return true;
                }
            }
            "FogStart" => {
                if let Some(f) = value.as_f32() {
                    self.fog_start = f;
                    self.lighting_changed.fire(false);
                    return true;
                }
            }
            _ => {}
        }
        false
    }
}
