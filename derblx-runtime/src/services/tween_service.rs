use crate::instance::InstanceTree;
use crate::services::RobloxService;
use crate::signal::RBXScriptSignal;
use crate::types::{
    EasingDirection, EasingStyle, InstanceId, PlaybackState, PropertyValue, TweenInfo,
};
use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TWEEN_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone)]
pub struct Tween {
    pub id: u64,
    pub target_id: InstanceId,
    pub tween_info: TweenInfo,
    pub goals: HashMap<String, PropertyValue>,
    pub initial_values: HashMap<String, PropertyValue>,
    pub playback_state: PlaybackState,
    pub elapsed: f64,
    pub completed: RBXScriptSignal<PlaybackState>,
}

impl Tween {
    pub fn new(
        target_id: InstanceId,
        tween_info: TweenInfo,
        goals: HashMap<String, PropertyValue>,
    ) -> Self {
        Self {
            id: NEXT_TWEEN_ID.fetch_add(1, Ordering::SeqCst),
            target_id,
            tween_info,
            goals,
            initial_values: HashMap::new(),
            playback_state: PlaybackState::Begin,
            elapsed: 0.0,
            completed: RBXScriptSignal::new("Completed"),
        }
    }

    pub fn play(&mut self) {
        if self.tween_info.delay_time > 0.0 && self.elapsed < self.tween_info.delay_time {
            self.playback_state = PlaybackState::Delayed;
        } else {
            self.playback_state = PlaybackState::Playing;
        }
    }

    pub fn pause(&mut self) {
        if matches!(
            self.playback_state,
            PlaybackState::Playing | PlaybackState::Delayed
        ) {
            self.playback_state = PlaybackState::Paused;
        }
    }

    pub fn cancel(&mut self) {
        self.playback_state = PlaybackState::Cancelled;
        self.completed.fire(PlaybackState::Cancelled);
    }
}

#[derive(Debug, Clone)]
pub struct TweenService {
    pub instance_id: InstanceId,
    pub tweens: HashMap<u64, Tween>,
}

impl TweenService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            tweens: HashMap::new(),
        }
    }

    pub fn create(
        &mut self,
        tree: &InstanceTree,
        target_id: InstanceId,
        tween_info: TweenInfo,
        goals: HashMap<String, PropertyValue>,
    ) -> u64 {
        let mut tween = Tween::new(target_id, tween_info, goals);
        if let Some(inst) = tree.get(target_id) {
            for prop_name in tween.goals.keys() {
                if let Some(val) = inst.get_property(prop_name) {
                    tween.initial_values.insert(prop_name.clone(), val);
                }
            }
        }
        let id = tween.id;
        self.tweens.insert(id, tween);
        id
    }

    pub fn play_tween(&mut self, tween_id: u64) -> bool {
        if let Some(tween) = self.tweens.get_mut(&tween_id) {
            tween.play();
            true
        } else {
            false
        }
    }

    pub fn pause_tween(&mut self, tween_id: u64) -> bool {
        if let Some(tween) = self.tweens.get_mut(&tween_id) {
            tween.pause();
            true
        } else {
            false
        }
    }

    pub fn cancel_tween(&mut self, tween_id: u64) -> bool {
        if let Some(tween) = self.tweens.get_mut(&tween_id) {
            tween.cancel();
            true
        } else {
            false
        }
    }

    pub fn get_tween(&self, tween_id: u64) -> Option<&Tween> {
        self.tweens.get(&tween_id)
    }

    pub fn get_value(
        &self,
        alpha: f32,
        easing_style: EasingStyle,
        easing_direction: EasingDirection,
    ) -> f32 {
        compute_easing(alpha.clamp(0.0, 1.0), easing_style, easing_direction)
    }

    pub fn step_tweens(&mut self, dt: f64, tree: &mut InstanceTree) {
        for tween in self.tweens.values_mut() {
            if !matches!(
                tween.playback_state,
                PlaybackState::Playing | PlaybackState::Delayed
            ) {
                continue;
            }

            if tween.initial_values.is_empty() {
                if let Some(inst) = tree.get(tween.target_id) {
                    for k in tween.goals.keys() {
                        if let Some(v) = inst.get_property(k) {
                            tween.initial_values.insert(k.clone(), v);
                        }
                    }
                }
            }

            tween.elapsed += dt;
            if tween.elapsed < tween.tween_info.delay_time {
                tween.playback_state = PlaybackState::Delayed;
                continue;
            }
            tween.playback_state = PlaybackState::Playing;

            let active_time = tween.elapsed - tween.tween_info.delay_time;
            let duration = tween.tween_info.time.max(1e-6);
            let cycle_duration = if tween.tween_info.reverses {
                duration * 2.0
            } else {
                duration
            };
            let total_cycles = (tween.tween_info.repeat_count.max(0) + 1) as f64;
            let total_duration = cycle_duration * total_cycles;

            let raw_alpha = if active_time >= total_duration && tween.tween_info.repeat_count >= 0 {
                if tween.tween_info.reverses {
                    0.0
                } else {
                    1.0
                }
            } else {
                let in_cycle = active_time % cycle_duration;
                if tween.tween_info.reverses && in_cycle > duration {
                    ((cycle_duration - in_cycle) / duration) as f32
                } else {
                    (in_cycle / duration) as f32
                }
            };

            let eased_alpha = compute_easing(
                raw_alpha.clamp(0.0, 1.0),
                tween.tween_info.easing_style,
                tween.tween_info.easing_direction,
            );

            if let Some(inst) = tree.get_mut(tween.target_id) {
                for (prop, goal_val) in &tween.goals {
                    if let Some(start_val) = tween.initial_values.get(prop) {
                        if let Some(interpolated) = start_val.lerp(goal_val, eased_alpha) {
                            inst.set_property(prop, interpolated);
                        } else if eased_alpha >= 1.0 {
                            inst.set_property(prop, goal_val.clone());
                        }
                    } else {
                        inst.set_property(prop, goal_val.clone());
                    }
                }
            }

            if tween.tween_info.repeat_count >= 0 && active_time >= total_duration {
                tween.playback_state = PlaybackState::Completed;
                tween.completed.fire(PlaybackState::Completed);
            }
        }
    }
}

pub fn compute_easing(alpha: f32, style: EasingStyle, direction: EasingDirection) -> f32 {
    if style == EasingStyle::Linear {
        return alpha;
    }
    match direction {
        EasingDirection::In => ease_in(alpha, style),
        EasingDirection::Out => 1.0 - ease_in(1.0 - alpha, style),
        EasingDirection::InOut => {
            if alpha < 0.5 {
                0.5 * ease_in(alpha * 2.0, style)
            } else {
                1.0 - 0.5 * ease_in((1.0 - alpha) * 2.0, style)
            }
        }
    }
}

fn ease_in(t: f32, style: EasingStyle) -> f32 {
    match style {
        EasingStyle::Linear => t,
        EasingStyle::Quad => t * t,
        EasingStyle::Cubic => t * t * t,
        EasingStyle::Quart => t * t * t * t,
        EasingStyle::Quint => t * t * t * t * t,
        EasingStyle::Sine => 1.0 - ((t * PI) / 2.0).cos(),
        EasingStyle::Exponential => {
            if t <= 0.0 {
                0.0
            } else {
                2.0f32.powf(10.0 * (t - 1.0))
            }
        }
        EasingStyle::Circular => 1.0 - (1.0 - t * t).max(0.0).sqrt(),
        EasingStyle::Back => {
            let s = 1.70158;
            t * t * ((s + 1.0) * t - s)
        }
        EasingStyle::Elastic => {
            if t <= 0.0 || t >= 1.0 {
                t
            } else {
                -2.0f32.powf(10.0 * (t - 1.0)) * (((t - 1.075) * (2.0 * PI)) / 0.3).sin()
            }
        }
        EasingStyle::Bounce => 1.0 - bounce_out(1.0 - t),
    }
}

fn bounce_out(mut t: f32) -> f32 {
    if t < 1.0 / 2.75 {
        7.5625 * t * t
    } else if t < 2.0 / 2.75 {
        t -= 1.5 / 2.75;
        7.5625 * t * t + 0.75
    } else if t < 2.5 / 2.75 {
        t -= 2.25 / 2.75;
        7.5625 * t * t + 0.9375
    } else {
        t -= 2.625 / 2.75;
        7.5625 * t * t + 0.984375
    }
}

impl RobloxService for TweenService {
    fn service_name(&self) -> &'static str {
        "TweenService"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, _prop: &str) -> Option<PropertyValue> {
        None
    }

    fn set_service_property(&mut self, _prop: &str, _value: PropertyValue) -> bool {
        false
    }
}
