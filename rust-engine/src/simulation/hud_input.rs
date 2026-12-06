use crate::bridge::EngineToReactEvent;
use crate::components::*;
use crate::config::{
    COMMAND_CARD_BTN_HEIGHT, COMMAND_CARD_BTN_WIDTH, COMMAND_CARD_GAP, COMMAND_CARD_HEIGHT,
    COMMAND_CARD_PADDING, COMMAND_CARD_WIDTH, HUD_MARGIN, MINIMAP_SIZE, SELECTION_PANEL_HEIGHT,
    SELECTION_PANEL_WIDTH,
};
use crate::map::{MAP_HEIGHT, MAP_WIDTH};
use crate::resources::SpecializationPath;
use crate::simulation::commands::set_player_formation_and_reform;
use crate::simulation::economy::send_sync_event;
use crate::GameEngine;

// Bấm nút UI trên HUD Bevy (Góc trên, Minimap, Bảng nút lệnh góc dưới phải)
pub fn check_bevy_hud_click(engine: &mut GameEngine, sx: f32, sy: f32) -> bool {
    let vw = engine.camera.viewport_w;
    let vh = engine.camera.viewport_h;

    // -2. Nút chỉnh tốc độ game (1.0x -> 1.25x -> 1.5x -> 2.0x) (x ~ vw - 570, y: 10..42, w: 85)
    if (vw - 570.0..=vw - 485.0).contains(&sx) && (10.0..=42.0).contains(&sy) {
        let cur = engine.settings.game_speed.clamp(1.0, 2.0);
        let next = if cur < 1.24 {
            1.25
        } else if cur < 1.49 {
            1.5
        } else if cur < 1.99 {
            2.0
        } else {
            1.0
        };
        engine.settings.game_speed = next;
        engine.top_bar_dirty = true;
        engine.outgoing_events.push(EngineToReactEvent::PlaySound {
            sound: "click".to_string(),
        });
        send_sync_event(engine);
        return true;
    }

    // -1. Nút đo FPS ở thanh trên cùng (click để bật/tắt bảng chi tiết hiệu năng)
    if (vw - 475.0..=vw - 400.0).contains(&sx) && (10.0..=42.0).contains(&sy) {
        engine.show_debug_overlay = !engine.show_debug_overlay;
        return true;
    }

    // -0.5. Nút mở Hướng Dẫn Chơi [H] (x ~ vw - 390, y: 10..42, w: 85)
    if (vw - 390.0..=vw - 305.0).contains(&sx) && (10.0..=42.0).contains(&sy) {
        engine
            .outgoing_events
            .push(EngineToReactEvent::OpenGuideModal);
        return true;
    }

    // 0. Nút mở Auto-Play [B] ở thanh trên cùng (x ~ vw - 295, y: 10..42, w: 95)
    if (vw - 295.0..=vw - 200.0).contains(&sx) && (10.0..=42.0).contains(&sy) {
        engine
            .outgoing_events
            .push(EngineToReactEvent::OpenAutoPlayModal);
        engine.autoplay_dirty = true;
        send_sync_event(engine);
        return true;
    }

    // 1. Nút mở Tech Tree [T] ở thanh trên cùng (x ~ vw - 190, y: 10..42, w: 90)
    if (vw - 190.0..=vw - 100.0).contains(&sx) && (10.0..=42.0).contains(&sy) {
        if engine.settings.auto_pause_on_tech {
            engine.is_paused = true;
        }
        engine
            .outgoing_events
            .push(EngineToReactEvent::OpenTechTreeModal);
        engine.tech_dirty = true;
        engine.autoplay_dirty = true;
        send_sync_event(engine);
        return true;
    }

    // 2. Nút Cài đặt [ESC] ở thanh trên cùng (x ~ vw - 90, y: 10..42, w: 80)
    if (vw - 90.0..=vw - 10.0).contains(&sx) && (10.0..=42.0).contains(&sy) {
        engine
            .outgoing_events
            .push(EngineToReactEvent::OpenSettingsModal);
        return true;
    }

    // 3. Minimap góc dưới trái
    let mm_min_x = HUD_MARGIN;
    let mm_max_x = HUD_MARGIN + MINIMAP_SIZE;
    let mm_min_y = vh - (HUD_MARGIN + MINIMAP_SIZE);
    let mm_max_y = vh - HUD_MARGIN;
    if (mm_min_x..=mm_max_x).contains(&sx) && (mm_min_y..=mm_max_y).contains(&sy) {
        let norm_x = (sx - mm_min_x) / MINIMAP_SIZE;
        let norm_y = (sy - mm_min_y) / MINIMAP_SIZE;
        engine.camera.x = norm_x * MAP_WIDTH;
        engine.camera.y = norm_y * MAP_HEIGHT;
        return true;
    }

    // 4. Selection Info Panel Canvas (đáy giữa màn hình): nhận click vào thẻ đơn vị & chặn xuyên qua bản đồ
    if engine.has_selection_info_content() {
        let sel_min_x = (vw - SELECTION_PANEL_WIDTH) * 0.5;
        let sel_max_x = (vw + SELECTION_PANEL_WIDTH) * 0.5;
        let sel_min_y = vh - (HUD_MARGIN + SELECTION_PANEL_HEIGHT);
        let sel_max_y = vh - HUD_MARGIN;
        if (sel_min_x..=sel_max_x).contains(&sx) && (sel_min_y..=sel_max_y).contains(&sy) {
            handle_selection_panel_left_click(engine, sx - sel_min_x, sy - sel_min_y);
            return true;
        }
    }

    // 5. Command Card góc dưới phải: chỉ nhận click nếu đang hiển thị
    if engine.has_command_card_content() {
        let cc_min_x = vw - (HUD_MARGIN + COMMAND_CARD_WIDTH);
        let cc_max_x = vw - HUD_MARGIN;
        let cc_min_y = vh - (HUD_MARGIN + COMMAND_CARD_HEIGHT);
        let cc_max_y = vh - HUD_MARGIN;
        if (cc_min_x..=cc_max_x).contains(&sx) && (cc_min_y..=cc_max_y).contains(&sy) {
            handle_command_card_click(engine, sx - cc_min_x, sy - cc_min_y);
            return true;
        }
    }

    false
}

pub fn handle_command_card_click(engine: &mut GameEngine, rel_x: f32, rel_y: f32) {
    let col_step = COMMAND_CARD_BTN_WIDTH + COMMAND_CARD_GAP;
    let row_step = COMMAND_CARD_BTN_HEIGHT + COMMAND_CARD_GAP;
    let col = ((rel_x - COMMAND_CARD_PADDING).max(0.0) / col_step).min(2.0) as usize;
    let row = ((rel_y - COMMAND_CARD_PADDING).max(0.0) / row_step).min(3.0) as usize;
    let btn_idx = row * 3 + col;

    // Nếu đang chọn Worker -> Nút xây nhà
    let has_worker = engine.selected_unit_ids.iter().any(|uid| {
        engine
            .units
            .iter()
            .any(|u| u.id == *uid && u.unit_type == UnitType::Engineer)
    });

    if has_worker {
        let is_science = engine.player_tech.chosen_specialization == Some(SpecializationPath::Science);
        match btn_idx {
            0 => engine.build_mode = Some(BuildingType::SupplyDepot),
            1 => engine.build_mode = Some(BuildingType::PowerReactor),
            2 => engine.build_mode = Some(BuildingType::Barracks),
            3 => engine.build_mode = Some(BuildingType::TurretTower),
            4 => engine.build_mode = Some(BuildingType::CommandCenter),
            5 => engine.build_mode = Some(BuildingType::EnergyConverter),
            6 if is_science => engine.build_mode = Some(BuildingType::Warship),
            7 if is_science => engine.build_mode = Some(BuildingType::LaserArtillery),
            9..=11 => {
                let next_form = engine.team_formation(Team::Player).next();
                set_player_formation_and_reform(engine, next_form);
                engine.outgoing_events.push(EngineToReactEvent::PlaySound {
                    sound: "click".to_string(),
                });
                send_sync_event(engine);
            }
            _ => {}
        }
        return;
    }

    // Nếu đang chọn Lính chiến đấu (không có Worker) -> 6 nút chọn trực tiếp đội hình
    if !engine.selected_unit_ids.is_empty() && btn_idx < 6 {
        let target_form = FormationType::from_index(btn_idx);
        set_player_formation_and_reform(engine, target_form);
        engine.outgoing_events.push(EngineToReactEvent::PlaySound {
            sound: "click".to_string(),
        });
        send_sync_event(engine);
        return;
    }

    // Nếu đang chọn Nhà -> Mua lính
    if let Some(bid) = engine.selected_building_id {
        let b = engine
            .buildings
            .iter()
            .find(|b| b.id == bid && b.team == Team::Player && b.build_progress >= 1.0)
            .cloned();
        if let Some(b) = b {
            match b.building_type {
                BuildingType::CommandCenter => {
                    if btn_idx == 0 {
                        try_queue_unit(engine, bid, UnitType::Engineer);
                    }
                }
                BuildingType::Barracks => match btn_idx {
                    0 => try_queue_unit(engine, bid, UnitType::ShockTrooper),
                    1 => try_queue_unit(engine, bid, UnitType::Rifleman),
                    2 if engine.player_tech.energy_shielding => {
                        try_queue_unit(engine, bid, UnitType::Vanguard);
                    }
                    3 if engine.player_tech.focused_laser => {
                        try_queue_unit(engine, bid, UnitType::LaserMarksman);
                    }
                    4 if engine.player_tech.dark_matter_rockets => {
                        try_queue_unit(engine, bid, UnitType::DarkRocketeer);
                    }
                    5 if engine.player_tech.celestial_flying_swords => {
                        try_queue_unit(engine, bid, UnitType::TaoistSwordmaster);
                    }
                    6 if engine.player_tech.void_cataclysm => {
                        try_queue_unit(engine, bid, UnitType::VoidWarlock);
                    }
                    7 if engine.player_tech.behemoth_mutation => {
                        try_queue_unit(engine, bid, UnitType::BehemothTitan);
                    }
                    8 if engine.player_tech.acid_banelings => {
                        try_queue_unit(engine, bid, UnitType::AcidBaneling);
                    }
                    9 if engine.player_tech.chosen_specialization
                        == Some(SpecializationPath::Monster) =>
                    {
                        try_queue_unit(engine, bid, UnitType::BroodQueen);
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }
}

pub fn handle_command_card_right_click(engine: &mut GameEngine, rel_x: f32, rel_y: f32) {
    let col_step = COMMAND_CARD_BTN_WIDTH + COMMAND_CARD_GAP;
    let row_step = COMMAND_CARD_BTN_HEIGHT + COMMAND_CARD_GAP;
    let col = ((rel_x - COMMAND_CARD_PADDING).max(0.0) / col_step).min(2.0) as usize;
    let row = ((rel_y - COMMAND_CARD_PADDING).max(0.0) / row_step).min(3.0) as usize;
    let btn_idx = row * 3 + col;

    if let Some(bid) = engine.selected_building_id {
        let b = engine
            .buildings
            .iter()
            .find(|b| b.id == bid && b.team == Team::Player && b.build_progress >= 1.0)
            .cloned();
        if let Some(b) = b {
            match b.building_type {
                BuildingType::CommandCenter => {
                    if btn_idx == 0 {
                        try_cancel_unit(engine, bid, UnitType::Engineer);
                    }
                }
                BuildingType::Barracks => match btn_idx {
                    0 => try_cancel_unit(engine, bid, UnitType::ShockTrooper),
                    1 => try_cancel_unit(engine, bid, UnitType::Rifleman),
                    2 if engine.player_tech.energy_shielding => {
                        try_cancel_unit(engine, bid, UnitType::Vanguard);
                    }
                    3 if engine.player_tech.focused_laser => {
                        try_cancel_unit(engine, bid, UnitType::LaserMarksman);
                    }
                    4 if engine.player_tech.dark_matter_rockets => {
                        try_cancel_unit(engine, bid, UnitType::DarkRocketeer);
                    }
                    5 if engine.player_tech.celestial_flying_swords => {
                        try_cancel_unit(engine, bid, UnitType::TaoistSwordmaster);
                    }
                    6 if engine.player_tech.void_cataclysm => {
                        try_cancel_unit(engine, bid, UnitType::VoidWarlock);
                    }
                    7 if engine.player_tech.behemoth_mutation => {
                        try_cancel_unit(engine, bid, UnitType::BehemothTitan);
                    }
                    8 if engine.player_tech.acid_banelings => {
                        try_cancel_unit(engine, bid, UnitType::AcidBaneling);
                    }
                    9 if engine.player_tech.chosen_specialization
                        == Some(SpecializationPath::Monster) =>
                    {
                        try_cancel_unit(engine, bid, UnitType::BroodQueen);
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }
}

pub fn try_queue_unit(engine: &mut GameEngine, bid: u32, u_type: UnitType) {
    if engine.player_eco.supply >= engine.player_eco.max_supply {
        return; // Hết dân số
    }

    let (mut min_cost, mut en_cost) = engine.config.get_unit_cost(u_type);
    if engine.player_tech.hive_proliferation {
        min_cost *= 0.65;
        en_cost *= 0.65;
    }
    if engine.player_eco.minerals >= min_cost && engine.player_eco.energy >= en_cost {
        if let Some(b) = engine.buildings.iter_mut().find(|b| b.id == bid) {
            if b.training_queue.len() < 5 {
                engine.player_eco.minerals -= min_cost;
                engine.player_eco.energy -= en_cost;
                b.training_queue.push(u_type);
                engine.outgoing_events.push(EngineToReactEvent::PlaySound {
                    sound: "train_unit".to_string(),
                });
            }
        }
    }
}

pub fn try_cancel_unit(engine: &mut GameEngine, bid: u32, u_type: UnitType) {
    let mut refunded = false;
    let mut spawn_pos = (0.0, 0.0);
    let (mut min_cost, mut en_cost) = engine.config.get_unit_cost(u_type);
    if engine.player_tech.hive_proliferation {
        min_cost *= 0.65;
        en_cost *= 0.65;
    }

    if let Some(b) = engine
        .buildings
        .iter_mut()
        .find(|b| b.id == bid && b.team == Team::Player)
    {
        // Tìm vị trí cuối cùng của đơn vị loại này trong hàng đợi để hủy
        if let Some(idx) = b.training_queue.iter().rposition(|&t| t == u_type) {
            b.training_queue.remove(idx);
            // Nếu đơn vị bị hủy là đơn vị đang chạy ở đầu hàng đợi
            if idx == 0 {
                b.training_timer = 0.0;
            }
            refunded = true;
            spawn_pos = (b.x, b.y);
        }
    }

    if refunded {
        engine.player_eco.minerals += min_cost;
        engine.player_eco.energy += en_cost;
        let ft_id = engine.alloc_id();
        let refund_str = if en_cost > 0.0 {
            format!("+{:.0}💎 +{:.0}⚡", min_cost, en_cost)
        } else {
            format!("+{:.0}💎", min_cost)
        };
        engine.floating_texts.push(FloatingText {
            id: ft_id,
            text: refund_str,
            x: spawn_pos.0,
            y: spawn_pos.1 - 35.0,
            color: "#22c55e".to_string(),
            lifetime: 0.0,
            max_lifetime: 1.2,
        });
        engine.outgoing_events.push(EngineToReactEvent::PlaySound {
            sound: "click".to_string(),
        });
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionGroupKind {
    Building(BuildingType),
    Unit(UnitType),
}

impl SelectionGroupKind {
    fn sort_order(self) -> usize {
        match self {
            SelectionGroupKind::Building(BuildingType::Warship) => 0,
            SelectionGroupKind::Building(BuildingType::LaserArtillery) => 1,
            SelectionGroupKind::Building(other) => 2 + (other as usize),
            SelectionGroupKind::Unit(UnitType::Engineer) => 1000,
            SelectionGroupKind::Unit(ut) => 100 + (ut as usize),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectionGroupEntry {
    pub kind: SelectionGroupKind,
    pub count: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct SelectionCardLayout {
    pub cols: usize,
    pub rows: usize,
    pub grid_x: f32,
    pub grid_y: f32,
    pub card_w: f32,
    pub card_h: f32,
    pub gap_x: f32,
    pub gap_y: f32,
}

#[inline]
pub fn is_multi_selection_panel(engine: &GameEngine) -> bool {
    engine.selected_unit_ids.len() + engine.selected_movable_building_ids.len() > 1
}

pub fn collect_selection_groups(engine: &GameEngine) -> Vec<SelectionGroupEntry> {
    let mut entries: Vec<SelectionGroupEntry> = Vec::new();

    for &bid in &engine.selected_movable_building_ids {
        if let Some(b) = engine.get_building_by_id(bid) {
            let kind = SelectionGroupKind::Building(b.building_type);
            if let Some(existing) = entries.iter_mut().find(|e| e.kind == kind) {
                existing.count += 1;
            } else {
                entries.push(SelectionGroupEntry { kind, count: 1 });
            }
        }
    }

    for &uid in &engine.selected_unit_ids {
        if let Some(u) = engine.get_unit_by_id(uid) {
            let kind = SelectionGroupKind::Unit(u.unit_type);
            if let Some(existing) = entries.iter_mut().find(|e| e.kind == kind) {
                existing.count += 1;
            } else {
                entries.push(SelectionGroupEntry { kind, count: 1 });
            }
        }
    }

    entries.sort_by_key(|e| e.kind.sort_order());
    entries
}

pub fn selection_card_layout(group_count: usize) -> SelectionCardLayout {
    let grid_x = 12.0;
    let grid_y = 30.0;
    let grid_w = SELECTION_PANEL_WIDTH - 24.0;
    let grid_h = 120.0;

    if group_count <= 12 {
        let cols = 6;
        let rows = 2;
        let gap_x = 6.0;
        let gap_y = 6.0;
        let card_w = (grid_w - ((cols - 1) as f32) * gap_x) / (cols as f32);
        let card_h = (grid_h - ((rows - 1) as f32) * gap_y) / (rows as f32);
        SelectionCardLayout {
            cols,
            rows,
            grid_x,
            grid_y,
            card_w,
            card_h,
            gap_x,
            gap_y,
        }
    } else {
        let cols = 7;
        let rows = 3;
        let gap_x = 5.0;
        let gap_y = 4.0;
        let card_w = (grid_w - ((cols - 1) as f32) * gap_x) / (cols as f32);
        let card_h = (grid_h - ((rows - 1) as f32) * gap_y) / (rows as f32);
        SelectionCardLayout {
            cols,
            rows,
            grid_x,
            grid_y,
            card_w,
            card_h,
            gap_x,
            gap_y,
        }
    }
}

#[inline]
pub fn selection_card_rect(layout: &SelectionCardLayout, idx: usize) -> (f32, f32, f32, f32) {
    let col = idx % layout.cols;
    let row = idx / layout.cols;
    let x = layout.grid_x + (col as f32) * (layout.card_w + layout.gap_x);
    let y = layout.grid_y + (row as f32) * (layout.card_h + layout.gap_y);
    (x, y, layout.card_w, layout.card_h)
}

pub fn hit_test_selection_card(
    engine: &GameEngine,
    rel_x: f32,
    rel_y: f32,
) -> Option<(usize, SelectionGroupEntry)> {
    if !is_multi_selection_panel(engine) {
        return None;
    }
    let groups = collect_selection_groups(engine);
    let layout = selection_card_layout(groups.len());
    let max_slots = layout.cols * layout.rows;
    for (idx, &entry) in groups.iter().take(max_slots).enumerate() {
        let (cx, cy, cw, ch) = selection_card_rect(&layout, idx);
        if (cx..=cx + cw).contains(&rel_x) && (cy..=cy + ch).contains(&rel_y) {
            return Some((idx, entry));
        }
    }
    None
}

pub fn select_only_selection_group(engine: &mut GameEngine, kind: SelectionGroupKind) {
    match kind {
        SelectionGroupKind::Unit(u_type) => {
            engine.selected_movable_building_ids.clear();
            engine.selected_building_id = None;
            engine.selected_unit_ids.retain(|uid| {
                engine
                    .units
                    .iter()
                    .find(|u| u.id == *uid)
                    .map(|u| u.unit_type == u_type)
                    .unwrap_or(false)
            });
        }
        SelectionGroupKind::Building(b_type) => {
            engine.selected_unit_ids.clear();
            engine.selected_movable_building_ids.retain(|bid| {
                engine
                    .buildings
                    .iter()
                    .find(|b| b.id == *bid)
                    .map(|b| b.building_type == b_type)
                    .unwrap_or(false)
            });
            engine.selected_building_id = None;
            engine.sync_movable_building_selection();
        }
    }
}

pub fn deselect_selection_group(engine: &mut GameEngine, kind: SelectionGroupKind) {
    match kind {
        SelectionGroupKind::Unit(u_type) => {
            engine.selected_unit_ids.retain(|uid| {
                engine
                    .units
                    .iter()
                    .find(|u| u.id == *uid)
                    .map(|u| u.unit_type != u_type)
                    .unwrap_or(false)
            });
        }
        SelectionGroupKind::Building(b_type) => {
            engine.selected_movable_building_ids.retain(|bid| {
                engine
                    .buildings
                    .iter()
                    .find(|b| b.id == *bid)
                    .map(|b| b.building_type != b_type)
                    .unwrap_or(false)
            });
        }
    }
    engine.sync_movable_building_selection();
}

pub fn update_selection_panel_hover(engine: &mut GameEngine, sx: f32, sy: f32) {
    if !is_multi_selection_panel(engine) {
        engine.hovered_selection_slot = None;
        return;
    }
    let vw = engine.camera.viewport_w;
    let vh = engine.camera.viewport_h;
    let sel_min_x = (vw - SELECTION_PANEL_WIDTH) * 0.5;
    let sel_max_x = (vw + SELECTION_PANEL_WIDTH) * 0.5;
    let sel_min_y = vh - (HUD_MARGIN + SELECTION_PANEL_HEIGHT);
    let sel_max_y = vh - HUD_MARGIN;

    if (sel_min_x..=sel_max_x).contains(&sx) && (sel_min_y..=sel_max_y).contains(&sy) {
        engine.hovered_selection_slot =
            hit_test_selection_card(engine, sx - sel_min_x, sy - sel_min_y).map(|(idx, _)| idx);
    } else {
        engine.hovered_selection_slot = None;
    }
}

pub fn handle_selection_panel_left_click(engine: &mut GameEngine, rel_x: f32, rel_y: f32) {
    if let Some((_, entry)) = hit_test_selection_card(engine, rel_x, rel_y) {
        select_only_selection_group(engine, entry.kind);
        update_selection_panel_hover(engine, engine.mouse_screen_x, engine.mouse_screen_y);
        engine.selection_dirty = true;
        engine.command_card_dirty = true;
        engine.outgoing_events.push(EngineToReactEvent::PlaySound {
            sound: "click".to_string(),
        });
    }
}

pub fn handle_selection_panel_right_click(engine: &mut GameEngine, rel_x: f32, rel_y: f32) {
    if let Some((_, entry)) = hit_test_selection_card(engine, rel_x, rel_y) {
        deselect_selection_group(engine, entry.kind);
        update_selection_panel_hover(engine, engine.mouse_screen_x, engine.mouse_screen_y);
        engine.selection_dirty = true;
        engine.command_card_dirty = true;
        engine.outgoing_events.push(EngineToReactEvent::PlaySound {
            sound: "click".to_string(),
        });
    }
}
