use crate::components::*;
use crate::resources::SpecializationPath;
use crate::GameEngine;

/// Ngưỡng thời gian không tấn công tối đa trước khi các đơn vị dùng tia laser tự reset.
pub const LASER_IDLE_RESET_THRESHOLD: f32 = 0.2001;

/// Đồng bộ khóa mục tiêu (Target Lock) cho các đơn vị/công trình bắn tia laser tích stack.
pub(crate) fn sync_laser_target_lock<F>(
    order: &mut UnitOrder,
    laser_target: &mut Option<(u32, bool)>,
    laser_stacks: &mut u32,
    laser_idle_timer: &mut f32,
    cooldown: &mut f32,
    last_attack_pos: &mut Option<(f32, f32)>,
    origin_x: f32,
    origin_y: f32,
    range: f32,
    get_target_info: F,
) where
    F: Fn(u32, bool) -> Option<(f32, f32, f32)>,
{
    sync_laser_target_lock_with_mode(
        order,
        laser_target,
        laser_stacks,
        laser_idle_timer,
        cooldown,
        last_attack_pos,
        origin_x,
        origin_y,
        range,
        true,
        get_target_info,
    );
}

/// Đồng bộ khóa mục tiêu (Target Lock) với tùy chọn có ghi đè `order` sang `AttackTarget` hay giữ nguyên `Idle`/`AttackMove`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_laser_target_lock_with_mode<F>(
    order: &mut UnitOrder,
    laser_target: &mut Option<(u32, bool)>,
    laser_stacks: &mut u32,
    laser_idle_timer: &mut f32,
    cooldown: &mut f32,
    last_attack_pos: &mut Option<(f32, f32)>,
    origin_x: f32,
    origin_y: f32,
    range: f32,
    allow_order_override: bool,
    get_target_info: F,
) where
    F: Fn(u32, bool) -> Option<(f32, f32, f32)>,
{
    let mut lock_valid = false;
    if let Some((lid, lis_b)) = *laser_target {
        if let Some((tx, ty, tr)) = get_target_info(lid, lis_b) {
            let dx = tx - origin_x;
            let dy = ty - origin_y;
            let dist = (dx * dx + dy * dy).sqrt();
            if (dist - tr).max(0.0) <= range {
                lock_valid = true;
            }
        }
    }

    if lock_valid {
        let (lid, lis_b) = laser_target.unwrap();
        match *order {
            UnitOrder::MoveTo { .. } => {
                // Chủ động di chuyển (rút lui): tạm ngắt tia laser hiển thị
                *last_attack_pos = None;
            }
            UnitOrder::AttackTarget {
                target_id,
                is_building,
            } if (target_id, is_building) != (lid, lis_b) => {
                // Chủ động đổi sang mục tiêu khác: làm nguội 1s mới bắn được
                *laser_target = None;
                *laser_stacks = 0;
                *laser_idle_timer = 0.0;
                *last_attack_pos = None;
                *cooldown = (*cooldown).max(1.0);
            }
            UnitOrder::Idle | UnitOrder::AttackMove { .. } if !allow_order_override => {
                // Giữ nguyên Idle / AttackMove cho công trình di động không tự đuổi mục tiêu
            }
            _ => {
                // Mục tiêu còn sống và trong tầm bắn: giữ nguyên khóa mục tiêu
                *order = UnitOrder::AttackTarget {
                    target_id: lid,
                    is_building: lis_b,
                };
            }
        }
    } else if laser_target.is_some() {
        // Mục tiêu cũ bị tiêu diệt hoặc ra khỏi tầm bắn -> hủy khóa mục tiêu, làm nguội 1s
        *laser_target = None;
        *laser_stacks = 0;
        *laser_idle_timer = 0.0;
        *last_attack_pos = None;
        *cooldown = (*cooldown).max(1.0);
    }
}

/// Bắn tia laser tích stack và tính sát thương hiện tại; tự reset nếu đã gián đoạn quá 0.2s.
pub(crate) fn fire_ramping_laser(
    laser_target: &mut Option<(u32, bool)>,
    laser_stacks: &mut u32,
    laser_idle_timer: &mut f32,
    last_attack_pos: &mut Option<(f32, f32)>,
    target: (u32, bool),
    hit_pos: (f32, f32),
    prev_cooldown: f32,
    dt: f32,
) -> f32 {
    let within_grace = if last_attack_pos.is_some() {
        true
    } else {
        let gap = *laser_idle_timer + if prev_cooldown > 1e-5 { prev_cooldown } else { dt };
        gap <= LASER_IDLE_RESET_THRESHOLD
    };
    let is_same_target = *laser_target == Some(target) && within_grace;
    if is_same_target {
        *laser_stacks += 1;
    } else {
        *laser_target = Some(target);
        *laser_stacks = 0;
    }
    *last_attack_pos = Some(hit_pos);
    *laser_idle_timer = 0.0;
    1.0 + (*laser_stacks as f32) * 2.0
}

/// Cập nhật bộ đếm thời gian không tấn công; nếu vượt quá 0.2s thì tự reset hoàn toàn trạng thái laser.
pub(crate) fn update_laser_idle_reset(
    laser_target: &mut Option<(u32, bool)>,
    laser_stacks: &mut u32,
    laser_idle_timer: &mut f32,
    last_attack_pos: &mut Option<(f32, f32)>,
    is_attacking_this_tick: bool,
    dt: f32,
) {
    if is_attacking_this_tick {
        *laser_idle_timer = 0.0;
    } else if laser_target.is_some() || *laser_stacks > 0 || last_attack_pos.is_some() {
        *laser_idle_timer += dt;
        if *laser_idle_timer > LASER_IDLE_RESET_THRESHOLD {
            *laser_target = None;
            *laser_stacks = 0;
            *last_attack_pos = None;
            *laser_idle_timer = 0.0;
        }
    } else {
        *laser_idle_timer = 0.0;
    }
}

pub fn calculate_effective_damage(raw_dmg: f32, dmg_type: DamageType, res: &Resistances) -> f32 {
    let r = match dmg_type {
        DamageType::Physical => res.physical,
        DamageType::Energy => res.energy,
        DamageType::Explosive => res.explosive,
        DamageType::Arcane => res.arcane,
    };
    let factor = (1.0 - r.clamp(-0.5, 0.85)).max(0.1);
    (raw_dmg * factor).max(1.0)
}

/// Trừ sát thương vào Khiên trước (nếu có), phần còn lại trừ vào Máu.
/// Với SuperTitan: mỗi lần nhận sát thương bị giới hạn tối đa theo `max_pct` (mặc định 5% MaxHP).
pub fn apply_damage_to_unit_with_cap(
    unit: &mut Unit,
    taken: f32,
    super_titan_max_pct: f32,
) -> f32 {
    let actual_taken = if unit.unit_type == UnitType::SuperTitan && unit.max_hp > 0.0 {
        taken.min(unit.max_hp * super_titan_max_pct.max(0.01))
    } else {
        taken
    };
    let mut remaining = actual_taken;
    if unit.shield > 0.0 {
        if unit.shield >= remaining {
            unit.shield -= remaining;
            remaining = 0.0;
        } else {
            remaining -= unit.shield;
            unit.shield = 0.0;
        }
    }
    if remaining > 0.0 {
        unit.hp -= remaining;
    }
    unit.hit_flash_timer = 0.08;
    actual_taken
}

/// Trừ sát thương vào Khiên trước (nếu có), phần còn lại trừ vào Máu (dùng ngưỡng mặc định 5% cho SuperTitan).
pub fn apply_damage_to_unit(unit: &mut Unit, taken: f32) -> f32 {
    apply_damage_to_unit_with_cap(unit, taken, 0.05)
}

/// Trừ sát thương vào Khiên công trình trước (nếu có, ví dụ LaserArtillery), phần còn lại trừ vào Máu.
pub fn apply_damage_to_building(b: &mut Building, taken: f32) -> f32 {
    let mut remaining = taken;
    if b.shield > 0.0 {
        if b.shield >= remaining {
            b.shield -= remaining;
            remaining = 0.0;
        } else {
            remaining -= b.shield;
            b.shield = 0.0;
        }
    }
    if remaining > 0.0 {
        b.hp -= remaining;
    }
    b.under_attack_timer = crate::config::BUILDING_UNDER_ATTACK_DURATION;
    b.hit_flash_timer = 0.08;
    taken
}

/// Thưởng tiến hóa hoặc tăng tu vi cho Pháp Sư / Kiếm Tiên khi hạ gục mục tiêu.
fn evolve_mage_unit(
    engine: &mut GameEngine,
    u_idx: usize,
    target_type: UnitType,
    has_barrier: bool,
    has_speed_boost: bool,
    label: &str,
    color_hex: &str,
) {
    let (new_hp, new_speed, new_range, new_cd, new_aoe, new_res, new_dps) = {
        if let Some(cfg) = engine.config.get_unit(target_type) {
            (
                cfg.hp,
                cfg.speed,
                cfg.attack_range,
                cfg.attack_cooldown,
                cfg.aoe_radius,
                cfg.resistances,
                cfg.percent_max_hp_dps,
            )
        } else if target_type == UnitType::Sage {
            (
                340.0,
                56.0,
                240.0,
                2.8,
                140.0,
                Resistances {
                    physical: 0.25,
                    energy: 0.45,
                    explosive: 0.30,
                    arcane: 0.75,
                },
                0.12,
            )
        } else {
            (
                240.0,
                52.5,
                210.0,
                3.0,
                125.0,
                Resistances {
                    physical: 0.20,
                    energy: 0.35,
                    explosive: 0.25,
                    arcane: 0.65,
                },
                0.10,
            )
        }
    };
    let u = &mut engine.units[u_idx];
    u.unit_type = target_type;
    u.max_hp = new_hp.max(u.max_hp);
    u.hp = u.max_hp;
    let boosted_speed = if has_speed_boost {
        new_speed * 1.25
    } else {
        new_speed
    };
    u.speed = boosted_speed.max(u.speed);
    u.attack_range = new_range.max(u.attack_range);
    u.attack_cooldown = new_cd;
    u.aoe_radius = new_aoe;
    u.resistances.physical = u.resistances.physical.max(new_res.physical);
    u.resistances.energy = u.resistances.energy.max(new_res.energy);
    u.resistances.explosive = u.resistances.explosive.max(new_res.explosive);
    u.resistances.arcane = u.resistances.arcane.max(new_res.arcane);
    u.percent_max_hp_dps = new_dps.max(u.percent_max_hp_dps);
    if has_barrier {
        u.max_shield = u.max_shield.max(120.0);
        u.shield = u.max_shield;
    }
    u.cast_timer = 0.0;
    u.cast_target = None;
    let ux = u.x;
    let uy = u.y;
    if !engine.is_headless {
        engine.spawn_particles(ux, uy, 18, color_hex, 125.0, 2.8, 0.5);
        let ft_id = engine.alloc_id();
        engine.floating_texts.push(FloatingText {
            id: ft_id,
            text: label.to_string(),
            x: ux,
            y: uy - 24.0,
            color: color_hex.to_string(),
            lifetime: 1.6,
            max_lifetime: 1.6,
        });
        engine
            .outgoing_events
            .push(crate::bridge::EngineToReactEvent::PlaySound {
                sound: "ascension".to_string(),
            });
    }
}

pub fn handle_magic_kill_triggers(engine: &mut GameEngine, killer_id: u32) {
    let spec_cfg = engine.config.specialization.clone();
    let idx = engine
        .units
        .iter()
        .position(|u| u.id == killer_id && u.hp > 0.0);
    let Some(u_idx) = idx else {
        return;
    };

    let team = engine.units[u_idx].team;
    let (
        chosen_spec,
        has_awakening,
        has_barrier,
        has_speed_boost,
        has_enlightenment,
        has_immortal_body,
    ) = {
        let t = engine.team_tech(team);
        (
            t.chosen_specialization,
            t.forbidden_awakening,
            t.mage_arcane_barrier,
            t.exo_boosters || t.hive_proliferation,
            t.swordmaster_enlightenment,
            t.swordmaster_immortal_body,
        )
    };
    if chosen_spec != Some(SpecializationPath::Magic) {
        return;
    }

    let u_type = engine.units[u_idx].unit_type;
    if u_type == UnitType::VoidWarlock {
        let evolve_chance = if has_awakening {
            (spec_cfg.forbidden_warlock_evolve_chance + 0.30).min(0.95)
        } else {
            spec_cfg.forbidden_warlock_evolve_chance
        };
        if fastrand::f32() < evolve_chance {
            evolve_mage_unit(
                engine,
                u_idx,
                UnitType::ForbiddenWarlock,
                has_barrier,
                has_speed_boost,
                "TIẾN HÓA: CẤM CHÚ PHÁP SƯ!",
                "#e879f9",
            );
        }
    } else if u_type == UnitType::ForbiddenWarlock {
        let sage_chance = if has_awakening {
            (spec_cfg.sage_evolve_chance + 0.30).min(0.95)
        } else {
            spec_cfg.sage_evolve_chance
        };
        if fastrand::f32() < sage_chance {
            evolve_mage_unit(
                engine,
                u_idx,
                UnitType::Sage,
                has_barrier,
                has_speed_boost,
                "THĂNG CẤP: HIỀN GIẢ!",
                "#38bdf8",
            );
        }
    } else if let Some(next_swordmaster) = u_type.next_swordmaster_realm() {
        let breakthrough_chance = if has_enlightenment {
            (spec_cfg.swordmaster_breakthrough_chance + 0.25).min(0.95)
        } else {
            spec_cfg.swordmaster_breakthrough_chance
        };
        if fastrand::f32() < breakthrough_chance {
            let next_realm = next_swordmaster.swordmaster_realm().unwrap_or(1) as u8;
            let (cfg_hp, cfg_spd, cfg_rng, cfg_atk, cfg_cd, cfg_aoe, cfg_res) =
                if let Some(cfg) = engine.config.get_unit(next_swordmaster) {
                    (
                        cfg.hp,
                        cfg.speed,
                        cfg.attack_range,
                        cfg.attack_damage,
                        cfg.attack_cooldown,
                        cfg.aoe_radius,
                        cfg.resistances,
                    )
                } else {
                    (210.0, 67.5, 150.0, 44.0, 0.1, 12.0, Resistances::default())
                };
            let u = &mut engine.units[u_idx];
            u.unit_type = next_swordmaster;
            u.cultivation_realm = next_realm;
            let base_new_hp = cfg_hp.max(u.max_hp);
            let realm_heal_bonus = 0.05 * (next_realm as f32);
            if has_immortal_body {
                u.max_hp = base_new_hp * 1.25;
                u.hp = (u.hp + u.max_hp * (0.45 + realm_heal_bonus)).min(u.max_hp);
            } else {
                u.max_hp = base_new_hp;
                u.hp = (u.hp + u.max_hp * (0.25 + realm_heal_bonus)).min(u.max_hp);
            }
            let boosted_spd = if has_speed_boost {
                cfg_spd * 1.25
            } else {
                cfg_spd
            };
            u.speed = boosted_spd.max(u.speed);
            u.attack_range = cfg_rng.max(u.attack_range);
            u.attack_damage = cfg_atk;
            u.attack_cooldown = cfg_cd;
            u.aoe_radius = cfg_aoe;
            u.resistances.physical = u.resistances.physical.max(cfg_res.physical);
            u.resistances.energy = u.resistances.energy.max(cfg_res.energy);
            u.resistances.explosive = u.resistances.explosive.max(cfg_res.explosive);
            u.resistances.arcane = u.resistances.arcane.max(cfg_res.arcane);

            let ux = u.x;
            let uy = u.y;
            let realm_label = match next_realm {
                1 => "ĐỘT PHÁ: NGUYÊN ANH!",
                2 => "ĐỘT PHÁ: HÓA THẦN!",
                _ => "ĐỘT PHÁ: ĐỘ KIẾP!",
            };
            if !engine.is_headless {
                engine.spawn_particles(ux, uy, 14, "#facc15", 110.0, 2.5, 0.45);
                let ft_id = engine.alloc_id();
                engine.floating_texts.push(FloatingText {
                    id: ft_id,
                    text: realm_label.to_string(),
                    x: ux,
                    y: uy - 24.0,
                    color: "#facc15".to_string(),
                    lifetime: 1.6,
                    max_lifetime: 1.6,
                });
                engine
                    .outgoing_events
                    .push(crate::bridge::EngineToReactEvent::PlaySound {
                        sound: "ascension".to_string(),
                    });
            }
        }
    }
}

/// Gây sát thương AoE tức thì qua SpatialGrid (dùng chung cho nổ Cấm Chú 50% MaxHP và Chấn Động Siêu Titan).
#[allow(clippy::too_many_arguments)]
pub fn apply_instant_aoe_damage(
    engine: &mut GameEngine,
    team: Team,
    x: f32,
    y: f32,
    radius: f32,
    flat_damage: f32,
    pct_max_hp: f32,
    dmg_type: DamageType,
    killer_id: Option<u32>,
) {
    let factions = engine.team_factions();
    engine
        .spatial_grid
        .ensure_synced(&engine.units, &engine.buildings, &factions);

    let team_idx = team.index() % 8;
    let my_faction = factions[team_idx];
    let has_corrosive = engine.team_tech(team).corrosive_curse;
    let super_titan_cap = engine.config.specialization.super_titan_max_damage_pct;

    let mut affected_units = std::mem::take(&mut engine.scratchpad.affected_units);
    let mut affected_buildings = std::mem::take(&mut engine.scratchpad.affected_buildings);
    let mut new_texts = std::mem::take(&mut engine.scratchpad.new_floating_texts);
    let mut kill_events = std::mem::take(&mut engine.scratchpad.unit_kill_events);
    affected_units.clear();
    affected_buildings.clear();
    new_texts.clear();
    kill_events.clear();

    let building_corner_pad = (engine.spatial_grid.max_entity_radius() * 0.45).max(25.0);
    engine.spatial_grid.for_each_hostile_in_radius(
        glam::Vec2::new(x, y),
        radius + building_corner_pad,
        my_faction,
        |entity, dist| {
            if entity.is_building {
                affected_buildings.push((entity.index, dist));
            } else if dist <= radius + entity.radius {
                affected_units.push((entity.index, dist));
            }
        },
    );

    for &(u_idx, _d) in &affected_units {
        if u_idx < engine.units.len() {
            let u = &mut engine.units[u_idx];
            let was_alive = u.hp > 0.0;
            let raw = flat_damage + pct_max_hp * u.max_hp;
            let taken = calculate_effective_damage(raw, dmg_type, &u.resistances);
            let actual_taken = apply_damage_to_unit_with_cap(u, taken, super_titan_cap);
            if was_alive && u.hp <= 0.0 {
                if let Some(kid) = killer_id {
                    kill_events.push((kid, team));
                }
            }
            if has_corrosive {
                u.resistances.physical = (u.resistances.physical - 0.04).max(0.0);
                u.resistances.energy = (u.resistances.energy - 0.04).max(0.0);
                u.resistances.explosive = (u.resistances.explosive - 0.04).max(0.0);
                u.resistances.arcane = (u.resistances.arcane - 0.04).max(0.0);
            }
            if !engine.is_headless {
                new_texts.push(FloatingText {
                    id: 0,
                    text: format!("-{:.0}", actual_taken),
                    x: u.x,
                    y: u.y - 14.0,
                    color: dmg_type.color_code().to_string(),
                    lifetime: 0.75,
                    max_lifetime: 0.75,
                });
            }
        }
    }

    for &(b_idx, _d) in &affected_buildings {
        if b_idx < engine.buildings.len() {
            let b = &mut engine.buildings[b_idx];
            let hw = b.width * 0.5;
            let hh = b.height * 0.5;
            let closest_x = x.clamp(b.x - hw, b.x + hw);
            let closest_y = y.clamp(b.y - hh, b.y + hh);
            let dx = x - closest_x;
            let dy = y - closest_y;
            if dx * dx + dy * dy > radius * radius {
                continue;
            }
            let was_alive = b.hp > 0.0;
            let b_rad = b.width.max(b.height) * 0.5;
            let raw = flat_damage + pct_max_hp * b.max_hp;
            let taken = calculate_effective_damage(raw, dmg_type, &b.resistances);
            apply_damage_to_building(b, taken);
            if was_alive && b.hp <= 0.0 {
                if let Some(kid) = killer_id {
                    kill_events.push((kid, team));
                }
            }
            if !engine.is_headless {
                new_texts.push(FloatingText {
                    id: 0,
                    text: format!("-{:.0}", taken),
                    x: b.x,
                    y: b.y - b_rad,
                    color: dmg_type.color_code().to_string(),
                    lifetime: 0.8,
                    max_lifetime: 0.8,
                });
            }
        }
    }

    for mut ft in new_texts.drain(..) {
        ft.id = engine.alloc_id();
        engine.floating_texts.push(ft);
    }

    affected_units.clear();
    affected_buildings.clear();
    engine.scratchpad.affected_units = affected_units;
    engine.scratchpad.affected_buildings = affected_buildings;
    engine.scratchpad.new_floating_texts = new_texts;

    crate::simulation::cleanup_dead_units(engine);
    crate::simulation::cleanup_dead_buildings(engine);

    for (kid, _t) in kill_events.drain(..) {
        handle_magic_kill_triggers(engine, kid);
    }
    engine.scratchpad.unit_kill_events = kill_events;
}

pub fn update_magic_circles(engine: &mut GameEngine, dt: f32) {
    if engine.magic_circles.is_empty() {
        return;
    }
    let factions = engine.team_factions();
    engine
        .spatial_grid
        .ensure_synced(&engine.units, &engine.buildings, &factions);

    let has_corrosive: [bool; 8] =
        std::array::from_fn(|i| engine.team_tech(Team::from_index(i)).corrosive_curse);
    let mut new_texts = std::mem::take(&mut engine.scratchpad.new_floating_texts);
    new_texts.clear();
    let mut affected_units = std::mem::take(&mut engine.scratchpad.affected_units);
    let mut affected_buildings = std::mem::take(&mut engine.scratchpad.affected_buildings);
    let mut kill_events = std::mem::take(&mut engine.scratchpad.unit_kill_events);
    kill_events.clear();
    let super_titan_cap = engine.config.specialization.super_titan_max_damage_pct;
    let default_dps = engine
        .config
        .get_unit(UnitType::VoidWarlock)
        .map(|u| u.percent_max_hp_dps)
        .filter(|&p| p > 0.0)
        .unwrap_or(crate::config::VOID_WARLOCK_DEFAULT_MAX_HP_DPS);

    for circle in engine.magic_circles.iter_mut() {
        circle.lifetime -= dt;
        circle.tick_timer += dt;

        let should_tick_text = circle.tick_timer >= 0.5;
        if should_tick_text {
            circle.tick_timer = 0.0;
        }

        let c_team_idx = circle.team.index() % 8;
        let c_faction = factions[c_team_idx];
        let circle_dps = if circle.damage_pct_per_sec > 0.0 {
            circle.damage_pct_per_sec
        } else {
            default_dps
        };
        let dmg_type = circle.damage_type;

        // 1. Sát thương lên lính & công trình địch qua SpatialGrid trong bán kính circle.radius
        // Mở rộng truy vấn thô thêm góc chéo công trình để bắt chính xác va chạm hình tròn - hình chữ nhật (AABB)
        affected_units.clear();
        affected_buildings.clear();
        let building_corner_pad = (engine.spatial_grid.max_entity_radius() * 0.45).max(25.0);

        engine.spatial_grid.for_each_hostile_in_radius(
            glam::Vec2::new(circle.x, circle.y),
            circle.radius + building_corner_pad,
            c_faction,
            |entity, dist| {
                if entity.is_building {
                    affected_buildings.push((entity.index, dist));
                } else if dist <= circle.radius + entity.radius {
                    affected_units.push((entity.index, dist));
                }
            },
        );

        for &(u_idx, _dist) in &affected_units {
            if u_idx < engine.units.len() {
                let u = &mut engine.units[u_idx];
                let was_alive = u.hp > 0.0;
                // Sát thương theo % máu tối đa mỗi giây từ config (mặc định 10% max HP/s)
                let raw_dmg = circle_dps * u.max_hp * dt;
                // Sát thương tính qua hệ số Kháng sát thương như các đòn đánh thường
                let taken = calculate_effective_damage(raw_dmg, dmg_type, &u.resistances);
                let actual_taken = apply_damage_to_unit_with_cap(u, taken, super_titan_cap);
                if was_alive && u.hp <= 0.0 {
                    if let Some(cid) = circle.caster_id {
                        kill_events.push((cid, circle.team));
                    }
                }

                // Hiệu ứng đòn đánh: Lời nguyền ăn mòn (Corrosive Curse) bào mòn kháng kẻ địch khi dính sát thương
                if has_corrosive[c_team_idx] && should_tick_text {
                    u.resistances.physical = (u.resistances.physical - 0.04).max(0.0);
                    u.resistances.energy = (u.resistances.energy - 0.04).max(0.0);
                    u.resistances.explosive = (u.resistances.explosive - 0.04).max(0.0);
                    u.resistances.arcane = (u.resistances.arcane - 0.04).max(0.0);
                }

                if should_tick_text && !engine.is_headless {
                    let tick_raw = circle_dps * u.max_hp * 0.5;
                    let tick_taken = calculate_effective_damage(tick_raw, dmg_type, &u.resistances);
                    let display_taken = if actual_taken < taken && taken > 0.0 {
                        tick_taken.min(u.max_hp * super_titan_cap)
                    } else {
                        tick_taken
                    };
                    new_texts.push(FloatingText {
                        id: 0,
                        text: format!("-{:.0}", display_taken),
                        x: u.x,
                        y: u.y - 12.0,
                        color: dmg_type.color_code().to_string(),
                        lifetime: 0.6,
                        max_lifetime: 0.6,
                    });
                }
            }
        }

        for &(b_idx, _dist) in &affected_buildings {
            if b_idx < engine.buildings.len() {
                let b = &mut engine.buildings[b_idx];
                let hw = b.width * 0.5;
                let hh = b.height * 0.5;
                let closest_x = circle.x.clamp(b.x - hw, b.x + hw);
                let closest_y = circle.y.clamp(b.y - hh, b.y + hh);
                let dx = circle.x - closest_x;
                let dy = circle.y - closest_y;
                if dx * dx + dy * dy > circle.radius * circle.radius {
                    continue;
                }
                let was_alive = b.hp > 0.0;
                let b_rad = b.width.max(b.height) * 0.5;
                let raw_dmg = circle_dps * b.max_hp * dt;
                let taken = calculate_effective_damage(raw_dmg, dmg_type, &b.resistances);
                apply_damage_to_building(b, taken);
                if was_alive && b.hp <= 0.0 {
                    if let Some(cid) = circle.caster_id {
                        kill_events.push((cid, circle.team));
                    }
                }

                if should_tick_text && !engine.is_headless {
                    let tick_raw = circle_dps * b.max_hp * 0.5;
                    let tick_taken = calculate_effective_damage(tick_raw, dmg_type, &b.resistances);
                    new_texts.push(FloatingText {
                        id: 0,
                        text: format!("-{:.0}", tick_taken),
                        x: b.x,
                        y: b.y - b_rad,
                        color: dmg_type.color_code().to_string(),
                        lifetime: 0.7,
                        max_lifetime: 0.7,
                    });
                }
            }
        }
    }

    for mut ft in new_texts.drain(..) {
        ft.id = engine.alloc_id();
        engine.floating_texts.push(ft);
    }

    affected_units.clear();
    affected_buildings.clear();
    engine.scratchpad.new_floating_texts = new_texts;
    engine.scratchpad.affected_units = affected_units;
    engine.scratchpad.affected_buildings = affected_buildings;

    engine.magic_circles.retain(|c| c.lifetime > 0.0);
    crate::simulation::cleanup_dead_units(engine);
    crate::simulation::cleanup_dead_buildings(engine);

    for (killer_id, _team) in kill_events.drain(..) {
        handle_magic_kill_triggers(engine, killer_id);
    }
    engine.scratchpad.unit_kill_events = kill_events;
}

pub fn update_projectiles(engine: &mut GameEngine, dt: f32) {
    if engine.projectiles.is_empty() {
        return;
    }
    let factions = engine.team_factions();
    engine
        .spatial_grid
        .ensure_synced(&engine.units, &engine.buildings, &factions);

    let has_corrosive: [bool; 8] =
        std::array::from_fn(|i| engine.team_tech(Team::from_index(i)).corrosive_curse);
    let mut new_texts = std::mem::take(&mut engine.scratchpad.new_floating_texts);
    new_texts.clear();
    let mut explosions = std::mem::take(&mut engine.scratchpad.explosions);
    explosions.clear();
    let mut hit_units = std::mem::take(&mut engine.scratchpad.affected_units);
    let mut hit_buildings = std::mem::take(&mut engine.scratchpad.affected_buildings);
    let mut kill_events = std::mem::take(&mut engine.scratchpad.unit_kill_events);
    kill_events.clear();
    let super_titan_cap = engine.config.specialization.super_titan_max_damage_pct;
    let sword_max_swords = engine
        .config
        .specialization
        .swordmaster_max_swords_per_realm;
    let sword_return_chances = engine
        .config
        .specialization
        .swordmaster_sword_return_chance;

    for p in engine.projectiles.iter_mut() {
        p.lifetime -= dt;
        p.prev_x = p.x;
        p.prev_y = p.y;

        if p.is_returning {
            if let Some(shooter) = p
                .shooter_id
                .and_then(|sid| engine.units.iter_mut().find(|u| u.id == sid && u.hp > 0.0))
            {
                p.target_x = shooter.x;
                p.target_y = shooter.y - 12.0;
                let dx = p.target_x - p.x;
                let dy = p.target_y - p.y;
                let dist = (dx * dx + dy * dy).sqrt();
                let step = (p.speed * dt).min(dist);
                if dist > 0.001 {
                    p.x += (dx / dist) * step;
                    p.y += (dy / dist) * step;
                    p.angle = dy.atan2(dx);
                }
                if (dist - step) <= 18.0 || p.lifetime <= 0.0 {
                    if let Some(realm) = shooter.unit_type.swordmaster_realm() {
                        let max_sw = sword_max_swords[realm];
                        if shooter.flying_swords < max_sw {
                            shooter.flying_swords += 1;
                        }
                    }
                    p.lifetime = -1.0;
                }
            } else {
                p.lifetime = -1.0;
            }
            continue;
        }

        let dx = p.target_x - p.x;
        let dy = p.target_y - p.y;
        let dist = (dx * dx + dy * dy).sqrt();
        let is_laser = p.is_laser || p.visual == ProjectileVisual::Laser;

        if !is_laser && dist > 10.0 {
            let step = (p.speed * dt).min(dist);
            p.x += (dx / dist) * step;
            p.y += (dy / dist) * step;
        }

        if p.lifetime <= 0.0 || (!is_laser && dist <= 18.0) {
            let is_aoe = p.aoe_radius > 0.0;
            let aoe_range = if is_aoe { p.aoe_radius.max(30.0) } else { 24.0 };
            let p_team_idx = p.team.index() % 8;
            let p_faction = factions[p_team_idx];

            // Sát thương lính & công trình địch bằng SpatialGrid (O(1) vùng nổ thay vì O(U+B))
            hit_units.clear();
            hit_buildings.clear();

            engine.spatial_grid.for_each_hostile_in_radius(
                glam::Vec2::new(p.target_x, p.target_y),
                aoe_range,
                p_faction,
                |entity, dist| {
                    if entity.is_building {
                        hit_buildings.push((entity.index, dist));
                    } else {
                        hit_units.push((entity.index, dist));
                    }
                },
            );

            // Sát thương lính địch (hấp thụ vào Khiên trước nếu có, giới hạn 5% MaxHP cho SuperTitan)
            for &(u_idx, d) in &hit_units {
                if u_idx < engine.units.len() {
                    let u = &mut engine.units[u_idx];
                    let was_alive = u.hp > 0.0;
                    let falloff = if is_aoe {
                        (1.0 - (d / aoe_range) * 0.35).max(0.65)
                    } else {
                        1.0
                    };
                    let taken = calculate_effective_damage(
                        p.damage * falloff,
                        p.damage_type,
                        &u.resistances,
                    );
                    let actual_taken = apply_damage_to_unit_with_cap(u, taken, super_titan_cap);
                    if was_alive && u.hp <= 0.0 {
                        if let Some(sid) = p.shooter_id {
                            kill_events.push((sid, p.team));
                        }
                    }

                    if has_corrosive[p_team_idx] {
                        u.resistances.physical = (u.resistances.physical - 0.04).max(0.0);
                        u.resistances.energy = (u.resistances.energy - 0.04).max(0.0);
                        u.resistances.explosive = (u.resistances.explosive - 0.04).max(0.0);
                        u.resistances.arcane = (u.resistances.arcane - 0.04).max(0.0);
                    }

                    if !engine.is_headless {
                        new_texts.push(FloatingText {
                            id: 0,
                            text: format!("-{:.0}", actual_taken),
                            x: u.x,
                            y: u.y - 12.0,
                            color: p.damage_type.color_code().to_string(),
                            lifetime: 0.7,
                            max_lifetime: 0.7,
                        });
                    }

                    if !is_aoe {
                        break;
                    }
                }
            }

            // Sát thương công trình địch (áp dụng building_damage_mult, ví dụ AcidBaneling x2, hấp thụ khiên nếu có)
            for &(b_idx, _d) in &hit_buildings {
                if b_idx < engine.buildings.len() {
                    let b = &mut engine.buildings[b_idx];
                    let was_alive = b.hp > 0.0;
                    let b_rad = b.width.max(b.height) * 0.5;
                    let raw_dmg = p.damage * p.building_damage_mult;
                    let taken = calculate_effective_damage(raw_dmg, p.damage_type, &b.resistances);
                    apply_damage_to_building(b, taken);
                    if was_alive && b.hp <= 0.0 {
                        if let Some(sid) = p.shooter_id {
                            kill_events.push((sid, p.team));
                        }
                    }

                    if !engine.is_headless {
                        new_texts.push(FloatingText {
                            id: 0,
                            text: format!("-{:.0}", taken),
                            x: b.x,
                            y: b.y - b_rad,
                            color: p.damage_type.color_code().to_string(),
                            lifetime: 0.8,
                            max_lifetime: 0.8,
                        });
                    }

                    if !is_aoe {
                        break;
                    }
                }
            }

            if !engine.is_headless && !p.is_melee {
                explosions.push((p.target_x, p.target_y, p.visual, is_aoe));
            }

            let mut returned_to_shooter = false;
            if !is_laser && dist <= 18.0 && p.visual == ProjectileVisual::FlyingSword {
                if let Some(shooter) = p
                    .shooter_id
                    .and_then(|sid| engine.units.iter().find(|u| u.id == sid && u.hp > 0.0))
                {
                    if let Some(realm) = shooter.unit_type.swordmaster_realm() {
                        let return_chance = sword_return_chances[realm];
                        if return_chance > 0.0 && fastrand::f32() < return_chance {
                            p.is_returning = true;
                            p.target_x = shooter.x;
                            p.target_y = shooter.y - 12.0;
                            p.angle = (p.target_y - p.y).atan2(p.target_x - p.x);
                            p.lifetime = 1.5;
                            returned_to_shooter = true;
                        }
                    }
                }
            }
            if !returned_to_shooter {
                p.lifetime = -1.0;
            }
        }
    }

    // Sinh hiệu ứng hạt khi đạn nổ trúng đích
    for (ex, ey, visual, is_aoe) in explosions.drain(..) {
        match visual {
            ProjectileVisual::Rocket => {
                engine.spawn_particles(ex, ey, 14, "#f97316", 150.0, 3.2, 0.4);
                engine.spawn_particles(ex, ey, 6, "#ef4444", 110.0, 2.5, 0.3);
            }
            ProjectileVisual::FlyingSword => {
                engine.spawn_particles(ex, ey, 6, "#38bdf8", 100.0, 2.0, 0.3);
            }
            _ => {
                if is_aoe {
                    engine.spawn_particles(ex, ey, 10, "#fbbf24", 130.0, 2.8, 0.35);
                } else {
                    engine.spawn_particles(ex, ey, 4, "#facc15", 85.0, 1.8, 0.25);
                }
            }
        }
    }

    for mut ft in new_texts.drain(..) {
        ft.id = engine.alloc_id();
        engine.floating_texts.push(ft);
    }

    hit_units.clear();
    hit_buildings.clear();
    engine.scratchpad.new_floating_texts = new_texts;
    engine.scratchpad.explosions = explosions;
    engine.scratchpad.affected_units = hit_units;
    engine.scratchpad.affected_buildings = hit_buildings;

    engine.projectiles.retain(|p| p.lifetime > 0.0);
    crate::simulation::cleanup_dead_units(engine);
    crate::simulation::cleanup_dead_buildings(engine);

    for (killer_id, _team) in kill_events.drain(..) {
        handle_magic_kill_triggers(engine, killer_id);
    }
    engine.scratchpad.unit_kill_events = kill_events;
}

pub fn update_floating_texts(engine: &mut GameEngine, dt: f32) {
    for ft in engine.floating_texts.iter_mut() {
        ft.lifetime -= dt;
        ft.y -= 25.0 * dt;
    }
    engine.floating_texts.retain(|ft| ft.lifetime > 0.0);
}
