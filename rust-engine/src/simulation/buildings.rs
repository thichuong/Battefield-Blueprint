use crate::components::*;
use crate::config::BuildingStatsConfig;
use crate::map::{MAP_HEIGHT, MAP_WIDTH};
use crate::resources::{SpecializationPath, TechTreeState};
use crate::GameEngine;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildPlacementError {
    OutOfBounds,
    OverlapsBuilding,
    OverlapsObstacle,
    OverlapsMineral,
    OutsideAlliedTerritory,
    InsideHostileTerritory,
    MissingSpecialization,
}

impl BuildPlacementError {
    pub fn message(self) -> &'static str {
        match self {
            BuildPlacementError::OutOfBounds => "Ngoài phạm vi bản đồ!",
            BuildPlacementError::OverlapsBuilding => "Không thể xây chồng lên công trình!",
            BuildPlacementError::OverlapsObstacle => "Vướng vật cản địa hình!",
            BuildPlacementError::OverlapsMineral => "Quá gần mỏ khoáng sản!",
            BuildPlacementError::OutsideAlliedTerritory => "Chỉ xây được trong lãnh thổ phe ta!",
            BuildPlacementError::InsideHostileTerritory => "Không thể xây trong lãnh thổ địch!",
            BuildPlacementError::MissingSpecialization => "Cần chọn hướng nâng cấp Khoa Học!",
        }
    }
}

pub fn apply_tech_bonuses_to_unit(unit: &mut Unit, team_tech: &TechTreeState) {
    let u_type = unit.unit_type;
    if u_type == UnitType::ShockTrooper && team_tech.energy_shielding {
        unit.hp += 30.0;
        unit.max_hp += 30.0;
    }
    if matches!(
        u_type,
        UnitType::VoidWarlock | UnitType::ForbiddenWarlock | UnitType::Sage
    ) && team_tech.mage_arcane_barrier
    {
        unit.max_shield = unit.max_shield.max(120.0);
        unit.shield = unit.shield.max(120.0);
    }
    if u_type == UnitType::SuperTitan && team_tech.super_titan_colossus {
        unit.max_hp *= 1.40;
        unit.hp *= 1.40;
    }
    if u_type == UnitType::BroodQueen && team_tech.queen_carapace {
        unit.max_hp *= 1.45;
        unit.hp *= 1.45;
    }
    if matches!(u_type, UnitType::BehemothTitan | UnitType::SuperTitan)
        && team_tech.titan_swift_stride
    {
        unit.speed *= 1.35;
    }
    if team_tech.exo_boosters || team_tech.hive_proliferation {
        unit.speed *= 1.25;
    }
    if team_tech.titan_alloy_plating {
        unit.resistances.physical = (unit.resistances.physical + 0.25).min(0.80);
    }
    if team_tech.golden_bell_shield {
        unit.resistances.energy = (unit.resistances.energy + 0.25).min(0.80);
        unit.resistances.arcane = (unit.resistances.arcane + 0.30).min(0.80);
    }
    if team_tech.primeval_scales
        && matches!(
            u_type,
            UnitType::ShockTrooper
                | UnitType::Vanguard
                | UnitType::BehemothTitan
                | UnitType::SuperTitan
                | UnitType::AcidBaneling
                | UnitType::BroodQueen
        )
    {
        unit.resistances.physical = (unit.resistances.physical + 0.25).min(0.80);
        unit.resistances.explosive = (unit.resistances.explosive + 0.25).min(0.80);
    }
}

pub fn apply_tech_bonuses_to_building(
    building: &mut Building,
    tech: &TechTreeState,
    config: &crate::config::GameConfig,
) {
    if tech.titan_alloy_plating {
        building.resistances.physical = (building.resistances.physical + 0.20).min(0.80);
    }

    let mut hp_mult = 1.0;
    if tech.fortified_blueprints {
        hp_mult += 0.3;
    }
    if tech.titan_alloy_plating {
        hp_mult += 0.25;
    }
    building.max_hp *= hp_mult;

    if building.building_type == BuildingType::Warship && tech.warship_reinforced_hull {
        building.max_hp *= 1.40;
    }

    let is_armed = config
        .get_building(building.building_type)
        .map(|c| c.turret_damage > 0.0)
        .unwrap_or(false);
    if is_armed && tech.dark_matter_rockets {
        building.damage_type = DamageType::Explosive;
    }
}

/// Xác định phe (faction) sở hữu lãnh thổ tại tọa độ (wx, wy).
/// Chỉ các công trình đã xây xong (`build_progress >= 1.0`) và còn sống (`hp > 0.0`) mới tạo lãnh thổ.
/// Khi nhiều lãnh thổ giao nhau, công trình có khoảng cách chuẩn hóa (`dist / radius`) nhỏ nhất sẽ chiếm quyền.
pub fn get_territory_owner_at(engine: &GameEngine, wx: f32, wy: f32) -> Option<u8> {
    let mut best_norm_dist = f32::INFINITY;
    let mut best_faction: Option<u8> = None;

    for b in &engine.buildings {
        if b.hp <= 0.0 || b.build_progress < 1.0 {
            continue;
        }
        let radius = engine.config.get_building_territory_radius(b.building_type);
        if radius <= 0.0 {
            continue;
        }
        let dx = wx - b.x;
        let dy = wy - b.y;
        let dist_sq = dx * dx + dy * dy;
        if dist_sq <= radius * radius {
            let norm_dist = dist_sq.sqrt() / radius;
            if norm_dist < best_norm_dist {
                best_norm_dist = norm_dist;
                best_faction = Some(engine.get_faction(b.team));
            }
        }
    }

    best_faction
}

/// Kiểm tra toàn diện điều kiện đặt công trình (ranh giới map, chống chồng lấn, lãnh thổ).
pub fn validate_building_placement(
    engine: &GameEngine,
    team: Team,
    b_type: BuildingType,
    wx: f32,
    wy: f32,
) -> Result<(), BuildPlacementError> {
    if (b_type == BuildingType::Warship || b_type == BuildingType::LaserArtillery)
        && engine.team_tech(team).chosen_specialization != Some(SpecializationPath::Science)
    {
        return Err(BuildPlacementError::MissingSpecialization);
    }

    let (bw, bh) = engine.config.get_building_dimensions(b_type);
    let half_w = bw * 0.5;
    let half_h = bh * 0.5;

    if wx < half_w
        || wx > crate::map::MAP_WIDTH - half_w
        || wy < half_h
        || wy > crate::map::MAP_HEIGHT - half_h
    {
        return Err(BuildPlacementError::OutOfBounds);
    }

    let pad = crate::config::BUILDING_PLACEMENT_PADDING;

    // 1. Không được xây chồng lên bất kỳ công trình nào đang tồn tại (kể cả đang xây)
    for b in &engine.buildings {
        if b.hp <= 0.0 {
            continue;
        }
        if (wx - b.x).abs() < (bw + b.width) * 0.5 + pad
            && (wy - b.y).abs() < (bh + b.height) * 0.5 + pad
        {
            return Err(BuildPlacementError::OverlapsBuilding);
        }
    }

    // 2. Không đè lên vật cản địa hình
    for obs in &engine.obstacles {
        let obs_cx = obs.x + obs.width * 0.5;
        let obs_cy = obs.y + obs.height * 0.5;
        if (wx - obs_cx).abs() < (bw + obs.width) * 0.5 + pad
            && (wy - obs_cy).abs() < (bh + obs.height) * 0.5 + pad
        {
            return Err(BuildPlacementError::OverlapsObstacle);
        }
    }

    // 3. Không đè lên mỏ khoáng sản
    let mineral_r_sq =
        crate::config::BUILDING_MINERAL_CLEARANCE * crate::config::BUILDING_MINERAL_CLEARANCE;
    for m in &engine.minerals {
        let dx = wx - m.x;
        let dy = wy - m.y;
        if dx * dx + dy * dy < mineral_r_sq {
            return Err(BuildPlacementError::OverlapsMineral);
        }
    }

    // 4. Kiểm tra lãnh thổ:
    // - CommandCenter: xây được trong vùng trung lập hoặc lãnh thổ bản thân/đồng minh (cấm lãnh thổ địch)
    // - Các tháp/công trình khác: chỉ xây được trong lãnh thổ bản thân hoặc đồng minh
    let my_faction = engine.get_faction(team);
    let owner = get_territory_owner_at(engine, wx, wy);
    if b_type == BuildingType::CommandCenter {
        if let Some(owner_faction) = owner {
            if owner_faction != my_faction {
                return Err(BuildPlacementError::InsideHostileTerritory);
            }
        }
    } else if owner != Some(my_faction) {
        return Err(BuildPlacementError::OutsideAlliedTerritory);
    }

    Ok(())
}

pub fn calculate_building_construction_step(
    build_progress: f32,
    under_attack_timer: f32,
    is_worker_near: bool,
    dt: f32,
) -> f32 {
    let mut build_speed = if is_worker_near {
        crate::config::BUILD_SPEED_WORKER
    } else {
        crate::config::BUILD_SPEED_BASE
    };
    if under_attack_timer > 0.0 {
        build_speed *= crate::config::BUILDING_UNDER_ATTACK_SPEED_MULTIPLIER;
    }
    (build_progress + build_speed * dt).min(1.0)
}

/// Tìm mục tiêu thù địch gần nhất nằm thực sự trong tầm bắn `range` (tính tới mép mục tiêu, không cấp phát heap).
fn find_nearest_hostile_in_weapon_range<F>(
    spatial_grid: &crate::spatial_grid::SpatialGrid,
    origin_x: f32,
    origin_y: f32,
    range: f32,
    my_faction: u8,
    get_hostile_target_info: F,
) -> Option<(u32, bool, (f32, f32, f32))>
where
    F: Fn(u32, bool) -> Option<(f32, f32, f32)>,
{
    if range <= 0.0 {
        return None;
    }
    let origin = glam::Vec2::new(origin_x, origin_y);
    let mut best_threat: Option<(u32, bool, (f32, f32, f32), f32)> = None;
    let mut best_other: Option<(u32, bool, (f32, f32, f32), f32)> = None;

    spatial_grid.for_each_hostile_in_radius(origin, range, my_faction, |entity, _| {
        if let Some((tx, ty, target_radius)) =
            get_hostile_target_info(entity.id, entity.is_building)
        {
            let dist = ((tx - origin_x).powi(2) + (ty - origin_y).powi(2)).sqrt();
            let effective_dist = (dist - target_radius).max(0.0);
            if effective_dist <= range {
                let slot = if entity.is_threat {
                    &mut best_threat
                } else {
                    &mut best_other
                };
                if slot
                    .as_ref()
                    .map(|(_, _, _, best_d)| effective_dist < *best_d)
                    .unwrap_or(true)
                {
                    *slot = Some((entity.id, entity.is_building, (tx, ty, target_radius), effective_dist));
                }
            }
        }
    });

    best_threat
        .or(best_other)
        .map(|(id, is_b, info, _)| (id, is_b, info))
}

/// Khai hỏa vũ khí của công trình di động (`Warship` / `LaserArtillery`) khi mục tiêu nằm trong tầm bắn.
#[allow(clippy::too_many_arguments)]
fn fire_movable_building_weapon(
    b: &mut Building,
    b_type: BuildingType,
    b_cfg: Option<&BuildingStatsConfig>,
    b_team_tech: &TechTreeState,
    target_id: u32,
    target_is_building: bool,
    tx: f32,
    ty: f32,
    target_radius: f32,
    range: f32,
    base_damage: f32,
    prev_cooldown: f32,
    dt: f32,
    laser_attacking_this_tick: &mut bool,
    new_turret_projectiles: &mut Vec<Projectile>,
) {
    let dx = tx - b.x;
    let dy = ty - b.y;
    let dist = (dx * dx + dy * dy).sqrt();
    b.facing_right = dx >= 0.0;

    let hit_dist = dist.min(range + target_radius);
    let hit_x = if dist > 0.0 {
        b.x + (dx / dist) * hit_dist
    } else {
        tx
    };
    let hit_y = if dist > 0.0 {
        b.y + (dy / dist) * hit_dist
    } else {
        ty
    };

    if b_type == BuildingType::LaserArtillery {
        if b.last_attack_pos.is_some() {
            b.last_attack_pos = Some((hit_x, hit_y));
            *laser_attacking_this_tick = true;
        }
    } else {
        b.last_attack_pos = Some((hit_x, hit_y));
    }

    if b.current_cooldown <= 0.0 && range > 0.0 && base_damage > 0.0 {
        let base_cd = b_cfg.map(|c| c.turret_cooldown).unwrap_or(1.0).max(0.1);
        let base_dmg_type = b_cfg.map(|c| c.turret_damage_type).unwrap_or(b.damage_type);
        let base_speed = b_cfg
            .map(|c| c.turret_projectile_speed)
            .unwrap_or(900.0)
            .max(100.0);
        let has_overload = b_team_tech.overload_strike;
        b.current_cooldown = if has_overload { base_cd * 0.6 } else { base_cd };

        if b_type == BuildingType::LaserArtillery {
            // Xe pháo laser: tia laser tích stack giống LaserMarksman, tự reset nếu không bắn quá 0.2s
            let dmg = crate::simulation::combat::fire_ramping_laser(
                &mut b.laser_target_id,
                &mut b.laser_stacks,
                &mut b.laser_idle_timer,
                &mut b.last_attack_pos,
                (target_id, target_is_building),
                (hit_x, hit_y),
                prev_cooldown,
                dt,
            );
            *laser_attacking_this_tick = true;
            new_turret_projectiles.push(Projectile {
                id: 0,
                team: b.team,
                x: hit_x,
                y: hit_y,
                prev_x: hit_x,
                prev_y: hit_y,
                target_x: hit_x,
                target_y: hit_y,
                speed: 2400.0,
                damage: dmg,
                damage_type: DamageType::Energy,
                aoe_radius: 0.0,
                is_laser: false,
                lifetime: 0.0,
                is_melee: true,
                building_damage_mult: 1.0,
                visual: ProjectileVisual::Laser,
                angle: 0.0,
                shooter_id: None,
                is_returning: false,
            });
        } else {
            // Chiến hạm: bắn tên lửa rocket AoE
            let spawn_x = b.x;
            let spawn_y = b.y - 10.0;
            let angle = (hit_y - spawn_y).atan2(hit_x - spawn_x);
            let mut aoe_r = b_cfg.map(|c| c.turret_aoe_radius).unwrap_or(50.0).max(40.0);
            let mut dmg = if b_team_tech.dark_matter_rockets {
                base_damage * 1.25
            } else {
                base_damage
            };
            if b_team_tech.warship_heavy_ordnance {
                dmg *= 1.40;
                aoe_r += 15.0;
            }
            new_turret_projectiles.push(Projectile {
                id: 0,
                team: b.team,
                x: spawn_x,
                y: spawn_y,
                prev_x: spawn_x,
                prev_y: spawn_y,
                target_x: hit_x,
                target_y: hit_y,
                speed: base_speed,
                damage: dmg,
                damage_type: base_dmg_type,
                aoe_radius: aoe_r,
                is_laser: false,
                lifetime: 1.5,
                is_melee: false,
                building_damage_mult: 1.0,
                visual: ProjectileVisual::Rocket,
                angle,
                shooter_id: None,
                is_returning: false,
            });
        }
    }
}

pub fn update_buildings(engine: &mut GameEngine, dt: f32) {
    let factions = engine.team_factions();
    engine
        .spatial_grid
        .ensure_synced(&engine.units, &engine.buildings, &factions);

    let mut new_spawned_units = std::mem::take(&mut engine.scratchpad.new_spawned_units);
    new_spawned_units.clear();
    let mut new_turret_projectiles = std::mem::take(&mut engine.scratchpad.new_projectiles);
    new_turret_projectiles.clear();
    let team_techs: [TechTreeState; 8] =
        std::array::from_fn(|i| engine.team_tech(Team::from_index(i)).clone());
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

    let worker_build_range_sq =
        crate::config::WORKER_BUILD_RANGE * crate::config::WORKER_BUILD_RANGE;

    // Chỉ thu thập vị trí của Engineer khi có ít nhất 1 công trình chưa xây xong
    let has_incomplete_building = engine.buildings.iter().any(|b| b.build_progress < 1.0);
    let mut engineer_pos = std::mem::take(&mut engine.scratchpad.engineer_pos);
    engineer_pos.clear();
    if has_incomplete_building {
        engineer_pos.extend(
            engine
                .units
                .iter()
                .filter(|u| u.unit_type == UnitType::Engineer)
                .map(|u| (u.team, u.x, u.y)),
        );
    }

    let mut any_building_moved = false;
    let mut warship_spawned_for_player = false;
    let mut super_titan_texts = std::mem::take(&mut engine.scratchpad.new_floating_texts);
    super_titan_texts.clear();

    let super_titan_chance = engine.config.specialization.super_titan_spawn_chance;
    let num_buildings = engine.buildings.len();
    for b_idx in 0..num_buildings {
        let (
            b_team,
            b_type,
            b_x,
            b_y,
            b_speed,
            b_order_orig,
            b_laser_target_orig,
            b_laser_stacks_orig,
            b_laser_idle_timer_orig,
            b_cooldown_orig,
            b_last_atk_orig,
        ) = {
            let b = &engine.buildings[b_idx];
            (
                b.team,
                b.building_type,
                b.x,
                b.y,
                b.speed,
                b.order,
                b.laser_target_id,
                b.laser_stacks,
                b.laser_idle_timer,
                b.current_cooldown,
                b.last_attack_pos,
            )
        };
        let b_team_tech = &team_techs[b_team.index() % 8];
        let my_faction = factions[b_team.index() % 8];

        let b_cfg = engine.config.get_building(b_type);
        let base_range = b_cfg.map(|c| c.turret_range).unwrap_or(0.0);
        let range = if b_type == BuildingType::TurretTower && b_team_tech.turret_long_range_optics
        {
            base_range * 1.40
        } else {
            base_range
        };
        let base_damage = b_cfg.map(|c| c.turret_damage).unwrap_or(0.0);
        let b_width = b_cfg.map(|c| c.width).unwrap_or(60.0);
        let b_height = b_cfg.map(|c| c.height).unwrap_or(60.0);

        let get_hostile_target_info =
            |target_id: u32, is_building: bool| -> Option<(f32, f32, f32)> {
                if is_building {
                    if let Some(&tb_idx) = engine.spatial_grid.building_id_to_index.get(&target_id)
                    {
                        if tb_idx < engine.buildings.len() {
                            let tb = &engine.buildings[tb_idx];
                            if tb.id == target_id
                                && factions[tb.team.index() % 8] != my_faction
                                && tb.hp > 0.0
                            {
                                return Some((tb.x, tb.y, tb.width.max(tb.height) * 0.5));
                            }
                        }
                    }
                } else if let Some(&t_idx) = engine.spatial_grid.unit_id_to_index.get(&target_id) {
                    if t_idx < engine.units.len() {
                        let tu = &engine.units[t_idx];
                        if tu.id == target_id
                            && factions[tu.team.index() % 8] != my_faction
                            && tu.hp > 0.0
                        {
                            return Some((tu.x, tu.y, 10.0));
                        }
                    }
                }
                None
            };

        let mut next_order = b_order_orig;
        let mut next_laser_target = b_laser_target_orig;
        let mut next_laser_stacks = b_laser_stacks_orig;
        let mut next_laser_idle_timer = b_laser_idle_timer_orig;
        let mut next_cooldown = b_cooldown_orig;
        let mut next_last_atk = b_last_atk_orig;

        // Xử lý khóa mục tiêu LaserArtillery (giữ nguyên Idle / AttackMove, không tự đổi sang AttackTarget)
        if b_type == BuildingType::LaserArtillery {
            crate::simulation::combat::sync_laser_target_lock_with_mode(
                &mut next_order,
                &mut next_laser_target,
                &mut next_laser_stacks,
                &mut next_laser_idle_timer,
                &mut next_cooldown,
                &mut next_last_atk,
                b_x,
                b_y,
                range,
                false,
                get_hostile_target_info,
            );
        }

        // Chuẩn bị dữ liệu mục tiêu cho công trình di động hoặc tháp pháo tĩnh:
        // Warship & LaserArtillery chỉ tự động bắn mục tiêu trong tầm bắn khi Idle / AttackMove, không tự đuổi mục tiêu ngoài tầm.
        let movable_target_info = if b_speed > 0.0 {
            match next_order {
                UnitOrder::AttackTarget {
                    target_id,
                    is_building,
                } => get_hostile_target_info(target_id, is_building)
                    .map(|t| (target_id, is_building, t)),
                UnitOrder::Idle | UnitOrder::AttackMove { .. } => {
                    let locked_in_range = if b_type == BuildingType::LaserArtillery {
                        next_laser_target.and_then(|(lid, lis_b)| {
                            get_hostile_target_info(lid, lis_b).and_then(|(tx, ty, tr)| {
                                let dist = ((tx - b_x).powi(2) + (ty - b_y).powi(2)).sqrt();
                                if (dist - tr).max(0.0) <= range {
                                    Some((lid, lis_b, (tx, ty, tr)))
                                } else {
                                    None
                                }
                            })
                        })
                    } else {
                        None
                    };
                    locked_in_range.or_else(|| {
                        find_nearest_hostile_in_weapon_range(
                            &engine.spatial_grid,
                            b_x,
                            b_y,
                            range,
                            my_faction,
                            get_hostile_target_info,
                        )
                    })
                }
                _ => None,
            }
        } else {
            None
        };

        let stationary_target_pos = if b_speed <= 0.0
            && range > 0.0
            && base_damage > 0.0
            && b_cooldown_orig <= 0.0
        {
            if let Some((target_id, is_target_building, _dist)) = engine
                .spatial_grid
                .find_nearest_hostile(glam::Vec2::new(b_x, b_y), range, my_faction)
            {
                get_hostile_target_info(target_id, is_target_building).map(|(tx, ty, _)| (tx, ty))
            } else {
                None
            }
        } else {
            None
        };

        let warship_dest = if b_type == BuildingType::Warship {
            Some(match next_order {
                UnitOrder::MoveTo { x, y } | UnitOrder::AttackMove { x, y } => (x, y),
                UnitOrder::AttackTarget { .. } => {
                    if let Some((_, _, (tx, ty, target_r))) = movable_target_info {
                        let dist = ((tx - b_x).powi(2) + (ty - b_y).powi(2)).sqrt();
                        if (dist - target_r).max(0.0) > range {
                            (tx, ty)
                        } else {
                            (b_x, b_y)
                        }
                    } else {
                        (b_x, b_y)
                    }
                }
                _ => (b_x, b_y),
            })
        } else {
            None
        };

        let b = &mut engine.buildings[b_idx];
        b.order = next_order;
        b.laser_target_id = next_laser_target;
        b.laser_stacks = next_laser_stacks;
        b.laser_idle_timer = next_laser_idle_timer;
        b.current_cooldown = next_cooldown;
        b.last_attack_pos = next_last_atk;
        if let Some((wx, wy)) = warship_dest {
            b.rally_x = wx;
            b.rally_y = wy;
        }

        if b.under_attack_timer > 0.0 {
            b.under_attack_timer = (b.under_attack_timer - dt).max(0.0);
        }

        if b.build_progress < 1.0 {
            let is_worker_near = engineer_pos.iter().any(|(t, x, y)| {
                *t == b.team && ((*x - b.x).powi(2) + (*y - b.y).powi(2)) <= worker_build_range_sq
            });
            let raw_progress = calculate_building_construction_step(
                b.build_progress,
                b.under_attack_timer,
                is_worker_near,
                dt,
            );
            let build_mult =
                if b_type == BuildingType::LaserArtillery && b_team_tech.laser_artillery_rapid_assembly
                {
                    2.0
                } else {
                    1.0
                };
            let next_progress =
                (b.build_progress + (raw_progress - b.build_progress).max(0.0) * build_mult)
                    .min(1.0);
            let added_hp = b.max_hp * (next_progress - b.build_progress).max(0.0);
            b.build_progress = next_progress;
            b.hp = (b.hp + added_hp).min(b.max_hp * b.build_progress);
        } else {
            // Hồi khiên định kỳ (ví dụ LaserArtillery: mỗi 5s nạp 300 khiên)
            let shield_interval = b_cfg.map(|c| c.shield_recharge_interval).unwrap_or(0.0);
            if b.max_shield > 0.0 && shield_interval > 0.0 {
                b.shield_timer += dt;
                if b.shield_timer >= shield_interval {
                    b.shield_timer -= shield_interval;
                    b.shield = b.max_shield;
                }
            }

            let b_team_idx = b.team.index() % 8;
            // Chiến hạm tự sản xuất binh lính Khoa học định kỳ, miễn phí tài nguyên (giới hạn bởi Supply)
            let base_auto_interval = b_cfg.map(|c| c.auto_spawn_interval).unwrap_or(0.0);
            let auto_interval = if base_auto_interval > 0.0 && b_team_tech.warship_rapid_deploy {
                (base_auto_interval * 0.65).max(3.0)
            } else {
                base_auto_interval
            };
            if auto_interval > 0.0 {
                let spawn_list = b_cfg
                    .map(|c| &c.auto_spawn_units)
                    .filter(|list| !list.is_empty())
                    .unwrap_or(&engine.config.specialization.warship_spawn_units);
                if !spawn_list.is_empty() {
                    b.spawn_timer += dt;
                    if b.spawn_timer >= auto_interval {
                        if team_supply[b_team_idx] < team_max_supply[b_team_idx] {
                            b.spawn_timer -= auto_interval;
                            let mut spawned_any = false;
                            let mut offset_idx = 0i32;
                            'warship_spawn_loop: for entry in spawn_list {
                                if let Some(ut) = parse_unit_type_from_str(&entry.unit_type) {
                                    for _ in 0..entry.count {
                                        if team_supply[b_team_idx] >= team_max_supply[b_team_idx] {
                                            break 'warship_spawn_loop;
                                        }
                                        team_supply[b_team_idx] += 1;
                                        spawned_any = true;
                                        let ang = (offset_idx as f32) * 1.05;
                                        let sx =
                                            (b.x + ang.cos() * 48.0).clamp(60.0, MAP_WIDTH - 60.0);
                                        let sy = (b.y + 42.0 + ang.sin() * 20.0)
                                            .clamp(60.0, MAP_HEIGHT - 60.0);
                                        let (rx, ry) = warship_dest.unwrap_or((b.rally_x, b.rally_y));
                                        new_spawned_units.push((
                                            b.team,
                                            ut,
                                            sx,
                                            sy,
                                            rx,
                                            ry,
                                        ));
                                        offset_idx += 1;
                                    }
                                }
                            }
                            if spawned_any && b.team == Team::Player {
                                warship_spawned_for_player = true;
                            }
                        } else {
                            // Hết dân số -> giữ timer sẵn sàng, không vượt quá giới hạn Supply
                            b.spawn_timer = auto_interval;
                        }
                    }
                }
            }

            // Huấn luyện lính (CommandCenter / Barracks)
            if !b.training_queue.is_empty() {
                b.training_timer += dt;
                let mut required_time = engine.config.get_unit_training_time(b.training_queue[0]);
                if b_team_tech.hive_proliferation {
                    required_time *= 0.65;
                }
                if b.training_timer >= required_time {
                    let mut u_type = b.training_queue.remove(0);
                    b.training_timer = 0.0;
                    // Hướng Quái Vật: khi sản xuất BehemothTitan, ngẫu nhiên biến dị thành Siêu Titan
                    let effective_super_titan_chance = if b_team_tech.apex_mutation_boost {
                        (super_titan_chance + 0.25).min(0.95)
                    } else {
                        super_titan_chance
                    };
                    if u_type == UnitType::BehemothTitan
                        && b_team_tech.chosen_specialization == Some(SpecializationPath::Monster)
                        && fastrand::f32() < effective_super_titan_chance
                    {
                        u_type = UnitType::SuperTitan;
                        if !engine.is_headless {
                            super_titan_texts.push(FloatingText {
                                id: 0,
                                text: "⚡ SIÊU TITAN!".to_string(),
                                x: b.x + 10.0,
                                y: b.y - 20.0,
                                color: "#f97316".to_string(),
                                lifetime: 1.6,
                                max_lifetime: 1.6,
                            });
                        }
                    }
                    team_supply[b_team_idx] += 1;
                    new_spawned_units.push((
                        b.team,
                        u_type,
                        b.x + 10.0,
                        b.y + 40.0,
                        b.rally_x,
                        b.rally_y,
                    ));
                }
            }

            let prev_cooldown = b.current_cooldown;
            let mut laser_attacking_this_tick = false;
            if b.current_cooldown > 0.0 {
                b.current_cooldown -= dt;
            }

            // Công trình di chuyển được (Warship, LaserArtillery)
            if b_speed > 0.0 {
                let half_w = b_width * 0.5;
                let half_h = b_height * 0.5;
                let mut cur_speed = b_speed;
                if b_team_tech.exo_boosters {
                    cur_speed *= 1.15;
                }

                match b.order {
                    UnitOrder::MoveTo { x, y } => {
                        b.last_attack_pos = None;
                        let dx = x - b.x;
                        let dy = y - b.y;
                        let dist = (dx * dx + dy * dy).sqrt();
                        if dist > 6.0 {
                            let step = (cur_speed * dt).min(dist);
                            b.x = (b.x + (dx / dist) * step).clamp(half_w, MAP_WIDTH - half_w);
                            b.y = (b.y + (dy / dist) * step).clamp(half_h, MAP_HEIGHT - half_h);
                            b.facing_right = dx >= 0.0;
                            any_building_moved = true;
                        } else {
                            b.order = UnitOrder::Idle;
                        }
                    }
                    UnitOrder::Idle => {
                        if let Some((tid, tis_b, (tx, ty, target_radius))) = movable_target_info {
                            fire_movable_building_weapon(
                                b,
                                b_type,
                                b_cfg,
                                b_team_tech,
                                tid,
                                tis_b,
                                tx,
                                ty,
                                target_radius,
                                range,
                                base_damage,
                                prev_cooldown,
                                dt,
                                &mut laser_attacking_this_tick,
                                &mut new_turret_projectiles,
                            );
                        } else {
                            b.last_attack_pos = None;
                        }
                    }
                    UnitOrder::AttackMove { x, y } => {
                        let dx = x - b.x;
                        let dy = y - b.y;
                        let dist = (dx * dx + dy * dy).sqrt();
                        if dist > 6.0 {
                            let step = (cur_speed * dt).min(dist);
                            b.x = (b.x + (dx / dist) * step).clamp(half_w, MAP_WIDTH - half_w);
                            b.y = (b.y + (dy / dist) * step).clamp(half_h, MAP_HEIGHT - half_h);
                            b.facing_right = dx >= 0.0;
                            any_building_moved = true;
                        } else {
                            b.order = UnitOrder::Idle;
                        }

                        if let Some((tid, tis_b, (tx, ty, target_radius))) = movable_target_info {
                            fire_movable_building_weapon(
                                b,
                                b_type,
                                b_cfg,
                                b_team_tech,
                                tid,
                                tis_b,
                                tx,
                                ty,
                                target_radius,
                                range,
                                base_damage,
                                prev_cooldown,
                                dt,
                                &mut laser_attacking_this_tick,
                                &mut new_turret_projectiles,
                            );
                        } else {
                            b.last_attack_pos = None;
                        }
                    }
                    UnitOrder::AttackTarget { .. } => {
                        if let Some((tid, tis_b, (tx, ty, target_radius))) = movable_target_info {
                            let dx = tx - b.x;
                            let dy = ty - b.y;
                            let dist = (dx * dx + dy * dy).sqrt();
                            b.facing_right = dx >= 0.0;
                            let effective_dist = (dist - target_radius).max(0.0);

                            if effective_dist > range {
                                let step = (cur_speed * dt).min(effective_dist - range + 5.0);
                                if dist > 0.0 {
                                    b.x = (b.x + (dx / dist) * step).clamp(half_w, MAP_WIDTH - half_w);
                                    b.y = (b.y + (dy / dist) * step).clamp(half_h, MAP_HEIGHT - half_h);
                                    any_building_moved = true;
                                }
                                b.last_attack_pos = None;
                            } else {
                                fire_movable_building_weapon(
                                    b,
                                    b_type,
                                    b_cfg,
                                    b_team_tech,
                                    tid,
                                    tis_b,
                                    tx,
                                    ty,
                                    target_radius,
                                    range,
                                    base_damage,
                                    prev_cooldown,
                                    dt,
                                    &mut laser_attacking_this_tick,
                                    &mut new_turret_projectiles,
                                );
                            }
                        } else {
                            // Mục tiêu đã bị hạ gục -> dừng về Idle (không tự lao sang căn cứ địch)
                            b.order = UnitOrder::Idle;
                            b.last_attack_pos = None;
                        }
                    }
                    _ => {
                        b.last_attack_pos = None;
                    }
                }
                if b_type == BuildingType::Warship {
                    let (rx, ry) = match b.order {
                        UnitOrder::MoveTo { x, y } | UnitOrder::AttackMove { x, y } => (x, y),
                        UnitOrder::AttackTarget { .. } => {
                            if let Some((_, _, (tx, ty, target_r))) = movable_target_info {
                                let dist = ((tx - b.x).powi(2) + (ty - b.y).powi(2)).sqrt();
                                if (dist - target_r).max(0.0) > range {
                                    (tx, ty)
                                } else {
                                    (b.x, b.y)
                                }
                            } else {
                                (b.x, b.y)
                            }
                        }
                        _ => (b.x, b.y),
                    };
                    b.rally_x = rx;
                    b.rally_y = ry;
                }
            } else if range > 0.0 && base_damage > 0.0 && b.current_cooldown <= 0.0 {
                // Công trình phòng thủ cố định (CommandCenter, TurretTower)
                if let Some((ex, ey)) = stationary_target_pos {
                    b.last_attack_pos = Some((ex, ey));
                    let base_cd = b_cfg.map(|c| c.turret_cooldown).unwrap_or(1.0).max(0.1);
                    let base_dmg_type =
                        b_cfg.map(|c| c.turret_damage_type).unwrap_or(b.damage_type);
                    let base_speed = b_cfg
                        .map(|c| c.turret_projectile_speed)
                        .unwrap_or(900.0)
                        .max(100.0);

                    let has_overload = b_team_tech.overload_strike;
                    b.current_cooldown = if has_overload { base_cd * 0.6 } else { base_cd };

                    let has_dark_rockets = b_team_tech.dark_matter_rockets;
                    let spawn_x = b.x;
                    let spawn_y = b.y - 12.0;
                    let is_laser = !has_dark_rockets && base_dmg_type == DamageType::Energy;
                    let angle = (ey - spawn_y).atan2(ex - spawn_x);
                    let visual = if has_dark_rockets {
                        ProjectileVisual::Rocket
                    } else if is_laser {
                        ProjectileVisual::Laser
                    } else {
                        ProjectileVisual::Bullet
                    };

                    new_turret_projectiles.push(Projectile {
                        id: 0,
                        team: b.team,
                        x: spawn_x,
                        y: spawn_y,
                        prev_x: spawn_x,
                        prev_y: spawn_y,
                        target_x: ex,
                        target_y: ey,
                        speed: if has_dark_rockets {
                            base_speed * (750.0 / 900.0)
                        } else {
                            base_speed
                        },
                        damage: if has_dark_rockets {
                            base_damage * 1.4
                        } else {
                            base_damage
                        },
                        damage_type: if has_dark_rockets {
                            DamageType::Explosive
                        } else {
                            base_dmg_type
                        },
                        aoe_radius: if has_dark_rockets { 40.0 } else { 0.0 },
                        is_laser,
                        lifetime: if has_dark_rockets {
                            1.2
                        } else if is_laser {
                            0.25
                        } else {
                            1.0
                        },
                        is_melee: false,
                        building_damage_mult: 1.0,
                        visual,
                        angle,
                        shooter_id: None,
                        is_returning: false,
                    });
                } else {
                    b.last_attack_pos = None;
                }
            }

            if b_type == BuildingType::LaserArtillery {
                crate::simulation::combat::update_laser_idle_reset(
                    &mut b.laser_target_id,
                    &mut b.laser_stacks,
                    &mut b.laser_idle_timer,
                    &mut b.last_attack_pos,
                    laser_attacking_this_tick,
                    dt,
                );
            }
        }
    }

    if any_building_moved {
        engine.spatial_grid.invalidate();
    }

    if warship_spawned_for_player && !engine.is_headless {
        engine
            .outgoing_events
            .push(crate::bridge::EngineToReactEvent::PlaySound {
                sound: "warship_spawn".to_string(),
            });
    }

    for mut ft in super_titan_texts.drain(..) {
        ft.id = engine.alloc_id();
        engine.floating_texts.push(ft);
    }
    engine.scratchpad.new_floating_texts = super_titan_texts;

    for (team, u_type, sx, sy, rx, ry) in new_spawned_units.drain(..) {
        let u_id = engine.alloc_id();
        let mut unit = engine.config.create_unit(u_id, team, u_type, sx, sy);
        unit.target_x = rx;
        unit.target_y = ry;
        unit.facing_right = rx >= sx;

        // Nếu là Engineer, tự động tìm mỏ quặng gần nhất để khai thác ngay lập tức
        if u_type == UnitType::Engineer {
            let nearest_mineral = engine
                .minerals
                .iter()
                .filter(|m| m.amount > 0.0)
                .min_by(|a, b| {
                    let da = (a.x - sx).powi(2) + (a.y - sy).powi(2);
                    let db = (b.x - sx).powi(2) + (b.y - sy).powi(2);
                    da.partial_cmp(&db).unwrap()
                })
                .map(|m| m.id);

            if let Some(target_mineral_id) = nearest_mineral {
                unit.order = UnitOrder::Harvest {
                    target_mineral_id,
                    phase: HarvestPhase::MovingToNode,
                };
            } else {
                unit.order = UnitOrder::MoveTo { x: rx, y: ry };
            }
        } else {
            unit.order = UnitOrder::MoveTo { x: rx, y: ry };
        }

        // Áp dụng nâng cấp công nghệ (Tech upgrades cho team)
        let team_tech = engine.team_tech(team).clone();
        apply_tech_bonuses_to_unit(&mut unit, &team_tech);

        engine.units.push(unit);
        engine.team_eco_mut(team).supply += 1;
    }

    for mut p in new_turret_projectiles.drain(..) {
        p.id = engine.alloc_id();
        engine.projectiles.push(p);
    }

    engineer_pos.clear();
    engine.scratchpad.new_spawned_units = new_spawned_units;
    engine.scratchpad.new_projectiles = new_turret_projectiles;
    engine.scratchpad.engineer_pos = engineer_pos;

    // Hiệu ứng khói lửa bốc lên từ các công trình bị hư hại nặng (< 45% HP)
    if !engine.is_headless && fastrand::f32() < 0.3 {
        let mut damaged_pos = std::mem::take(&mut engine.scratchpad.damaged_building_pos);
        damaged_pos.clear();
        damaged_pos.extend(
            engine
                .buildings
                .iter()
                .filter(|b| b.hp < b.max_hp * 0.45 && b.build_progress >= 1.0)
                .map(|b| {
                    (
                        b.x + (fastrand::f32() - 0.5) * b.width * 0.5,
                        b.y - b.height * 0.2,
                    )
                }),
        );
        for &(rx, ry) in &damaged_pos {
            engine.spawn_particles(rx, ry, 1, "#f97316", 30.0, 2.2, 0.45);
            engine.spawn_particles(rx, ry, 1, "#475569", 22.0, 3.0, 0.65);
        }
        damaged_pos.clear();
        engine.scratchpad.damaged_building_pos = damaged_pos;
    }

    cleanup_dead_buildings(engine);
}

/// Sinh hiệu ứng vụ nổ và dọn dẹp các công trình đã sập (`hp <= 0.0`), đồng thời đánh dấu `SpatialGrid` cần đồng bộ lại.
pub fn cleanup_dead_buildings(engine: &mut GameEngine) {
    if !engine.buildings.iter().any(|b| b.hp <= 0.0) {
        return;
    }

    // Sinh vụ nổ lớn và rung chấn màn hình khi công trình bị sập
    if !engine.is_headless {
        let mut dead_buildings = std::mem::take(&mut engine.scratchpad.dead_buildings);
        dead_buildings.clear();
        dead_buildings.extend(
            engine
                .buildings
                .iter()
                .filter(|b| b.hp <= 0.0)
                .map(|b| (b.x, b.y)),
        );
        for &(x, y) in &dead_buildings {
            engine.spawn_particles(x, y, 24, "#ea580c", 170.0, 3.8, 0.55);
            engine.spawn_particles(x, y, 14, "#94a3b8", 110.0, 2.8, 0.5);
        }
        dead_buildings.clear();
        engine.scratchpad.dead_buildings = dead_buildings;
    }

    // Xóa nhà sập
    engine.buildings.retain(|b| b.hp > 0.0);
    let pre_movable = engine.selected_movable_building_ids.len();
    if !engine.selected_movable_building_ids.is_empty() {
        engine
            .selected_movable_building_ids
            .retain(|id| engine.buildings.iter().any(|b| b.id == *id));
        if engine.selected_movable_building_ids.len() != pre_movable {
            engine.selection_dirty = true;
            engine.command_card_dirty = true;
        }
    }
    if let Some(bid) = engine.selected_building_id {
        if !engine.buildings.iter().any(|b| b.id == bid) {
            engine.selected_building_id = None;
            engine.selection_dirty = true;
            engine.command_card_dirty = true;
        }
    }
    engine.sync_movable_building_selection();
    engine.spatial_grid.invalidate();
}

fn parse_unit_type_from_str(s: &str) -> Option<UnitType> {
    match s {
        "Engineer" => Some(UnitType::Engineer),
        "ShockTrooper" => Some(UnitType::ShockTrooper),
        "Rifleman" => Some(UnitType::Rifleman),
        "Vanguard" => Some(UnitType::Vanguard),
        "LaserMarksman" => Some(UnitType::LaserMarksman),
        "DarkRocketeer" => Some(UnitType::DarkRocketeer),
        "TaoistSwordmaster" => Some(UnitType::TaoistSwordmaster),
        "VoidWarlock" => Some(UnitType::VoidWarlock),
        "BehemothTitan" => Some(UnitType::BehemothTitan),
        "AcidBaneling" => Some(UnitType::AcidBaneling),
        "ForbiddenWarlock" => Some(UnitType::ForbiddenWarlock),
        "SuperTitan" => Some(UnitType::SuperTitan),
        "BroodQueen" => Some(UnitType::BroodQueen),
        "Sage" => Some(UnitType::Sage),
        "SwordmasterNascentSoul" => Some(UnitType::SwordmasterNascentSoul),
        "SwordmasterSpiritSevering" => Some(UnitType::SwordmasterSpiritSevering),
        "SwordmasterTribulation" => Some(UnitType::SwordmasterTribulation),
        _ => None,
    }
}

pub fn process_building_combat(
    b: &mut Building,
    b_cfg: Option<&BuildingStatsConfig>,
    player_tech: &TechTreeState,
    enemy_tech: &TechTreeState,
    enemy_unit_targets: &[(Team, f32, f32)],
    enemy_building_targets: &[(Team, f32, f32)],
    dt: f32,
) -> Option<Projectile> {
    let b_tech = if b.team == Team::Player {
        player_tech
    } else {
        enemy_tech
    };
    process_building_combat_with_factions(
        b,
        b_cfg,
        b_tech,
        None,
        enemy_unit_targets,
        enemy_building_targets,
        dt,
    )
}

pub fn process_building_combat_with_factions(
    b: &mut Building,
    b_cfg: Option<&BuildingStatsConfig>,
    b_tech: &TechTreeState,
    factions: Option<&[u8; 8]>,
    enemy_unit_targets: &[(Team, f32, f32)],
    enemy_building_targets: &[(Team, f32, f32)],
    dt: f32,
) -> Option<Projectile> {
    let range = b_cfg.map(|c| c.turret_range).unwrap_or(0.0);
    let base_damage = b_cfg.map(|c| c.turret_damage).unwrap_or(0.0);

    if range <= 0.0 || base_damage <= 0.0 {
        return None;
    }

    if b.current_cooldown > 0.0 {
        b.current_cooldown -= dt;
        return None;
    }

    let base_cd = b_cfg.map(|c| c.turret_cooldown).unwrap_or(1.0).max(0.1);
    let base_dmg_type = b_cfg.map(|c| c.turret_damage_type).unwrap_or(b.damage_type);
    let base_speed = b_cfg
        .map(|c| c.turret_projectile_speed)
        .unwrap_or(900.0)
        .max(100.0);

    let is_hostile = |t: Team| {
        if let Some(factions) = factions {
            let my_faction = factions[b.team.index() % 8];
            factions[t.index() % 8] != my_faction
        } else {
            t != b.team
        }
    };

    // Ưu tiên ngắm lính đối phương gần nhất, nếu không có mới ngắm công trình đối phương
    let target_pos = enemy_unit_targets
        .iter()
        .find(|(t, x, y)| {
            is_hostile(*t) && ((*x - b.x).powi(2) + (*y - b.y).powi(2)).sqrt() <= range
        })
        .or_else(|| {
            enemy_building_targets.iter().find(|(t, x, y)| {
                is_hostile(*t) && ((*x - b.x).powi(2) + (*y - b.y).powi(2)).sqrt() <= range
            })
        });

    if let Some((_, ex, ey)) = target_pos {
        let has_overload = b_tech.overload_strike;
        b.current_cooldown = if has_overload { base_cd * 0.6 } else { base_cd };

        let has_dark_rockets = b_tech.dark_matter_rockets;

        let spawn_y = b.y - (b.height * 0.25).min(20.0);
        let is_laser = !has_dark_rockets && base_dmg_type == DamageType::Energy;
        let angle = (*ey - spawn_y).atan2(*ex - b.x);
        let visual = if has_dark_rockets {
            ProjectileVisual::Rocket
        } else if is_laser {
            ProjectileVisual::Laser
        } else {
            ProjectileVisual::Bullet
        };

        Some(Projectile {
            id: 0,
            team: b.team,
            x: b.x,
            y: spawn_y,
            prev_x: b.x,
            prev_y: spawn_y,
            target_x: *ex,
            target_y: *ey,
            speed: if has_dark_rockets {
                base_speed * (750.0 / 900.0)
            } else {
                base_speed
            },
            damage: if has_dark_rockets {
                base_damage * 1.4
            } else {
                base_damage
            },
            damage_type: if has_dark_rockets {
                DamageType::Explosive
            } else {
                base_dmg_type
            },
            aoe_radius: if has_dark_rockets { 40.0 } else { 0.0 },
            is_laser,
            lifetime: if has_dark_rockets {
                1.2
            } else if is_laser {
                0.3
            } else {
                1.0
            },
            is_melee: false,
            building_damage_mult: 1.0,
            visual,
            angle,
            shooter_id: None,
            is_returning: false,
        })
    } else {
        None
    }
}
