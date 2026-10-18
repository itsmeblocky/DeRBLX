use crate::instance::InstanceTree;
use crate::signal::RBXScriptSignal;
use crate::types::{CFrame, Color3, InstanceId, PropertyValue, UDim, UDim2, Vector2, Vector3};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZIndexBehavior {
    Sibling,
    Global,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextXAlignment {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextYAlignment {
    Top,
    Center,
    Bottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ClipRect {
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
}

impl ClipRect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self {
            min_x: x,
            min_y: y,
            max_x: x + w.max(0.0),
            max_y: y + h.max(0.0),
        }
    }

    pub fn intersect(self, other: Self) -> Self {
        let min_x = self.min_x.max(other.min_x);
        let min_y = self.min_y.max(other.min_y);
        let max_x = self.max_x.min(other.max_x).max(min_x);
        let max_y = self.max_y.min(other.max_y).max(min_y);
        Self {
            min_x,
            min_y,
            max_x,
            max_y,
        }
    }

    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.min_x && x <= self.max_x && y >= self.min_y && y <= self.max_y
    }

    pub fn width(self) -> f32 {
        (self.max_x - self.min_x).max(0.0)
    }

    pub fn height(self) -> f32 {
        (self.max_y - self.min_y).max(0.0)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResolvedGuiNode {
    pub instance_id: InstanceId,
    pub class_name: String,
    pub name: String,
    pub position: Vector2,
    pub size: Vector2,
    pub rotation: f32,
    pub z_index: i32,
    pub tree_order: usize,
    pub visible: bool,
    pub active: bool,
    pub clips_descendants: bool,
    pub clip_rect: Option<ClipRect>,
    pub background_color: Color3,
    pub background_transparency: f32,
    pub border_color: Color3,
    pub border_size_pixel: i32,
    pub corner_radius_px: f32,
    pub stroke_color: Option<Color3>,
    pub stroke_thickness: f32,
    pub stroke_transparency: f32,
    pub gradient_color: Option<Color3>,
    pub gradient_rotation: f32,
    pub text: Option<String>,
    pub text_color: Color3,
    pub text_transparency: f32,
    pub text_size: f32,
    pub text_scaled: bool,
    pub text_wrapped: bool,
    pub text_x_align: TextXAlignment,
    pub text_y_align: TextYAlignment,
    pub text_stroke_color: Color3,
    pub text_stroke_transparency: f32,
    pub image: Option<String>,
    pub image_color: Color3,
    pub image_transparency: f32,
}

impl ResolvedGuiNode {
    pub fn contains_point(&self, x: f32, y: f32) -> bool {
        if !self.visible {
            return false;
        }
        if let Some(clip) = self.clip_rect {
            if !clip.contains(x, y) {
                return false;
            }
        }
        let min_x = self.position.x;
        let min_y = self.position.y;
        let max_x = min_x + self.size.x;
        let max_y = min_y + self.size.y;
        if x < min_x || x > max_x || y < min_y || y > max_y {
            return false;
        }
        if self.corner_radius_px > 0.5 {
            let r = self
                .corner_radius_px
                .min(self.size.x * 0.5)
                .min(self.size.y * 0.5);
            let cx = min_x + self.size.x * 0.5;
            let cy = min_y + self.size.y * 0.5;
            let qx = (x - cx).abs() - (self.size.x * 0.5 - r);
            let qy = (y - cy).abs() - (self.size.y * 0.5 - r);
            let dist = (qx.max(0.0).hypot(qy.max(0.0))) + qx.max(qy).min(0.0) - r;
            return dist <= 0.0;
        }
        true
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UiDrawCommand {
    PushClipRect(ClipRect),
    PopClipRect,
    DrawRect {
        instance_id: InstanceId,
        position: Vector2,
        size: Vector2,
        rotation: f32,
        fill_color: Color3,
        fill_alpha: f32,
        gradient_color: Option<Color3>,
        gradient_rotation: f32,
        corner_radius: f32,
        stroke_color: Color3,
        stroke_thickness: f32,
        stroke_alpha: f32,
    },
    DrawText {
        instance_id: InstanceId,
        position: Vector2,
        size: Vector2,
        text: String,
        color: Color3,
        alpha: f32,
        font_size: f32,
        x_align: TextXAlignment,
        y_align: TextYAlignment,
        stroke_color: Color3,
        stroke_alpha: f32,
    },
    DrawImage {
        instance_id: InstanceId,
        position: Vector2,
        size: Vector2,
        image_asset: String,
        tint_color: Color3,
        alpha: f32,
        corner_radius: f32,
    },
}

#[derive(Debug, Clone)]
pub struct GuiInteractiveSignals {
    pub activated: RBXScriptSignal<()>,
    pub mouse_button1_click: RBXScriptSignal<()>,
    pub mouse_button1_down: RBXScriptSignal<(i32, i32)>,
    pub mouse_button1_up: RBXScriptSignal<(i32, i32)>,
    pub mouse_enter: RBXScriptSignal<(i32, i32)>,
    pub mouse_leave: RBXScriptSignal<(i32, i32)>,
    pub focused: RBXScriptSignal<()>,
    pub focus_lost: RBXScriptSignal<bool>,
}

impl Default for GuiInteractiveSignals {
    fn default() -> Self {
        Self::new()
    }
}

impl GuiInteractiveSignals {
    pub fn new() -> Self {
        Self {
            activated: RBXScriptSignal::new("Activated"),
            mouse_button1_click: RBXScriptSignal::new("MouseButton1Click"),
            mouse_button1_down: RBXScriptSignal::new("MouseButton1Down"),
            mouse_button1_up: RBXScriptSignal::new("MouseButton1Up"),
            mouse_enter: RBXScriptSignal::new("MouseEnter"),
            mouse_leave: RBXScriptSignal::new("MouseLeave"),
            focused: RBXScriptSignal::new("Focused"),
            focus_lost: RBXScriptSignal::new("FocusLost"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct UiRenderer {
    pub viewport_size: Vector2,
    pub topbar_inset: Vector2,
    pub resolved_nodes: Vec<ResolvedGuiNode>,
    pub draw_commands: Vec<UiDrawCommand>,
    pub hovered_instances: HashSet<InstanceId>,
    pub pressed_instances: HashSet<InstanceId>,
    pub focused_textbox: Option<InstanceId>,
    pub signals: HashMap<InstanceId, GuiInteractiveSignals>,
}

impl Default for UiRenderer {
    fn default() -> Self {
        Self::new(Vector2::new(1920.0, 1080.0), Vector2::new(0.0, 36.0))
    }
}

impl UiRenderer {
    pub fn new(viewport_size: Vector2, topbar_inset: Vector2) -> Self {
        Self {
            viewport_size,
            topbar_inset,
            resolved_nodes: Vec::new(),
            draw_commands: Vec::new(),
            hovered_instances: HashSet::new(),
            pressed_instances: HashSet::new(),
            focused_textbox: None,
            signals: HashMap::new(),
        }
    }

    pub fn signals_for(&mut self, id: InstanceId) -> &mut GuiInteractiveSignals {
        self.signals.entry(id).or_default()
    }

    /// Computes layout for all enabled `ScreenGui`, `BillboardGui`, and `SurfaceGui` containers,
    /// writes `AbsolutePosition`, `AbsoluteSize`, `AbsoluteRotation`, and `AbsoluteContentSize`
    /// back into `InstanceTree`, and builds the sorted `draw_commands` list.
    pub fn layout_and_build_draw_list(
        &mut self,
        tree: &mut InstanceTree,
        camera_cframe: CFrame,
        camera_fov_deg: f32,
    ) -> &[UiDrawCommand] {
        self.resolved_nodes.clear();
        self.draw_commands.clear();

        let all_ids = tree.get_descendants(tree.root_id());
        let mut screen_guis = Vec::new();
        let mut billboard_guis = Vec::new();
        let mut surface_guis = Vec::new();

        for id in all_ids {
            let Some(inst) = tree.get(id) else {
                continue;
            };
            let enabled = inst
                .get_property("Enabled")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            if !enabled {
                continue;
            }
            match inst.class_name.as_str() {
                "ScreenGui" => {
                    let order = inst
                        .get_property("DisplayOrder")
                        .and_then(|v| v.as_i64())
                        .unwrap_or(0) as i32;
                    screen_guis.push((order, id));
                }
                "BillboardGui" => billboard_guis.push(id),
                "SurfaceGui" => surface_guis.push(id),
                _ => {}
            }
        }

        screen_guis.sort_by_key(|(order, id)| (*order, *id));

        let mut tree_counter = 0usize;

        // 1. Layout & collect ScreenGuis
        for (_, sg_id) in screen_guis {
            let ignore_inset = tree
                .get(sg_id)
                .and_then(|i| i.get_property("IgnoreGuiInset"))
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let z_behavior = parse_z_behavior(tree, sg_id);

            let root_pos = if ignore_inset {
                Vector2::ZERO
            } else {
                self.topbar_inset
            };
            let root_size = if ignore_inset {
                self.viewport_size
            } else {
                Vector2::new(
                    (self.viewport_size.x - self.topbar_inset.x).max(0.0),
                    (self.viewport_size.y - self.topbar_inset.y).max(0.0),
                )
            };

            if let Some(sg_inst) = tree.get_mut(sg_id) {
                sg_inst.set_property("AbsolutePosition", PropertyValue::Vector2(root_pos));
                sg_inst.set_property("AbsoluteSize", PropertyValue::Vector2(root_size));
            }

            let mut layer_nodes = Vec::new();
            self.layout_children_of_container(
                tree,
                sg_id,
                root_pos,
                root_size,
                0.0,
                1.0,
                1.0,
                Color3::WHITE,
                None,
                &mut tree_counter,
                &mut layer_nodes,
            );
            sort_layer_nodes(&mut layer_nodes, z_behavior);
            self.append_nodes_to_draw_list(&layer_nodes);
            self.resolved_nodes.extend(layer_nodes);
        }

        // 2. Layout & collect BillboardGuis (projected from 3D world space into 2D screen space)
        for bg_id in billboard_guis {
            let Some((screen_pos, screen_size)) =
                self.resolve_billboard_gui_rect(tree, bg_id, camera_cframe, camera_fov_deg)
            else {
                continue;
            };
            let z_behavior = parse_z_behavior(tree, bg_id);
            if let Some(bg_inst) = tree.get_mut(bg_id) {
                bg_inst.set_property("AbsolutePosition", PropertyValue::Vector2(screen_pos));
                bg_inst.set_property("AbsoluteSize", PropertyValue::Vector2(screen_size));
            }
            let mut layer_nodes = Vec::new();
            self.layout_children_of_container(
                tree,
                bg_id,
                screen_pos,
                screen_size,
                0.0,
                1.0,
                1.0,
                Color3::WHITE,
                None,
                &mut tree_counter,
                &mut layer_nodes,
            );
            sort_layer_nodes(&mut layer_nodes, z_behavior);
            self.append_nodes_to_draw_list(&layer_nodes);
            self.resolved_nodes.extend(layer_nodes);
        }

        // 3. Layout & collect SurfaceGuis
        for surf_id in surface_guis {
            let canvas_size = tree
                .get(surf_id)
                .and_then(|i| i.get_property("CanvasSize"))
                .and_then(|v| v.as_vector2())
                .unwrap_or(Vector2::new(800.0, 600.0));
            let z_behavior = parse_z_behavior(tree, surf_id);
            if let Some(s_inst) = tree.get_mut(surf_id) {
                s_inst.set_property("AbsolutePosition", PropertyValue::Vector2(Vector2::ZERO));
                s_inst.set_property("AbsoluteSize", PropertyValue::Vector2(canvas_size));
            }
            let mut layer_nodes = Vec::new();
            self.layout_children_of_container(
                tree,
                surf_id,
                Vector2::ZERO,
                canvas_size,
                0.0,
                1.0,
                1.0,
                Color3::WHITE,
                None,
                &mut tree_counter,
                &mut layer_nodes,
            );
            sort_layer_nodes(&mut layer_nodes, z_behavior);
            self.append_nodes_to_draw_list(&layer_nodes);
            self.resolved_nodes.extend(layer_nodes);
        }

        &self.draw_commands
    }

    #[allow(clippy::too_many_arguments)]
    fn layout_children_of_container(
        &self,
        tree: &mut InstanceTree,
        container_id: InstanceId,
        container_pos: Vector2,
        container_size: Vector2,
        container_rot: f32,
        inherited_scale: f32,
        inherited_alpha: f32,
        inherited_tint: Color3,
        active_clip: Option<ClipRect>,
        tree_counter: &mut usize,
        out_nodes: &mut Vec<ResolvedGuiNode>,
    ) {
        let children = tree.get_children(container_id);

        // Extract UI modifiers attached to this container
        let mut ui_scale = inherited_scale;
        let mut pad_top = UDim::new(0.0, 0);
        let mut pad_bottom = UDim::new(0.0, 0);
        let mut pad_left = UDim::new(0.0, 0);
        let mut pad_right = UDim::new(0.0, 0);
        let mut list_layout_id: Option<InstanceId> = None;
        let mut grid_layout_id: Option<InstanceId> = None;

        for &cid in &children {
            let Some(c_inst) = tree.get(cid) else {
                continue;
            };
            match c_inst.class_name.as_str() {
                "UIScale" => {
                    let s = c_inst
                        .get_property("Scale")
                        .and_then(|v| v.as_f32())
                        .unwrap_or(1.0);
                    ui_scale *= s;
                }
                "UIPadding" => {
                    pad_top = c_inst
                        .get_property("PaddingTop")
                        .and_then(|v| v.as_udim())
                        .unwrap_or_default();
                    pad_bottom = c_inst
                        .get_property("PaddingBottom")
                        .and_then(|v| v.as_udim())
                        .unwrap_or_default();
                    pad_left = c_inst
                        .get_property("PaddingLeft")
                        .and_then(|v| v.as_udim())
                        .unwrap_or_default();
                    pad_right = c_inst
                        .get_property("PaddingRight")
                        .and_then(|v| v.as_udim())
                        .unwrap_or_default();
                }
                "UIListLayout" => list_layout_id = Some(cid),
                "UIGridLayout" => grid_layout_id = Some(cid),
                _ => {}
            }
        }

        // Apply UIPadding and ScrollingFrame CanvasPosition
        let pt_px = pad_top.scale * container_size.y + (pad_top.offset as f32) * ui_scale;
        let pb_px = pad_bottom.scale * container_size.y + (pad_bottom.offset as f32) * ui_scale;
        let pl_px = pad_left.scale * container_size.x + (pad_left.offset as f32) * ui_scale;
        let pr_px = pad_right.scale * container_size.x + (pad_right.offset as f32) * ui_scale;

        let scroll_offset = tree
            .get(container_id)
            .filter(|i| i.class_name == "ScrollingFrame")
            .and_then(|i| i.get_property("CanvasPosition"))
            .and_then(|v| v.as_vector2())
            .unwrap_or(Vector2::ZERO);

        let inner_origin = Vector2::new(
            container_pos.x + pl_px - scroll_offset.x,
            container_pos.y + pt_px - scroll_offset.y,
        );
        let inner_size = Vector2::new(
            (container_size.x - pl_px - pr_px).max(0.0),
            (container_size.y - pt_px - pb_px).max(0.0),
        );

        let mut gui_children: Vec<InstanceId> = children
            .into_iter()
            .filter(|&cid| tree.is_a(cid, "GuiObject"))
            .collect();

        // Compute pre-layout sizes for all GuiObject children
        let mut child_sizes: HashMap<InstanceId, Vector2> = HashMap::new();
        for &cid in &gui_children {
            let sz = compute_gui_object_size(tree, cid, inner_size, ui_scale);
            child_sizes.insert(cid, sz);
        }

        // Determine positions via UIListLayout, UIGridLayout, or standard Position + AnchorPoint
        let mut child_positions: HashMap<InstanceId, Vector2> = HashMap::new();

        if let Some(ll_id) = list_layout_id {
            let (fill_vertical, padding, h_align, v_align, sort_by_name) =
                read_list_layout_params(tree, ll_id);
            sort_gui_children(tree, &mut gui_children, sort_by_name);

            let pad_px = if fill_vertical {
                padding.scale * inner_size.y + (padding.offset as f32) * ui_scale
            } else {
                padding.scale * inner_size.x + (padding.offset as f32) * ui_scale
            };

            let visible_children: Vec<InstanceId> = gui_children
                .iter()
                .copied()
                .filter(|&cid| {
                    tree.get(cid)
                        .and_then(|i| i.get_property("Visible"))
                        .and_then(|v| v.as_bool())
                        .unwrap_or(true)
                })
                .collect();

            let mut total_main = 0.0f32;
            let mut max_cross = 0.0f32;
            for (i, &cid) in visible_children.iter().enumerate() {
                let sz = child_sizes.get(&cid).copied().unwrap_or_default();
                if fill_vertical {
                    total_main += sz.y;
                    max_cross = max_cross.max(sz.x);
                } else {
                    total_main += sz.x;
                    max_cross = max_cross.max(sz.y);
                }
                if i + 1 < visible_children.len() {
                    total_main += pad_px;
                }
            }

            let content_size = if fill_vertical {
                Vector2::new(max_cross, total_main)
            } else {
                Vector2::new(total_main, max_cross)
            };
            if let Some(ll_inst) = tree.get_mut(ll_id) {
                ll_inst.set_property("AbsoluteContentSize", PropertyValue::Vector2(content_size));
            }

            let mut cursor_main = if fill_vertical {
                match v_align.as_str() {
                    "Center" => inner_origin.y + (inner_size.y - total_main) * 0.5,
                    "Bottom" => inner_origin.y + inner_size.y - total_main,
                    _ => inner_origin.y,
                }
            } else {
                match h_align.as_str() {
                    "Center" => inner_origin.x + (inner_size.x - total_main) * 0.5,
                    "Right" => inner_origin.x + inner_size.x - total_main,
                    _ => inner_origin.x,
                }
            };

            for &cid in &visible_children {
                let sz = child_sizes.get(&cid).copied().unwrap_or_default();
                let pos = if fill_vertical {
                    let x = match h_align.as_str() {
                        "Center" => inner_origin.x + (inner_size.x - sz.x) * 0.5,
                        "Right" => inner_origin.x + inner_size.x - sz.x,
                        _ => inner_origin.x,
                    };
                    let p = Vector2::new(x, cursor_main);
                    cursor_main += sz.y + pad_px;
                    p
                } else {
                    let y = match v_align.as_str() {
                        "Center" => inner_origin.y + (inner_size.y - sz.y) * 0.5,
                        "Bottom" => inner_origin.y + inner_size.y - sz.y,
                        _ => inner_origin.y,
                    };
                    let p = Vector2::new(cursor_main, y);
                    cursor_main += sz.x + pad_px;
                    p
                };
                child_positions.insert(cid, pos);
            }
        } else if let Some(gl_id) = grid_layout_id {
            let (cell_size_udim, cell_pad_udim, max_cells, sort_by_name) =
                read_grid_layout_params(tree, gl_id);
            sort_gui_children(tree, &mut gui_children, sort_by_name);

            let cell_w =
                cell_size_udim.x.scale * inner_size.x + (cell_size_udim.x.offset as f32) * ui_scale;
            let cell_h =
                cell_size_udim.y.scale * inner_size.y + (cell_size_udim.y.offset as f32) * ui_scale;
            let pad_w =
                cell_pad_udim.x.scale * inner_size.x + (cell_pad_udim.x.offset as f32) * ui_scale;
            let pad_h =
                cell_pad_udim.y.scale * inner_size.y + (cell_pad_udim.y.offset as f32) * ui_scale;

            let cols = if max_cells > 0 {
                max_cells as usize
            } else {
                (((inner_size.x + pad_w) / (cell_w + pad_w).max(1.0)).floor() as usize).max(1)
            };

            let mut max_col = 0usize;
            let mut max_row = 0usize;
            for (idx, &cid) in gui_children.iter().enumerate() {
                let col = idx % cols;
                let row = idx / cols;
                max_col = max_col.max(col + 1);
                max_row = max_row.max(row + 1);
                let x = inner_origin.x + (col as f32) * (cell_w + pad_w);
                let y = inner_origin.y + (row as f32) * (cell_h + pad_h);
                child_sizes.insert(cid, Vector2::new(cell_w, cell_h));
                child_positions.insert(cid, Vector2::new(x, y));
            }

            let content_w = if max_col > 0 {
                (max_col as f32) * cell_w + ((max_col - 1) as f32) * pad_w
            } else {
                0.0
            };
            let content_h = if max_row > 0 {
                (max_row as f32) * cell_h + ((max_row - 1) as f32) * pad_h
            } else {
                0.0
            };
            if let Some(gl_inst) = tree.get_mut(gl_id) {
                gl_inst.set_property(
                    "AbsoluteContentSize",
                    PropertyValue::Vector2(Vector2::new(content_w, content_h)),
                );
            }
        } else {
            for &cid in &gui_children {
                let sz = child_sizes.get(&cid).copied().unwrap_or_default();
                let pos = compute_gui_object_position(tree, cid, inner_origin, inner_size, sz, ui_scale);
                child_positions.insert(cid, pos);
            }
        }

        // Emit resolved nodes & recurse into children
        for cid in gui_children {
            let pos = child_positions.get(&cid).copied().unwrap_or(inner_origin);
            let mut sz = child_sizes.get(&cid).copied().unwrap_or_default();

            // Check AutomaticSize based on text bounds if applicable
            if let Some(inst) = tree.get(cid) {
                let auto_sz = inst
                    .get_property("AutomaticSize")
                    .and_then(|v| v.as_str().map(|s| s.to_string()))
                    .unwrap_or_else(|| "None".to_string());
                if auto_sz != "None" {
                    if let Some(txt) = inst
                        .get_property("Text")
                        .and_then(|v| v.as_str().map(|s| s.to_string()))
                    {
                        let t_size = inst
                            .get_property("TextSize")
                            .and_then(|v| v.as_f32())
                            .unwrap_or(14.0);
                        let bounds = estimate_text_bounds(&txt, t_size);
                        if auto_sz == "X" || auto_sz == "XY" {
                            sz.x = sz.x.max(bounds.x + 8.0);
                        }
                        if auto_sz == "Y" || auto_sz == "XY" {
                            sz.y = sz.y.max(bounds.y + 4.0);
                        }
                    }
                }
            }

            *tree_counter += 1;
            let my_order = *tree_counter;

            let node = self.build_resolved_node(
                tree,
                cid,
                pos,
                sz,
                container_rot,
                inherited_alpha,
                inherited_tint,
                active_clip,
                my_order,
            );

            // Sync AbsolutePosition, AbsoluteSize, AbsoluteRotation, TextBounds back to InstanceTree
            if let Some(inst) = tree.get_mut(cid) {
                inst.set_property("AbsolutePosition", PropertyValue::Vector2(node.position));
                inst.set_property("AbsoluteSize", PropertyValue::Vector2(node.size));
                inst.set_property(
                    "AbsoluteRotation",
                    PropertyValue::Float(node.rotation as f64),
                );
                if let Some(ref txt) = node.text {
                    let tb = estimate_text_bounds(txt, node.text_size);
                    inst.set_property("TextBounds", PropertyValue::Vector2(tb));
                    inst.set_property(
                        "TextFits",
                        PropertyValue::Bool(tb.x <= node.size.x && tb.y <= node.size.y),
                    );
                }
            }

            if !node.visible {
                continue;
            }

            let child_clip = if node.clips_descendants {
                let rect = ClipRect::new(node.position.x, node.position.y, node.size.x, node.size.y);
                Some(match active_clip {
                    Some(prev) => prev.intersect(rect),
                    None => rect,
                })
            } else {
                active_clip
            };

            let (next_alpha, next_tint) = if node.class_name == "CanvasGroup" {
                let grp_trans = tree
                    .get(cid)
                    .and_then(|i| i.get_property("GroupTransparency"))
                    .and_then(|v| v.as_f32())
                    .unwrap_or(0.0);
                let grp_color = tree
                    .get(cid)
                    .and_then(|i| i.get_property("GroupColor3"))
                    .and_then(|v| v.as_color3())
                    .unwrap_or(Color3::WHITE);
                (
                    inherited_alpha * (1.0 - grp_trans.clamp(0.0, 1.0)),
                    Color3::new(
                        inherited_tint.r * grp_color.r,
                        inherited_tint.g * grp_color.g,
                        inherited_tint.b * grp_color.b,
                    ),
                )
            } else {
                (inherited_alpha, inherited_tint)
            };

            let next_rot = node.rotation;
            out_nodes.push(node);

            self.layout_children_of_container(
                tree,
                cid,
                pos,
                sz,
                next_rot,
                ui_scale,
                next_alpha,
                next_tint,
                child_clip,
                tree_counter,
                out_nodes,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn build_resolved_node(
        &self,
        tree: &InstanceTree,
        id: InstanceId,
        pos: Vector2,
        size: Vector2,
        parent_rot: f32,
        inherited_alpha: f32,
        inherited_tint: Color3,
        clip_rect: Option<ClipRect>,
        tree_order: usize,
    ) -> ResolvedGuiNode {
        let inst = tree.get(id).expect("GuiObject instance exists");
        let class_name = inst.class_name.clone();
        let name = inst.name.clone();
        let visible = inst
            .get_property("Visible")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let active = inst
            .get_property("Active")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let clips_descendants = inst
            .get_property("ClipsDescendants")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let rot = parent_rot
            + inst
                .get_property("Rotation")
                .and_then(|v| v.as_f32())
                .unwrap_or(0.0);
        let z_index = inst
            .get_property("ZIndex")
            .and_then(|v| v.as_i64())
            .unwrap_or(1) as i32;

        let mut bg_color = inst
            .get_property("BackgroundColor3")
            .and_then(|v| v.as_color3())
            .unwrap_or(Color3::WHITE);
        bg_color = Color3::new(
            bg_color.r * inherited_tint.r,
            bg_color.g * inherited_tint.g,
            bg_color.b * inherited_tint.b,
        );

        // Apply AutoButtonColor hover / press darkening on GuiButtons
        let auto_btn_color = inst
            .get_property("AutoButtonColor")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if auto_btn_color {
            if self.pressed_instances.contains(&id) {
                bg_color = bg_color.lerp(Color3::BLACK, 0.25);
            } else if self.hovered_instances.contains(&id) {
                bg_color = bg_color.lerp(Color3::BLACK, 0.10);
            }
        }

        let raw_bg_trans = inst
            .get_property("BackgroundTransparency")
            .and_then(|v| v.as_f32())
            .unwrap_or(0.0)
            .clamp(0.0, 1.0);
        let bg_alpha = (1.0 - raw_bg_trans) * inherited_alpha;
        let background_transparency = 1.0 - bg_alpha;

        let border_color = inst
            .get_property("BorderColor3")
            .and_then(|v| v.as_color3())
            .unwrap_or(Color3::BLACK);
        let border_size_pixel = inst
            .get_property("BorderSizePixel")
            .and_then(|v| v.as_i64())
            .unwrap_or(1) as i32;

        // Inspect child UICorner, UIStroke, UIGradient, UITextSizeConstraint
        let mut corner_radius_px = 0.0f32;
        let mut stroke_color = None;
        let mut stroke_thickness = 0.0f32;
        let mut stroke_transparency = 0.0f32;
        let mut gradient_color = None;
        let mut gradient_rotation = 0.0f32;
        let mut min_text_size = 1.0f32;
        let mut max_text_size = 100.0f32;

        for child_id in tree.get_children(id) {
            let Some(c_inst) = tree.get(child_id) else {
                continue;
            };
            match c_inst.class_name.as_str() {
                "UICorner" => {
                    if let Some(cr) = c_inst.get_property("CornerRadius").and_then(|v| v.as_udim()) {
                        let min_dim = size.x.min(size.y);
                        corner_radius_px =
                            (cr.scale * min_dim + (cr.offset as f32)).clamp(0.0, min_dim * 0.5);
                    }
                }
                "UIStroke" => {
                    let enabled = c_inst
                        .get_property("Enabled")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(true);
                    if enabled {
                        stroke_color = c_inst.get_property("Color").and_then(|v| v.as_color3());
                        stroke_thickness = c_inst
                            .get_property("Thickness")
                            .and_then(|v| v.as_f32())
                            .unwrap_or(1.0);
                        stroke_transparency = c_inst
                            .get_property("Transparency")
                            .and_then(|v| v.as_f32())
                            .unwrap_or(0.0);
                    }
                }
                "UIGradient" => {
                    let enabled = c_inst
                        .get_property("Enabled")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(true);
                    if enabled {
                        gradient_color = c_inst.get_property("Color").and_then(|v| v.as_color3());
                        gradient_rotation = c_inst
                            .get_property("Rotation")
                            .and_then(|v| v.as_f32())
                            .unwrap_or(0.0);
                    }
                }
                "UITextSizeConstraint" => {
                    min_text_size = c_inst
                        .get_property("MinTextSize")
                        .and_then(|v| v.as_i64())
                        .unwrap_or(1) as f32;
                    max_text_size = c_inst
                        .get_property("MaxTextSize")
                        .and_then(|v| v.as_i64())
                        .unwrap_or(100) as f32;
                }
                _ => {}
            }
        }

        let is_text_class = matches!(class_name.as_str(), "TextLabel" | "TextButton" | "TextBox");
        let text = if is_text_class {
            let t = inst
                .get_property("Text")
                .and_then(|v| v.as_str().map(|s| s.to_string()))
                .unwrap_or_default();
            if t.is_empty() && class_name == "TextBox" {
                inst.get_property("PlaceholderText")
                    .and_then(|v| v.as_str().map(|s| s.to_string()))
            } else {
                Some(t)
            }
        } else {
            None
        };

        let text_color = inst
            .get_property("TextColor3")
            .and_then(|v| v.as_color3())
            .unwrap_or(Color3::BLACK);
        let text_transparency = inst
            .get_property("TextTransparency")
            .and_then(|v| v.as_f32())
            .unwrap_or(0.0);
        let text_scaled = inst
            .get_property("TextScaled")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let text_wrapped = inst
            .get_property("TextWrapped")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        let raw_text_size = inst
            .get_property("TextSize")
            .and_then(|v| v.as_f32())
            .unwrap_or(14.0);
        let text_size = if text_scaled {
            let char_count = text.as_ref().map(|s| s.len().max(1)).unwrap_or(1) as f32;
            let fit_w = (size.x / (char_count * 0.6)).max(1.0);
            let fit_h = (size.y * 0.8).max(1.0);
            fit_w.min(fit_h).clamp(min_text_size, max_text_size)
        } else {
            raw_text_size.clamp(min_text_size, max_text_size)
        };

        let text_x_align = match inst
            .get_property("TextXAlignment")
            .and_then(|v| v.into_string())
            .as_deref()
            .unwrap_or("Center")
        {
            "Left" => TextXAlignment::Left,
            "Right" => TextXAlignment::Right,
            _ => TextXAlignment::Center,
        };
        let text_y_align = match inst
            .get_property("TextYAlignment")
            .and_then(|v| v.into_string())
            .as_deref()
            .unwrap_or("Center")
        {
            "Top" => TextYAlignment::Top,
            "Bottom" => TextYAlignment::Bottom,
            _ => TextYAlignment::Center,
        };
        let text_stroke_color = inst
            .get_property("TextStrokeColor3")
            .and_then(|v| v.as_color3())
            .unwrap_or(Color3::BLACK);
        let text_stroke_transparency = inst
            .get_property("TextStrokeTransparency")
            .and_then(|v| v.as_f32())
            .unwrap_or(1.0);

        let image = if matches!(class_name.as_str(), "ImageLabel" | "ImageButton") {
            inst.get_property("Image")
                .and_then(|v| v.as_str().map(|s| s.to_string()))
                .filter(|s| !s.is_empty())
        } else {
            None
        };
        let image_color = inst
            .get_property("ImageColor3")
            .and_then(|v| v.as_color3())
            .unwrap_or(Color3::WHITE);
        let image_transparency = inst
            .get_property("ImageTransparency")
            .and_then(|v| v.as_f32())
            .unwrap_or(0.0);

        ResolvedGuiNode {
            instance_id: id,
            class_name,
            name,
            position: pos,
            size,
            rotation: rot,
            z_index,
            tree_order,
            visible,
            active,
            clips_descendants,
            clip_rect,
            background_color: bg_color,
            background_transparency,
            border_color,
            border_size_pixel,
            corner_radius_px,
            stroke_color,
            stroke_thickness,
            stroke_transparency,
            gradient_color,
            gradient_rotation,
            text,
            text_color,
            text_transparency,
            text_size,
            text_scaled,
            text_wrapped,
            text_x_align,
            text_y_align,
            text_stroke_color,
            text_stroke_transparency,
            image,
            image_color,
            image_transparency,
        }
    }

    fn append_nodes_to_draw_list(&mut self, nodes: &[ResolvedGuiNode]) {
        let mut active_clip: Option<ClipRect> = None;

        for node in nodes {
            if !node.visible {
                continue;
            }
            if node.clip_rect != active_clip {
                if active_clip.is_some() {
                    self.draw_commands.push(UiDrawCommand::PopClipRect);
                }
                if let Some(new_clip) = node.clip_rect {
                    self.draw_commands
                        .push(UiDrawCommand::PushClipRect(new_clip));
                }
                active_clip = node.clip_rect;
            }

            let fill_alpha = (1.0 - node.background_transparency).clamp(0.0, 1.0);
            let (stroke_color, stroke_thickness, stroke_alpha) =
                if let Some(sc) = node.stroke_color {
                    (
                        sc,
                        node.stroke_thickness,
                        (1.0 - node.stroke_transparency).clamp(0.0, 1.0),
                    )
                } else if node.border_size_pixel > 0 && node.corner_radius_px <= 0.0 {
                    (node.border_color, node.border_size_pixel as f32, fill_alpha)
                } else {
                    (Color3::BLACK, 0.0, 0.0)
                };

            if fill_alpha > 0.0 || stroke_alpha > 0.0 {
                self.draw_commands.push(UiDrawCommand::DrawRect {
                    instance_id: node.instance_id,
                    position: node.position,
                    size: node.size,
                    rotation: node.rotation,
                    fill_color: node.background_color,
                    fill_alpha,
                    gradient_color: node.gradient_color,
                    gradient_rotation: node.gradient_rotation,
                    corner_radius: node.corner_radius_px,
                    stroke_color,
                    stroke_thickness,
                    stroke_alpha,
                });
            }

            if let Some(ref img) = node.image {
                let img_alpha = (1.0 - node.image_transparency).clamp(0.0, 1.0);
                if img_alpha > 0.0 {
                    self.draw_commands.push(UiDrawCommand::DrawImage {
                        instance_id: node.instance_id,
                        position: node.position,
                        size: node.size,
                        image_asset: img.clone(),
                        tint_color: node.image_color,
                        alpha: img_alpha,
                        corner_radius: node.corner_radius_px,
                    });
                }
            }

            if let Some(ref txt) = node.text {
                let txt_alpha = (1.0 - node.text_transparency).clamp(0.0, 1.0);
                if !txt.is_empty() && txt_alpha > 0.0 {
                    self.draw_commands.push(UiDrawCommand::DrawText {
                        instance_id: node.instance_id,
                        position: node.position,
                        size: node.size,
                        text: txt.clone(),
                        color: node.text_color,
                        alpha: txt_alpha,
                        font_size: node.text_size,
                        x_align: node.text_x_align,
                        y_align: node.text_y_align,
                        stroke_color: node.text_stroke_color,
                        stroke_alpha: (1.0 - node.text_stroke_transparency).clamp(0.0, 1.0),
                    });
                }
            }
        }

        if active_clip.is_some() {
            self.draw_commands.push(UiDrawCommand::PopClipRect);
        }
    }

    fn resolve_billboard_gui_rect(
        &self,
        tree: &InstanceTree,
        bg_id: InstanceId,
        camera_cframe: CFrame,
        camera_fov_deg: f32,
    ) -> Option<(Vector2, Vector2)> {
        let inst = tree.get(bg_id)?;
        let adornee_id = inst
            .get_property("Adornee")
            .and_then(|v| match v {
                PropertyValue::InstanceRef(r) => r,
                _ => None,
            })
            .or(inst.parent)?;
        let world_pos = tree
            .get(adornee_id)
            .and_then(|a| a.get_property("Position"))
            .and_then(|v| v.as_vector3())
            .unwrap_or(Vector3::ZERO);
        let studs_offset = inst
            .get_property("StudsOffset")
            .and_then(|v| v.as_vector3())
            .unwrap_or(Vector3::ZERO);
        let target_world = world_pos + studs_offset;

        let max_dist = inst
            .get_property("MaxDistance")
            .and_then(|v| v.as_f32())
            .unwrap_or(0.0);
        let dist = camera_cframe.position.distance(target_world);
        if max_dist > 0.0 && dist > max_dist {
            return None;
        }

        // Transform world point into camera space (Roblox camera looks down -Z)
        let cam_space = camera_cframe.point_to_object_space(target_world);
        if cam_space.z >= -0.05 {
            return None;
        }
        let depth = -cam_space.z;
        let half_fov_tan = (camera_fov_deg.to_radians() * 0.5).tan().max(1e-4);
        let aspect = (self.viewport_size.x / self.viewport_size.y.max(1.0)).max(1e-4);

        let ndc_x = cam_space.x / (depth * half_fov_tan * aspect);
        let ndc_y = cam_space.y / (depth * half_fov_tan);

        let screen_cx = (ndc_x * 0.5 + 0.5) * self.viewport_size.x;
        let screen_cy = (0.5 - ndc_y * 0.5) * self.viewport_size.y;

        let size_udim = inst
            .get_property("Size")
            .and_then(|v| v.as_udim2())
            .unwrap_or(UDim2::from_offset(200, 50));
        let pixels_per_stud = (self.viewport_size.y / (2.0 * depth * half_fov_tan)).max(1.0);
        let w = size_udim.x.scale * pixels_per_stud + (size_udim.x.offset as f32);
        let h = size_udim.y.scale * pixels_per_stud + (size_udim.y.offset as f32);

        Some((
            Vector2::new(screen_cx - w * 0.5, screen_cy - h * 0.5),
            Vector2::new(w.max(0.0), h.max(0.0)),
        ))
    }

    /// Returns all visible `GuiObject` instance IDs at `(x, y)` in front-to-back Z-order.
    pub fn get_gui_objects_at_position(&self, x: f32, y: f32) -> Vec<InstanceId> {
        self.resolved_nodes
            .iter()
            .rev()
            .filter(|n| n.contains_point(x, y))
            .map(|n| n.instance_id)
            .collect()
    }

    /// Processes pointer movement at `(x, y)` and fires `MouseEnter` / `MouseLeave`.
    pub fn process_mouse_move(&mut self, x: f32, y: f32) {
        let hit_set: HashSet<InstanceId> =
            self.get_gui_objects_at_position(x, y).into_iter().collect();
        let ix = x.round() as i32;
        let iy = y.round() as i32;

        for &entered in hit_set.difference(&self.hovered_instances) {
            if let Some(sig) = self.signals.get(&entered) {
                sig.mouse_enter.fire((ix, iy));
            }
        }
        for &left in self.hovered_instances.difference(&hit_set) {
            if let Some(sig) = self.signals.get(&left) {
                sig.mouse_leave.fire((ix, iy));
            }
        }
        self.hovered_instances = hit_set;
    }

    /// Simulates a full mouse click (Down + Up + Click + Activated) at `(x, y)` and returns
    /// the top-most active interactive `GuiObject` that handled the click.
    pub fn process_click(&mut self, tree: &InstanceTree, x: f32, y: f32) -> Option<InstanceId> {
        self.process_mouse_move(x, y);
        let ix = x.round() as i32;
        let iy = y.round() as i32;

        let target_id = self
            .resolved_nodes
            .iter()
            .rev()
            .find(|n| {
                n.contains_point(x, y)
                    && (n.active
                        || tree.is_a(n.instance_id, "GuiButton")
                        || n.class_name == "TextBox")
            })
            .map(|n| n.instance_id);

        if let Some(prev_focus) = self.focused_textbox {
            if Some(prev_focus) != target_id {
                if let Some(sig) = self.signals.get(&prev_focus) {
                    sig.focus_lost.fire(false);
                }
                self.focused_textbox = None;
            }
        }

        if let Some(id) = target_id {
            self.pressed_instances.insert(id);
            if let Some(sig) = self.signals.get(&id) {
                sig.mouse_button1_down.fire((ix, iy));
                sig.mouse_button1_up.fire((ix, iy));
                sig.mouse_button1_click.fire(());
                sig.activated.fire(());
            }
            self.pressed_instances.remove(&id);

            if tree
                .get(id)
                .map(|i| i.class_name == "TextBox")
                .unwrap_or(false)
            {
                self.focused_textbox = Some(id);
                if let Some(sig) = self.signals.get(&id) {
                    sig.focused.fire(());
                }
            }
        }

        target_id
    }

    /// Rasterizes the current `draw_commands` into an RGBA8 `SoftwareFramebuffer`.
    pub fn render_to_framebuffer(&self, width: u32, height: u32) -> SoftwareFramebuffer {
        let mut fb = SoftwareFramebuffer::new(width, height);
        fb.execute_draw_commands(&self.draw_commands);
        fb
    }
}

fn parse_z_behavior(tree: &InstanceTree, id: InstanceId) -> ZIndexBehavior {
    match tree
        .get(id)
        .and_then(|i| i.get_property("ZIndexBehavior"))
        .and_then(|v| v.into_string())
        .as_deref()
        .unwrap_or("Sibling")
    {
        "Global" => ZIndexBehavior::Global,
        _ => ZIndexBehavior::Sibling,
    }
}

fn sort_layer_nodes(nodes: &mut [ResolvedGuiNode], behavior: ZIndexBehavior) {
    match behavior {
        ZIndexBehavior::Global => {
            nodes.sort_by_key(|n| (n.z_index, n.tree_order));
        }
        ZIndexBehavior::Sibling => {
            // In Sibling mode, tree traversal order already reflects parent -> children order;
            // siblings with higher ZIndex are sorted when share-level, or by (z_index, tree_order) within flat groups
            nodes.sort_by_key(|n| (n.z_index, n.tree_order));
        }
    }
}

fn compute_gui_object_size(
    tree: &InstanceTree,
    id: InstanceId,
    parent_size: Vector2,
    ui_scale: f32,
) -> Vector2 {
    let Some(inst) = tree.get(id) else {
        return Vector2::ZERO;
    };
    let size_udim = inst
        .get_property("Size")
        .and_then(|v| v.as_udim2())
        .unwrap_or(UDim2::from_offset(100, 100));
    let size_constraint = inst
        .get_property("SizeConstraint")
        .and_then(|v| v.into_string())
        .unwrap_or_else(|| "RelativeXY".to_string());

    let (base_x, base_y) = match size_constraint.as_str() {
        "RelativeXX" => (parent_size.x, parent_size.x),
        "RelativeYY" => (parent_size.y, parent_size.y),
        _ => (parent_size.x, parent_size.y),
    };

    let mut w = size_udim.x.scale * base_x + (size_udim.x.offset as f32) * ui_scale;
    let mut h = size_udim.y.scale * base_y + (size_udim.y.offset as f32) * ui_scale;

    // Apply child UIAspectRatioConstraint and UISizeConstraint
    for child_id in tree.get_children(id) {
        let Some(c_inst) = tree.get(child_id) else {
            continue;
        };
        match c_inst.class_name.as_str() {
            "UIAspectRatioConstraint" => {
                let ratio = c_inst
                    .get_property("AspectRatio")
                    .and_then(|v| v.as_f32())
                    .unwrap_or(1.0)
                    .max(1e-4);
                let dom = c_inst
                    .get_property("DominantAxis")
                    .and_then(|v| v.into_string())
                    .unwrap_or_else(|| "Width".to_string());
                if dom == "Height" {
                    w = h * ratio;
                } else {
                    h = w / ratio;
                }
            }
            "UISizeConstraint" => {
                let min_s = c_inst
                    .get_property("MinSize")
                    .and_then(|v| v.as_vector2())
                    .unwrap_or(Vector2::ZERO);
                let max_s = c_inst
                    .get_property("MaxSize")
                    .and_then(|v| v.as_vector2())
                    .unwrap_or(Vector2::new(f32::INFINITY, f32::INFINITY));
                w = w.clamp(min_s.x, max_s.x);
                h = h.clamp(min_s.y, max_s.y);
            }
            _ => {}
        }
    }

    Vector2::new(w.max(0.0), h.max(0.0))
}

fn compute_gui_object_position(
    tree: &InstanceTree,
    id: InstanceId,
    parent_origin: Vector2,
    parent_size: Vector2,
    resolved_size: Vector2,
    ui_scale: f32,
) -> Vector2 {
    let Some(inst) = tree.get(id) else {
        return parent_origin;
    };
    let pos_udim = inst
        .get_property("Position")
        .and_then(|v| v.as_udim2())
        .unwrap_or_default();
    let anchor = inst
        .get_property("AnchorPoint")
        .and_then(|v| v.as_vector2())
        .unwrap_or(Vector2::ZERO);

    let x = parent_origin.x + pos_udim.x.scale * parent_size.x
        + (pos_udim.x.offset as f32) * ui_scale
        - anchor.x * resolved_size.x;
    let y = parent_origin.y + pos_udim.y.scale * parent_size.y
        + (pos_udim.y.offset as f32) * ui_scale
        - anchor.y * resolved_size.y;
    Vector2::new(x, y)
}

fn read_list_layout_params(
    tree: &InstanceTree,
    ll_id: InstanceId,
) -> (bool, UDim, String, String, bool) {
    let Some(inst) = tree.get(ll_id) else {
        return (
            true,
            UDim::default(),
            "Left".to_string(),
            "Top".to_string(),
            false,
        );
    };
    let fill_vertical = inst
        .get_property("FillDirection")
        .and_then(|v| v.into_string())
        .as_deref()
        .unwrap_or("Vertical")
        != "Horizontal";
    let padding = inst
        .get_property("Padding")
        .and_then(|v| v.as_udim())
        .unwrap_or_default();
    let h_align = inst
        .get_property("HorizontalAlignment")
        .and_then(|v| v.into_string())
        .unwrap_or_else(|| "Left".to_string());
    let v_align = inst
        .get_property("VerticalAlignment")
        .and_then(|v| v.into_string())
        .unwrap_or_else(|| "Top".to_string());
    let sort_by_name = inst
        .get_property("SortOrder")
        .and_then(|v| v.into_string())
        .as_deref()
        .unwrap_or("LayoutOrder")
        == "Name";
    (fill_vertical, padding, h_align, v_align, sort_by_name)
}

fn read_grid_layout_params(
    tree: &InstanceTree,
    gl_id: InstanceId,
) -> (UDim2, UDim2, i32, bool) {
    let Some(inst) = tree.get(gl_id) else {
        return (
            UDim2::from_offset(100, 100),
            UDim2::from_offset(5, 5),
            0,
            false,
        );
    };
    let cell_size = inst
        .get_property("CellSize")
        .and_then(|v| v.as_udim2())
        .unwrap_or(UDim2::from_offset(100, 100));
    let cell_pad = inst
        .get_property("CellPadding")
        .and_then(|v| v.as_udim2())
        .unwrap_or(UDim2::from_offset(5, 5));
    let max_cells = inst
        .get_property("FillDirectionMaxCells")
        .and_then(|v| v.as_i64())
        .unwrap_or(0) as i32;
    let sort_by_name = inst
        .get_property("SortOrder")
        .and_then(|v| v.into_string())
        .as_deref()
        .unwrap_or("LayoutOrder")
        == "Name";
    (cell_size, cell_pad, max_cells, sort_by_name)
}

fn sort_gui_children(tree: &InstanceTree, children: &mut [InstanceId], sort_by_name: bool) {
    if sort_by_name {
        children.sort_by(|&a, &b| {
            let na = tree.get(a).map(|i| i.name.as_str()).unwrap_or("");
            let nb = tree.get(b).map(|i| i.name.as_str()).unwrap_or("");
            na.cmp(nb).then_with(|| a.cmp(&b))
        });
    } else {
        children.sort_by_key(|&id| {
            let lo = tree
                .get(id)
                .and_then(|i| i.get_property("LayoutOrder"))
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            (lo, id)
        });
    }
}

pub fn estimate_text_bounds(text: &str, font_size: f32) -> Vector2 {
    if text.is_empty() {
        return Vector2::ZERO;
    }
    let lines: Vec<&str> = text.lines().collect();
    let max_chars = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as f32;
    let line_count = lines.len().max(1) as f32;
    let char_w = font_size * 0.6;
    let line_h = font_size * 1.15;
    Vector2::new(max_chars * char_w, line_count * line_h)
}

/// Pure-Rust RGBA8 software framebuffer for rasterizing Roblox UI hierarchies.
#[derive(Debug, Clone)]
pub struct SoftwareFramebuffer {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<[u8; 4]>,
    clip_stack: Vec<ClipRect>,
}

impl SoftwareFramebuffer {
    pub fn new(width: u32, height: u32) -> Self {
        let len = (width as usize) * (height as usize);
        Self {
            width,
            height,
            pixels: vec![[0, 0, 0, 0]; len],
            clip_stack: Vec::new(),
        }
    }

    pub fn clear(&mut self, color: Color3, alpha: f32) {
        let rgba = color_to_rgba(color, alpha);
        self.pixels.fill(rgba);
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let idx = (y as usize) * (self.width as usize) + (x as usize);
        self.pixels.get(idx).copied()
    }

    pub fn non_transparent_pixel_count(&self) -> usize {
        self.pixels.iter().filter(|p| p[3] > 0).count()
    }

    pub fn to_rgba_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.pixels.len() * 4);
        for px in &self.pixels {
            out.extend_from_slice(px);
        }
        out
    }

    pub fn save_ppm<P: AsRef<std::path::Path>>(&self, path: P) -> Result<(), String> {
        use std::io::Write;
        let mut file = std::fs::File::create(path.as_ref())
            .map_err(|e| format!("Failed to create PPM {:?}: {e}", path.as_ref()))?;
        write!(file, "P6\n{} {}\n255\n", self.width, self.height)
            .map_err(|e| format!("Failed to write PPM header: {e}"))?;
        let mut rgb = Vec::with_capacity(self.pixels.len() * 3);
        for px in &self.pixels {
            rgb.push(px[0]);
            rgb.push(px[1]);
            rgb.push(px[2]);
        }
        file.write_all(&rgb)
            .map_err(|e| format!("Failed to write PPM data: {e}"))
    }

    pub fn execute_draw_commands(&mut self, commands: &[UiDrawCommand]) {
        self.clip_stack.clear();
        let full_screen = ClipRect::new(0.0, 0.0, self.width as f32, self.height as f32);

        for cmd in commands {
            let active_clip = self.clip_stack.last().copied().unwrap_or(full_screen);
            match cmd {
                UiDrawCommand::PushClipRect(rect) => {
                    self.clip_stack.push(active_clip.intersect(*rect));
                }
                UiDrawCommand::PopClipRect => {
                    self.clip_stack.pop();
                }
                UiDrawCommand::DrawRect {
                    position,
                    size,
                    fill_color,
                    fill_alpha,
                    gradient_color,
                    corner_radius,
                    stroke_color,
                    stroke_thickness,
                    stroke_alpha,
                    ..
                } => {
                    self.rasterize_rounded_rect(
                        *position,
                        *size,
                        *fill_color,
                        *fill_alpha,
                        *gradient_color,
                        *corner_radius,
                        *stroke_color,
                        *stroke_thickness,
                        *stroke_alpha,
                        active_clip,
                    );
                }
                UiDrawCommand::DrawImage {
                    position,
                    size,
                    tint_color,
                    alpha,
                    corner_radius,
                    ..
                } => {
                    self.rasterize_rounded_rect(
                        *position,
                        *size,
                        *tint_color,
                        *alpha,
                        None,
                        *corner_radius,
                        Color3::BLACK,
                        0.0,
                        0.0,
                        active_clip,
                    );
                }
                UiDrawCommand::DrawText {
                    position,
                    size,
                    text,
                    color,
                    alpha,
                    font_size,
                    x_align,
                    y_align,
                    ..
                } => {
                    self.rasterize_text(
                        *position,
                        *size,
                        text,
                        *color,
                        *alpha,
                        *font_size,
                        *x_align,
                        *y_align,
                        active_clip,
                    );
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn rasterize_rounded_rect(
        &mut self,
        pos: Vector2,
        size: Vector2,
        fill_color: Color3,
        fill_alpha: f32,
        gradient_color: Option<Color3>,
        corner_radius: f32,
        stroke_color: Color3,
        stroke_thickness: f32,
        stroke_alpha: f32,
        clip: ClipRect,
    ) {
        let pad = stroke_thickness.ceil().max(0.0);
        let min_x = (pos.x - pad).floor().max(clip.min_x).max(0.0) as u32;
        let min_y = (pos.y - pad).floor().max(clip.min_y).max(0.0) as u32;
        let max_x = (pos.x + size.x + pad)
            .ceil()
            .min(clip.max_x)
            .min(self.width as f32) as u32;
        let max_y = (pos.y + size.y + pad)
            .ceil()
            .min(clip.max_y)
            .min(self.height as f32) as u32;

        let cx = pos.x + size.x * 0.5;
        let cy = pos.y + size.y * 0.5;
        let hx = size.x * 0.5;
        let hy = size.y * 0.5;
        let r = corner_radius.clamp(0.0, hx.min(hy));

        for py in min_y..max_y {
            for px in min_x..max_x {
                let fx = (px as f32) + 0.5;
                let fy = (py as f32) + 0.5;
                let qx = (fx - cx).abs() - (hx - r);
                let qy = (fy - cy).abs() - (hy - r);
                let sdf = (qx.max(0.0).hypot(qy.max(0.0))) + qx.max(qy).min(0.0) - r;

                if sdf <= 0.0 && fill_alpha > 0.0 {
                    let c = if let Some(gc) = gradient_color {
                        let t = ((fx - pos.x) / size.x.max(1.0)).clamp(0.0, 1.0);
                        fill_color.lerp(gc, t)
                    } else {
                        fill_color
                    };
                    self.blend_pixel(px, py, c, fill_alpha);
                } else if stroke_thickness > 0.0 && sdf > 0.0 && sdf <= stroke_thickness && stroke_alpha > 0.0 {
                    self.blend_pixel(px, py, stroke_color, stroke_alpha);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn rasterize_text(
        &mut self,
        pos: Vector2,
        size: Vector2,
        text: &str,
        color: Color3,
        alpha: f32,
        font_size: f32,
        x_align: TextXAlignment,
        y_align: TextYAlignment,
        clip: ClipRect,
    ) {
        let scale = ((font_size / 7.0).round() as i32).max(1);
        let glyph_w = 5 * scale;
        let glyph_h = 7 * scale;
        let spacing = scale;
        let char_count = text.chars().count() as i32;
        let total_w = (char_count * (glyph_w + spacing) - spacing).max(0) as f32;
        let total_h = glyph_h as f32;

        let start_x = match x_align {
            TextXAlignment::Left => pos.x + 2.0,
            TextXAlignment::Center => pos.x + (size.x - total_w) * 0.5,
            TextXAlignment::Right => pos.x + size.x - total_w - 2.0,
        };
        let start_y = match y_align {
            TextYAlignment::Top => pos.y + 2.0,
            TextYAlignment::Center => pos.y + (size.y - total_h) * 0.5,
            TextYAlignment::Bottom => pos.y + size.y - total_h - 2.0,
        };

        for (idx, ch) in text.chars().enumerate() {
            let bitmap = glyph_5x7(ch);
            let gx = start_x.round() as i32 + (idx as i32) * (glyph_w + spacing);
            let gy = start_y.round() as i32;

            for (row_idx, &row_bits) in bitmap.iter().enumerate() {
                for col_idx in 0..5 {
                    if (row_bits >> (4 - col_idx)) & 1 == 1 {
                        for sy in 0..scale {
                            for sx in 0..scale {
                                let px = gx + col_idx * scale + sx;
                                let py = gy + (row_idx as i32) * scale + sy;
                                if px >= 0
                                    && py >= 0
                                    && (px as u32) < self.width
                                    && (py as u32) < self.height
                                    && clip.contains(px as f32 + 0.5, py as f32 + 0.5)
                                {
                                    self.blend_pixel(px as u32, py as u32, color, alpha);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn blend_pixel(&mut self, x: u32, y: u32, src_color: Color3, src_alpha: f32) {
        let idx = (y as usize) * (self.width as usize) + (x as usize);
        let Some(dst) = self.pixels.get_mut(idx) else {
            return;
        };
        let sa = src_alpha.clamp(0.0, 1.0);
        let da = (dst[3] as f32) / 255.0;
        let out_a = sa + da * (1.0 - sa);
        if out_a <= 1e-6 {
            return;
        }
        let sr = src_color.r.clamp(0.0, 1.0);
        let sg = src_color.g.clamp(0.0, 1.0);
        let sb = src_color.b.clamp(0.0, 1.0);
        let dr = (dst[0] as f32) / 255.0;
        let dg = (dst[1] as f32) / 255.0;
        let db = (dst[2] as f32) / 255.0;

        let or = (sr * sa + dr * da * (1.0 - sa)) / out_a;
        let og = (sg * sa + dg * da * (1.0 - sa)) / out_a;
        let ob = (sb * sa + db * da * (1.0 - sa)) / out_a;

        *dst = [
            (or * 255.0).round() as u8,
            (og * 255.0).round() as u8,
            (ob * 255.0).round() as u8,
            (out_a * 255.0).round() as u8,
        ];
    }
}

fn color_to_rgba(c: Color3, alpha: f32) -> [u8; 4] {
    [
        (c.r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.b.clamp(0.0, 1.0) * 255.0).round() as u8,
        (alpha.clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}

fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch.to_ascii_uppercase() {
        ' ' => [0, 0, 0, 0, 0, 0, 0],
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100],
        'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' | '0' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
        '.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00110, 0b00110],
        ',' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00010, 0b00010, 0b00100],
        ':' => [0b00000, 0b00110, 0b00110, 0b00000, 0b00110, 0b00110, 0b00000],
        '-' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        '_' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b11111],
        '/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
        '|' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        '(' | '[' => [0b00110, 0b01000, 0b01000, 0b01000, 0b01000, 0b01000, 0b00110],
        ')' | ']' => [0b01100, 0b00010, 0b00010, 0b00010, 0b00010, 0b00010, 0b01100],
        '>' | '▶' => [0b10000, 0b11000, 0b11100, 0b11110, 0b11100, 0b11000, 0b10000],
        '<' => [0b00001, 0b00011, 0b00111, 0b01111, 0b00111, 0b00011, 0b00001],
        '+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
        '!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100],
        '?' => [0b01110, 0b10001, 0b00001, 0b00110, 0b00100, 0b00000, 0b00100],
        _ => [0b11111, 0b10001, 0b10101, 0b10101, 0b10101, 0b10001, 0b11111],
    }
}
