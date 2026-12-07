use super::*;
use crate::components::*;
use crate::config::GameConfig;
use crate::resources::{PlayerEconomy, TechTreeState};

#[test]
fn test_energy_conversion_normal() {
    // Có 1 nhà chuyển đổi, năng lượng 1200 (> 1000), dt = 1.0
    let (used_en, gained_minerals) = calculate_energy_conversion(1200.0, 1, 1.0);
    assert_eq!(used_en, 30.0);
    let expected_minerals = 30.0 * (CONVERT_MINERALS_PER_SEC / CONVERT_ENERGY_PER_SEC);
    assert_eq!(gained_minerals, expected_minerals);
}

#[test]
fn test_energy_conversion_at_threshold_stops() {
    // Năng lượng đúng 1000 -> Không chuyển đổi
    let (used_en, gained_minerals) = calculate_energy_conversion(1000.0, 1, 1.0);
    assert_eq!(used_en, 0.0);
    assert_eq!(gained_minerals, 0.0);

    // Năng lượng thấp hơn 1000 -> Hoàn toàn dừng chuyển đổi
    let (used_en2, gained_minerals2) = calculate_energy_conversion(999.0, 1, 1.0);
    assert_eq!(used_en2, 0.0);
    assert_eq!(gained_minerals2, 0.0);
}

#[test]
fn test_energy_conversion_partial_surplus_does_not_drop_below_1000() {
    // Năng lượng là 1010, thặng dư chỉ là 10.
    // Nhu cầu chuyển đổi là 30, nhưng chỉ được phép tiêu thụ tối đa 10 để bảo toàn ngưỡng 1000.
    let (used_en, gained_minerals) = calculate_energy_conversion(1010.0, 1, 1.0);
    assert_eq!(used_en, 10.0);
    let expected = 10.0 * (CONVERT_MINERALS_PER_SEC / CONVERT_ENERGY_PER_SEC);
    assert!((gained_minerals - expected).abs() < 1e-5);
}

#[test]
fn test_energy_conversion_multiple_converters() {
    // 2 nhà chuyển đổi, năng lượng 1200, dt = 1.0 -> Tiêu thụ 60 năng lượng
    let (used_en, gained_minerals) = calculate_energy_conversion(1200.0, 2, 1.0);
    assert_eq!(used_en, 60.0);
    let expected = 60.0 * (CONVERT_MINERALS_PER_SEC / CONVERT_ENERGY_PER_SEC);
    assert_eq!(gained_minerals, expected);
}

#[test]
fn test_energy_conversion_no_converters() {
    // Không có nhà nào -> 0
    let (used_en, gained_minerals) = calculate_energy_conversion(5000.0, 0, 1.0);
    assert_eq!(used_en, 0.0);
    assert_eq!(gained_minerals, 0.0);
}

#[test]
fn test_building_combat_command_center_fires_at_enemy_unit() {
    let cfg = crate::config::GameConfig::default();
    let cc_cfg = cfg.get_building(BuildingType::CommandCenter).unwrap();
    let mut cc = cfg.create_building(
        1,
        Team::Player,
        BuildingType::CommandCenter,
        100.0,
        100.0,
        true,
    );

    let p_tech = TechTreeState::default();
    let e_tech = TechTreeState::default();
    let enemy_units = vec![(Team::Enemy, 200.0, 100.0)];
    let enemy_buildings = vec![];

    let proj = process_building_combat(
        &mut cc,
        Some(cc_cfg),
        &p_tech,
        &e_tech,
        &enemy_units,
        &enemy_buildings,
        0.05,
    );

    assert!(proj.is_some(), "Command Center should fire at nearby enemy");
    let p = proj.unwrap();
    assert_eq!(p.team, Team::Player);
    assert_eq!(p.target_x, 200.0);
    assert_eq!(p.target_y, 100.0);
    assert_eq!(p.damage, 100.0);
    assert_eq!(p.damage_type, DamageType::Physical);
    assert_eq!(p.speed, 900.0);
    assert!(!p.is_laser);
    assert_eq!(cc.current_cooldown, 1.0);
}

#[test]
fn test_custom_barracks_fires_when_configured() {
    let mut cfg = crate::config::GameConfig::default();
    if let Some(b) = cfg.buildings.get_mut("Barracks") {
        b.turret_range = 220.0;
        b.turret_damage = 35.0;
        b.turret_cooldown = 0.8;
        b.turret_damage_type = DamageType::Arcane;
    }

    let b_cfg = cfg.get_building(BuildingType::Barracks).unwrap();
    let mut barracks =
        cfg.create_building(2, Team::Player, BuildingType::Barracks, 100.0, 100.0, true);

    let p_tech = TechTreeState::default();
    let e_tech = TechTreeState::default();
    let enemy_units = vec![(Team::Enemy, 180.0, 100.0)];
    let enemy_buildings = vec![];

    let proj = process_building_combat(
        &mut barracks,
        Some(b_cfg),
        &p_tech,
        &e_tech,
        &enemy_units,
        &enemy_buildings,
        0.05,
    );

    assert!(proj.is_some(), "Custom configured Barracks should fire");
    let p = proj.unwrap();
    assert_eq!(p.damage, 35.0);
    assert_eq!(p.damage_type, DamageType::Arcane);
    assert_eq!(barracks.current_cooldown, 0.8);
}

#[test]
fn test_building_combat_receives_tech_upgrades() {
    let cfg = crate::config::GameConfig::default();
    let cc_cfg = cfg.get_building(BuildingType::CommandCenter).unwrap();
    let mut cc = cfg.create_building(
        1,
        Team::Player,
        BuildingType::CommandCenter,
        100.0,
        100.0,
        true,
    );

    let p_tech = TechTreeState {
        overload_strike: true,
        dark_matter_rockets: true,
        ..Default::default()
    };

    let e_tech = TechTreeState::default();
    let enemy_units = vec![(Team::Enemy, 200.0, 100.0)];
    let enemy_buildings = vec![];

    let proj = process_building_combat(
        &mut cc,
        Some(cc_cfg),
        &p_tech,
        &e_tech,
        &enemy_units,
        &enemy_buildings,
        0.05,
    );

    assert!(proj.is_some());
    let p = proj.unwrap();
    assert_eq!(p.damage, 140.0); // 100 * 1.4
    assert_eq!(p.damage_type, DamageType::Explosive);
    assert_eq!(p.aoe_radius, 40.0);
    assert_eq!(cc.current_cooldown, 0.6); // 1.0 * 0.6
}

#[test]
fn test_unarmed_building_does_not_fire() {
    let cfg = crate::config::GameConfig::default();
    let depot_cfg = cfg.get_building(BuildingType::SupplyDepot).unwrap();
    let mut depot = cfg.create_building(
        3,
        Team::Player,
        BuildingType::SupplyDepot,
        100.0,
        100.0,
        true,
    );

    let p_tech = TechTreeState::default();
    let e_tech = TechTreeState::default();
    let enemy_units = vec![(Team::Enemy, 120.0, 100.0)];
    let enemy_buildings = vec![];

    let proj = process_building_combat(
        &mut depot,
        Some(depot_cfg),
        &p_tech,
        &e_tech,
        &enemy_units,
        &enemy_buildings,
        0.05,
    );

    assert!(proj.is_none(), "Unarmed building should not fire");
}

#[test]
fn test_multi_branch_concurrent_research() {
    let config = crate::config::GameConfig::default();
    let mut p_tech = TechTreeState::default();
    let mut p_eco = PlayerEconomy {
        minerals: 1000.0,
        energy: 1000.0,
        supply: 4,
        max_supply: 10,
        minerals_per_sec: 0.0,
        energy_per_sec: 2.0,
    };
    let mut buildings = Vec::new();
    let mut units = Vec::new();

    // Bắt đầu nghiên cứu nhánh Khoa học (focused_laser)
    let ok1 = process_start_research(&mut p_tech, &mut p_eco, &config, "focused_laser");
    assert!(ok1, "Khởi động focused_laser thành công");
    assert_eq!(p_tech.active_researches.len(), 1);
    assert_eq!(p_tech.active_researches[0].tech_id, "focused_laser");

    // Cùng lúc đó, bắt đầu nghiên cứu nhánh Ma thuật (celestial_flying_swords)
    let ok2 = process_start_research(&mut p_tech, &mut p_eco, &config, "celestial_flying_swords");
    assert!(ok2, "Khởi động celestial_flying_swords cùng lúc thành công");
    assert_eq!(p_tech.active_researches.len(), 2);
    assert_eq!(
        p_tech.active_researches[1].tech_id,
        "celestial_flying_swords"
    );

    // Cố gắng bắt đầu thêm 1 công nghệ cùng nhánh Khoa học (dark_matter_rockets) -> Bị chặn
    let ok3 = process_start_research(&mut p_tech, &mut p_eco, &config, "dark_matter_rockets");
    assert!(!ok3, "Không được bắt đầu 2 công nghệ cùng nhánh Khoa học khi MAX_CONCURRENT_RESEARCH_PER_BRANCH = 1");
    assert_eq!(p_tech.active_researches.len(), 2);

    // Tiến hành nghiên cứu 15 giây (chưa tech nào xong: 20s và 22s)
    let completed_early = process_update_tech_research(
        Team::Player,
        &mut p_tech,
        &mut buildings,
        &mut units,
        &config,
        15.0,
    );
    assert!(completed_early.is_empty());
    assert!(!p_tech.focused_laser);
    assert!(!p_tech.celestial_flying_swords);

    // Tiến hành nghiên cứu thêm 10 giây nữa (tổng 25s, cả 2 đều xong)
    let completed_done = process_update_tech_research(
        Team::Player,
        &mut p_tech,
        &mut buildings,
        &mut units,
        &config,
        10.0,
    );
    assert_eq!(completed_done.len(), 2);
    assert!(p_tech.focused_laser, "Focused laser phải được mở khóa");
    assert!(
        p_tech.celestial_flying_swords,
        "Celestial flying swords phải được mở khóa"
    );
    assert_eq!(p_tech.active_researches.len(), 0);
}

#[test]
fn test_building_under_attack_slows_down() {
    // Tiến độ 1.0s bình thường không có thợ
    let progress_normal = calculate_building_construction_step(0.0, 0.0, false, 1.0);
    let expected_normal = crate::config::BUILD_SPEED_BASE * 1.0;
    assert!((progress_normal - expected_normal).abs() < 1e-4);

    // Tiến độ 1.0s khi đang bị tấn công (under_attack_timer = 5.0)
    let progress_attacked = calculate_building_construction_step(0.0, 5.0, false, 1.0);
    let expected_slowed = crate::config::BUILD_SPEED_BASE
        * crate::config::BUILDING_UNDER_ATTACK_SPEED_MULTIPLIER
        * 1.0;
    assert!(
        (progress_attacked - expected_slowed).abs() < 1e-4,
        "Tốc độ xây phải giảm còn 30% khi bị tấn công"
    );

    // Tiến độ 1.0s khi có thợ xây nhưng bị tấn công
    let progress_worker_attacked = calculate_building_construction_step(0.0, 3.5, true, 1.0);
    let expected_worker_slowed = crate::config::BUILD_SPEED_WORKER
        * crate::config::BUILDING_UNDER_ATTACK_SPEED_MULTIPLIER
        * 1.0;
    assert!(
        (progress_worker_attacked - expected_worker_slowed).abs() < 1e-4,
        "Tốc độ xây thợ phải giảm còn 30% khi bị tấn công"
    );
}

#[test]
fn test_vanguard_shield_regeneration_and_absorption() {
    let cfg = crate::config::GameConfig::default();
    let mut vanguard = cfg.create_unit(1, Team::Player, UnitType::Vanguard, 100.0, 100.0);
    assert_eq!(vanguard.shield, 100.0);
    assert_eq!(vanguard.max_shield, 100.0);

    // Chịu 60 sát thương -> trừ vào khiên, máu nguyên vẹn
    apply_damage_to_unit(&mut vanguard, 60.0);
    assert_eq!(vanguard.shield, 40.0);
    assert_eq!(vanguard.hp, vanguard.max_hp);

    // Chịu thêm 70 sát thương -> khiên hết (40), thừa 30 trừ vào máu
    apply_damage_to_unit(&mut vanguard, 70.0);
    assert_eq!(vanguard.shield, 0.0);
    assert_eq!(vanguard.hp, vanguard.max_hp - 30.0);

    // Giả lập trôi qua 5s để hồi đầy khiên
    vanguard.shield_timer = 4.9;
    let mut engine = crate::GameEngine::new_headless();
    engine.units.clear();
    engine.units.push(vanguard);
    update_units(&mut engine, 0.2); // 4.9 + 0.2 = 5.1s -> hồi lại 100 khiên
    let v = &engine.units[0];
    assert_eq!(v.shield, 100.0);
    assert_eq!(v.max_shield, 100.0);
}

#[test]
fn test_laser_marksman_ramping_damage_and_reset() {
    let cfg = crate::config::GameConfig::default();
    let mut engine = crate::GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.projectiles.clear();

    // LaserMarksman của Player
    let mut laser = cfg.create_unit(1, Team::Player, UnitType::LaserMarksman, 100.0, 100.0);
    // Mục tiêu 1: Dummy địch (Engineer không chủ động bắn trả)
    let target1 = cfg.create_unit(2, Team::Enemy, UnitType::Engineer, 150.0, 100.0);
    // Mục tiêu 2: Dummy địch khác
    let target2 = cfg.create_unit(3, Team::Enemy, UnitType::Engineer, 180.0, 100.0);

    laser.order = UnitOrder::AttackTarget {
        target_id: 2,
        is_building: false,
    };
    engine.units.push(laser);
    engine.units.push(target1);
    engine.units.push(target2);

    // Bắn phát 1 vào target 2
    update_units(&mut engine, 0.05);
    assert_eq!(engine.projectiles.len(), 1);
    assert_eq!(engine.projectiles[0].damage, 1.0); // Sát thương khởi đầu = 1
    assert_eq!(engine.units[0].laser_stacks, 0);
    engine.projectiles.clear();

    // Qua 0.2s, bắn phát 2 cùng mục tiêu -> tăng 2 sát thương = 3
    engine.units[0].current_cooldown = 0.0;
    update_units(&mut engine, 0.05);
    assert_eq!(engine.projectiles.len(), 1);
    assert_eq!(engine.projectiles[0].damage, 3.0);
    assert_eq!(engine.units[0].laser_stacks, 1);
    engine.projectiles.clear();

    // Qua 0.2s, bắn phát 3 cùng mục tiêu -> tăng 2 sát thương = 5
    engine.units[0].current_cooldown = 0.0;
    update_units(&mut engine, 0.05);
    assert_eq!(engine.projectiles.len(), 1);
    assert_eq!(engine.projectiles[0].damage, 5.0);
    assert_eq!(engine.units[0].laser_stacks, 2);
    engine.projectiles.clear();

    // Đổi mục tiêu sang target 3 -> kích hoạt làm nguội 1s, chưa bắn ngay
    engine.units[0].order = UnitOrder::AttackTarget {
        target_id: 3,
        is_building: false,
    };
    update_units(&mut engine, 0.05);
    // Trong thời gian làm nguội 1s, chưa bắn ra đạn và không vẽ tia laser
    assert_eq!(engine.projectiles.len(), 0);
    assert!(engine.units[0].current_cooldown > 0.0);
    assert_eq!(engine.units[0].laser_stacks, 0);
    assert_eq!(engine.units[0].last_attack_pos, None);

    // Chờ hết 1s làm nguội (khoảng 20 ticks 0.05s)
    for _ in 0..20 {
        update_units(&mut engine, 0.05);
        if !engine.projectiles.is_empty() {
            break;
        }
    }

    // Đã bắn phát đầu tiên vào target 3 sau 1s làm nguội: sát thương reset về 1, stack = 0
    assert_eq!(engine.projectiles.len(), 1);
    assert_eq!(engine.projectiles[0].damage, 1.0);
    assert_eq!(engine.units[0].laser_stacks, 0);
    assert!(engine.units[0].last_attack_pos.is_some());
    engine.projectiles.clear();

    // Phát bắn tiếp theo vào target 3: tăng sát thương lên 3, stack = 1
    engine.units[0].current_cooldown = 0.0;
    update_units(&mut engine, 0.05);
    assert_eq!(engine.projectiles.len(), 1);
    assert_eq!(engine.projectiles[0].damage, 3.0);
    assert_eq!(engine.units[0].laser_stacks, 1);
    engine.projectiles.clear();

    // KIỂM TRA KHÓA MỤC TIÊU: AI/hệ thống gán AttackMove, nhưng target 3 còn sống & trong tầm
    // LaserMarksman vẫn giữ nguyên khóa mục tiêu target 3 và không bị reset stack!
    engine.units[0].order = UnitOrder::AttackMove { x: 500.0, y: 500.0 };
    update_units(&mut engine, 0.05);
    assert_eq!(
        engine.units[0].order,
        UnitOrder::AttackTarget {
            target_id: 3,
            is_building: false
        }
    );
    assert_eq!(engine.units[0].laser_stacks, 1);

    // KIỂM TRA MỤC TIÊU BỊ TIÊU DIỆT: khi target 3 chết, khóa mục tiêu bị hủy và làm nguội 1s
    if let Some(t3) = engine.units.iter_mut().find(|u| u.id == 3) {
        t3.hp = 0.0;
    }
    update_units(&mut engine, 0.05);
    assert_eq!(engine.units[0].laser_target_id, None);
    assert_eq!(engine.units[0].laser_stacks, 0);
    assert_eq!(engine.units[0].last_attack_pos, None);
    assert!(engine.units[0].current_cooldown >= 0.9);
}

#[test]
fn test_laser_marksman_out_of_range_unlocks_and_cooldown() {
    let cfg = crate::config::GameConfig::default();
    let mut engine = crate::GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.projectiles.clear();

    let mut laser = cfg.create_unit(1, Team::Player, UnitType::LaserMarksman, 100.0, 100.0);
    let target = cfg.create_unit(2, Team::Enemy, UnitType::Engineer, 150.0, 100.0);

    laser.order = UnitOrder::AttackTarget {
        target_id: 2,
        is_building: false,
    };
    engine.units.push(laser);
    engine.units.push(target);

    // Bắn 1 phát vào target -> khóa mục tiêu
    update_units(&mut engine, 0.05);
    assert_eq!(engine.units[0].laser_target_id, Some((2, false)));
    assert!(engine.units[0].last_attack_pos.is_some());
    engine.projectiles.clear();

    // Di chuyển target ra xa ngoài tầm bắn (attack_range của Laser là 220, chuyển x ra 500)
    engine.units[1].x = 500.0;
    update_units(&mut engine, 0.05);

    // Khóa mục tiêu bị hủy vì mục tiêu đã ra ngoài tầm bắn
    assert_eq!(engine.units[0].laser_target_id, None);
    assert_eq!(engine.units[0].laser_stacks, 0);
    assert_eq!(engine.units[0].last_attack_pos, None);
    assert!(engine.units[0].current_cooldown >= 0.9);
}

#[test]
fn test_taoist_swordmaster_sword_ammo_and_regen() {
    let cfg = crate::config::GameConfig::default();
    let mut engine = crate::GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.projectiles.clear();

    let mut swordmaster =
        cfg.create_unit(1, Team::Player, UnitType::TaoistSwordmaster, 100.0, 100.0);
    assert_eq!(swordmaster.flying_swords, 7);

    let target = cfg.create_unit(2, Team::Enemy, UnitType::Engineer, 130.0, 100.0);
    swordmaster.order = UnitOrder::AttackTarget {
        target_id: 2,
        is_building: false,
    };

    engine.units.push(swordmaster);
    engine.units.push(target);

    // Bắn 1 phát -> tiêu hao 1 kiếm, còn 6 kiếm, cooldown = 0.1
    update_units(&mut engine, 0.05);
    assert_eq!(engine.units[0].flying_swords, 6);
    assert_eq!(engine.units[0].current_cooldown, 0.1);
    engine.projectiles.clear();

    // Bắn hết toàn bộ kiếm còn lại (6 phát)
    for _ in 0..6 {
        engine.units[0].current_cooldown = 0.0;
        update_units(&mut engine, 0.05);
        engine.projectiles.clear();
    }
    assert_eq!(engine.units[0].flying_swords, 0);

    // Khi hết phi kiếm, cooldown = 0 nhưng không bắn được
    engine.units[0].current_cooldown = 0.0;
    update_units(&mut engine, 0.05);
    assert_eq!(engine.projectiles.len(), 0);

    // Đặt trạng thái Idle để kiếm hồi mà không bị bắn ngay lập tức
    engine.units[0].order = UnitOrder::Idle;
    // Trôi qua 1s -> hồi lại 1 phi kiếm
    update_units(&mut engine, 1.1);
    assert_eq!(engine.units[0].flying_swords, 1);
}

#[test]
fn test_void_warlock_summons_persistent_magic_circles() {
    let cfg = crate::config::GameConfig::default();
    let mut engine = crate::GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.projectiles.clear();
    engine.magic_circles.clear();

    let mut warlock = cfg.create_unit(1, Team::Player, UnitType::VoidWarlock, 100.0, 100.0);
    let target = cfg.create_unit(2, Team::Enemy, UnitType::Vanguard, 200.0, 100.0);
    let initial_target_total = target.hp + target.shield;
    let target_max_hp = target.max_hp;
    let target_resistances = target.resistances;

    warlock.order = UnitOrder::AttackTarget {
        target_id: 2,
        is_building: false,
    };
    engine.units.push(warlock);
    engine.units.push(target);

    // Warlock triệu hồi vòng ma thuật tại vị trí target
    update_units(&mut engine, 0.05);
    assert_eq!(engine.magic_circles.len(), 1);
    assert_eq!(engine.magic_circles[0].x, 200.0);
    assert_eq!(engine.magic_circles[0].y, 100.0);
    assert_eq!(engine.magic_circles[0].lifetime, 5.0);
    assert_eq!(engine.projectiles.len(), 0); // Không bắn đạn thường

    // Tiêu diệt VoidWarlock (chỉ còn target ở index 0)
    engine.units.retain(|u| u.id == 2);
    assert_eq!(engine.units.len(), 1);

    // Vòng ma thuật vẫn tồn tại và thiêu đốt 5% max HP mỗi giây trong 1s (tính qua kháng Arcane)
    update_magic_circles(&mut engine, 1.0);
    assert_eq!(engine.magic_circles.len(), 1);
    let expected_dmg = calculate_effective_damage(
        target_max_hp * crate::config::VOID_WARLOCK_DEFAULT_MAX_HP_DPS,
        DamageType::Arcane,
        &target_resistances,
    );
    let current_target_total = engine.units[0].hp + engine.units[0].shield;
    let actual_dmg = initial_target_total - current_target_total;
    assert!((actual_dmg - expected_dmg).abs() < 1.0);
}

#[test]
fn test_void_warlock_custom_config_percent_damage() {
    let mut cfg = crate::config::GameConfig::default();
    if let Some(u) = cfg.units.get_mut("VoidWarlock") {
        u.percent_max_hp_dps = 0.25; // Tùy chỉnh lên 25% max HP mỗi giây
    }
    let mut engine = crate::GameEngine::new_headless();
    engine.config = cfg.clone();
    engine.units.clear();
    engine.buildings.clear();
    engine.projectiles.clear();
    engine.magic_circles.clear();

    let mut warlock = cfg.create_unit(1, Team::Player, UnitType::VoidWarlock, 100.0, 100.0);
    let target = cfg.create_unit(2, Team::Enemy, UnitType::Vanguard, 200.0, 100.0);
    let initial_target_total = target.hp + target.shield;
    let target_max_hp = target.max_hp;
    let target_resistances = target.resistances;

    warlock.order = UnitOrder::AttackTarget {
        target_id: 2,
        is_building: false,
    };
    engine.units.push(warlock);
    engine.units.push(target);

    update_units(&mut engine, 0.05);
    assert_eq!(engine.magic_circles.len(), 1);
    assert_eq!(engine.magic_circles[0].damage_pct_per_sec, 0.25);

    // Tiêu diệt VoidWarlock (chỉ còn target ở index 0)
    engine.units.retain(|u| u.id == 2);
    update_magic_circles(&mut engine, 1.0);

    let expected_dmg = calculate_effective_damage(
        target_max_hp * 0.25,
        DamageType::Arcane,
        &target_resistances,
    );
    let current_target_total = engine.units[0].hp + engine.units[0].shield;
    let actual_dmg = initial_target_total - current_target_total;
    assert!((actual_dmg - expected_dmg).abs() < 1.0);
}

#[test]
fn test_void_warlock_magic_circle_corrosive_and_building_effects() {
    let cfg = crate::config::GameConfig::default();
    let mut engine = crate::GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.projectiles.clear();
    engine.magic_circles.clear();

    // Kích hoạt Lời nguyền ăn mòn cho Team Player
    engine.player_tech.corrosive_curse = true;

    let target_unit = cfg.create_unit(1, Team::Enemy, UnitType::Rifleman, 200.0, 200.0);
    let init_arcane_res = target_unit.resistances.arcane;
    engine.units.push(target_unit);

    let target_building = cfg.create_building(
        2,
        Team::Enemy,
        BuildingType::SupplyDepot,
        210.0,
        200.0,
        true,
    );
    let b_init_hp = target_building.hp;
    engine.buildings.push(target_building);

    // Đặt 1 vòng ma thuật của Player tại (200, 200)
    engine.magic_circles.push(crate::components::MagicCircle {
        id: 1,
        team: Team::Player,
        x: 200.0,
        y: 200.0,
        radius: 60.0,
        lifetime: 5.0,
        max_lifetime: 5.0,
        tick_timer: 0.0,
        damage_pct_per_sec: 0.10,
        damage_type: DamageType::Arcane,
        caster_id: None,
        is_forbidden: false,
    });

    // Chạy 0.6s để kích hoạt tick text và hiệu ứng đòn đánh
    update_magic_circles(&mut engine, 0.6);

    // 1. Kiểm tra Lời nguyền ăn mòn (Corrosive Curse) làm giảm chỉ số kháng
    assert!(engine.units[0].resistances.arcane < init_arcane_res);

    // 2. Kiểm tra công trình bị trừ máu
    assert!(engine.buildings[0].hp < b_init_hp);

    // 3. Kiểm tra công trình kích hoạt hiệu ứng bị tấn công (under_attack_timer)
    assert_eq!(
        engine.buildings[0].under_attack_timer,
        crate::config::BUILDING_UNDER_ATTACK_DURATION
    );
}

#[test]
fn test_void_warlock_magic_circle_damages_building_on_edge_corner_and_cell_boundary() {
    let cfg = crate::config::GameConfig::default();

    // Trường hợp 1: Vòng ma thuật chạm mép công trình qua ranh giới ô SpatialGrid (CELL_SIZE = 150)
    // CommandCenter (90x90, half=45) tâm tại x=310 (ô 2), mép trái tại x=265.
    // Vòng ma thuật r=55 tâm tại x=215 (ô 1), mép phải tại x=270 (<300 nên vẫn trong ô 1, nhưng chạm công trình 5px).
    {
        let mut engine = crate::GameEngine::new_headless();
        engine.units.clear();
        engine.buildings.clear();
        engine.magic_circles.clear();

        let cc = cfg.create_building(1, Team::Enemy, BuildingType::CommandCenter, 310.0, 200.0, true);
        let init_hp = cc.hp;
        engine.buildings.push(cc);
        engine.magic_circles.push(crate::components::MagicCircle {
            id: 1,
            team: Team::Player,
            x: 215.0,
            y: 200.0,
            radius: 55.0,
            lifetime: 5.0,
            max_lifetime: 5.0,
            tick_timer: 0.0,
            damage_pct_per_sec: 0.10,
            damage_type: DamageType::Arcane,
            caster_id: None,
            is_forbidden: false,
        });

        update_magic_circles(&mut engine, 0.5);
        assert!(
            engine.buildings[0].hp < init_hp,
            "Building should take damage when magic circle touches edge across spatial grid cell boundary"
        );
    }

    // Trường hợp 2: Vòng ma thuật chạm góc công trình (dist tới tâm > r + half_width, nhưng chạm góc AABB)
    // CommandCenter (90x90) tâm (300, 200), góc trên-trái (255, 155).
    // Vòng ma thuật r=55 tâm (220, 120): dist tới góc = sqrt(35^2 + 35^2) = 49.5 <= 55.
    {
        let mut engine = crate::GameEngine::new_headless();
        engine.units.clear();
        engine.buildings.clear();
        engine.magic_circles.clear();

        let cc = cfg.create_building(1, Team::Enemy, BuildingType::CommandCenter, 300.0, 200.0, true);
        let init_hp = cc.hp;
        engine.buildings.push(cc);
        engine.magic_circles.push(crate::components::MagicCircle {
            id: 1,
            team: Team::Player,
            x: 220.0,
            y: 120.0,
            radius: 55.0,
            lifetime: 5.0,
            max_lifetime: 5.0,
            tick_timer: 0.0,
            damage_pct_per_sec: 0.10,
            damage_type: DamageType::Arcane,
            caster_id: None,
            is_forbidden: false,
        });

        update_magic_circles(&mut engine, 0.5);
        assert!(
            engine.buildings[0].hp < init_hp,
            "Building should take damage when magic circle touches building corner"
        );
    }

    // Trường hợp 3: Vòng ma thuật nằm ngoài công trình (cách mép 1px) -> không gây sát thương
    {
        let mut engine = crate::GameEngine::new_headless();
        engine.units.clear();
        engine.buildings.clear();
        engine.magic_circles.clear();

        let cc = cfg.create_building(1, Team::Enemy, BuildingType::CommandCenter, 300.0, 200.0, true);
        let init_hp = cc.hp;
        engine.buildings.push(cc);
        engine.magic_circles.push(crate::components::MagicCircle {
            id: 1,
            team: Team::Player,
            x: 199.0,
            y: 200.0,
            radius: 55.0,
            lifetime: 5.0,
            max_lifetime: 5.0,
            tick_timer: 0.0,
            damage_pct_per_sec: 0.10,
            damage_type: DamageType::Arcane,
            caster_id: None,
            is_forbidden: false,
        });

        update_magic_circles(&mut engine, 0.5);
        assert_eq!(
            engine.buildings[0].hp, init_hp,
            "Building should NOT take damage when magic circle does not touch it"
        );
    }
}

#[test]
fn test_acid_baneling_double_damage_to_buildings() {
    let cfg = crate::config::GameConfig::default();
    let mut engine = crate::GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.projectiles.clear();

    let mut baneling = cfg.create_unit(1, Team::Player, UnitType::AcidBaneling, 100.0, 100.0);
    let mut building = cfg.create_building(
        2,
        Team::Enemy,
        BuildingType::SupplyDepot,
        110.0,
        100.0,
        true,
    );
    building.resistances.explosive = 0.0; // Để so sánh trực tiếp sát thương thuần
    let b_initial_hp = building.hp;

    baneling.order = UnitOrder::AttackTarget {
        target_id: 2,
        is_building: true,
    };
    engine.units.push(baneling);
    engine.buildings.push(building);

    // Baneling tự nổ
    update_units(&mut engine, 0.05);
    assert_eq!(engine.projectiles.len(), 1);
    let p = &engine.projectiles[0];
    assert_eq!(p.building_damage_mult, 2.0);
    assert_eq!(p.damage, 90.0); // Sát thương gốc

    // Đạn nổ áp sát thương vào công trình
    update_projectiles(&mut engine, 0.1);
    // Sát thương nhận phải = 90.0 * 2.0 = 180.0
    let damage_taken = b_initial_hp - engine.buildings[0].hp;
    assert_eq!(damage_taken, 180.0);
}

#[test]
fn test_bot_resource_multiplier_by_difficulty() {
    let mut engine = crate::GameEngine::new_headless();

    // 1. Chế độ Tân binh (easy)
    engine.difficulty = "easy".to_string();
    assert_eq!(engine.bot_resource_multiplier(Team::Player), 1.0);
    assert_eq!(engine.bot_resource_multiplier(Team::Enemy), 0.8);
    assert_eq!(engine.bot_resource_multiplier(Team::Player2), 0.8);

    // 2. Chế độ Tiêu chuẩn (normal)
    engine.difficulty = "normal".to_string();
    assert_eq!(engine.bot_resource_multiplier(Team::Player), 1.0);
    assert_eq!(engine.bot_resource_multiplier(Team::Enemy), 1.0);
    assert_eq!(engine.bot_resource_multiplier(Team::Player2), 1.0);

    // 3. Chế độ Chuyên gia (hard)
    engine.difficulty = "hard".to_string();
    assert_eq!(engine.bot_resource_multiplier(Team::Player), 1.0);
    assert_eq!(engine.bot_resource_multiplier(Team::Enemy), 1.2);
    assert_eq!(engine.bot_resource_multiplier(Team::Player2), 1.2);
}

#[test]
fn test_ranged_units_projectile_visuals() {
    let cfg = crate::config::GameConfig::default();
    let mut engine = crate::GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.projectiles.clear();

    // Target là 1 Dummy ở (200, 100)
    let target = cfg.create_unit(99, Team::Enemy, UnitType::Engineer, 200.0, 100.0);
    engine.units.push(target);

    // Test 1: Rifleman -> Bullet
    let mut rifleman = cfg.create_unit(1, Team::Player, UnitType::Rifleman, 100.0, 100.0);
    rifleman.order = UnitOrder::AttackTarget {
        target_id: 99,
        is_building: false,
    };
    engine.units.push(rifleman);
    update_units(&mut engine, 0.05);
    assert_eq!(engine.projectiles.len(), 1);
    assert_eq!(engine.projectiles[0].visual, ProjectileVisual::Bullet);
    assert!(!engine.projectiles[0].is_melee);
    engine.projectiles.clear();
    engine.units.retain(|u| u.id == 99);

    // Test 2: DarkRocketeer -> Rocket
    let mut rocketeer = cfg.create_unit(2, Team::Player, UnitType::DarkRocketeer, 100.0, 100.0);
    rocketeer.order = UnitOrder::AttackTarget {
        target_id: 99,
        is_building: false,
    };
    engine.units.push(rocketeer);
    update_units(&mut engine, 0.05);
    assert_eq!(engine.projectiles.len(), 1);
    assert_eq!(engine.projectiles[0].visual, ProjectileVisual::Rocket);
    assert_eq!(engine.projectiles[0].damage_type, DamageType::Explosive);
    engine.projectiles.clear();
    engine.units.retain(|u| u.id == 99);

    // Test 3: TaoistSwordmaster -> FlyingSword
    let mut swordmaster =
        cfg.create_unit(3, Team::Player, UnitType::TaoistSwordmaster, 100.0, 100.0);
    swordmaster.order = UnitOrder::AttackTarget {
        target_id: 99,
        is_building: false,
    };
    engine.units.push(swordmaster);
    update_units(&mut engine, 0.05);
    assert_eq!(engine.projectiles.len(), 1);
    assert_eq!(engine.projectiles[0].visual, ProjectileVisual::FlyingSword);
    assert_eq!(engine.projectiles[0].damage_type, DamageType::Arcane);
}

#[test]
fn test_unit_prev_position_and_interpolation() {
    let mut engine = GameEngine::new_headless();
    engine.units.clear();
    engine.is_paused = false;
    let cfg = GameConfig::default();
    let mut unit = cfg.create_unit(1, Team::Player, UnitType::Rifleman, 200.0, 200.0);
    unit.order = UnitOrder::MoveTo { x: 500.0, y: 200.0 };
    engine.units.push(unit);

    assert_eq!(engine.units[0].prev_x, 200.0);
    assert_eq!(engine.units[0].x, 200.0);

    // Chạy 1 step mô phỏng
    step(&mut engine, 0.1);

    // prev_x phải lưu lại vị trí ban đầu (200.0), trong khi x đã tăng lên vì di chuyển sang phải
    assert_eq!(engine.units[0].prev_x, 200.0);
    assert!(engine.units[0].x > 200.0);

    // Kiểm tra tính toán nội suy
    let alpha = 0.5;
    let interp_x = engine.units[0].prev_x + (engine.units[0].x - engine.units[0].prev_x) * alpha;
    assert!(interp_x > 200.0 && interp_x < engine.units[0].x);
}

#[test]
fn test_fog_of_war_is_explored_and_visible() {
    let mut engine = GameEngine::new_headless();
    // Vị trí (1000, 1000) ban đầu chưa được khám phá
    assert!(!engine.fog.is_visible(1000.0, 1000.0));
    assert!(!engine.fog.is_explored(1000.0, 1000.0));

    // Mở sương mù tại (1000, 1000) với bán kính 100.0
    engine.fog.reveal_circle(1000.0, 1000.0, 100.0);
    assert!(engine.fog.is_visible(1000.0, 1000.0));
    assert!(engine.fog.is_explored(1000.0, 1000.0));

    // Chuyển tầm nhìn về Explored
    engine.fog.reset_visibility_to_explored();
    assert!(!engine.fog.is_visible(1000.0, 1000.0));
    assert!(engine.fog.is_explored(1000.0, 1000.0));
}

#[test]
fn test_particle_pool_and_lifecycle() {
    let mut engine = GameEngine::new_headless();
    engine.is_headless = false; // Bật để test sinh hạt
    assert_eq!(engine.particles.len(), 0);

    engine.spawn_particles(100.0, 100.0, 20, "#f97316", 100.0, 2.5, 0.4);
    assert_eq!(engine.particles.len(), 20);

    // Test giới hạn pool 400
    for _ in 0..30 {
        engine.spawn_particles(100.0, 100.0, 20, "#f97316", 100.0, 2.5, 0.4);
    }
    assert!(engine.particles.len() <= 400);

    // Cập nhật hạt suy giảm thời gian sống
    for p in &mut engine.particles {
        p.lifetime = 0.0;
    }
    engine.particles.retain(|p| p.lifetime > 0.0);
    assert_eq!(engine.particles.len(), 0);
}

#[test]
fn test_hit_flash() {
    let cfg = GameConfig::default();
    let mut unit = cfg.create_unit(1, Team::Player, UnitType::Rifleman, 200.0, 200.0);

    assert_eq!(unit.hit_flash_timer, 0.0);
    apply_damage_to_unit(&mut unit, 10.0);
    assert!(unit.hit_flash_timer > 0.0);
}

#[test]
fn test_high_load_8_teams_simulation_performance() {
    let mut engine = GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    for i in 0..8 {
        engine.player_slots[i].active = true;
    }

    // Spawn 80 units per team (640 units total) scattered across map
    let cfg = GameConfig::default();
    let mut uid = 100;
    for team_idx in 0..8 {
        let team = Team::from_index(team_idx);
        let center_x = 500.0 + (team_idx as f32 % 4.0) * 1000.0;
        let center_y = 500.0 + (team_idx as f32 / 4.0) * 2000.0;

        // Base CC
        engine.buildings.push(cfg.create_building(
            uid,
            team,
            BuildingType::CommandCenter,
            center_x,
            center_y,
            true,
        ));
        uid += 1;

        for j in 0..80 {
            let offset_x = (j % 10) as f32 * 35.0;
            let offset_y = (j / 10) as f32 * 35.0;
            let u_type = match j % 4 {
                0 => UnitType::Rifleman,
                1 => UnitType::ShockTrooper,
                2 => UnitType::LaserMarksman,
                _ => UnitType::Engineer,
            };
            let mut u =
                cfg.create_unit(uid, team, u_type, center_x + offset_x, center_y + offset_y);
            // Issue orders to simulate real battle load
            if j % 2 == 0 {
                u.order = UnitOrder::AttackMove {
                    x: 2400.0,
                    y: 2400.0,
                };
            } else {
                u.order = UnitOrder::MoveTo {
                    x: 2400.0,
                    y: 2400.0,
                };
            }
            engine.units.push(u);
            uid += 1;
        }
    }

    assert_eq!(engine.units.len(), 640);
    assert_eq!(engine.buildings.len(), 8);

    // Run 60 simulation steps (1 full second at 60Hz)
    let start = std::time::Instant::now();
    for _ in 0..60 {
        crate::simulation::step(&mut engine, 1.0 / 60.0);
    }
    let elapsed = start.elapsed();

    // Verify simulation completed and runs within high performance threshold
    let threshold_ms = if cfg!(debug_assertions) { 2000 } else { 500 };
    assert!(
        elapsed.as_millis() < threshold_ms,
        "High-load 640-unit 8-team simulation took too long: {:?} (threshold: {}ms)",
        elapsed,
        threshold_ms
    );
}

#[test]
fn test_hud_canvas_content_visibility() {
    let mut engine = GameEngine::new_headless();
    let cfg = GameConfig::default();

    // 1. Khi chưa chọn gì -> Cả hai canvas đều ẩn
    assert!(!engine.has_selection_info_content());
    assert!(!engine.has_command_card_content());

    // 2. Chọn lính Player -> Cả hai canvas đều hiện
    let player_unit_id = engine
        .units
        .iter()
        .find(|u| u.team == Team::Player)
        .unwrap()
        .id;
    engine.selected_unit_ids = vec![player_unit_id];
    assert!(engine.has_selection_info_content());
    assert!(engine.has_command_card_content());

    // 3. Chọn lính Địch -> Selection Info hiện, Command Card ẩn
    let enemy_unit_id = engine
        .units
        .iter()
        .find(|u| u.team == Team::Enemy)
        .unwrap()
        .id;
    engine.selected_unit_ids = vec![enemy_unit_id];
    assert!(engine.has_selection_info_content());
    assert!(!engine.has_command_card_content());

    // 4. Chọn nhà chính Player (CommandCenter) -> Cả hai canvas đều hiện
    engine.selected_unit_ids.clear();
    let player_cc_id = engine
        .buildings
        .iter()
        .find(|b| b.team == Team::Player && b.building_type == BuildingType::CommandCenter)
        .unwrap()
        .id;
    engine.selected_building_id = Some(player_cc_id);
    assert!(engine.has_selection_info_content());
    assert!(engine.has_command_card_content());

    // 5. Chọn Trụ thủ Player (TurretTower) -> Selection Info hiện, Command Card ẩn
    let turret_id = engine.alloc_id();
    let b_turret = cfg.create_building(
        turret_id,
        Team::Player,
        BuildingType::TurretTower,
        400.0,
        400.0,
        true,
    );
    engine.buildings.push(b_turret);
    engine.selected_building_id = Some(turret_id);
    assert!(engine.has_selection_info_content());
    assert!(!engine.has_command_card_content());

    // 6. Xóa chọn -> Cả hai canvas lại ẩn
    engine.selected_building_id = None;
    assert!(!engine.has_selection_info_content());
    assert!(!engine.has_command_card_content());
}

#[test]
fn test_unit_death_and_acid_baneling_spawn_particles_and_reset_clears() {
    let cfg = GameConfig::default();
    let mut engine = GameEngine::new_headless();
    engine.is_headless = false; // Bật chế độ sinh hạt hiệu ứng
    engine.units.clear();
    engine.buildings.clear();
    engine.projectiles.clear();
    engine.particles.clear();

    // 1. AcidBaneling tự nổ cảm tử phải sinh 18 hạt axit màu xanh lá (#84cc16)
    let mut baneling = cfg.create_unit(1, Team::Player, UnitType::AcidBaneling, 200.0, 200.0);
    let target_building = cfg.create_building(
        2,
        Team::Enemy,
        BuildingType::SupplyDepot,
        210.0,
        200.0,
        true,
    );
    baneling.order = UnitOrder::AttackTarget {
        target_id: 2,
        is_building: true,
    };
    engine.units.push(baneling);
    engine.buildings.push(target_building);

    update_units(&mut engine, 0.05);
    assert_eq!(engine.units.len(), 0);
    assert_eq!(engine.particles.len(), 18);
    assert!(engine
        .particles
        .iter()
        .all(|p| p.color == ParticleColor::Green));

    // 2. Lính thường tử trận khi nhận sát thương đạn/phép phải sinh thêm 8 hạt theo màu phe
    let mut enemy_unit = cfg.create_unit(3, Team::Enemy, UnitType::Rifleman, 300.0, 300.0);
    enemy_unit.hp = 5.0;
    engine.units.push(enemy_unit);

    engine.projectiles.push(Projectile {
        id: 10,
        team: Team::Player,
        x: 300.0,
        y: 300.0,
        prev_x: 300.0,
        prev_y: 300.0,
        target_x: 300.0,
        target_y: 300.0,
        speed: 750.0,
        damage: 50.0,
        damage_type: DamageType::Physical,
        aoe_radius: 0.0,
        is_laser: false,
        lifetime: 0.0,
        is_melee: true,
        building_damage_mult: 1.0,
        visual: ProjectileVisual::Bullet,
        angle: 0.0,
        shooter_id: None,
        is_returning: false,
    });

    update_projectiles(&mut engine, 0.05);
    assert_eq!(engine.units.len(), 0);
    assert_eq!(engine.particles.len(), 18 + 8);
    let red_count = engine
        .particles
        .iter()
        .filter(|p| p.color == ParticleColor::Red)
        .count();
    assert_eq!(red_count, 8);

    // 3. reset_game() phải xóa sạch hạt nổ cũ
    engine.reset_game();
    assert!(engine.particles.is_empty());
}

#[test]
fn test_unit_anim_state_never_attacks_while_moving() {
    let mut engine = GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    let cfg = engine.config.clone();

    // Giữ 2 Command Center ở xa để game không kết thúc (game_over = false)
    engine.buildings.push(cfg.create_building(
        100,
        Team::Player,
        BuildingType::CommandCenter,
        50.0,
        50.0,
        true,
    ));
    engine.buildings.push(cfg.create_building(
        101,
        Team::Enemy,
        BuildingType::CommandCenter,
        4700.0,
        4700.0,
        true,
    ));

    let mut attacker = cfg.create_unit(1, Team::Player, UnitType::Rifleman, 200.0, 200.0);
    attacker.order = UnitOrder::AttackTarget {
        target_id: 2,
        is_building: false,
    };
    let enemy = cfg.create_unit(2, Team::Enemy, UnitType::Rifleman, 280.0, 200.0);
    engine.units.push(attacker);
    engine.units.push(enemy);

    // 1. Trong tầm bắn: lính chuyển sang Attacking và bật attack_anim_timer
    step(&mut engine, 0.05);
    assert_eq!(engine.units[0].anim_state, UnitAnimState::Attacking);
    assert!(engine.units[0].attack_anim_timer > 0.0);

    // 2. Ra lệnh MoveTo khi đang Attacking: lập tức chuyển sang Moving và reset attack_anim_timer = 0.0
    engine.units[0].order = UnitOrder::MoveTo {
        x: 600.0,
        y: 200.0,
    };
    step(&mut engine, 0.05);
    assert_eq!(engine.units[0].anim_state, UnitAnimState::Moving);
    assert_eq!(engine.units[0].attack_anim_timer, 0.0);

    // 3. Đuổi mục tiêu ngoài tầm bắn (AttackTarget): anim_state phải là Moving, không phải Idle hay Attacking
    engine.units[0].order = UnitOrder::AttackTarget {
        target_id: 2,
        is_building: false,
    };
    engine.units[1].x = 900.0;
    step(&mut engine, 0.05);
    assert_eq!(engine.units[0].anim_state, UnitAnimState::Moving);
    assert_eq!(engine.units[0].attack_anim_timer, 0.0);

    // 4. Engineer đang khai thác mỏ (Mining): anim_state phải là Working
    let mut worker = cfg.create_unit(3, Team::Player, UnitType::Engineer, 100.0, 100.0);
    worker.order = UnitOrder::Harvest {
        target_mineral_id: 99,
        phase: HarvestPhase::Mining(0.1),
    };
    engine.units.push(worker);
    step(&mut engine, 0.05);
    assert_eq!(engine.units[2].anim_state, UnitAnimState::Working);
    assert_eq!(engine.units[2].attack_anim_timer, 0.0);
}

#[test]
fn test_game_speed_scaling_clamping_and_controls() {
    let mut engine = GameEngine::new_headless();
    engine.is_paused = false;

    // 1. Tốc độ mặc định là 1.0x
    assert!((engine.settings.game_speed - 1.0).abs() < 1e-6);

    // 0.1s thực tế ở 1.0x -> 6 sub-steps (~0.1s game_time)
    let steps_1x = advance_sim_accumulator(&mut engine, 0.1);
    assert_eq!(steps_1x, 6);
    assert!((engine.game_time - 0.1).abs() < 0.01);

    // 2. Đặt tốc độ 2.0x -> 0.1s thực tế chạy 12 sub-steps (~0.2s game_time)
    engine.game_time = 0.0;
    engine.sim_accumulator = 0.0;
    engine.settings.game_speed = 2.0;
    let steps_2x = advance_sim_accumulator(&mut engine, 0.1);
    assert_eq!(steps_2x, 12);
    assert!((engine.game_time - 0.2).abs() < 0.01);

    // 3. Kiểm tra clamp [1.0, 2.0] qua lệnh ReactToEngineCommand
    engine
        .pending_commands
        .push_back(crate::bridge::ReactToEngineCommand::SetGameSpeed { speed: 5.0 });
    process_commands(&mut engine);
    assert!((engine.settings.game_speed - 2.0).abs() < 1e-6);

    engine
        .pending_commands
        .push_back(crate::bridge::ReactToEngineCommand::SetGameSpeed { speed: 0.2 });
    process_commands(&mut engine);
    assert!((engine.settings.game_speed - 1.0).abs() < 1e-6);

    // 4. Kiểm tra click nút tốc độ trên Top Bar HUD: 1.0 -> 1.25 -> 1.5 -> 2.0 -> 1.0
    let vw = engine.camera.viewport_w;
    let click_x = vw - 525.0;
    assert!(check_bevy_hud_click(&mut engine, click_x, 24.0));
    assert!((engine.settings.game_speed - 1.25).abs() < 1e-6);
    assert!(check_bevy_hud_click(&mut engine, click_x, 24.0));
    assert!((engine.settings.game_speed - 1.5).abs() < 1e-6);
    assert!(check_bevy_hud_click(&mut engine, click_x, 24.0));
    assert!((engine.settings.game_speed - 2.0).abs() < 1e-6);
    assert!(check_bevy_hud_click(&mut engine, click_x, 24.0));
    assert!((engine.settings.game_speed - 1.0).abs() < 1e-6);

    // 5. Kiểm tra phím tắt Equal (+) và Minus (-)
    handle_hotkeys(&mut engine, "Equal");
    assert!((engine.settings.game_speed - 1.25).abs() < 1e-6);
    handle_hotkeys(&mut engine, "Minus");
    assert!((engine.settings.game_speed - 1.0).abs() < 1e-6);
}

#[test]
fn test_building_placement_overlap_and_territory_rules() {
    let mut engine = GameEngine::new_headless();
    engine.buildings.clear();
    engine.minerals.clear();
    engine.obstacles.clear();
    engine.player_eco.minerals = 5000.0;
    engine.player_eco.energy = 5000.0;

    // Thiết lập Slot 0 (Player) và Slot 2 (Ally) cùng phe 0; Slot 1 (Enemy) phe 1
    engine.player_slots[0].faction = 0;
    engine.player_slots[1].faction = 1;
    engine.player_slots[2].active = true;
    engine.player_slots[2].faction = 0;

    let cfg = engine.config.clone();
    // Player CC tại (1000, 1000) đã xây xong -> mở lãnh thổ bán kính 550px
    engine.buildings.push(cfg.create_building(
        1,
        Team::Player,
        BuildingType::CommandCenter,
        1000.0,
        1000.0,
        true,
    ));
    // Ally Turret tại (2200, 2200) đã xây xong -> mở lãnh thổ bán kính 220px
    engine.buildings.push(cfg.create_building(
        2,
        Team::from_index(2),
        BuildingType::TurretTower,
        2200.0,
        2200.0,
        true,
    ));
    // Enemy CC tại (3600, 3600) đã xây xong -> mở lãnh thổ địch bán kính 550px
    engine.buildings.push(cfg.create_building(
        3,
        Team::Enemy,
        BuildingType::CommandCenter,
        3600.0,
        3600.0,
        true,
    ));

    // 1. Không được xây chồng lên công trình có sẵn
    assert_eq!(
        validate_building_placement(&engine, Team::Player, BuildingType::TurretTower, 1010.0, 1010.0),
        Err(BuildPlacementError::OverlapsBuilding)
    );
    assert!(!try_place_building(
        &mut engine,
        BuildingType::TurretTower,
        1010.0,
        1010.0
    ));

    // 2. Xây tháp trong lãnh thổ bản thân (cách CC 200px <= 550px) -> Hợp lệ
    assert!(try_place_building(
        &mut engine,
        BuildingType::TurretTower,
        1200.0,
        1000.0
    ));

    // 3. Xây tháp trong lãnh thổ đồng minh (cách Ally Turret 100px <= 220px) -> Hợp lệ
    assert!(
        validate_building_placement(&engine, Team::Player, BuildingType::SupplyDepot, 2300.0, 2200.0)
            .is_ok()
    );

    // 4. Không thể xây tháp thường ở vùng trung lập (không thuộc phe nào)
    assert_eq!(
        validate_building_placement(&engine, Team::Player, BuildingType::TurretTower, 1700.0, 1000.0),
        Err(BuildPlacementError::OutsideAlliedTerritory)
    );

    // 5. Không thể xây tháp thường ở lãnh thổ địch
    assert_eq!(
        validate_building_placement(&engine, Team::Player, BuildingType::Barracks, 3750.0, 3600.0),
        Err(BuildPlacementError::OutsideAlliedTerritory)
    );

    // 6. CommandCenter xây được ở vùng trung lập, nhưng KHÔNG xây được trong lãnh thổ địch
    assert!(validate_building_placement(
        &engine,
        Team::Player,
        BuildingType::CommandCenter,
        1700.0,
        1000.0
    )
    .is_ok());
    assert_eq!(
        validate_building_placement(
            &engine,
            Team::Player,
            BuildingType::CommandCenter,
            3750.0,
            3600.0
        ),
        Err(BuildPlacementError::InsideHostileTerritory)
    );
}

#[test]
fn test_territory_activates_only_after_construction_completes_and_clears_on_destroy() {
    let mut engine = GameEngine::new_headless();
    engine.buildings.clear();
    engine.minerals.clear();
    engine.obstacles.clear();
    engine.player_eco.minerals = 5000.0;
    engine.player_eco.energy = 5000.0;

    let cfg = engine.config.clone();
    // CC tại (1000, 1000) đã xây xong (bán kính 550px -> mép tại x = 1550)
    engine.buildings.push(cfg.create_building(
        1,
        Team::Player,
        BuildingType::CommandCenter,
        1000.0,
        1000.0,
        true,
    ));

    // Đặt 1 TurretTower tại (1500, 1000) sát mép trong lãnh thổ CC (chưa xây xong: build_progress = 0.05)
    assert!(try_place_building(
        &mut engine,
        BuildingType::TurretTower,
        1500.0,
        1000.0
    ));
    let turret_id = engine.buildings.last().unwrap().id;

    // Điểm (1650, 1000) nằm ngoài 550px của CC (cách CC 650px), nhưng nằm trong 220px của tháp (cách tháp 150px).
    // Khi tháp CHƯA xây xong -> chưa tạo lãnh thổ -> KHÔNG được xây!
    assert_eq!(
        get_territory_owner_at(&engine, 1650.0, 1000.0),
        None
    );
    assert_eq!(
        validate_building_placement(&engine, Team::Player, BuildingType::PowerReactor, 1650.0, 1000.0),
        Err(BuildPlacementError::OutsideAlliedTerritory)
    );

    // Hoàn tất xây dựng tháp -> lãnh thổ nhỏ (220px) kích hoạt -> xây được!
    if let Some(t) = engine.buildings.iter_mut().find(|b| b.id == turret_id) {
        t.build_progress = 1.0;
        t.hp = t.max_hp;
    }
    assert_eq!(
        get_territory_owner_at(&engine, 1650.0, 1000.0),
        Some(engine.get_faction(Team::Player))
    );
    assert!(validate_building_placement(
        &engine,
        Team::Player,
        BuildingType::PowerReactor,
        1650.0,
        1000.0
    )
    .is_ok());

    // Phá hủy tháp -> vùng (1650, 1000) mất lãnh thổ trở về trung lập
    if let Some(t) = engine.buildings.iter_mut().find(|b| b.id == turret_id) {
        t.hp = 0.0;
    }
    cleanup_dead_buildings(&mut engine);
    assert_eq!(get_territory_owner_at(&engine, 1650.0, 1000.0), None);
    assert_eq!(
        validate_building_placement(&engine, Team::Player, BuildingType::PowerReactor, 1650.0, 1000.0),
        Err(BuildPlacementError::OutsideAlliedTerritory)
    );
}

#[test]
fn test_territory_perimeter_segments_meet_seamlessly_without_gaps() {
    let mut engine = GameEngine::new_headless();
    engine.buildings.clear();
    engine.camera.x = 1200.0;
    engine.camera.y = 1000.0;
    engine.camera.viewport_w = 2000.0;
    engine.camera.viewport_h = 2000.0;
    engine.camera.zoom = 1.0;

    let cfg = engine.config.clone();
    // Hai vòng tròn giao nhau: CC (1000, 1000, r=550) và Turret (1480, 1000, r=220)
    engine.buildings.push(cfg.create_building(
        1,
        Team::Player,
        BuildingType::CommandCenter,
        1000.0,
        1000.0,
        true,
    ));
    engine.buildings.push(cfg.create_building(
        2,
        Team::Player,
        BuildingType::TurretTower,
        1480.0,
        1000.0,
        true,
    ));
    // Tháp nằm trọn bên trong CC (1100, 1000, r=220) -> không được phát ra đoạn nào
    engine.buildings.push(cfg.create_building(
        3,
        Team::Player,
        BuildingType::SupplyDepot,
        1100.0,
        1000.0,
        true,
    ));

    let mut segments: Vec<([f32; 2], [f32; 2])> = Vec::new();
    crate::renderer::buildings::for_each_territory_perimeter_segment(
        &engine,
        |_team_idx, p1, p2| {
            segments.push((p1, p2));
        },
    );

    assert!(!segments.is_empty());

    // Mọi đỉnh đầu/cuối phải xuất hiện với bậc chẵn (tạo thành chu trình khép kín không đứt nét)
    for (i, &(p1, p2)) in segments.iter().enumerate() {
        let mut p1_matches = 0usize;
        let mut p2_matches = 0usize;
        for (j, &(q1, q2)) in segments.iter().enumerate() {
            if i == j {
                continue;
            }
            if (p1[0] - q1[0]).hypot(p1[1] - q1[1]) < 1e-2
                || (p1[0] - q2[0]).hypot(p1[1] - q2[1]) < 1e-2
            {
                p1_matches += 1;
            }
            if (p2[0] - q1[0]).hypot(p2[1] - q1[1]) < 1e-2
                || (p2[0] - q2[0]).hypot(p2[1] - q2[1]) < 1e-2
            {
                p2_matches += 1;
            }
        }
        assert!(
            p1_matches >= 1 && p2_matches >= 1,
            "Segment {:?} -> {:?} has dangling endpoint (matches: {}, {})",
            p1,
            p2,
            p1_matches,
            p2_matches
        );
    }
}

fn unlock_all_19_techs(tech: &mut TechTreeState) {
    tech.focused_laser = true;
    tech.energy_shielding = true;
    tech.dark_matter_rockets = true;
    tech.titan_alloy_plating = true;
    tech.celestial_flying_swords = true;
    tech.golden_bell_shield = true;
    tech.corrosive_curse = true;
    tech.void_cataclysm = true;
    tech.primeval_scales = true;
    tech.behemoth_mutation = true;
    tech.acid_banelings = true;
    tech.hive_proliferation = true;
    tech.optical_drills = true;
    tech.overcharged_reactors = true;
    tech.fortified_blueprints = true;
    tech.magnetic_rounds = true;
    tech.exo_boosters = true;
    tech.superheated_blades = true;
    tech.overload_strike = true;
}

#[test]
fn test_choose_specialization_requires_full_tree_and_exclusive() {
    use crate::resources::SpecializationPath;
    let mut tech = TechTreeState::default();
    assert!(!is_full_tech_tree_unlocked(&tech));
    assert!(!process_choose_specialization(&mut tech, SpecializationPath::Science));

    unlock_all_19_techs(&mut tech);
    assert!(is_full_tech_tree_unlocked(&tech));
    assert!(process_choose_specialization(&mut tech, SpecializationPath::Science));
    assert_eq!(tech.chosen_specialization, Some(SpecializationPath::Science));

    // Chỉ được chọn 1 trong 3: 2 nhánh còn lại bị khóa vĩnh viễn
    assert!(!process_choose_specialization(&mut tech, SpecializationPath::Magic));
    assert!(!process_choose_specialization(&mut tech, SpecializationPath::Monster));
    assert_eq!(tech.chosen_specialization, Some(SpecializationPath::Science));
}

#[test]
fn test_warship_movable_rocket_and_free_science_squad_spawn() {
    use crate::resources::SpecializationPath;
    let mut engine = GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    unlock_all_19_techs(&mut engine.player_tech);
    assert!(process_choose_specialization(
        &mut engine.player_tech,
        SpecializationPath::Science
    ));
    engine.player_eco.minerals = 0.0;
    engine.player_eco.energy = 0.0;
    engine.player_eco.supply = 0;
    engine.player_eco.max_supply = 10;

    let mut warship = engine.config.create_building(
        1,
        Team::Player,
        BuildingType::Warship,
        600.0,
        600.0,
        true,
    );
    warship.order = UnitOrder::MoveTo { x: 900.0, y: 600.0 };
    warship.spawn_timer = engine.config.specialization.warship_spawn_interval - 0.05;
    engine.buildings.push(warship);

    // Chạy 0.2s để Warship di chuyển và kích hoạt chu kỳ đẻ quân (6/10 supply)
    update_buildings(&mut engine, 0.2);

    assert!(engine.buildings[0].x > 600.0, "Warship phải di chuyển được");
    assert_eq!(
        engine
            .config
            .get_building_territory_radius(BuildingType::Warship),
        0.0
    );

    let vanguards = engine
        .units
        .iter()
        .filter(|u| u.unit_type == UnitType::Vanguard)
        .count();
    let lasers = engine
        .units
        .iter()
        .filter(|u| u.unit_type == UnitType::LaserMarksman)
        .count();
    let rockets = engine
        .units
        .iter()
        .filter(|u| u.unit_type == UnitType::DarkRocketeer)
        .count();
    assert_eq!(vanguards, 2);
    assert_eq!(lasers, 2);
    assert_eq!(rockets, 2);
    assert_eq!(engine.units.len(), 6);

    // Đẩy giới hạn supply về bằng số quân hiện tại (6/6) -> chu kỳ kế tiếp không được vượt supply
    engine.player_eco.max_supply = 6;
    engine.player_eco.supply = 6;
    engine.buildings[0].spawn_timer = engine.config.specialization.warship_spawn_interval - 0.05;
    update_buildings(&mut engine, 0.2);
    assert_eq!(
        engine.units.len(),
        6,
        "Warship không được phép sinh thêm lính vượt quá giới hạn Supply"
    );

    // Cho phép hở 2 chỗ trống (6/8) -> chỉ được sinh thêm tối đa 2 lính
    engine.player_eco.max_supply = 8;
    update_buildings(&mut engine, 0.2);
    assert_eq!(
        engine.units.len(),
        8,
        "Warship chỉ được sinh vừa đủ tới giới hạn Supply tối đa"
    );
}

#[test]
fn test_laser_artillery_movable_shield_and_ramping_laser() {
    use crate::resources::SpecializationPath;
    let mut engine = GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.projectiles.clear();
    unlock_all_19_techs(&mut engine.player_tech);
    process_choose_specialization(&mut engine.player_tech, SpecializationPath::Science);

    let mut tank = engine.config.create_building(
        1,
        Team::Player,
        BuildingType::LaserArtillery,
        500.0,
        500.0,
        true,
    );
    assert_eq!(tank.max_shield, 300.0);
    assert_eq!(tank.shield, 300.0);
    assert_eq!(
        engine
            .config
            .get_building_territory_radius(BuildingType::LaserArtillery),
        0.0
    );

    // Kiểm tra khiên hấp thụ sát thương & tự hồi sau 5s
    apply_damage_to_building(&mut tank, 200.0);
    assert_eq!(tank.shield, 100.0);
    assert_eq!(tank.hp, tank.max_hp);

    let mut enemy = engine
        .config
        .create_unit(2, Team::Enemy, UnitType::BehemothTitan, 650.0, 500.0);
    enemy.hp = 2000.0;
    enemy.max_hp = 2000.0;
    engine.units.push(enemy);

    tank.order = UnitOrder::AttackTarget {
        target_id: 2,
        is_building: false,
    };
    engine.buildings.push(tank);

    for _ in 0..5 {
        update_buildings(&mut engine, 0.25);
        update_projectiles(&mut engine, 0.05);
    }
    assert!(engine.buildings[0].laser_stacks >= 2, "LaserArtillery phải tích stack tia laser");
}

#[test]
fn test_forbidden_warlock_evolution_and_forbidden_spell() {
    use crate::resources::SpecializationPath;
    let mut engine = GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.magic_circles.clear();
    engine.config.specialization.forbidden_warlock_evolve_chance = 1.0;

    unlock_all_19_techs(&mut engine.player_tech);
    process_choose_specialization(&mut engine.player_tech, SpecializationPath::Magic);

    let warlock = engine
        .config
        .create_unit(10, Team::Player, UnitType::VoidWarlock, 200.0, 200.0);
    engine.units.push(warlock);

    let mut target = engine
        .config
        .create_unit(11, Team::Enemy, UnitType::Rifleman, 260.0, 200.0);
    target.hp = 1.0;
    engine.units.push(target);

    engine.magic_circles.push(MagicCircle {
        id: 50,
        team: Team::Player,
        x: 260.0,
        y: 200.0,
        radius: 75.0,
        lifetime: 5.0,
        max_lifetime: 5.0,
        tick_timer: 0.0,
        damage_pct_per_sec: 0.10,
        damage_type: DamageType::Arcane,
        caster_id: Some(10),
        is_forbidden: false,
    });

    update_magic_circles(&mut engine, 0.5);
    let evolved = engine
        .units
        .iter()
        .find(|u| u.id == 10)
        .expect("Warlock phải còn sống");
    assert_eq!(evolved.unit_type, UnitType::ForbiddenWarlock);
    assert!(evolved.attack_range > 125.0);

    // Kiểm tra Cấm Chú Ma Pháp: niệm 2s -> nổ 50% MaxHP + vòng 10%/s trong 5s
    let mut boss = engine
        .config
        .create_unit(12, Team::Enemy, UnitType::BehemothTitan, 350.0, 200.0);
    boss.max_hp = 1000.0;
    boss.hp = 1000.0;
    boss.resistances = Resistances::default();
    engine.units.push(boss);

    if let Some(fw) = engine.units.iter_mut().find(|u| u.id == 10) {
        fw.order = UnitOrder::AttackTarget {
            target_id: 12,
            is_building: false,
        };
    }

    // Bước 1: bắt đầu niệm phép (cast_timer = 2.0s)
    update_units(&mut engine, 0.1);
    assert!(engine.units.iter().find(|u| u.id == 10).unwrap().cast_timer > 0.0);
    assert_eq!(engine.units.iter().find(|u| u.id == 12).unwrap().hp, 1000.0);

    // Bước 2: chạy hết 2.0s niệm phép -> nổ 50% MaxHP (còn <= 500 HP) + tạo vòng cấm chú 5s (radius > 75)
    for _ in 0..20 {
        update_units(&mut engine, 0.1);
    }
    let boss_after = engine.units.iter().find(|u| u.id == 12).unwrap();
    assert!(boss_after.hp <= 500.0, "Nổ tức thì 50% MaxHP");
    let f_circle = engine
        .magic_circles
        .iter()
        .find(|c| c.is_forbidden)
        .expect("Phải triệu hồi vòng cấm chú");
    assert!(f_circle.radius > 75.0);
    assert_eq!(f_circle.damage_pct_per_sec, 0.10);
}

#[test]
fn test_taoist_swordmaster_cultivation_realms() {
    use crate::resources::SpecializationPath;
    let mut engine = GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.projectiles.clear();
    engine.config.specialization.swordmaster_breakthrough_chance = 1.0;

    unlock_all_19_techs(&mut engine.player_tech);
    process_choose_specialization(&mut engine.player_tech, SpecializationPath::Magic);

    let mut sm = engine.config.create_unit(
        20,
        Team::Player,
        UnitType::TaoistSwordmaster,
        200.0,
        200.0,
    );
    sm.flying_swords = 0;
    engine.units.push(sm);

    // Tiêu diệt 3 kẻ địch liên tiếp -> tăng tu vi 0 -> 1 (Nguyên Anh) -> 2 (Hóa Thần) -> 3 (Độ Kiếp)
    for k in 0..3u32 {
        let mut e = engine
            .config
            .create_unit(30 + k, Team::Enemy, UnitType::Rifleman, 250.0, 200.0);
        e.hp = 1.0;
        engine.units.push(e);
        engine.projectiles.push(Projectile {
            id: 100 + k,
            team: Team::Player,
            x: 250.0,
            y: 200.0,
            prev_x: 250.0,
            prev_y: 200.0,
            target_x: 250.0,
            target_y: 200.0,
            speed: 1100.0,
            damage: 50.0,
            damage_type: DamageType::Arcane,
            aoe_radius: 0.0,
            is_laser: false,
            lifetime: 0.0,
            is_melee: false,
            building_damage_mult: 1.0,
            visual: ProjectileVisual::FlyingSword,
            angle: 0.0,
            shooter_id: Some(20),
            is_returning: false,
        });
        update_projectiles(&mut engine, 0.05);
    }

    assert_eq!(engine.units[0].unit_type, UnitType::SwordmasterTribulation);
    assert_eq!(engine.units[0].cultivation_realm, 3);
    assert_eq!(engine.units[0].attack_damage, 52.0);
    engine.projectiles.clear();
    engine.units[0].flying_swords = 0;
    // Ở Độ Kiếp: mỗi 1s sạc 4 kiếm, tối đa 10 kiếm
    update_units(&mut engine, 1.05);
    assert_eq!(engine.units[0].flying_swords, 4);
    update_units(&mut engine, 1.05);
    update_units(&mut engine, 1.05);
    assert_eq!(engine.units[0].flying_swords, 10);

    // Kiểm tra swordmaster_immortal_body áp dụng +25% Max HP khi đột phá lên Nguyên Anh
    engine.player_tech.swordmaster_immortal_body = true;
    let mut sm2 = engine.config.create_unit(
        200,
        Team::Player,
        UnitType::TaoistSwordmaster,
        200.0,
        200.0,
    );
    sm2.flying_swords = 5;
    engine.units.push(sm2);
    let mut e2 = engine
        .config
        .create_unit(201, Team::Enemy, UnitType::Rifleman, 260.0, 200.0);
    e2.hp = 1.0;
    engine.units.push(e2);
    engine.projectiles.push(Projectile {
        id: 250,
        team: Team::Player,
        x: 260.0,
        y: 200.0,
        prev_x: 260.0,
        prev_y: 200.0,
        target_x: 260.0,
        target_y: 200.0,
        speed: 1100.0,
        damage: 50.0,
        damage_type: DamageType::Arcane,
        aoe_radius: 0.0,
        is_laser: false,
        lifetime: 0.0,
        is_melee: false,
        building_damage_mult: 1.0,
        visual: ProjectileVisual::FlyingSword,
        angle: 0.0,
        shooter_id: Some(200),
        is_returning: false,
    });
    update_projectiles(&mut engine, 0.05);
    let sm2_after = engine.units.iter().find(|u| u.id == 200).unwrap();
    assert_eq!(sm2_after.unit_type, UnitType::SwordmasterNascentSoul);
    assert!((sm2_after.max_hp - 210.0 * 1.25).abs() < 0.01);
}

#[test]
fn test_taoist_swordmaster_sword_return_by_realm() {
    let mut engine = GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.projectiles.clear();

    // Kiểm tra tỉ lệ mặc định theo 4 cảnh giới: 0% / 30% / 40% / 50%
    assert_eq!(
        engine.config.specialization.swordmaster_sword_return_chance,
        [0.0, 0.30, 0.40, 0.50]
    );

    // 1. Base TaoistSwordmaster (tu vi 0): tỉ lệ 0% -> không bao giờ quay về
    let mut base_sm = engine.config.create_unit(
        1,
        Team::Player,
        UnitType::TaoistSwordmaster,
        100.0,
        200.0,
    );
    base_sm.flying_swords = 3;
    engine.units.push(base_sm);

    let mut target1 = engine
        .config
        .create_unit(2, Team::Enemy, UnitType::BehemothTitan, 200.0, 200.0);
    target1.hp = 500.0;
    engine.units.push(target1);

    engine.projectiles.push(Projectile {
        id: 10,
        team: Team::Player,
        x: 200.0,
        y: 200.0,
        prev_x: 200.0,
        prev_y: 200.0,
        target_x: 200.0,
        target_y: 200.0,
        speed: 1100.0,
        damage: 40.0,
        damage_type: DamageType::Arcane,
        aoe_radius: 0.0,
        is_laser: false,
        lifetime: 1.0,
        is_melee: false,
        building_damage_mult: 1.0,
        visual: ProjectileVisual::FlyingSword,
        angle: 0.0,
        shooter_id: Some(1),
        is_returning: false,
    });
    update_projectiles(&mut engine, 0.05);
    assert!(engine.projectiles.is_empty());
    assert_eq!(engine.units[0].flying_swords, 3);

    // 2. Sau khi tăng tu vi (Nguyên Anh / Hóa Thần / Độ Kiếp): kiếm khí quay trở về để đánh tiếp
    engine.config.specialization.swordmaster_sword_return_chance = [0.0, 1.0, 1.0, 1.0];
    let mut nascent = engine.config.create_unit(
        3,
        Team::Player,
        UnitType::SwordmasterNascentSoul,
        100.0,
        300.0,
    );
    nascent.flying_swords = 4;
    engine.units.push(nascent);

    let mut target2 = engine
        .config
        .create_unit(4, Team::Enemy, UnitType::BehemothTitan, 200.0, 300.0);
    target2.hp = 500.0;
    engine.units.push(target2);

    engine.projectiles.push(Projectile {
        id: 11,
        team: Team::Player,
        x: 200.0,
        y: 300.0,
        prev_x: 200.0,
        prev_y: 300.0,
        target_x: 200.0,
        target_y: 300.0,
        speed: 1100.0,
        damage: 44.0,
        damage_type: DamageType::Arcane,
        aoe_radius: 0.0,
        is_laser: false,
        lifetime: 1.0,
        is_melee: false,
        building_damage_mult: 1.0,
        visual: ProjectileVisual::FlyingSword,
        angle: 0.0,
        shooter_id: Some(3),
        is_returning: false,
    });

    // Tick 1: Đánh trúng địch -> chuyển sang trạng thái quay trở về
    update_projectiles(&mut engine, 0.05);
    assert_eq!(engine.projectiles.len(), 1);
    assert!(engine.projectiles[0].is_returning);
    let hp_after_hit = engine.units.iter().find(|u| u.id == 4).unwrap().hp;
    assert!(hp_after_hit < 500.0);

    // Tick 2..4: Kiếm khí bay về tới chủ nhân -> cộng lại flying_swords để đánh tiếp, không gây sát thương lại khi đang về
    for _ in 0..4 {
        update_projectiles(&mut engine, 0.05);
    }
    assert!(engine.projectiles.is_empty());
    let sm_after = engine.units.iter().find(|u| u.id == 3).unwrap();
    assert_eq!(sm_after.flying_swords, 5);
    let hp_after_return = engine.units.iter().find(|u| u.id == 4).unwrap().hp;
    assert!((hp_after_return - hp_after_hit).abs() < 0.001);
}

#[test]
fn test_super_titan_random_spawn_damage_cap_and_tremors() {
    use crate::resources::SpecializationPath;
    let mut engine = GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.config.specialization.super_titan_spawn_chance = 1.0;

    unlock_all_19_techs(&mut engine.player_tech);
    process_choose_specialization(&mut engine.player_tech, SpecializationPath::Monster);

    let mut barracks = engine.config.create_building(
        1,
        Team::Player,
        BuildingType::Barracks,
        400.0,
        400.0,
        true,
    );
    barracks.training_queue.push(UnitType::BehemothTitan);
    barracks.training_timer = 19.95;
    engine.buildings.push(barracks);

    update_buildings(&mut engine, 0.1);
    let st = engine
        .units
        .iter()
        .find(|u| u.unit_type == UnitType::SuperTitan)
        .expect("BehemothTitan phải biến dị thành SuperTitan khi chance = 1.0");
    let st_max_hp = st.max_hp;

    // 1. Sát thương nhận tối đa mỗi lần không vượt quá 5% MaxHP
    let st_mut = engine.units.iter_mut().find(|u| u.unit_type == UnitType::SuperTitan).unwrap();
    apply_damage_to_unit_with_cap(st_mut, 9999.0, 0.05);
    assert!(
        (st_mut.max_hp - st_mut.hp) <= st_max_hp * 0.05 + 0.01,
        "SuperTitan chỉ mất tối đa 5% MaxHP mỗi đòn"
    );

    // 2. Khi di chuyển gây chấn động AoE lên kẻ địch xung quanh
    st_mut.order = UnitOrder::MoveTo { x: 900.0, y: 400.0 };
    st_mut.tremor_timer = 0.55;
    let st_x = st_mut.x;
    let st_y = st_mut.y;
    let enemy = engine
        .config
        .create_unit(99, Team::Enemy, UnitType::Rifleman, st_x + 30.0, st_y);
    let e_hp_before = enemy.hp;
    engine.units.push(enemy);

    update_units(&mut engine, 0.1);
    let e_after = engine.units.iter().find(|u| u.id == 99).unwrap();
    assert!(e_after.hp < e_hp_before, "Chấn động khi di chuyển phải gây sát thương địch xung quanh");
}

#[test]
fn test_brood_queen_barracks_train_no_attack_spawns_baneling() {
    use crate::resources::SpecializationPath;
    let mut engine = GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    assert!(!crate::autoplay::can_train_unit(
        &engine.player_tech,
        UnitType::BroodQueen
    ));

    unlock_all_19_techs(&mut engine.player_tech);
    process_choose_specialization(&mut engine.player_tech, SpecializationPath::Monster);
    assert!(crate::autoplay::can_train_unit(
        &engine.player_tech,
        UnitType::BroodQueen
    ));

    assert!(
        (engine.config.specialization.brood_queen_spawn_interval - 6.0).abs() < 1e-4,
        "Thời gian đẻ bọ gốc của BroodQueen mặc định là 6.0s"
    );
    engine.player_eco.supply = 1;
    engine.player_eco.max_supply = 2;

    let mut queen = engine
        .config
        .create_unit(1, Team::Player, UnitType::BroodQueen, 500.0, 500.0);
    assert_eq!(queen.attack_damage, 0.0);
    queen.spawn_timer = engine.config.specialization.brood_queen_spawn_interval - 0.05;
    engine.units.push(queen);

    update_units(&mut engine, 0.1);
    assert_eq!(
        engine
            .units
            .iter()
            .filter(|u| u.unit_type == UnitType::AcidBaneling)
            .count(),
        1,
        "BroodQueen đẻ AcidBaneling khi còn chỗ trống trong giới hạn Supply"
    );

    // Đã chạm giới hạn Supply (2/2) -> chu kỳ tiếp theo không được đẻ vượt quá max_supply
    engine.units[0].spawn_timer = engine.config.specialization.brood_queen_spawn_interval - 0.05;
    update_units(&mut engine, 0.1);
    assert_eq!(
        engine
            .units
            .iter()
            .filter(|u| u.unit_type == UnitType::AcidBaneling)
            .count(),
        1,
        "BroodQueen không được phép đẻ AcidBaneling vượt quá giới hạn Supply"
    );
}

#[test]
fn test_extended_specialization_tech_gating_and_science_effects() {
    use crate::resources::SpecializationPath;
    let mut engine = GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.player_eco.minerals = 5000.0;
    engine.player_eco.energy = 5000.0;

    // 1. Chưa chọn hướng chuyên hóa -> không thể nâng công nghệ mở rộng
    assert!(!process_start_research(
        &mut engine.player_tech,
        &mut engine.player_eco,
        &engine.config,
        "warship_rapid_deploy",
    ));

    unlock_all_19_techs(&mut engine.player_tech);
    assert!(is_full_tech_tree_unlocked(&engine.player_tech));
    assert!(process_choose_specialization(
        &mut engine.player_tech,
        SpecializationPath::Science
    ));

    // 2. Hướng khác bị khóa vĩnh viễn
    assert!(!process_start_research(
        &mut engine.player_tech,
        &mut engine.player_eco,
        &engine.config,
        "forbidden_awakening",
    ));
    assert!(!process_start_research(
        &mut engine.player_tech,
        &mut engine.player_eco,
        &engine.config,
        "titan_swift_stride",
    ));

    // 3. Đặt Warship trước khi hoàn tất tech -> HP và spawn tốc độ phải tăng theo
    let mut warship =
        engine
            .config
            .create_building(1, Team::Player, BuildingType::Warship, 300.0, 300.0, true);
    let base_hp = warship.max_hp;
    warship.spawn_timer = (engine.config.specialization.warship_spawn_interval * 0.65) - 0.05;
    engine.buildings.push(warship);

    for tech_id in [
        "warship_rapid_deploy",
        "warship_reinforced_hull",
        "warship_heavy_ordnance",
        "laser_artillery_rapid_assembly",
        "turret_long_range_optics",
    ] {
        assert!(process_start_research(
            &mut engine.player_tech,
            &mut engine.player_eco,
            &engine.config,
            tech_id,
        ));
        let completed = process_update_tech_research(
            Team::Player,
            &mut engine.player_tech,
            &mut engine.buildings,
            &mut engine.units,
            &engine.config,
            30.0,
        );
        assert_eq!(completed, vec![tech_id.to_string()]);
    }
    assert!(engine.player_tech.warship_rapid_deploy);
    assert!(engine.player_tech.warship_reinforced_hull);
    assert!(engine.player_tech.warship_heavy_ordnance);
    assert!(engine.player_tech.laser_artillery_rapid_assembly);
    assert!(engine.player_tech.turret_long_range_optics);

    // HP Warship tăng +40%
    assert!(
        (engine.buildings[0].max_hp - base_hp * 1.40).abs() < 0.1,
        "Warship HP phải tăng 40%"
    );

    // LaserArtillery xây nhanh gấp đôi (-50% thời gian xây dựng)
    let mut laser_tank = engine.config.create_building(
        2,
        Team::Player,
        BuildingType::LaserArtillery,
        350.0,
        350.0,
        false,
    );
    laser_tank.build_progress = 0.05;
    engine.buildings.push(laser_tank);

    // TurretTower tăng +40% tầm bắn (250 -> 350), bắn trúng mục tiêu ở khoảng cách 320px
    let mut turret = engine.config.create_building(
        3,
        Team::Player,
        BuildingType::TurretTower,
        500.0,
        500.0,
        true,
    );
    turret.current_cooldown = 0.0;
    engine.buildings.push(turret);

    let target = engine
        .config
        .create_unit(99, Team::Enemy, UnitType::Rifleman, 820.0, 500.0);
    engine.units.push(target);

    // Warship triển khai quân nhanh hơn (-35% thời gian) + LaserArtillery tăng tiến độ x2 + Turret bắn xa 320px
    update_buildings(&mut engine, 1.0);
    assert!(
        engine.units.len() >= 6,
        "Warship phải tự sản xuất đội lính nhanh hơn sau nâng cấp Triển Khai Thần Tốc"
    );
    let lt_progress = engine
        .buildings
        .iter()
        .find(|b| b.id == 2)
        .unwrap()
        .build_progress;
    let expected_lt = 0.05 + crate::config::BUILD_SPEED_BASE * 1.0 * 2.0;
    assert!(
        (lt_progress - expected_lt).abs() < 0.001,
        "LaserArtillery phải xây nhanh gấp 2x (got {}, expected {})",
        lt_progress,
        expected_lt
    );
    assert!(
        !engine.projectiles.is_empty(),
        "TurretTower sau khi nâng tầm bắn +40% (350px) phải bắn được địch ở khoảng cách 320px"
    );
}

#[test]
fn test_extended_magic_and_monster_effects() {
    use crate::resources::SpecializationPath;
    // Test Magic extended techs: mage_arcane_barrier dùng chung cho VoidWarlock, ForbiddenWarlock & Sage + thăng cấp Hiền Giả
    let mut m_engine = GameEngine::new_headless();
    m_engine.units.clear();
    m_engine.buildings.clear();
    m_engine.magic_circles.clear();
    m_engine.config.specialization.sage_evolve_chance = 1.0;

    unlock_all_19_techs(&mut m_engine.player_tech);
    process_choose_specialization(&mut m_engine.player_tech, SpecializationPath::Magic);
    m_engine.player_tech.forbidden_awakening = true;
    m_engine.player_tech.mage_arcane_barrier = true;
    m_engine.player_tech.swordmaster_enlightenment = true;
    m_engine.player_tech.swordmaster_immortal_body = true;

    // 1. Class Pháp Sư (VoidWarlock, ForbiddenWarlock, Sage) cùng hưởng nâng cấp giáp ảo 120
    let mut vw = m_engine
        .config
        .create_unit(1, Team::Player, UnitType::VoidWarlock, 250.0, 300.0);
    crate::simulation::apply_tech_bonuses_to_unit(&mut vw, &m_engine.player_tech);
    assert_eq!(vw.max_shield, 120.0);
    assert_eq!(vw.shield, 120.0);

    let mut fw = m_engine
        .config
        .create_unit(2, Team::Player, UnitType::ForbiddenWarlock, 300.0, 300.0);
    crate::simulation::apply_tech_bonuses_to_unit(&mut fw, &m_engine.player_tech);
    assert_eq!(fw.max_shield, 120.0);
    fw.shield = 0.0;
    fw.shield_timer = 4.95;
    fw.current_cooldown = 0.0;
    fw.order = UnitOrder::AttackTarget {
        target_id: 3,
        is_building: false,
    };

    let enemy = m_engine
        .config
        .create_unit(3, Team::Enemy, UnitType::Rifleman, 360.0, 300.0);
    m_engine.units.push(fw);
    m_engine.units.push(enemy);
    update_units(&mut m_engine, 0.1);
    assert_eq!(
        m_engine.units[0].shield, 120.0,
        "Linh Giáp Pháp Sư phải hồi phục giáp ảo 120 cho Cấm Chú Pháp Sư"
    );
    assert!(
        (m_engine.units[0].cast_timer - 2.0).abs() < 0.05,
        "Không còn Tức Niệm Chân Ngôn, Cấm Chú Pháp Sư niệm đủ 2.0s"
    );

    // 2. Cấm Chú Pháp Sư dùng Cấm Chú phá hủy công trình -> thăng cấp thành Hiền Giả (Sage)
    let mut weak_building = m_engine.config.create_building(
        10,
        Team::Enemy,
        BuildingType::SupplyDepot,
        420.0,
        300.0,
        true,
    );
    weak_building.hp = 1.0;
    m_engine.buildings.push(weak_building);
    apply_instant_aoe_damage(
        &mut m_engine,
        Team::Player,
        420.0,
        300.0,
        125.0,
        0.0,
        0.50,
        DamageType::Arcane,
        Some(2),
    );
    let sage = m_engine
        .units
        .iter()
        .find(|u| u.id == 2)
        .expect("Cấm Chú Pháp Sư vẫn tồn tại");
    assert_eq!(
        sage.unit_type,
        UnitType::Sage,
        "Dùng Cấm Chú phá hủy công trình phải thăng cấp thành Hiền Giả"
    );
    assert_eq!(
        sage.max_shield, 120.0,
        "Hiền Giả dùng chung nâng cấp giáp ảo của class Pháp Sư"
    );

    // 3. Hiền Giả dùng Cấm Chú TỨC THÌ không cần niệm phép (cast_timer == 0.0)
    m_engine.magic_circles.clear();
    let mut boss = m_engine
        .config
        .create_unit(4, Team::Enemy, UnitType::BehemothTitan, 460.0, 300.0);
    boss.max_hp = 1000.0;
    boss.hp = 1000.0;
    boss.resistances = Resistances::default();
    m_engine.units.push(boss);

    let sage_mut = m_engine.units.iter_mut().find(|u| u.id == 2).unwrap();
    sage_mut.current_cooldown = 0.0;
    sage_mut.order = UnitOrder::AttackTarget {
        target_id: 4,
        is_building: false,
    };
    update_units(&mut m_engine, 0.05);

    let sage_after = m_engine.units.iter().find(|u| u.id == 2).unwrap();
    assert_eq!(
        sage_after.cast_timer, 0.0,
        "Hiền Giả thi triển Cấm Chú tức thì không cần niệm phép"
    );
    assert!(
        m_engine.magic_circles.iter().any(|c| c.is_forbidden),
        "Hiền Giả phải tạo ngay vòng ma thuật Cấm Chú sau 1 tick"
    );
    let boss_after = m_engine.units.iter().find(|u| u.id == 4).unwrap();
    assert!(
        boss_after.hp <= 500.01,
        "Cấm Chú tức thì của Hiền Giả phải nổ 50% MaxHP ngay lập tức (hp={})",
        boss_after.hp
    );

    // Test Monster extended techs
    let mut z_engine = GameEngine::new_headless();
    z_engine.units.clear();
    z_engine.buildings.clear();
    unlock_all_19_techs(&mut z_engine.player_tech);
    process_choose_specialization(&mut z_engine.player_tech, SpecializationPath::Monster);
    z_engine.player_tech.super_titan_colossus = true;
    z_engine.player_tech.super_titan_earthshaker = true;
    z_engine.player_tech.titan_swift_stride = true;
    z_engine.player_tech.queen_carapace = true;
    z_engine.player_tech.queen_rapid_spawning = true;

    let mut st = z_engine
        .config
        .create_unit(10, Team::Player, UnitType::SuperTitan, 400.0, 400.0);
    let st_base_hp = st.max_hp;
    let st_base_spd = st.speed;
    crate::simulation::apply_tech_bonuses_to_unit(&mut st, &z_engine.player_tech);
    assert!((st.max_hp - st_base_hp * 1.40).abs() < 0.1);
    assert!((st.speed - st_base_spd * 1.25 * 1.35).abs() < 0.1);

    let mut queen = z_engine
        .config
        .create_unit(11, Team::Player, UnitType::BroodQueen, 450.0, 400.0);
    let q_base_hp = queen.max_hp;
    crate::simulation::apply_tech_bonuses_to_unit(&mut queen, &z_engine.player_tech);
    assert!((queen.max_hp - q_base_hp * 1.45).abs() < 0.1);
    queen.spawn_timer = z_engine.config.specialization.brood_queen_spawn_interval * 0.65 - 0.05;
    z_engine.units.push(queen);
    update_units(&mut z_engine, 0.1);
    assert_eq!(
        z_engine
            .units
            .iter()
            .filter(|u| u.unit_type == UnitType::AcidBaneling)
            .count(),
        1,
        "BroodQueen nâng cấp Ổ Ấp Siêu Tốc phải sinh bọ ở 65% thời gian gốc"
    );
}

#[test]
fn test_toggle_priority_extended_tech_requires_all_mandatory_base_prioritized() {
    use crate::bridge::ReactToEngineCommand;
    let mut engine = GameEngine::new_headless();

    // 1. Chưa ưu tiên / mở khóa đủ 19 tech bắt buộc -> không thể thêm tech mở rộng vào priority_techs
    engine
        .pending_commands
        .push_back(ReactToEngineCommand::TogglePriorityTech {
            tech_id: "warship_rapid_deploy".to_string(),
        });
    process_commands(&mut engine);
    assert!(
        engine.autoplay.config.priority_techs.is_empty(),
        "Không được phép ưu tiên tech mở rộng trước khi ưu tiên xong các nhánh bắt buộc"
    );

    // 2. Chọn ưu tiên cho đủ 19 tech bắt buộc
    for &base_id in &crate::autoplay::ALL_TECH_IDS {
        engine
            .pending_commands
            .push_back(ReactToEngineCommand::TogglePriorityTech {
                tech_id: base_id.to_string(),
            });
    }
    process_commands(&mut engine);
    assert_eq!(engine.autoplay.config.priority_techs.len(), 19);

    // 3. Sau khi đã chọn ưu tiên xong các nhánh bắt buộc -> có thể chọn ưu tiên tech mở rộng
    engine
        .pending_commands
        .push_back(ReactToEngineCommand::TogglePriorityTech {
            tech_id: "warship_rapid_deploy".to_string(),
        });
    process_commands(&mut engine);
    assert!(
        engine
            .autoplay
            .config
            .priority_techs
            .iter()
            .any(|t| t == "warship_rapid_deploy"),
        "Phải chọn được ưu tiên tech mở rộng sau khi đã ưu tiên xong 19 tech bắt buộc"
    );

    // 4. Bỏ chọn ưu tiên 1 tech bắt buộc chưa mở khóa -> tech mở rộng cũng bị gỡ khỏi hàng đợi
    engine
        .pending_commands
        .push_back(ReactToEngineCommand::TogglePriorityTech {
            tech_id: "focused_laser".to_string(),
        });
    process_commands(&mut engine);
    assert!(
        !engine
            .autoplay
            .config
            .priority_techs
            .iter()
            .any(|t| t == "warship_rapid_deploy")
    );
}

#[test]
fn test_taoist_swordmaster_hp_regen_scales_with_realm() {
    let mut engine = GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.projectiles.clear();

    let rates = engine
        .config
        .specialization
        .swordmaster_hp_regen_pct_per_realm;
    assert!(
        rates[0] > 0.0 && rates[0] < rates[1] && rates[1] < rates[2] && rates[2] < rates[3],
        "Tỉ lệ hồi máu của Kiếm Tiên phải tăng dần theo tu vi"
    );

    let realms = [
        UnitType::TaoistSwordmaster,
        UnitType::SwordmasterNascentSoul,
        UnitType::SwordmasterSpiritSevering,
        UnitType::SwordmasterTribulation,
    ];
    let mut initial_hps = Vec::new();
    for (idx, &ut) in realms.iter().enumerate() {
        let mut u = engine.config.create_unit(
            (idx + 1) as u32,
            Team::Player,
            ut,
            200.0 + (idx as f32) * 120.0,
            200.0,
        );
        u.hp = u.max_hp * 0.25;
        initial_hps.push(u.hp);
        engine.units.push(u);
    }

    update_units(&mut engine, 1.0);

    let mut healed_amounts = Vec::new();
    for idx in 0..4 {
        let u = &engine.units[idx];
        let healed = u.hp - initial_hps[idx];
        let expected = u.max_hp * rates[idx];
        assert!(
            (healed - expected).abs() < 0.05,
            "Kiếm Tiên tu vi {} phải hồi {:.2} HP/s (thực tế {:.2})",
            idx,
            expected,
            healed
        );
        healed_amounts.push(healed);
    }

    assert!(
        healed_amounts[0] < healed_amounts[1]
            && healed_amounts[1] < healed_amounts[2]
            && healed_amounts[2] < healed_amounts[3],
        "Tu vi càng cao hồi máu càng nhanh: {:?}",
        healed_amounts
    );

    // Đảm bảo hồi máu không vượt quá max_hp
    update_units(&mut engine, 50.0);
    for u in &engine.units {
        assert!((u.hp - u.max_hp).abs() < 1e-4);
    }
}

#[test]
fn test_restart_and_start_sync_priority_techs_and_tech_state() {
    use crate::bridge::{EngineToReactEvent, ReactToEngineCommand};
    let mut engine = GameEngine::new_headless();
    engine.is_headless = false;

    engine
        .pending_commands
        .push_back(ReactToEngineCommand::TogglePriorityTech {
            tech_id: "focused_laser".to_string(),
        });
    process_commands(&mut engine);
    engine.outgoing_events.clear();
    assert!(!engine.tech_dirty);
    assert!(!engine.autoplay_dirty);

    // RestartGame phải đồng bộ lại cả tech_state lẫn autoplay_state (priority_techs)
    engine
        .pending_commands
        .push_back(ReactToEngineCommand::RestartGame);
    process_commands(&mut engine);

    let sync = engine.outgoing_events.iter().find_map(|ev| match ev {
        EngineToReactEvent::SyncState {
            tech_state,
            autoplay_state,
            ..
        } => Some((tech_state.clone(), autoplay_state.clone())),
        _ => None,
    });
    let (tech_json, autoplay_json) = sync.expect("RestartGame phải bắn SyncState");
    assert!(!tech_json.is_empty(), "RestartGame phải gửi tech_state");
    assert!(
        !autoplay_json.is_empty(),
        "RestartGame phải gửi autoplay_state"
    );
    let parsed: crate::autoplay::AutoPlayConfig =
        serde_json::from_str(&autoplay_json).expect("autoplay_state JSON hợp lệ");
    assert_eq!(parsed.priority_techs, vec!["focused_laser".to_string()]);

    // StartGame từ menu cũng phải đồng bộ lại cả tech_state và autoplay_state
    engine.outgoing_events.clear();
    engine
        .pending_commands
        .push_back(ReactToEngineCommand::StartGame {
            difficulty: "normal".to_string(),
            slots: vec![],
        });
    process_commands(&mut engine);

    let sync_start = engine.outgoing_events.iter().find_map(|ev| match ev {
        EngineToReactEvent::SyncState {
            tech_state,
            autoplay_state,
            ..
        } => Some((tech_state.clone(), autoplay_state.clone())),
        _ => None,
    });
    let (tech_json2, autoplay_json2) = sync_start.expect("StartGame phải bắn SyncState");
    assert!(!tech_json2.is_empty(), "StartGame phải gửi tech_state");
    assert!(
        !autoplay_json2.is_empty(),
        "StartGame phải gửi autoplay_state"
    );
}

#[test]
fn test_open_tech_tree_modal_syncs_autoplay_priority_techs() {
    use crate::bridge::{EngineToReactEvent, ReactToEngineCommand};
    let mut engine = GameEngine::new_headless();
    engine.is_headless = false;
    engine.camera.viewport_w = 1280.0;
    engine.camera.viewport_h = 720.0;

    engine
        .pending_commands
        .push_back(ReactToEngineCommand::TogglePriorityTech {
            tech_id: "dark_matter_rockets".to_string(),
        });
    process_commands(&mut engine);
    engine.outgoing_events.clear();
    assert!(!engine.tech_dirty);
    assert!(!engine.autoplay_dirty);

    // 1. Click nút Tech Tree [T] trên thanh HUD
    assert!(check_bevy_hud_click(&mut engine, 1280.0 - 150.0, 20.0));
    assert!(engine
        .outgoing_events
        .iter()
        .any(|ev| matches!(ev, EngineToReactEvent::OpenTechTreeModal)));
    let (_, autoplay_json) = engine
        .outgoing_events
        .iter()
        .find_map(|ev| match ev {
            EngineToReactEvent::SyncState {
                tech_state,
                autoplay_state,
                ..
            } => Some((tech_state.clone(), autoplay_state.clone())),
            _ => None,
        })
        .expect("Mở TechTree trên HUD phải bắn SyncState");
    assert!(
        !autoplay_json.is_empty(),
        "Mở TechTree trên HUD phải gửi kèm autoplay_state"
    );

    // 2. Nhấn phím KeyT
    engine.outgoing_events.clear();
    handle_hotkeys(&mut engine, "KeyT");
    assert!(engine
        .outgoing_events
        .iter()
        .any(|ev| matches!(ev, EngineToReactEvent::OpenTechTreeModal)));
    let (tech_json2, autoplay_json2) = engine
        .outgoing_events
        .iter()
        .find_map(|ev| match ev {
            EngineToReactEvent::SyncState {
                tech_state,
                autoplay_state,
                ..
            } => Some((tech_state.clone(), autoplay_state.clone())),
            _ => None,
        })
        .expect("KeyT phải bắn SyncState");
    assert!(!tech_json2.is_empty(), "KeyT phải gửi kèm tech_state");
    assert!(
        !autoplay_json2.is_empty(),
        "KeyT phải gửi kèm autoplay_state"
    );
}

#[test]
fn test_reset_autoplay_defaults_command_restores_default_config() {
    use crate::autoplay::{AutoCondition, AutoPlayConfig};
    use crate::bridge::{EngineToReactEvent, ReactToEngineCommand};

    let mut engine = GameEngine::new_headless();
    engine.is_headless = false;

    engine.autoplay.config.enabled = true;
    engine.autoplay.config.priority_techs.push("focused_laser".to_string());
    engine.autoplay.config.loops.truncate(1);
    engine.autoplay.config.loops[0].cards.clear();
    engine.autoplay_dirty = false;

    engine
        .pending_commands
        .push_back(ReactToEngineCommand::ResetAutoPlayDefaults);
    process_commands(&mut engine);

    let default_cfg = AutoPlayConfig::default();
    assert!(!engine.autoplay.config.enabled);
    assert!(engine.autoplay.config.priority_techs.is_empty());
    assert_eq!(engine.autoplay.config.loops.len(), default_cfg.loops.len());
    assert_eq!(
        engine.autoplay.config.loops[0].cards.len(),
        default_cfg.loops[0].cards.len()
    );

    let autoplay_json = engine
        .outgoing_events
        .iter()
        .find_map(|ev| match ev {
            EngineToReactEvent::SyncState { autoplay_state, .. } => Some(autoplay_state.clone()),
            _ => None,
        })
        .expect("ResetAutoPlayDefaults phải bắn SyncState");
    let synced: AutoPlayConfig = serde_json::from_str(&autoplay_json).unwrap();
    assert_eq!(synced.loops[0].cards.len(), 8);
    assert_eq!(
        synced.loops[0]
            .cards
            .iter()
            .find(|c| c.id == "card_prod_reactor")
            .unwrap()
            .conditions,
        vec![AutoCondition::BuildingCountLessThan {
            building_type: "PowerReactor".to_string(),
            count: 10
        }]
    );
    assert_eq!(
        synced.loops[1]
            .cards
            .iter()
            .find(|c| c.id == "card_mil_attack")
            .unwrap()
            .conditions,
        vec![AutoCondition::UnitCountGreaterThan {
            unit_type: "Combat".to_string(),
            count: 20
        }]
    );
}

#[test]
fn test_warship_spawned_units_follow_warship_pos_or_destination() {
    use crate::resources::SpecializationPath;
    let mut engine = GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    unlock_all_19_techs(&mut engine.player_tech);
    assert!(process_choose_specialization(
        &mut engine.player_tech,
        SpecializationPath::Science
    ));
    engine.player_eco.supply = 0;
    engine.player_eco.max_supply = 60;

    // 1. Warship đứng yên (Idle) -> lính mới sinh đi về vị trí Warship (600, 600)
    let mut ws = engine.config.create_building(
        10,
        Team::Player,
        BuildingType::Warship,
        600.0,
        600.0,
        true,
    );
    ws.rally_x = 120.0;
    ws.rally_y = 120.0;
    ws.order = UnitOrder::Idle;
    ws.spawn_timer = engine.config.specialization.warship_spawn_interval - 0.02;
    engine.buildings.push(ws);

    update_buildings(&mut engine, 0.05);
    assert!(!engine.units.is_empty());
    assert!((engine.buildings[0].rally_x - 600.0).abs() < 1.0);
    assert!((engine.buildings[0].rally_y - 600.0).abs() < 1.0);
    for u in &engine.units {
        assert_eq!(u.order, UnitOrder::MoveTo { x: 600.0, y: 600.0 });
    }

    // 2. Warship đang di chuyển (MoveTo) -> lính mới sinh đi về vị trí Warship cần đến (1200, 950)
    engine.units.clear();
    engine.player_eco.supply = 0;
    engine.buildings[0].order = UnitOrder::MoveTo { x: 1200.0, y: 950.0 };
    engine.buildings[0].spawn_timer = engine.config.specialization.warship_spawn_interval - 0.02;
    update_buildings(&mut engine, 0.05);
    assert!(!engine.units.is_empty());
    assert!((engine.buildings[0].rally_x - 1200.0).abs() < 1.0);
    assert!((engine.buildings[0].rally_y - 950.0).abs() < 1.0);
    for u in &engine.units {
        assert_eq!(u.order, UnitOrder::MoveTo { x: 1200.0, y: 950.0 });
    }

    // 3. Warship AttackTarget ngoài tầm bắn -> lính hướng tới mục tiêu; trong tầm -> hướng tới Warship
    engine.units.clear();
    engine.player_eco.supply = 0;
    let enemy_b = engine.config.create_building(
        99,
        Team::Enemy,
        BuildingType::TurretTower,
        2200.0,
        950.0,
        true,
    );
    engine.buildings.push(enemy_b);
    engine.buildings[0].order = UnitOrder::AttackTarget {
        target_id: 99,
        is_building: true,
    };
    engine.buildings[0].spawn_timer = engine.config.specialization.warship_spawn_interval - 0.02;
    update_buildings(&mut engine, 0.05);
    assert!(!engine.units.is_empty());
    assert!((engine.buildings[0].rally_x - 2200.0).abs() < 1.0);
    assert!((engine.buildings[0].rally_y - 950.0).abs() < 1.0);
    for u in &engine.units {
        assert_eq!(u.order, UnitOrder::MoveTo { x: 2200.0, y: 950.0 });
    }
}

#[test]
fn test_right_click_sets_rally_only_for_producers_and_emits_click_indicators() {
    let mut engine = GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.minerals.clear();
    engine.click_indicators.clear();

    let barracks = engine.config.create_building(
        1,
        Team::Player,
        BuildingType::Barracks,
        400.0,
        400.0,
        true,
    );
    let turret = engine.config.create_building(
        2,
        Team::Player,
        BuildingType::TurretTower,
        550.0,
        400.0,
        true,
    );
    let enemy_cc = engine.config.create_building(
        3,
        Team::Enemy,
        BuildingType::CommandCenter,
        1400.0,
        1400.0,
        true,
    );
    let unfinished = engine.config.create_building(
        4,
        Team::Player,
        BuildingType::SupplyDepot,
        650.0,
        400.0,
        false,
    );
    engine.buildings.extend([barracks, turret, enemy_cc, unfinished]);
    engine.minerals.push(MineralNode {
        id: 50,
        x: 750.0,
        y: 450.0,
        amount: 1000.0,
    });

    // 1. Chọn Barracks -> chuột phải đặt Rally Point + tạo hiệu ứng Rally
    engine.selected_building_id = Some(1);
    crate::simulation::input::issue_right_click_order(&mut engine, 900.0, 850.0);
    assert!((engine.buildings[0].rally_x - 900.0).abs() < 0.01);
    assert!((engine.buildings[0].rally_y - 850.0).abs() < 0.01);
    assert_eq!(
        engine.click_indicators.last().map(|c| c.kind),
        Some(ClickIndicatorKind::Rally)
    );

    // 2. Chọn TurretTower (không tạo lính) -> chuột phải không đổi rally và không phát hiệu ứng Rally
    let prev_len = engine.click_indicators.len();
    let old_turret_rally = (engine.buildings[1].rally_x, engine.buildings[1].rally_y);
    engine.selected_building_id = Some(2);
    crate::simulation::input::issue_right_click_order(&mut engine, 950.0, 900.0);
    assert_eq!(
        (engine.buildings[1].rally_x, engine.buildings[1].rally_y),
        old_turret_rally
    );
    assert_eq!(engine.click_indicators.len(), prev_len);

    // 3. Chọn lính chiến đấu -> click vào gần mỏ khoáng vẫn di chuyển (Move), click nhà địch -> Attack
    let rifleman = engine
        .config
        .create_unit(10, Team::Player, UnitType::Rifleman, 300.0, 300.0);
    let eng = engine
        .config
        .create_unit(11, Team::Player, UnitType::Engineer, 320.0, 300.0);
    engine.units.extend([rifleman, eng]);

    engine.selected_building_id = None;
    engine.selected_unit_ids = vec![10];
    crate::simulation::input::issue_right_click_order(&mut engine, 750.0, 450.0);
    assert_eq!(
        engine.click_indicators.last().map(|c| c.kind),
        Some(ClickIndicatorKind::Move)
    );
    assert!(matches!(engine.units[0].order, UnitOrder::MoveTo { .. }));

    crate::simulation::input::issue_right_click_order(&mut engine, 1400.0, 1400.0);
    assert_eq!(
        engine.click_indicators.last().map(|c| c.kind),
        Some(ClickIndicatorKind::Attack)
    );
    assert_eq!(
        engine.units[0].order,
        UnitOrder::AttackTarget {
            target_id: 3,
            is_building: true
        }
    );

    // 4. Chọn Kỹ sư -> click mỏ khoáng -> Harvest, click nhà đang xây -> Build
    engine.selected_unit_ids = vec![11];
    crate::simulation::input::issue_right_click_order(&mut engine, 750.0, 450.0);
    assert_eq!(
        engine.click_indicators.last().map(|c| c.kind),
        Some(ClickIndicatorKind::Harvest)
    );
    crate::simulation::input::issue_right_click_order(&mut engine, 650.0, 400.0);
    assert_eq!(
        engine.click_indicators.last().map(|c| c.kind),
        Some(ClickIndicatorKind::Build)
    );
}

#[test]
fn test_laser_marksman_resets_after_idle_over_0_2s() {
    let cfg = crate::config::GameConfig::default();
    let mut engine = crate::GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.projectiles.clear();

    let mut laser = cfg.create_unit(1, Team::Player, UnitType::LaserMarksman, 100.0, 100.0);
    let mut target = cfg.create_unit(2, Team::Enemy, UnitType::BehemothTitan, 160.0, 100.0);
    target.hp = 2000.0;
    target.max_hp = 2000.0;

    laser.order = UnitOrder::AttackTarget {
        target_id: 2,
        is_building: false,
    };
    engine.units.push(laser);
    engine.units.push(target);

    // 1. Bắn liên tục ở 60Hz trong 0.5s (30 ticks) -> phải tích được stack và không bị reset nhầm
    for _ in 0..30 {
        update_units(&mut engine, 1.0 / 60.0);
        engine.projectiles.clear();
    }
    assert!(
        engine.units[0].laser_stacks >= 2,
        "LaserMarksman bắn liên tục 60Hz phải tích stack (got {})",
        engine.units[0].laser_stacks
    );
    let stacks_before_pause = engine.units[0].laser_stacks;

    // 2. Di chuyển ngắn <= 0.2s (0.10s) rồi bắn tiếp cùng mục tiêu -> giữ nguyên stack và tiếp tục tăng
    engine.units[0].order = UnitOrder::MoveTo { x: 110.0, y: 100.0 };
    for _ in 0..2 {
        update_units(&mut engine, 0.05);
    }
    assert_eq!(engine.units[0].laser_target_id, Some((2, false)));
    assert_eq!(engine.units[0].laser_stacks, stacks_before_pause);

    engine.units[0].order = UnitOrder::AttackTarget {
        target_id: 2,
        is_building: false,
    };
    for _ in 0..4 {
        update_units(&mut engine, 0.05);
        if !engine.projectiles.is_empty() {
            break;
        }
    }
    assert_eq!(engine.projectiles.len(), 1);
    assert_eq!(engine.units[0].laser_stacks, stacks_before_pause + 1);
    engine.projectiles.clear();

    // 3. Không tấn công quá 0.2s (0.25s MoveTo lùi ra xa) -> tự reset hoàn toàn laser
    engine.units[0].order = UnitOrder::MoveTo { x: 0.0, y: 100.0 };
    for _ in 0..4 {
        update_units(&mut engine, 0.05);
    }
    // Ở đúng mốc 0.20s vẫn chưa vượt quá 0.2s
    assert_eq!(engine.units[0].laser_target_id, Some((2, false)));
    assert!(engine.units[0].laser_stacks > 0);

    // Sang mốc 0.25s (> 0.2s) -> phải tự reset
    update_units(&mut engine, 0.05);
    assert_eq!(engine.units[0].laser_target_id, None);
    assert_eq!(engine.units[0].laser_stacks, 0);
    assert_eq!(engine.units[0].last_attack_pos, None);
    assert_eq!(engine.units[0].laser_idle_timer, 0.0);

    // 4. Bắn lại mục tiêu sau khi reset -> không bị phạt cooldown 1s và sát thương khởi đầu lại là 1.0
    engine.units[0].order = UnitOrder::AttackTarget {
        target_id: 2,
        is_building: false,
    };
    update_units(&mut engine, 0.05);
    assert_eq!(engine.projectiles.len(), 1);
    assert_eq!(engine.projectiles[0].damage, 1.0);
    assert_eq!(engine.units[0].laser_stacks, 0);
}

#[test]
fn test_laser_artillery_resets_after_idle_over_0_2s() {
    let mut engine = GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.projectiles.clear();

    let mut tank = engine.config.create_building(
        1,
        Team::Player,
        BuildingType::LaserArtillery,
        500.0,
        500.0,
        true,
    );
    tank.order = UnitOrder::AttackTarget {
        target_id: 2,
        is_building: false,
    };
    engine.buildings.push(tank);

    let mut enemy = engine
        .config
        .create_unit(2, Team::Enemy, UnitType::BehemothTitan, 620.0, 500.0);
    enemy.hp = 2000.0;
    enemy.max_hp = 2000.0;
    engine.units.push(enemy);

    // 1. Bắn liên tục ở 60Hz trong 0.5s -> tích stack bình thường
    for _ in 0..30 {
        update_buildings(&mut engine, 1.0 / 60.0);
        engine.projectiles.clear();
    }
    assert!(
        engine.buildings[0].laser_stacks >= 2,
        "LaserArtillery bắn liên tục 60Hz phải tích stack (got {})",
        engine.buildings[0].laser_stacks
    );

    // 2. Di chuyển (không tấn công) quá 0.2s (0.25s) -> tự reset laser
    engine.buildings[0].order = UnitOrder::MoveTo { x: 520.0, y: 500.0 };
    for _ in 0..5 {
        update_buildings(&mut engine, 0.05);
    }
    assert_eq!(engine.buildings[0].laser_target_id, None);
    assert_eq!(engine.buildings[0].laser_stacks, 0);
    assert_eq!(engine.buildings[0].last_attack_pos, None);
    assert_eq!(engine.buildings[0].laser_idle_timer, 0.0);

    // 3. Tấn công lại -> sát thương khởi đầu lại là 1.0, stack = 0
    engine.buildings[0].order = UnitOrder::AttackTarget {
        target_id: 2,
        is_building: false,
    };
    update_buildings(&mut engine, 0.05);
    assert_eq!(engine.projectiles.len(), 1);
    assert_eq!(engine.projectiles[0].damage, 1.0);
    assert_eq!(engine.buildings[0].laser_stacks, 0);
}

#[test]
fn test_box_select_mixed_warship_lazertank_and_units() {
    let mut engine = GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.camera.x = 500.0;
    engine.camera.y = 500.0;
    engine.camera.zoom = 1.0;
    engine.camera.viewport_w = 1280.0;
    engine.camera.viewport_h = 720.0;

    let ws = engine
        .config
        .create_building(1, Team::Player, BuildingType::Warship, 440.0, 480.0, true);
    let lt = engine.config.create_building(
        2,
        Team::Player,
        BuildingType::LaserArtillery,
        520.0,
        480.0,
        true,
    );
    let cc = engine.config.create_building(
        3,
        Team::Player,
        BuildingType::CommandCenter,
        500.0,
        500.0,
        true,
    );
    engine.buildings.extend([ws, lt, cc]);

    let r1 = engine
        .config
        .create_unit(10, Team::Player, UnitType::Rifleman, 460.0, 520.0);
    let r2 = engine
        .config
        .create_unit(11, Team::Player, UnitType::Rifleman, 540.0, 520.0);
    let st = engine
        .config
        .create_unit(12, Team::Player, UnitType::ShockTrooper, 480.0, 540.0);
    engine.units.extend([r1, r2, st]);

    // Kéo khung chọn bao quanh từ (400, 420) tới (600, 580) trên world
    let (sx1, sy1) = (640.0 - 100.0, 360.0 - 80.0);
    let (sx2, sy2) = (640.0 + 100.0, 360.0 + 80.0);
    handle_mouse_down(&mut engine, 0, sx1, sy1);
    handle_mouse_move(&mut engine, sx2, sy2);
    handle_mouse_up(&mut engine, 0, sx2, sy2);

    assert_eq!(engine.selected_unit_ids.len(), 3);
    assert_eq!(engine.selected_movable_building_ids, vec![1, 2]);
    assert_eq!(engine.selected_building_id, None);
    assert!(is_multi_selection_panel(&engine));

    let groups = collect_selection_groups(&engine);
    assert_eq!(
        groups,
        vec![
            SelectionGroupEntry {
                kind: SelectionGroupKind::Building(BuildingType::Warship),
                count: 1,
            },
            SelectionGroupEntry {
                kind: SelectionGroupKind::Building(BuildingType::LaserArtillery),
                count: 1,
            },
            SelectionGroupEntry {
                kind: SelectionGroupKind::Unit(UnitType::ShockTrooper),
                count: 1,
            },
            SelectionGroupEntry {
                kind: SelectionGroupKind::Unit(UnitType::Rifleman),
                count: 2,
            },
        ]
    );

    // Click chuột phải ra ngoài bản đồ -> Cả lính, Warship và LaserTank đều nhận lệnh MoveTo
    handle_mouse_down(&mut engine, 2, 900.0, 200.0);
    for u in &engine.units {
        assert!(
            matches!(u.order, UnitOrder::MoveTo { .. }),
            "Unit {} must receive MoveTo, got {:?}",
            u.id,
            u.order
        );
    }
    for b in engine
        .buildings
        .iter()
        .filter(|b| b.building_type != BuildingType::CommandCenter)
    {
        assert!(
            matches!(b.order, UnitOrder::MoveTo { .. }),
            "Movable building {} must receive MoveTo, got {:?}",
            b.id,
            b.order
        );
    }

    // Phím A + Click chuột trái -> Cả lính, Warship và LaserTank đều nhận lệnh AttackMove
    handle_hotkeys(&mut engine, "KeyA");
    assert!(engine.is_attack_move_mode);
    handle_mouse_down(&mut engine, 0, 950.0, 220.0);
    for u in &engine.units {
        assert!(matches!(u.order, UnitOrder::AttackMove { .. }));
    }
    for b in engine
        .buildings
        .iter()
        .filter(|b| b.building_type != BuildingType::CommandCenter)
    {
        assert!(matches!(b.order, UnitOrder::AttackMove { .. }));
    }
}

#[test]
fn test_selection_panel_left_and_right_click_filtering() {
    let mut engine = GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.camera.viewport_w = 1280.0;
    engine.camera.viewport_h = 720.0;

    let ws = engine
        .config
        .create_building(1, Team::Player, BuildingType::Warship, 440.0, 480.0, true);
    let lt = engine.config.create_building(
        2,
        Team::Player,
        BuildingType::LaserArtillery,
        520.0,
        480.0,
        true,
    );
    engine.buildings.extend([ws, lt]);

    let r1 = engine
        .config
        .create_unit(10, Team::Player, UnitType::Rifleman, 460.0, 520.0);
    let r2 = engine
        .config
        .create_unit(11, Team::Player, UnitType::Rifleman, 540.0, 520.0);
    let st = engine
        .config
        .create_unit(12, Team::Player, UnitType::ShockTrooper, 480.0, 540.0);
    engine.units.extend([r1, r2, st]);

    engine.selected_unit_ids = vec![10, 11, 12];
    engine.selected_movable_building_ids = vec![1, 2];
    engine.selected_building_id = None;

    let sel_min_x = (engine.camera.viewport_w - crate::config::SELECTION_PANEL_WIDTH) * 0.5;
    let sel_min_y = engine.camera.viewport_h
        - (crate::config::HUD_MARGIN + crate::config::SELECTION_PANEL_HEIGHT);

    // 1. Click chuột phải vào thẻ Rifleman (index 3) -> bỏ chọn 2 Rifleman
    let layout = selection_card_layout(4);
    let (rx, ry, rw, rh) = selection_card_rect(&layout, 3);
    handle_mouse_down(&mut engine, 2, sel_min_x + rx + rw * 0.5, sel_min_y + ry + rh * 0.5);
    assert_eq!(engine.selected_unit_ids, vec![12]);
    assert_eq!(engine.selected_movable_building_ids, vec![1, 2]);
    assert_eq!(engine.selected_building_id, None);

    // 2. Click chuột phải vào thẻ ShockTrooper (index 2) -> còn lại Warship + LaserArtillery
    let layout = selection_card_layout(3);
    let (rx, ry, rw, rh) = selection_card_rect(&layout, 2);
    handle_mouse_down(&mut engine, 2, sel_min_x + rx + rw * 0.5, sel_min_y + ry + rh * 0.5);
    assert!(engine.selected_unit_ids.is_empty());
    assert_eq!(engine.selected_movable_building_ids, vec![1, 2]);
    assert_eq!(engine.selected_building_id, None);

    // 3. Click chuột phải vào thẻ Warship (index 0) -> còn lại duy nhất LaserArtillery (id 2)
    let layout = selection_card_layout(2);
    let (rx, ry, rw, rh) = selection_card_rect(&layout, 0);
    handle_mouse_down(&mut engine, 2, sel_min_x + rx + rw * 0.5, sel_min_y + ry + rh * 0.5);
    assert!(engine.selected_unit_ids.is_empty());
    assert_eq!(engine.selected_movable_building_ids, vec![2]);
    assert_eq!(engine.selected_building_id, Some(2));
    assert!(!is_multi_selection_panel(&engine));

    // 4. Chọn lại cả 5 rồi click chuột trái vào thẻ Rifleman (index 3) -> chỉ chọn riêng Rifleman
    engine.selected_unit_ids = vec![10, 11, 12];
    engine.selected_movable_building_ids = vec![1, 2];
    engine.selected_building_id = None;
    let layout = selection_card_layout(4);
    let (rx, ry, rw, rh) = selection_card_rect(&layout, 3);
    handle_mouse_down(&mut engine, 0, sel_min_x + rx + rw * 0.5, sel_min_y + ry + rh * 0.5);
    assert_eq!(engine.selected_unit_ids, vec![10, 11]);
    assert!(engine.selected_movable_building_ids.is_empty());
    assert_eq!(engine.selected_building_id, None);

    // 5. Chọn lại cả 5 rồi click chuột trái vào thẻ Warship (index 0) -> chỉ chọn riêng Warship
    engine.selected_unit_ids = vec![10, 11, 12];
    engine.selected_movable_building_ids = vec![1, 2];
    engine.selected_building_id = None;
    let layout = selection_card_layout(4);
    let (rx, ry, rw, rh) = selection_card_rect(&layout, 0);
    handle_mouse_down(&mut engine, 0, sel_min_x + rx + rw * 0.5, sel_min_y + ry + rh * 0.5);
    assert!(engine.selected_unit_ids.is_empty());
    assert_eq!(engine.selected_movable_building_ids, vec![1]);
    assert_eq!(engine.selected_building_id, Some(1));
}

#[test]
fn test_unit_speeds_halved_except_acid_baneling() {
    let cfg = GameConfig::default();
    let expected = [
        (UnitType::Engineer, 60.0),
        (UnitType::ShockTrooper, 70.0),
        (UnitType::Rifleman, 55.0),
        (UnitType::Vanguard, 45.0),
        (UnitType::LaserMarksman, 47.5),
        (UnitType::DarkRocketeer, 47.5),
        (UnitType::TaoistSwordmaster, 65.0),
        (UnitType::SwordmasterNascentSoul, 67.5),
        (UnitType::SwordmasterSpiritSevering, 71.0),
        (UnitType::SwordmasterTribulation, 75.0),
        (UnitType::VoidWarlock, 50.0),
        (UnitType::BehemothTitan, 30.0),
        (UnitType::AcidBaneling, 160.0),
        (UnitType::ForbiddenWarlock, 52.5),
        (UnitType::Sage, 56.0),
        (UnitType::SuperTitan, 32.5),
        (UnitType::BroodQueen, 42.5),
    ];

    for (u_type, speed) in expected {
        let unit = cfg.create_unit(1, Team::Player, u_type, 100.0, 100.0);
        assert!(
            (unit.speed - speed).abs() < 1e-4,
            "Expected speed {} for {:?}, got {}",
            speed,
            u_type,
            unit.speed
        );
    }

    let warship = cfg.create_building(1, Team::Player, BuildingType::Warship, 100.0, 100.0, true);
    let laser_tank =
        cfg.create_building(2, Team::Player, BuildingType::LaserArtillery, 100.0, 100.0, true);
    assert_eq!(warship.speed, 60.0);
    assert_eq!(laser_tank.speed, 80.0);
}

#[test]
fn test_warship_and_laser_artillery_idle_do_not_chase_out_of_range() {
    let mut engine = GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.projectiles.clear();

    let warship = engine
        .config
        .create_building(1, Team::Player, BuildingType::Warship, 500.0, 500.0, true);
    let tank = engine.config.create_building(
        2,
        Team::Player,
        BuildingType::LaserArtillery,
        500.0,
        900.0,
        true,
    );
    engine.buildings.push(warship);
    engine.buildings.push(tank);

    // Địch ở khoảng cách 350px (trước đây nằm trong scan_r 416-448px nhưng ngoài tầm bắn 260/280px)
    let mut e1 = engine
        .config
        .create_unit(10, Team::Enemy, UnitType::Vanguard, 850.0, 500.0);
    e1.hp = 1000.0;
    e1.max_hp = 1000.0;
    let mut e2 = engine
        .config
        .create_unit(11, Team::Enemy, UnitType::Vanguard, 850.0, 900.0);
    e2.hp = 1000.0;
    e2.max_hp = 1000.0;
    engine.units.push(e1);
    engine.units.push(e2);

    for _ in 0..10 {
        update_buildings(&mut engine, 0.1);
    }

    assert_eq!(engine.buildings[0].x, 500.0);
    assert_eq!(engine.buildings[0].y, 500.0);
    assert_eq!(engine.buildings[0].order, UnitOrder::Idle);
    assert_eq!(engine.buildings[1].x, 500.0);
    assert_eq!(engine.buildings[1].y, 900.0);
    assert_eq!(engine.buildings[1].order, UnitOrder::Idle);
    assert!(
        engine.projectiles.is_empty(),
        "Không được tự bắn khi địch ở ngoài tầm bắn"
    );

    // Đưa địch vào trong tầm bắn -> đứng yên bắn tại chỗ mà vẫn giữ Idle
    engine.units[0].x = 700.0;
    engine.units[1].x = 700.0;
    engine.spatial_grid.invalidate();
    for _ in 0..5 {
        update_buildings(&mut engine, 0.25);
    }

    assert_eq!(engine.buildings[0].x, 500.0);
    assert_eq!(engine.buildings[0].order, UnitOrder::Idle);
    assert_eq!(engine.buildings[1].x, 500.0);
    assert_eq!(engine.buildings[1].order, UnitOrder::Idle);
    assert!(!engine.projectiles.is_empty(), "Phải tự bắn khi địch trong tầm");
    assert!(
        engine.buildings[1].laser_stacks >= 2,
        "LaserArtillery Idle phải tích stack khi bắn địch trong tầm"
    );
}

#[test]
fn test_warship_and_laser_artillery_attack_move_fires_without_chasing() {
    let mut engine = GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.projectiles.clear();

    let mut warship = engine
        .config
        .create_building(1, Team::Player, BuildingType::Warship, 500.0, 500.0, true);
    warship.order = UnitOrder::AttackMove {
        x: 1500.0,
        y: 500.0,
    };
    let mut tank = engine.config.create_building(
        2,
        Team::Player,
        BuildingType::LaserArtillery,
        500.0,
        1200.0,
        true,
    );
    tank.order = UnitOrder::AttackMove {
        x: 1500.0,
        y: 1200.0,
    };
    engine.buildings.push(warship);
    engine.buildings.push(tank);

    // Địch lệch trục Y ở ngoài tầm bắn (350px) -> không được bẻ lái đuổi theo
    let off_axis_enemy = engine
        .config
        .create_unit(10, Team::Enemy, UnitType::Rifleman, 500.0, 150.0);
    let in_range_enemy = engine
        .config
        .create_unit(11, Team::Enemy, UnitType::BehemothTitan, 650.0, 1200.0);
    engine.units.push(off_axis_enemy);
    engine.units.push(in_range_enemy);

    for _ in 0..4 {
        update_buildings(&mut engine, 0.25);
    }

    assert!(engine.buildings[0].x > 540.0);
    assert_eq!(engine.buildings[0].y, 500.0);
    assert_eq!(
        engine.buildings[0].order,
        UnitOrder::AttackMove {
            x: 1500.0,
            y: 500.0
        }
    );
    assert!(engine.buildings[1].x > 560.0);
    assert_eq!(engine.buildings[1].y, 1200.0);
    assert_eq!(
        engine.buildings[1].order,
        UnitOrder::AttackMove {
            x: 1500.0,
            y: 1200.0
        }
    );
    assert!(
        engine.buildings[1].laser_stacks >= 1,
        "LaserArtillery AttackMove vẫn phải bắn địch trong tầm trên đường đi"
    );
}

#[test]
fn test_warship_and_laser_artillery_manual_attack_target_returns_idle_on_kill() {
    let mut engine = GameEngine::new_headless();
    engine.units.clear();
    engine.buildings.clear();
    engine.projectiles.clear();

    // Có CommandCenter địch ở xa để chắc chắn không tự AttackMove sang đó khi hạ mục tiêu
    let enemy_cc = engine.config.create_building(
        99,
        Team::Enemy,
        BuildingType::CommandCenter,
        4200.0,
        4200.0,
        true,
    );
    let mut warship = engine
        .config
        .create_building(1, Team::Player, BuildingType::Warship, 500.0, 500.0, true);
    warship.order = UnitOrder::AttackTarget {
        target_id: 10,
        is_building: false,
    };
    let mut tank = engine.config.create_building(
        2,
        Team::Player,
        BuildingType::LaserArtillery,
        500.0,
        900.0,
        true,
    );
    tank.order = UnitOrder::AttackTarget {
        target_id: 11,
        is_building: false,
    };
    engine.buildings.push(enemy_cc);
    engine.buildings.push(warship);
    engine.buildings.push(tank);

    // Địch ở ngoài tầm (400px) -> lệnh AttackTarget thủ công vẫn tiến vào tầm bắn
    let e1 = engine
        .config
        .create_unit(10, Team::Enemy, UnitType::Rifleman, 900.0, 500.0);
    let e2 = engine
        .config
        .create_unit(11, Team::Enemy, UnitType::Rifleman, 900.0, 900.0);
    engine.units.push(e1);
    engine.units.push(e2);

    update_buildings(&mut engine, 0.5);
    assert!(engine.buildings[1].x > 500.0);
    assert!(engine.buildings[2].x > 500.0);

    // Mục tiêu bị tiêu diệt -> quay về Idle (không tự AttackMove tới enemy_cc)
    engine.units.clear();
    update_buildings(&mut engine, 0.1);
    assert_eq!(engine.buildings[1].order, UnitOrder::Idle);
    assert_eq!(engine.buildings[2].order, UnitOrder::Idle);
}
