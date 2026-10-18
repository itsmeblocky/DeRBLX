use crate::camera::CameraController;
use crate::gpu_pipeline::WgpuPlaceRenderer;
use derblx_runtime::{
    handle_window_or_ui_click, load_and_play_place, DataModel, KeyCode, UserInputState,
    UserInputType, Vector2,
};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, Event, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::keyboard::{KeyCode as WinitKey, PhysicalKey};
use winit::window::WindowBuilder;

#[derive(Debug, Clone)]
pub struct WindowConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub target_fps: u32,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: "DeRBLX Studio Player (wgpu: DX12 / Metal / Vulkan)".to_string(),
            width: 1280,
            height: 720,
            target_fps: 60,
        }
    }
}

/// Launches a native cross-platform window (Windows, macOS, Linux) running the full DeRBLX
/// 3D `wgpu` renderer + 2D `UiRenderer` HUD overlay and 60 Hz PGS physics simulation.
pub fn run_place_window(
    datamodel: Arc<Mutex<DataModel>>,
    config: WindowConfig,
) -> Result<(), String> {
    let event_loop = EventLoop::new().map_err(|e| format!("Failed to create EventLoop: {e}"))?;
    let window = Arc::new(
        WindowBuilder::new()
            .with_title(&config.title)
            .with_inner_size(LogicalSize::new(config.width, config.height))
            .build(&event_loop)
            .map_err(|e| format!("Failed to create OS window: {e}"))?,
    );

    let mut gpu = pollster::block_on(WgpuPlaceRenderer::new(Arc::clone(&window)))?;
    let mut camera = {
        let dm = datamodel.lock().map_err(|e| e.to_string())?;
        CameraController::from_datamodel(&dm)
    };

    let mut cursor_pos = Vector2::ZERO;
    let mut last_cursor_pos: Option<Vector2> = None;
    let mut last_frame_time = Instant::now();
    let window_loop = Arc::clone(&window);

    event_loop
        .run(move |event, elwt| {
            elwt.set_control_flow(ControlFlow::Poll);

            match event {
                Event::WindowEvent {
                    ref event,
                    window_id,
                } if window_id == window_loop.id() => match event {
                    WindowEvent::CloseRequested => {
                        if let Ok(mut dm) = datamodel.lock() {
                            dm.shutdown();
                        }
                        elwt.exit();
                    }
                    WindowEvent::Resized(physical_size) => {
                        gpu.resize(physical_size.width, physical_size.height);
                    }
                    WindowEvent::CursorMoved { position, .. } => {
                        let new_pos = Vector2::new(position.x as f32, position.y as f32);
                        if camera.right_mouse_dragging {
                            if let Some(prev) = last_cursor_pos {
                                camera.rotate(new_pos.x - prev.x, new_pos.y - prev.y);
                            }
                        }
                        last_cursor_pos = Some(new_pos);
                        cursor_pos = new_pos;

                        if let Ok(mut dm) = datamodel.lock() {
                            dm.user_input_service
                                .set_mouse_location(cursor_pos.x, cursor_pos.y);
                            dm.ui_renderer
                                .process_mouse_move(cursor_pos.x, cursor_pos.y);
                        }
                    }
                    WindowEvent::DroppedFile(dropped_path) => {
                        match load_and_play_place(&datamodel, &dropped_path) {
                            Ok(summary) => {
                                println!(
                                    "Dropped & started playing '{}' [{}] ({} instances, {} 3D parts, {} scripts)",
                                    summary.name,
                                    summary.format,
                                    summary.total_instances,
                                    summary.part_count,
                                    summary.scripts_executed
                                );
                                window_loop.set_title(&format!(
                                    "DeRBLX Player - {} (wgpu: DX12 / Metal / Vulkan)",
                                    summary.name
                                ));
                                if let Ok(dm) = datamodel.lock() {
                                    camera = CameraController::from_datamodel(&dm);
                                }
                            }
                            Err(err) => {
                                eprintln!("Failed to load dropped place {:?}: {}", dropped_path, err);
                            }
                        }
                    }
                    WindowEvent::MouseInput { state, button, .. } => {
                        let pressed = *state == ElementState::Pressed;
                        match button {
                            MouseButton::Left => {
                                if pressed {
                                    let (_, _, loaded_opt) = handle_window_or_ui_click(
                                        &datamodel,
                                        cursor_pos.x,
                                        cursor_pos.y,
                                    );
                                    if let Some(Ok(summary)) = loaded_opt {
                                        println!(
                                            "One-click loaded & playing '{}' [{}] ({} instances, {} 3D parts, {} scripts)",
                                            summary.name,
                                            summary.format,
                                            summary.total_instances,
                                            summary.part_count,
                                            summary.scripts_executed
                                        );
                                        window_loop.set_title(&format!(
                                            "DeRBLX Player - {} (wgpu: DX12 / Metal / Vulkan)",
                                            summary.name
                                        ));
                                        if let Ok(dm) = datamodel.lock() {
                                            camera = CameraController::from_datamodel(&dm);
                                        }
                                    }
                                    if let Ok(mut dm) = datamodel.lock() {
                                        dm.user_input_service.simulate_mouse_button(
                                            UserInputType::MouseButton1,
                                            UserInputState::Begin,
                                            cursor_pos,
                                            false,
                                        );
                                    }
                                } else if let Ok(mut dm) = datamodel.lock() {
                                    dm.user_input_service.simulate_mouse_button(
                                        UserInputType::MouseButton1,
                                        UserInputState::End,
                                        cursor_pos,
                                        false,
                                    );
                                }
                            }
                            MouseButton::Right => {
                                camera.right_mouse_dragging = pressed;
                            }
                            _ => {}
                        }
                    }
                    WindowEvent::MouseWheel { delta, .. } => {
                        let scroll = match delta {
                            MouseScrollDelta::LineDelta(_, y) => *y,
                            MouseScrollDelta::PixelDelta(p) => (p.y as f32) * 0.05,
                        };
                        camera.zoom(scroll);
                    }
                    WindowEvent::KeyboardInput {
                        event: key_event, ..
                    } => {
                        let pressed = key_event.state == ElementState::Pressed;
                        if let PhysicalKey::Code(code) = key_event.physical_key {
                            match code {
                                WinitKey::KeyW | WinitKey::ArrowUp => {
                                    camera.move_forward = pressed
                                }
                                WinitKey::KeyS | WinitKey::ArrowDown => {
                                    camera.move_backward = pressed
                                }
                                WinitKey::KeyA | WinitKey::ArrowLeft => {
                                    camera.move_left = pressed
                                }
                                WinitKey::KeyD | WinitKey::ArrowRight => {
                                    camera.move_right = pressed
                                }
                                WinitKey::KeyE | WinitKey::Space => camera.move_up = pressed,
                                WinitKey::KeyQ | WinitKey::ShiftLeft => {
                                    camera.move_down = pressed
                                }
                                WinitKey::KeyF if pressed => {
                                    if let Ok(mut dm) = datamodel.lock() {
                                        dm.humanoid_controller.camera_follow_enabled =
                                            !dm.humanoid_controller.camera_follow_enabled;
                                        println!(
                                            "Camera mode switched to: {}",
                                            if dm.humanoid_controller.camera_follow_enabled {
                                                "Humanoid Follow Camera (WASD/Space controls Character)"
                                            } else {
                                                "Studio Free-Fly Camera (WASD/QE flies Camera)"
                                            }
                                        );
                                    }
                                }
                                WinitKey::Tab if pressed => {
                                    if let Ok(mut dm) = datamodel.lock() {
                                        dm.place_launcher.refresh_places();
                                        dm.place_launcher.launcher_modal_open =
                                            !dm.place_launcher.launcher_modal_open;
                                        dm.rebuild_launcher_ui();
                                        dm.step_ui();
                                    }
                                }
                                WinitKey::Escape if pressed => {
                                    elwt.exit();
                                }
                                _ => {}
                            }

                            if let Some(rbx_key) = map_winit_key(code) {
                                if let Ok(mut dm) = datamodel.lock() {
                                    let input_state = if pressed {
                                        UserInputState::Begin
                                    } else {
                                        UserInputState::End
                                    };
                                    dm.user_input_service
                                        .simulate_key_input(rbx_key, input_state, false);
                                    dm.context_action_service
                                        .process_input(input_state, rbx_key);
                                }
                            }
                        }
                    }
                    WindowEvent::RedrawRequested => {
                        let now = Instant::now();
                        let dt = now
                            .duration_since(last_frame_time)
                            .as_secs_f64()
                            .clamp(1.0 / 240.0, 0.1);
                        last_frame_time = now;

                        if let Ok(mut dm) = datamodel.lock() {
                            dm.step(dt);
                            match gpu.render_frame(&mut dm, &mut camera, dt as f32) {
                                Ok(_) => {}
                                Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                                    gpu.resize(gpu.width, gpu.height);
                                }
                                Err(wgpu::SurfaceError::OutOfMemory) => {
                                    elwt.exit();
                                }
                                Err(wgpu::SurfaceError::Timeout) => {}
                            }
                        }
                    }
                    _ => {}
                },
                Event::AboutToWait => {
                    window_loop.request_redraw();
                }
                _ => {}
            }
        })
        .map_err(|e| format!("Window event loop error: {e}"))
}

fn map_winit_key(code: WinitKey) -> Option<KeyCode> {
    match code {
        WinitKey::KeyW => Some(KeyCode::W),
        WinitKey::KeyA => Some(KeyCode::A),
        WinitKey::KeyS => Some(KeyCode::S),
        WinitKey::KeyD => Some(KeyCode::D),
        WinitKey::KeyE => Some(KeyCode::E),
        WinitKey::KeyQ => Some(KeyCode::Q),
        WinitKey::KeyR => Some(KeyCode::R),
        WinitKey::KeyF => Some(KeyCode::F),
        WinitKey::ArrowUp => Some(KeyCode::Up),
        WinitKey::ArrowDown => Some(KeyCode::Down),
        WinitKey::ArrowLeft => Some(KeyCode::Left),
        WinitKey::ArrowRight => Some(KeyCode::Right),
        WinitKey::Space => Some(KeyCode::Space),
        WinitKey::ShiftLeft => Some(KeyCode::LeftShift),
        WinitKey::ControlLeft => Some(KeyCode::LeftControl),
        WinitKey::Enter => Some(KeyCode::Return),
        WinitKey::Escape => Some(KeyCode::Escape),
        _ => None,
    }
}
