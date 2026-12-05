use crate::components::*;
use crate::map::{MAP_HEIGHT, MAP_WIDTH};
use crate::GameEngine;

type PendingAoeBurst = (Team, f32, f32, f32, f32, f32, DamageType, Option<u32>);

#[allow(clippy::too_many_arguments)]
fn emit_forbidden_spell(
    unit: &Unit,
    cx: f32,
    cy: f32,
    spec_cfg: &crate::config::SpecializationConfig,
    is_headless: bool,
    pending_aoe_bursts: &mut Vec<PendingAoeBurst>,
    new_magic_circles: &mut Vec<MagicCircle>,
    new_shockwaves: &mut Vec<ShockwaveEffect>,
    outgoing_events: &mut Vec<crate::bridge::EngineToReactEvent>,
) {
    let radius = unit.aoe_radius.max(spec_cfg.forbidden_spell_radius).max(80.0);
    let duration = spec_cfg.forbidden_spell_duration.max(1.0);
    let dot_pct = unit.percent_max_hp_dps.max(spec_cfg.forbidden_spell_dot_pct);

    // 1. Sát thương nổ tức thì tương đương 50% máu tối đa
    pending_aoe_bursts.push((
        unit.team,
        cx,
        cy,
        radius,
        0.0,
        spec_cfg.forbidden_spell_instant_pct,
        DamageType::Arcane,
        Some(unit.id),
    ));
    // 2. Duy trì vòng ma thuật đốt % máu tối đa/s trong 5s
    new_magic_circles.push(MagicCircle {
        id: 0,
        team: unit.team,
        x: cx,
        y: cy,
        radius,
        lifetime: duration,
        max_lifetime: duration,
        tick_timer: 0.0,
        damage_pct_per_sec: dot_pct,
        damage_type: DamageType::Arcane,
        caster_id: Some(unit.id),
        is_forbidden: true,
    });
    if !is_headless {
        new_shockwaves.push(ShockwaveEffect {
            x: cx,
            y: cy,
            max_radius: radius,
            lifetime: 0.45,
            max_lifetime: 0.45,
            color: if unit.unit_type == UnitType::Sage {
                ParticleColor::Cyan
            } else {
                ParticleColor::Purple
            },
        });
        outgoing_events.push(crate::bridge::EngineToReactEvent::PlaySound {
            sound: "forbidden_cast".to_string(),
        });
    }
}

pub fn update_units(engine: &mut GameEngine, dt: f32) {
    let mut new_projectiles = std::mem::take(&mut engine.scratchpad.new_projectiles);
    new_projectiles.clear();
    let mut new_floating_texts = std::mem::take(&mut engine.scratchpad.new_floating_texts);
    new_floating_texts.clear();
    let mut new_magic_circles = std::mem::take(&mut engine.scratchpad.new_magic_circles);
    new_magic_circles.clear();
    let mut mineral_deliveries = std::mem::take(&mut engine.scratchpad.mineral_deliveries);
    mineral_deliveries.clear();
    let mut new_shockwaves = std::mem::take(&mut engine.scratchpad.new_shockwaves);
    new_shockwaves.clear();
    let mut pending_aoe_bursts = std::mem::take(&mut engine.scratchpad.pending_aoe_bursts);
    pending_aoe_bursts.clear();
    let mut queen_spawns = std::mem::take(&mut engine.scratchpad.new_spawned_units);
    queen_spawns.clear();
    let spec_cfg = engine.config.specialization.clone();
    let factions = engine.team_factions();

    let has_exo: [bool; 8] =
        std::array::from_fn(|i| engine.team_tech(Team::from_index(i)).exo_boosters);
    let has_superheated: [bool; 8] =
        std::array::from_fn(|i| engine.team_tech(Team::from_index(i)).superheated_blades);
    let has_magnetic: [bool; 8] =
        std::array::from_fn(|i| engine.team_tech(Team::from_index(i)).magnetic_rounds);
    let has_bell: [bool; 8] =
        std::array::from_fn(|i| engine.team_tech(Team::from_index(i)).golden_bell_shield);
    let has_drills: [bool; 8] =
        std::array::from_fn(|i| engine.team_tech(Team::from_index(i)).optical_drills);
    let has_mage_barrier: [bool; 8] =
        std::array::from_fn(|i| engine.team_tech(Team::from_index(i)).mage_arcane_barrier);
    let has_earthshaker: [bool; 8] =
        std::array::from_fn(|i| engine.team_tech(Team::from_index(i)).super_titan_earthshaker);
    let has_queen_rapid: [bool; 8] =
        std::array::from_fn(|i| engine.team_tech(Team::from_index(i)).queen_rapid_spawning);
    let team_max_supply: [u32; 8] =
        std::array::from_fn(|i| engine.team_eco(Team::from_index(i)).max_supply);
    let mut team_supply: [u32; 8] =
        std::array::from_fn(|i| engine.team_eco(Team::from_index(i)).supply);
    let mut actual_counts = [0u32; 8];
    for u in &engine.units {
        actual_counts[u.team.index() % 8] += 1;
    }
    for i in 0..8 {
        team_supply[i] = team_supply[i].max(actual_counts[i]);
    }
    let warlock_cfg_dps = engine
        .config
        .get_unit(UnitType::VoidWarlock)
        .map(|u| u.percent_max_hp_dps)
        .filter(|&p| p > 0.0)
        .unwrap_or(crate::config::VOID_WARLOCK_DEFAULT_MAX_HP_DPS);

    let mut mineral_nodes = std::mem::take(&mut engine.scratchpad.mineral_nodes);
    mineral_nodes.clear();
    mineral_nodes.extend(engine.minerals.iter().map(|m| (m.id, m.x, m.y)));

    let mut cc_targets = std::mem::take(&mut engine.scratchpad.cc_targets);
    cc_targets.clear();
    cc_targets.extend(
        engine
            .buildings
            .iter()
            .filter(|b| b.building_type == BuildingType::CommandCenter)
            .map(|b| (b.team, b.x, b.y)),
    );

    engine
        .spatial_grid
        .rebuild_with_factions(&engine.units, &engine.buildings, &factions);
    let spatial_grid = &engine.spatial_grid;

    let num_units = engine.units.len();
    for u_idx in 0..num_units {
        let (
            u_team,
            mut u_order,
            u_type,
            mut u_laser_target,
            u_range,
            u_x,
            u_y,
            mut u_laser_stacks,
            mut u_cooldown,
            mut u_last_attack_pos,
        ) = {
            let u = &engine.units[u_idx];
            (
                u.team,
                u.order,
                u.unit_type,
                u.laser_target_id,
                u.attack_range,
                u.x,
                u.y,
                u.laser_stacks,
                u.current_cooldown,
                u.last_attack_pos,
            )
        };
        let u_team_idx = u_team.index() % 8;
        let my_faction = factions[u_team_idx];

        // Hàm tra cứu mục tiêu O(1) qua spatial_grid
        let get_target_info = |target_id: u32, is_building: bool| -> Option<(f32, f32, f32)> {
            if is_building {
                if let Some(&b_idx) = spatial_grid.building_id_to_index.get(&target_id) {
                    if b_idx < engine.buildings.len() {
                        let b = &engine.buildings[b_idx];
                        if b.id == target_id
                            && factions[b.team.index() % 8] != my_faction
                            && b.hp > 0.0
                        {
                            return Some((b.x, b.y, b.width.max(b.height) * 0.5));
                        }
                    }
                }
            } else {
                if let Some(&t_idx) = spatial_grid.unit_id_to_index.get(&target_id) {
                    if t_idx < engine.units.len() {
                        let target_u = &engine.units[t_idx];
                        if target_u.id == target_id
                            && factions[target_u.team.index() % 8] != my_faction
                            && target_u.hp > 0.0
                        {
                            return Some((target_u.x, target_u.y, 10.0));
                        }
                    }
                }
            }
            None
        };

        if u_type == UnitType::LaserMarksman {
            // LaserMarksman: Quản lý khóa mục tiêu (Target Lock)
            let mut lock_valid = false;
            if let Some((lid, lis_b)) = u_laser_target {
                if let Some((tx, ty, tr)) = get_target_info(lid, lis_b) {
                    let dx = tx - u_x;
                    let dy = ty - u_y;
                    let dist = (dx * dx + dy * dy).sqrt();
                    let effective_dist = (dist - tr).max(0.0);
                    if effective_dist <= u_range {
                        lock_valid = true;
                    }
                }
            }

            if lock_valid {
                let (lid, lis_b) = u_laser_target.unwrap();
                match u_order {
                    UnitOrder::MoveTo { .. } => {
                        // Người chơi chủ động ra lệnh di chuyển (rút lui), tạm ngắt tia laser
                        u_last_attack_pos = None;
                    }
                    UnitOrder::AttackTarget {
                        target_id,
                        is_building,
                    } if (target_id, is_building) != (lid, lis_b) => {
                        // Người chơi chủ động đổi sang tấn công mục tiêu khác: làm nguội 1s mới bắn được
                        u_laser_target = Some((target_id, is_building));
                        u_laser_stacks = 0;
                        u_last_attack_pos = None;
                        u_cooldown = u_cooldown.max(1.0);
                        u_order = UnitOrder::AttackTarget {
                            target_id,
                            is_building,
                        };
                    }
                    _ => {
                        // Mục tiêu còn sống và trong tầm bắn: KHÔNG đổi mục tiêu!
                        // Khóa chặt trạng thái AttackTarget vào mục tiêu này để tối ưu sát thương
                        u_order = UnitOrder::AttackTarget {
                            target_id: lid,
                            is_building: lis_b,
                        };
                    }
                }
            } else {
                // Mục tiêu cũ bị tiêu diệt hoặc ra khỏi tầm bắn -> Hủy khóa mục tiêu, làm nguội 1s khi đổi mục tiêu
                if u_laser_target.is_some() {
                    u_laser_target = None;
                    u_laser_stacks = 0;
                    u_last_attack_pos = None;
                    u_cooldown = u_cooldown.max(1.0);
                }
            }
        }

        // Lấy thông tin mục tiêu AttackTarget hoặc Build nhanh O(1) qua spatial_grid
        let attack_target_info = if let UnitOrder::AttackTarget {
            target_id,
            is_building,
        } = u_order
        {
            get_target_info(target_id, is_building)
        } else {
            None
        };

        let build_target_info = if let UnitOrder::Build { target_building_id } = u_order {
            if let Some(&b_idx) = spatial_grid.building_id_to_index.get(&target_building_id) {
                if b_idx < engine.buildings.len() {
                    let b = &engine.buildings[b_idx];
                    if b.id == target_building_id {
                        Some((b.x, b.y, b.build_progress))
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        };

        let unit = &mut engine.units[u_idx];
        unit.order = u_order;
        unit.laser_target_id = u_laser_target;
        unit.laser_stacks = u_laser_stacks;
        unit.current_cooldown = u_cooldown;
        unit.last_attack_pos = u_last_attack_pos;

        if unit.current_cooldown > 0.0 {
            unit.current_cooldown -= dt;
        }

        unit.attack_anim_timer = (unit.attack_anim_timer - dt * 3.5).max(0.0);

        // Vanguard & Class Pháp Sư (khi có Linh Giáp Pháp Sư): hồi phục giáp ảo mỗi 5s
        if unit.unit_type == UnitType::Vanguard {
            unit.shield_timer += dt;
            if unit.shield_timer >= 5.0 {
                unit.shield_timer -= 5.0;
                unit.shield = 100.0;
                unit.max_shield = 100.0;
            }
        } else if has_mage_barrier[u_team_idx]
            && matches!(
                unit.unit_type,
                UnitType::VoidWarlock | UnitType::ForbiddenWarlock | UnitType::Sage
            )
        {
            unit.max_shield = unit.max_shield.max(120.0);
            unit.shield_timer += dt;
            if unit.shield_timer >= 5.0 {
                unit.shield_timer -= 5.0;
                unit.shield = unit.max_shield;
            }
        }

        // TaoistSwordmaster (4 cảnh giới tu vi): sạc phi kiếm theo cảnh giới (1/2/3/4 kiếm/s, tối đa 7/8/9/10)
        // và tự hồi phục HP liên tục (% MaxHP/s tăng dần theo tu vi)
        if let Some(realm) = unit.unit_type.swordmaster_realm() {
            let realm = realm.min(3);
            let max_swords = spec_cfg.swordmaster_max_swords_per_realm[realm];
            let regen_cnt = spec_cfg.swordmaster_regen_per_realm[realm];
            if unit.flying_swords < max_swords {
                unit.sword_regen_timer += dt;
                if unit.sword_regen_timer >= 1.0 {
                    unit.sword_regen_timer -= 1.0;
                    unit.flying_swords = (unit.flying_swords + regen_cnt).min(max_swords);
                }
            }
            let hp_regen_pct = spec_cfg.swordmaster_hp_regen_pct_per_realm[realm];
            if hp_regen_pct > 0.0 && unit.hp > 0.0 && unit.hp < unit.max_hp {
                unit.hp = (unit.hp + unit.max_hp * hp_regen_pct * dt).min(unit.max_hp);
            }
        }

        // BroodQueen: liên tục đẻ AcidBaneling miễn phí mỗi spawn_interval (mặc định 6s, giới hạn bởi Supply)
        if unit.unit_type == UnitType::BroodQueen {
            unit.spawn_timer += dt;
            let mut interval = spec_cfg.brood_queen_spawn_interval.max(1.0);
            if has_queen_rapid[u_team_idx] {
                interval = (interval * 0.65).max(1.0);
            }
            if unit.spawn_timer >= interval {
                if team_supply[u_team_idx] < team_max_supply[u_team_idx] {
                    team_supply[u_team_idx] += 1;
                    unit.spawn_timer -= interval;
                    let nearest_enemy_cc = cc_targets
                        .iter()
                        .filter(|(t, _, _)| factions[t.index() % 8] != my_faction)
                        .min_by(|a, b| {
                            let da = (a.1 - unit.x).powi(2) + (a.2 - unit.y).powi(2);
                            let db = (b.1 - unit.x).powi(2) + (b.2 - unit.y).powi(2);
                            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                        });
                    let (rx, ry) = if let Some((_, ex, ey)) = nearest_enemy_cc {
                        (*ex, *ey)
                    } else {
                        (MAP_WIDTH * 0.5, MAP_HEIGHT * 0.5)
                    };
                    let off_x = if unit.facing_right { 18.0 } else { -18.0 };
                    let sx = (unit.x + off_x).clamp(60.0, MAP_WIDTH - 60.0);
                    let sy = (unit.y + 10.0).clamp(60.0, MAP_HEIGHT - 60.0);
                    queen_spawns.push((unit.team, UnitType::AcidBaneling, sx, sy, rx, ry));
                } else {
                    // Đã đạt giới hạn Supply -> giữ timer ở ngưỡng sẵn sàng, không vượt quá giới hạn
                    unit.spawn_timer = interval;
                }
            }
        }

        // Nếu không trong trạng thái AttackTarget, dọn dẹp trạng thái ngắm/laser
        if !matches!(unit.order, UnitOrder::AttackTarget { .. }) {
            unit.last_attack_pos = None;
            if unit.unit_type != UnitType::LaserMarksman {
                unit.laser_target_id = None;
                unit.laser_stacks = 0;
            }
        }

        let u_team_idx = unit.team.index() % 8;
        let my_faction = factions[u_team_idx];

        let mut cur_speed = unit.speed;
        if has_exo[u_team_idx] {
            cur_speed *= 1.2;
        }

        let mut next_anim_state = UnitAnimState::Idle;

        // ForbiddenWarlock: Đang niệm Cấm Chú (2s) -> đứng yên niệm phép cho tới khi phóng chiêu
        let mut is_channeling = false;
        if unit.unit_type == UnitType::ForbiddenWarlock && unit.cast_timer > 0.0 {
            is_channeling = true;
            unit.cast_timer -= dt;
            unit.attack_anim_timer = 1.0;
            next_anim_state = UnitAnimState::Attacking;
            if unit.cast_timer <= 0.0 {
                unit.cast_timer = 0.0;
                unit.current_cooldown = unit.attack_cooldown;
                let (cx, cy) = unit.cast_target.take().unwrap_or((unit.x, unit.y));
                emit_forbidden_spell(
                    unit,
                    cx,
                    cy,
                    &spec_cfg,
                    engine.is_headless,
                    &mut pending_aoe_bursts,
                    &mut new_magic_circles,
                    &mut new_shockwaves,
                    &mut engine.outgoing_events,
                );
            }
        }

        if !is_channeling {
            match unit.order {
                UnitOrder::Idle => {
                    if unit.unit_type != UnitType::Engineer && unit.unit_type != UnitType::BroodQueen
                    {
                        let scan_range = (unit.attack_range * 1.6).max(300.0);
                        if let Some((target_id, is_building, _)) = spatial_grid
                            .find_nearest_hostile(
                                glam::Vec2::new(unit.x, unit.y),
                                scan_range,
                                my_faction,
                            )
                        {
                            unit.order = UnitOrder::AttackTarget {
                                target_id,
                                is_building,
                            };
                        }
                    }
                }
                UnitOrder::AttackMove { x, y } => {
                    // Tự động tìm mục tiêu lính hoặc nhà trên đường di chuyển (trừ BroodQueen không tấn công)
                    let found_hostile = if unit.unit_type != UnitType::BroodQueen {
                        let scan_range = (unit.attack_range * 2.2).max(380.0);
                        spatial_grid.find_nearest_hostile(
                            glam::Vec2::new(unit.x, unit.y),
                            scan_range,
                            my_faction,
                        )
                    } else {
                        None
                    };
                    if let Some((target_id, is_building, _)) = found_hostile {
                        unit.order = UnitOrder::AttackTarget {
                            target_id,
                            is_building,
                        };
                    } else {
                        let dx = x - unit.x;
                        let dy = y - unit.y;
                        let dist = (dx * dx + dy * dy).sqrt();
                        if dist > 4.0 {
                            let move_dist = (cur_speed * dt).min(dist);
                            unit.x += (dx / dist) * move_dist;
                            unit.y += (dy / dist) * move_dist;
                            unit.walk_cycle += dt * 10.0;
                            unit.facing_right = dx >= 0.0;
                            next_anim_state = UnitAnimState::Moving;
                            unit.attack_anim_timer = 0.0;
                        } else {
                            unit.order = UnitOrder::Idle;
                        }
                    }
                }
            UnitOrder::MoveTo { x, y } => {
                let dx = x - unit.x;
                let dy = y - unit.y;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist > 4.0 {
                    let move_dist = (cur_speed * dt).min(dist);
                    unit.x += (dx / dist) * move_dist;
                    unit.y += (dy / dist) * move_dist;
                    unit.walk_cycle += dt * 10.0;
                    unit.facing_right = dx >= 0.0;
                    next_anim_state = UnitAnimState::Moving;
                    unit.attack_anim_timer = 0.0;
                } else {
                    unit.order = UnitOrder::Idle;
                }
            }
            UnitOrder::Harvest {
                target_mineral_id,
                phase,
            } => {
                match phase {
                    HarvestPhase::MovingToNode => {
                        if let Some((_, mx, my)) = mineral_nodes
                            .iter()
                            .find(|(id, _, _)| *id == target_mineral_id)
                        {
                            let dx = mx - unit.x;
                            let dy = my - unit.y;
                            let dist = (dx * dx + dy * dy).sqrt();
                            if dist > 35.0 {
                                let move_dist = (cur_speed * dt).min(dist);
                                unit.x += (dx / dist) * move_dist;
                                unit.y += (dy / dist) * move_dist;
                                unit.walk_cycle += dt * 10.0;
                                unit.facing_right = dx >= 0.0;
                                next_anim_state = UnitAnimState::Moving;
                                unit.attack_anim_timer = 0.0;
                            } else {
                                unit.order = UnitOrder::Harvest {
                                    target_mineral_id,
                                    phase: HarvestPhase::Mining(0.0),
                                };
                            }
                        } else {
                            // Mỏ không còn -> Tìm mỏ gần nhất kế tiếp
                            let nearest = mineral_nodes.iter().min_by(|a, b| {
                                let da = (a.1 - unit.x).powi(2) + (a.2 - unit.y).powi(2);
                                let db = (b.1 - unit.x).powi(2) + (b.2 - unit.y).powi(2);
                                da.partial_cmp(&db).unwrap()
                            });
                            if let Some((nid, _, _)) = nearest {
                                unit.order = UnitOrder::Harvest {
                                    target_mineral_id: *nid,
                                    phase: HarvestPhase::MovingToNode,
                                };
                            } else {
                                unit.order = UnitOrder::Idle;
                            }
                        }
                    }
                    HarvestPhase::Mining(mut t) => {
                        next_anim_state = UnitAnimState::Working;
                        unit.attack_anim_timer = 0.0;
                        let has_drill = has_drills[u_team_idx];
                        let mining_duration = if has_drill {
                            engine.config.economy.worker_mining_time_upgraded
                        } else {
                            engine.config.economy.worker_mining_time
                        };
                        t += dt;
                        if t >= mining_duration {
                            unit.carried_minerals = if has_drill {
                                engine.config.economy.worker_carry_capacity_upgraded
                            } else {
                                engine.config.economy.worker_carry_capacity
                            };
                            // Trừ trữ lượng mỏ quặng
                            if let Some(m) = engine
                                .minerals
                                .iter_mut()
                                .find(|m| m.id == target_mineral_id)
                            {
                                m.amount -= unit.carried_minerals;
                            }
                            unit.order = UnitOrder::Harvest {
                                target_mineral_id,
                                phase: HarvestPhase::ReturningToBase,
                            };
                        } else {
                            unit.order = UnitOrder::Harvest {
                                target_mineral_id,
                                phase: HarvestPhase::Mining(t),
                            };
                        }
                    }
                    HarvestPhase::ReturningToBase => {
                        // Tìm Command Center gần nhất của phe mình để giao khoáng sản
                        let my_cc = cc_targets
                            .iter()
                            .filter(|(t, _, _)| factions[t.index() % 8] == my_faction)
                            .min_by(|a, b| {
                                let da = (a.1 - unit.x).powi(2) + (a.2 - unit.y).powi(2);
                                let db = (b.1 - unit.x).powi(2) + (b.2 - unit.y).powi(2);
                                da.partial_cmp(&db).unwrap()
                            });

                        if let Some((_, cx, cy)) = my_cc {
                            let dx = *cx - unit.x;
                            let dy = *cy - unit.y;
                            let dist = (dx * dx + dy * dy).sqrt();
                            if dist > 55.0 {
                                let move_dist = (cur_speed * dt).min(dist);
                                unit.x += (dx / dist) * move_dist;
                                unit.y += (dy / dist) * move_dist;
                                unit.walk_cycle += dt * 10.0;
                                unit.facing_right = dx >= 0.0;
                                next_anim_state = UnitAnimState::Moving;
                                unit.attack_anim_timer = 0.0;
                            } else {
                                // Giao hàng thành công!
                                let carried = unit.carried_minerals;
                                mineral_deliveries.push((
                                    unit.team,
                                    carried,
                                    unit.x,
                                    unit.y - 15.0,
                                ));
                                unit.carried_minerals = 0.0;
                                unit.order = UnitOrder::Harvest {
                                    target_mineral_id,
                                    phase: HarvestPhase::MovingToNode,
                                };
                            }
                        }
                    }
                }
            }
            UnitOrder::Build { .. } => {
                let is_still_building = if let Some((bx, by, build_prog)) = build_target_info {
                    if build_prog < 1.0 {
                        let dx = bx - unit.x;
                        let dy = by - unit.y;
                        let dist = (dx * dx + dy * dy).sqrt();
                        if dist > 60.0 {
                            let move_dist = (cur_speed * dt).min(dist);
                            unit.x += (dx / dist) * move_dist;
                            unit.y += (dy / dist) * move_dist;
                            unit.walk_cycle += dt * 10.0;
                            unit.facing_right = dx >= 0.0;
                            next_anim_state = UnitAnimState::Moving;
                            unit.attack_anim_timer = 0.0;
                        } else {
                            unit.facing_right = dx >= 0.0;
                            next_anim_state = UnitAnimState::Working;
                            unit.attack_anim_timer = 0.0;
                        }
                        true
                    } else {
                        false // Công trình đã hoàn thành (build_prog >= 1.0)
                    }
                } else {
                    false // Công trình không tồn tại nữa
                };

                if !is_still_building {
                    // Công trình đã xây xong! Engineer lập tức chuyển sang khai thác mỏ quặng gần nhất
                    let nearest_mineral = mineral_nodes
                        .iter()
                        .min_by(|a, b| {
                            let da = (a.1 - unit.x).powi(2) + (a.2 - unit.y).powi(2);
                            let db = (b.1 - unit.x).powi(2) + (b.2 - unit.y).powi(2);
                            da.partial_cmp(&db).unwrap()
                        })
                        .map(|m| m.0);

                    if let Some(target_mineral_id) = nearest_mineral {
                        unit.order = UnitOrder::Harvest {
                            target_mineral_id,
                            phase: HarvestPhase::MovingToNode,
                        };
                    } else {
                        unit.order = UnitOrder::Idle;
                    }
                }
            }
            UnitOrder::AttackTarget {
                target_id,
                is_building,
            } => {
                let target_info = attack_target_info;

                if let Some((tx, ty, target_radius)) = target_info {
                    let dx = tx - unit.x;
                    let dy = ty - unit.y;
                    let dist = (dx * dx + dy * dy).sqrt();
                    unit.facing_right = dx >= 0.0;

                    // KHOẢNG CÁCH TÍNH TỚI MÉP MỤC TIÊU
                    let effective_dist = (dist - target_radius).max(0.0);

                    if effective_dist > unit.attack_range {
                        // Di chuyển tiếp cận mép mục tiêu
                        let move_dist =
                            (cur_speed * dt).min(effective_dist - unit.attack_range + 5.0);
                        unit.x += (dx / dist) * move_dist;
                        unit.y += (dy / dist) * move_dist;
                        unit.walk_cycle += dt * 10.0;
                        next_anim_state = UnitAnimState::Moving;
                        unit.attack_anim_timer = 0.0;
                        if unit.unit_type == UnitType::LaserMarksman {
                            unit.last_attack_pos = None;
                        }
                    } else {
                        // Điểm va chạm nằm ở mép mục tiêu
                        let hit_dist = dist.min(unit.attack_range + target_radius);
                        let hit_x = if dist > 0.0 {
                            unit.x + (dx / dist) * hit_dist
                        } else {
                            tx
                        };
                        let hit_y = if dist > 0.0 {
                            unit.y + (dy / dist) * hit_dist
                        } else {
                            ty
                        };

                        if unit.unit_type == UnitType::LaserMarksman {
                            if unit.last_attack_pos.is_some() {
                                unit.last_attack_pos = Some((hit_x, hit_y));
                            }
                        } else {
                            unit.last_attack_pos = Some((hit_x, hit_y));
                        }

                        // TẤN CÔNG ĐÍCH XÁC
                        if unit.current_cooldown <= 0.0 {
                            if unit.unit_type == UnitType::BroodQueen {
                                // BroodQueen không có chỉ số tấn công
                            } else if unit.unit_type == UnitType::Sage {
                                // Hiền Giả: thi triển Cấm Chú tức thì không cần niệm phép
                                unit.current_cooldown = unit.attack_cooldown;
                                unit.attack_anim_timer = 1.0;
                                next_anim_state = UnitAnimState::Attacking;
                                emit_forbidden_spell(
                                    unit,
                                    tx,
                                    ty,
                                    &spec_cfg,
                                    engine.is_headless,
                                    &mut pending_aoe_bursts,
                                    &mut new_magic_circles,
                                    &mut new_shockwaves,
                                    &mut engine.outgoing_events,
                                );
                            } else if unit.unit_type == UnitType::ForbiddenWarlock {
                                // Cấm chú pháp sư: bắt đầu niệm phép 2s trước khi ra chiêu
                                unit.cast_timer = spec_cfg.forbidden_spell_cast_time.max(0.1);
                                unit.cast_target = Some((tx, ty));
                                unit.attack_anim_timer = 1.0;
                                next_anim_state = UnitAnimState::Attacking;
                            } else if unit.unit_type == UnitType::VoidWarlock {
                                // VoidWarlock không tấn công thường, mỗi 2s triệu hồi 1 vòng ma thuật duy trì 5s
                                unit.current_cooldown = unit.attack_cooldown;
                                unit.attack_anim_timer = 1.0;
                                let dps_pct = if unit.percent_max_hp_dps > 0.0 {
                                    unit.percent_max_hp_dps
                                } else {
                                    warlock_cfg_dps
                                };
                                new_magic_circles.push(MagicCircle {
                                    id: 0,
                                    team: unit.team,
                                    x: tx,
                                    y: ty,
                                    radius: crate::config::VOID_WARLOCK_CIRCLE_RADIUS,
                                    lifetime: crate::config::VOID_WARLOCK_CIRCLE_LIFETIME,
                                    max_lifetime: crate::config::VOID_WARLOCK_CIRCLE_LIFETIME,
                                    tick_timer: 0.0,
                                    damage_pct_per_sec: dps_pct,
                                    damage_type: unit.damage_type,
                                    caster_id: Some(unit.id),
                                    is_forbidden: false,
                                });
                            } else if unit.unit_type.is_swordmaster() && unit.flying_swords == 0 {
                                // Hết phi kiếm -> chờ tích lũy kiếm
                            } else {
                                unit.current_cooldown = unit.attack_cooldown;
                                unit.attack_anim_timer = 1.0;
                                let mut dmg = unit.attack_damage;
                                let has_mag = has_magnetic[u_team_idx];
                                let has_super = has_superheated[u_team_idx];
                                if unit.unit_type == UnitType::Rifleman && has_mag {
                                    dmg *= 1.25;
                                }
                                if unit.unit_type == UnitType::ShockTrooper && has_super {
                                    dmg *= 1.35;
                                }

                                if unit.unit_type == UnitType::LaserMarksman {
                                    // LaserMarksman: Tăng sát thương theo thời gian trên cùng mục tiêu
                                    // Sát thương khởi đầu là 1, mỗi lần tăng 2
                                    let current_target = (target_id, is_building);
                                    let is_same_target =
                                        unit.laser_target_id == Some(current_target);

                                    if is_same_target && unit.last_attack_pos.is_some() {
                                        unit.laser_stacks += 1;
                                    } else {
                                        unit.laser_target_id = Some(current_target);
                                        unit.laser_stacks = 0;
                                    }
                                    dmg = 1.0 + (unit.laser_stacks as f32) * 2.0;
                                    unit.last_attack_pos = Some((hit_x, hit_y));
                                } else if unit.unit_type.is_swordmaster() {
                                    // Tiêu hao 1 phi kiếm (uy lực đã cấu hình theo từng binh chủng tu vi)
                                    unit.flying_swords = unit.flying_swords.saturating_sub(1);
                                }

                                if unit.unit_type == UnitType::AcidBaneling {
                                    // Bọ nổ cảm tử: nổ tung ngay lập tức, x2 sát thương lên công trình
                                    unit.hp = 0.0;
                                    new_projectiles.push(Projectile {
                                        id: 0,
                                        team: unit.team,
                                        x: hit_x,
                                        y: hit_y,
                                        prev_x: hit_x,
                                        prev_y: hit_y,
                                        target_x: hit_x,
                                        target_y: hit_y,
                                        speed: 1500.0,
                                        damage: dmg,
                                        damage_type: DamageType::Explosive,
                                        aoe_radius: unit.aoe_radius,
                                        is_laser: false,
                                        lifetime: 0.0,
                                        is_melee: true,
                                        building_damage_mult: 2.0,
                                        visual: ProjectileVisual::Bullet,
                                        angle: 0.0,
                                        shooter_id: Some(unit.id),
                                        is_returning: false,
                                    });
                                } else if unit.unit_type == UnitType::ShockTrooper
                                    || unit.unit_type == UnitType::Vanguard
                                    || unit.unit_type == UnitType::Engineer
                                    || unit.unit_type == UnitType::BehemothTitan
                                    || unit.unit_type == UnitType::SuperTitan
                                {
                                    // Cận chiến: gây sát thương tức thì trực tiếp tại mục tiêu, không có tia đạn
                                    new_projectiles.push(Projectile {
                                        id: 0,
                                        team: unit.team,
                                        x: hit_x,
                                        y: hit_y,
                                        prev_x: hit_x,
                                        prev_y: hit_y,
                                        target_x: hit_x,
                                        target_y: hit_y,
                                        speed: 2000.0,
                                        damage: dmg,
                                        damage_type: unit.damage_type,
                                        aoe_radius: unit.aoe_radius,
                                        is_laser: false,
                                        lifetime: 0.0,
                                        is_melee: true,
                                        building_damage_mult: 1.0,
                                        visual: ProjectileVisual::Bullet,
                                        angle: 0.0,
                                        shooter_id: Some(unit.id),
                                        is_returning: false,
                                    });
                                    // Siêu Titan: gây chấn động AoE xung quanh khi tấn công
                                    if unit.unit_type == UnitType::SuperTitan {
                                        let tremor_dmg = if has_earthshaker[u_team_idx] {
                                            spec_cfg.super_titan_tremor_damage * 1.50
                                        } else {
                                            spec_cfg.super_titan_tremor_damage
                                        };
                                        pending_aoe_bursts.push((
                                            unit.team,
                                            unit.x,
                                            unit.y,
                                            spec_cfg.super_titan_tremor_radius,
                                            tremor_dmg,
                                            0.0,
                                            DamageType::Physical,
                                            Some(unit.id),
                                        ));
                                        if !engine.is_headless {
                                            new_shockwaves.push(ShockwaveEffect {
                                                x: unit.x,
                                                y: unit.y,
                                                max_radius: spec_cfg.super_titan_tremor_radius,
                                                lifetime: 0.35,
                                                max_lifetime: 0.35,
                                                color: ParticleColor::Orange,
                                            });
                                            engine.outgoing_events.push(
                                                crate::bridge::EngineToReactEvent::PlaySound {
                                                    sound: "tremor".to_string(),
                                                },
                                            );
                                        }
                                    }
                                } else if unit.unit_type == UnitType::LaserMarksman {
                                    // LaserMarksman: Tia laser công kích liên tục trực tiếp vào mục tiêu.
                                    // Tia laser hiển thị đã được render riêng từ họng súng (gun tip) theo số cộng dồn.
                                    // Projectile tác động tức thì tại vị trí mục tiêu, đánh dấu is_melee: true để không vẽ tia trùng lặp.
                                    new_projectiles.push(Projectile {
                                        id: 0,
                                        team: unit.team,
                                        x: hit_x,
                                        y: hit_y,
                                        prev_x: hit_x,
                                        prev_y: hit_y,
                                        target_x: hit_x,
                                        target_y: hit_y,
                                        speed: 2400.0,
                                        damage: dmg,
                                        damage_type: unit.damage_type,
                                        aoe_radius: unit.aoe_radius,
                                        is_laser: false,
                                        lifetime: 0.0,
                                        is_melee: true,
                                        building_damage_mult: 1.0,
                                        visual: ProjectileVisual::Laser,
                                        angle: 0.0,
                                        shooter_id: Some(unit.id),
                                        is_returning: false,
                                    });
                                } else {
                                    // Tầm xa (Rifleman, DarkRocketeer, Kiếm Tiên 4 cảnh giới)
                                    let speed = if unit.unit_type.is_swordmaster() {
                                        1100.0
                                    } else if unit.unit_type == UnitType::DarkRocketeer {
                                        650.0
                                    } else {
                                        750.0
                                    };
                                    let spawn_y = unit.y - 12.0;
                                    let angle = (hit_y - spawn_y).atan2(hit_x - unit.x);
                                    let visual = match unit.unit_type {
                                        UnitType::Rifleman => ProjectileVisual::Bullet,
                                        UnitType::DarkRocketeer => ProjectileVisual::Rocket,
                                        ut if ut.is_swordmaster() => ProjectileVisual::FlyingSword,
                                        _ => ProjectileVisual::Bullet,
                                    };
                                    new_projectiles.push(Projectile {
                                        id: 0,
                                        team: unit.team,
                                        x: unit.x,
                                        y: spawn_y,
                                        prev_x: unit.x,
                                        prev_y: spawn_y,
                                        target_x: hit_x,
                                        target_y: hit_y,
                                        speed,
                                        damage: dmg,
                                        damage_type: unit.damage_type,
                                        aoe_radius: unit.aoe_radius,
                                        is_laser: false,
                                        lifetime: 1.5,
                                        is_melee: false,
                                        building_damage_mult: 1.0,
                                        visual,
                                        angle,
                                        shooter_id: Some(unit.id),
                                        is_returning: false,
                                    });
                                }
                            }
                        }
                        if unit.attack_anim_timer > 0.0 {
                            next_anim_state = UnitAnimState::Attacking;
                        }
                    }
                } else {
                    // Mục tiêu đã bị hạ gục! Nếu là đơn vị chiến đấu, tiếp tục AttackMove về căn cứ thù địch gần nhất
                    if unit.unit_type != UnitType::Engineer && unit.unit_type != UnitType::BroodQueen
                    {
                        let nearest_enemy_cc = cc_targets
                            .iter()
                            .filter(|(t, _, _)| factions[t.index() % 8] != my_faction)
                            .min_by(|a, b| {
                                let da = (a.1 - unit.x).powi(2) + (a.2 - unit.y).powi(2);
                                let db = (b.1 - unit.x).powi(2) + (b.2 - unit.y).powi(2);
                                da.partial_cmp(&db).unwrap()
                            });

                        let (tx, ty) = if let Some((_, ex, ey)) = nearest_enemy_cc {
                            (*ex + unit.formation_offset.0, *ey + unit.formation_offset.1)
                        } else {
                            (
                                MAP_WIDTH * 0.5 + unit.formation_offset.0,
                                MAP_HEIGHT * 0.5 + unit.formation_offset.1,
                            )
                        };

                        unit.order = UnitOrder::AttackMove {
                            x: tx.clamp(60.0, MAP_WIDTH - 60.0),
                            y: ty.clamp(60.0, MAP_HEIGHT - 60.0),
                        };
                    } else {
                        unit.order = UnitOrder::Idle;
                    }
                }
            }
        }
        } // end if !is_channeling

        // Siêu Titan: gây chấn động gây sát thương lên kẻ địch xung quanh khi di chuyển
        if unit.unit_type == UnitType::SuperTitan && next_anim_state == UnitAnimState::Moving {
            unit.tremor_timer += dt;
            let interval = spec_cfg.super_titan_tremor_interval.max(0.2);
            if unit.tremor_timer >= interval {
                unit.tremor_timer -= interval;
                let tremor_dmg = if has_earthshaker[u_team_idx] {
                    spec_cfg.super_titan_tremor_damage * 1.50
                } else {
                    spec_cfg.super_titan_tremor_damage
                };
                pending_aoe_bursts.push((
                    unit.team,
                    unit.x,
                    unit.y,
                    spec_cfg.super_titan_tremor_radius,
                    tremor_dmg,
                    0.0,
                    DamageType::Physical,
                    Some(unit.id),
                ));
                if !engine.is_headless {
                    new_shockwaves.push(ShockwaveEffect {
                        x: unit.x,
                        y: unit.y,
                        max_radius: spec_cfg.super_titan_tremor_radius,
                        lifetime: 0.30,
                        max_lifetime: 0.30,
                        color: ParticleColor::Orange,
                    });
                }
            }
        }

        if next_anim_state != UnitAnimState::Attacking {
            unit.attack_anim_timer = 0.0;
        }
        unit.anim_state = next_anim_state;
    }

    // Giao khoáng sản vào kinh tế từng team
    for (team, amount, fx, fy) in mineral_deliveries.drain(..) {
        let t_idx = team.index() % 8;
        let bot_mult = engine.bot_resource_multiplier(team);
        let actual_amount = amount * bot_mult;
        engine.team_minerals_mined[t_idx] += actual_amount;
        let eco = match team {
            Team::Player => {
                engine.minerals_mined_accumulator += actual_amount;
                if !engine.is_headless {
                    new_floating_texts.push(FloatingText {
                        id: 0,
                        text: format!("+{} 💎", actual_amount as u32),
                        x: fx,
                        y: fy,
                        color: "#00e5ff".to_string(),
                        lifetime: 1.0,
                        max_lifetime: 1.0,
                    });
                }
                &mut engine.player_eco
            }
            Team::Enemy => &mut engine.enemy_eco,
            _ => &mut engine.extra_ecos[team.index() - 2],
        };
        eco.minerals += actual_amount;
    }

    // Hồi máu linh quang từ Kim cang hộ thể (3 HP/s)
    for u in engine.units.iter_mut() {
        let t_idx = u.team.index() % 8;
        if has_bell[t_idx] && u.hp > 0.0 && u.hp < u.max_hp {
            u.hp = (u.hp + 3.0 * dt).min(u.max_hp);
        }
    }

    for mut p in new_projectiles.drain(..) {
        p.id = engine.alloc_id();
        engine.projectiles.push(p);
    }

    for mut c in new_magic_circles.drain(..) {
        c.id = engine.alloc_id();
        engine.magic_circles.push(c);
    }

    for mut ft in new_floating_texts.drain(..) {
        ft.id = engine.alloc_id();
        engine.floating_texts.push(ft);
    }

    for sw in new_shockwaves.drain(..) {
        engine.shockwaves.push(sw);
    }

    for (team, u_type, sx, sy, rx, ry) in queen_spawns.drain(..) {
        let u_id = engine.alloc_id();
        let mut unit = engine.config.create_unit(u_id, team, u_type, sx, sy);
        unit.target_x = rx;
        unit.target_y = ry;
        unit.facing_right = rx >= sx;
        unit.order = UnitOrder::AttackMove { x: rx, y: ry };
        let team_tech = engine.team_tech(team).clone();
        crate::simulation::buildings::apply_tech_bonuses_to_unit(&mut unit, &team_tech);
        engine.units.push(unit);
        engine.team_eco_mut(team).supply += 1;
    }

    for (team, ax, ay, rad, flat, pct, dmg_type, kid) in pending_aoe_bursts.drain(..) {
        crate::simulation::combat::apply_instant_aoe_damage(
            engine, team, ax, ay, rad, flat, pct, dmg_type, kid,
        );
    }

    engine.scratchpad.new_projectiles = new_projectiles;
    engine.scratchpad.new_floating_texts = new_floating_texts;
    engine.scratchpad.new_magic_circles = new_magic_circles;
    engine.scratchpad.mineral_deliveries = mineral_deliveries;
    engine.scratchpad.mineral_nodes = mineral_nodes;
    engine.scratchpad.cc_targets = cc_targets;
    engine.scratchpad.new_shockwaves = new_shockwaves;
    engine.scratchpad.new_spawned_units = queen_spawns;
    engine.scratchpad.pending_aoe_bursts = pending_aoe_bursts;

    // Xóa quặng đã khai thác hết
    engine.minerals.retain(|m| m.amount > 0.0);

    // Sinh hạt nổ & dọn dẹp lính tử trận (ví dụ AcidBaneling tự nổ)
    cleanup_dead_units(engine);
}

/// Sinh hiệu ứng hạt tử trận và loại bỏ toàn bộ lính có `hp <= 0.0`, đồng thời đánh dấu `SpatialGrid` cần đồng bộ lại.
pub fn cleanup_dead_units(engine: &mut GameEngine) {
    if !engine.units.iter().any(|u| u.hp <= 0.0) {
        return;
    }

    // Sinh hiệu ứng hạt vụn tan biến khi lính tử trận
    if !engine.is_headless {
        let mut dead_units = std::mem::take(&mut engine.scratchpad.dead_units);
        dead_units.clear();
        dead_units.extend(
            engine
                .units
                .iter()
                .filter(|u| u.hp <= 0.0)
                .map(|u| (u.x, u.y, u.team, u.unit_type)),
        );
        for &(x, y, team, u_type) in &dead_units {
            let color = match team {
                Team::Player => "#00e5ff",
                _ => "#f43f5e",
            };
            if u_type == UnitType::AcidBaneling {
                engine.spawn_particles(x, y, 18, "#84cc16", 180.0, 3.2, 0.45);
            } else {
                engine.spawn_particles(x, y, 8, color, 85.0, 2.0, 0.35);
            }
        }
        dead_units.clear();
        engine.scratchpad.dead_units = dead_units;
    }

    // Xóa lính tử trận
    let pre_selected = engine.selected_unit_ids.len();
    engine.units.retain(|u| u.hp > 0.0);
    if pre_selected > 0 {
        engine
            .selected_unit_ids
            .retain(|id| engine.units.iter().any(|u| u.id == *id));
        if engine.selected_unit_ids.len() != pre_selected {
            engine.selection_dirty = true;
            engine.command_card_dirty = true;
        }
    }
    engine.spatial_grid.invalidate();
}
