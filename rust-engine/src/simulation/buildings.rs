use crate::components::*;
use crate::config::BuildingStatsConfig;
use crate::resources::TechTreeState;
use crate::GameEngine;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildPlacementError {
    OutOfBounds,
    OverlapsBuilding,
    OverlapsObstacle,
    OverlapsMineral,
    OutsideAlliedTerritory,
    InsideHostileTerritory,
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
        }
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

    let num_buildings = engine.buildings.len();
    for b_idx in 0..num_buildings {
        let (b_team, b_type, b_x, b_y) = {
            let b = &engine.buildings[b_idx];
            (b.team, b.building_type, b.x, b.y)
        };
        let b_team_tech = &team_techs[b_team.index() % 8];
        let my_faction = factions[b_team.index() % 8];

        let b_cfg = engine.config.get_building(b_type);
        let range = b_cfg.map(|c| c.turret_range).unwrap_or(0.0);
        let base_damage = b_cfg.map(|c| c.turret_damage).unwrap_or(0.0);

        let target_pos = if range > 0.0
            && base_damage > 0.0
            && engine.buildings[b_idx].current_cooldown <= 0.0
        {
            if let Some((target_id, is_target_building, _dist)) = engine
                .spatial_grid
                .find_nearest_hostile(glam::Vec2::new(b_x, b_y), range, my_faction)
            {
                if is_target_building {
                    if let Some(&tb_idx) = engine.spatial_grid.building_id_to_index.get(&target_id)
                    {
                        if tb_idx < engine.buildings.len() {
                            let tb = &engine.buildings[tb_idx];
                            if tb.id == target_id {
                                Some((tb.x, tb.y))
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
                    if let Some(&t_idx) = engine.spatial_grid.unit_id_to_index.get(&target_id) {
                        if t_idx < engine.units.len() {
                            let tu = &engine.units[t_idx];
                            if tu.id == target_id {
                                Some((tu.x, tu.y))
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                }
            } else {
                None
            }
        } else {
            None
        };

        let b = &mut engine.buildings[b_idx];
        if b.under_attack_timer > 0.0 {
            b.under_attack_timer = (b.under_attack_timer - dt).max(0.0);
        }

        if b.build_progress < 1.0 {
            let is_worker_near = engineer_pos.iter().any(|(t, x, y)| {
                *t == b.team && ((*x - b.x).powi(2) + (*y - b.y).powi(2)) <= worker_build_range_sq
            });
            let next_progress = calculate_building_construction_step(
                b.build_progress,
                b.under_attack_timer,
                is_worker_near,
                dt,
            );
            let added_hp = b.max_hp * (next_progress - b.build_progress).max(0.0);
            b.build_progress = next_progress;
            b.hp = (b.hp + added_hp).min(b.max_hp * b.build_progress);
        } else {
            // Huấn luyện lính
            if !b.training_queue.is_empty() {
                b.training_timer += dt;
                let mut required_time = engine.config.get_unit_training_time(b.training_queue[0]);
                if b_team_tech.hive_proliferation {
                    required_time *= 0.65;
                }
                if b.training_timer >= required_time {
                    let u_type = b.training_queue.remove(0);
                    b.training_timer = 0.0;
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

            // Công trình phòng thủ / tấn công tự động: Sử dụng SpatialGrid để tìm mục tiêu O(1)
            let b_cfg = engine.config.get_building(b_type);
            let range = b_cfg.map(|c| c.turret_range).unwrap_or(0.0);
            let base_damage = b_cfg.map(|c| c.turret_damage).unwrap_or(0.0);

            if range > 0.0 && base_damage > 0.0 {
                if b.current_cooldown > 0.0 {
                    b.current_cooldown -= dt;
                } else if let Some((ex, ey)) = target_pos {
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
                    });
                }
            }
        }
    }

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
        let team_tech = engine.team_tech(team);
        if u_type == UnitType::ShockTrooper && team_tech.energy_shielding {
            unit.hp += 30.0;
            unit.max_hp += 30.0;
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
            && (u_type == UnitType::ShockTrooper
                || u_type == UnitType::Vanguard
                || u_type == UnitType::BehemothTitan
                || u_type == UnitType::AcidBaneling)
        {
            unit.resistances.physical = (unit.resistances.physical + 0.25).min(0.80);
            unit.resistances.explosive = (unit.resistances.explosive + 0.25).min(0.80);
        }

        engine.units.push(unit);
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
    if let Some(bid) = engine.selected_building_id {
        if !engine.buildings.iter().any(|b| b.id == bid) {
            engine.selected_building_id = None;
            engine.selection_dirty = true;
            engine.command_card_dirty = true;
        }
    }
    engine.spatial_grid.invalidate();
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
        })
    } else {
        None
    }
}
