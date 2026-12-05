use super::*;
use crate::components::{FormationType, Team};
use crate::rl::{BotStrategicAction, STATE_DIM};
use crate::GameEngine;

#[test]
fn test_ai_state_default() {
    let state = AiState::default();
    assert_eq!(state.current_action, BotStrategicAction::ExpandEco);
}

#[test]
fn test_state_extraction_dimension() {
    let engine = GameEngine::new_headless();
    let s_enemy = extract_state_vector(&engine);
    assert_eq!(s_enemy.len(), STATE_DIM);

    let s_player = extract_state_vector_for_team(&engine, Team::Player);
    assert_eq!(s_player.len(), STATE_DIM);
}

#[test]
fn test_strategic_action_mapping() {
    for idx in 0..15 {
        let action = BotStrategicAction::from_index(idx);
        assert_eq!(action.to_index(), idx);
    }
}

#[test]
fn test_compute_ai_step_reward_cc_and_turrets() {
    let prev = RewardSnapshot {
        my_ccs: 1,
        my_turrets: 2,
        my_total_buildings: 5,
        ..Default::default()
    };

    let mut cur = prev.clone();
    cur.my_ccs = 2; // Xây thêm 1 CC
    cur.my_turrets = 4; // Xây thêm 2 tháp
    cur.my_total_buildings = 8; // Tăng 3 công trình

    let r = compute_ai_step_reward(
        &prev,
        &cur,
        BotStrategicAction::ExpandEco,
        FormationType::Line,
        false,
        120.0,
        1800.0,
    );

    // CC mới (+85.0), 2 tháp mới (+48.0), duy trì CC (+1.0), duy trì tháp (+0.8),
    // 3 nhà mới (+24.0), tổng nhà duy trì, action ExpandEco khi < 4 CC (+0.8)...
    assert!(
        r > 150.0,
        "Reward should be substantial for expanding base & building turrets, got {}",
        r
    );
}

#[test]
fn test_compute_ai_step_reward_penalizes_excess_banelings() {
    let prev = RewardSnapshot {
        my_banelings: 0,
        my_ccs: 1,
        my_combat: 5,
        ..Default::default()
    };

    let mut cur = prev.clone();
    cur.my_banelings = 5; // Quá nhiều baneling (vượt ngưỡng 2)

    let r = compute_ai_step_reward(
        &prev,
        &cur,
        BotStrategicAction::MilitarySwarmRush,
        FormationType::Line,
        false,
        60.0,
        1800.0,
    );

    // Phạt baneling vượt ngưỡng: -1.5 * (5 - 2) = -4.5
    // Phạt hành động tấn công khi my_combat < 18: -2.0
    assert!(
        r < 0.0,
        "Reward should be negative for spamming banelings and attacking early, got {}",
        r
    );
}

#[test]
fn test_compute_ai_step_reward_tech_branch_and_resources() {
    let prev = RewardSnapshot {
        my_unlocked_techs: 3,
        sci_techs: 3,
        minerals_rate: 10.0,
        energy_rate: 20.0,
        ..Default::default()
    };

    let mut cur = prev.clone();
    cur.my_unlocked_techs = 4;
    cur.sci_techs = 4; // Hoàn thành nhánh Science!
    cur.minerals_rate = 30.0; // Tăng tốc độ khoáng sản
    cur.energy_rate = 50.0; // Tăng tốc độ năng lượng

    let r = compute_ai_step_reward(
        &prev,
        &cur,
        BotStrategicAction::TechScienceBranch,
        FormationType::Line,
        false,
        150.0,
        1800.0,
    );

    // Mở khóa tech mới (+38.0), hoàn thành nhánh Khoa học (+90.0), tốc độ tài nguyên, duy trì nhánh...
    assert!(
        r > 120.0,
        "Reward should strongly reward completing a tech branch and resource generation, got {}",
        r
    );
}

#[test]
fn test_ai_specialization_and_extended_tech_research() {
    use crate::resources::SpecializationPath;
    let mut engine = GameEngine::new_headless();
    let team = Team::Enemy;
    engine.enemy_eco.minerals = 3000.0;
    engine.enemy_eco.energy = 3000.0;
    engine.team_ai_mut(team).current_action = BotStrategicAction::TechScienceBranch;

    {
        let t = engine.team_tech_mut(team);
        t.focused_laser = true;
        t.energy_shielding = true;
        t.dark_matter_rockets = true;
        t.titan_alloy_plating = true;
        t.celestial_flying_swords = true;
        t.golden_bell_shield = true;
        t.corrosive_curse = true;
        t.void_cataclysm = true;
        t.primeval_scales = true;
        t.behemoth_mutation = true;
        t.acid_banelings = true;
        t.hive_proliferation = true;
        t.optical_drills = true;
        t.overcharged_reactors = true;
        t.fortified_blueprints = true;
        t.magnetic_rounds = true;
        t.exo_boosters = true;
        t.superheated_blades = true;
        t.overload_strike = true;
    }

    super::macro_ops::try_team_research(
        &mut engine,
        team,
        &[
            "warship_rapid_deploy",
            "warship_heavy_ordnance",
            "warship_reinforced_hull",
        ],
    );

    assert_eq!(
        engine.team_tech(team).chosen_specialization,
        Some(SpecializationPath::Science)
    );
    assert!(
        engine
            .team_tech(team)
            .active_researches
            .iter()
            .any(|r| r.tech_id == "warship_rapid_deploy"),
        "AI phải tự động nghiên cứu công nghệ mở rộng sau khi chọn hướng chuyên hóa"
    );

    let s = extract_state_vector_for_team(&engine, team);
    assert_eq!(s.len(), STATE_DIM);
    assert!(
        s[26] > 1.0,
        "Kênh nhánh Khoa học trong vector 64 chiều phải phản ánh chuyên hóa Science (> 1.0)"
    );
}

#[test]
fn test_compute_ai_step_reward_specialization_and_extended_techs() {
    let prev = RewardSnapshot {
        my_unlocked_techs: 19,
        sci_techs: 4,
        mag_techs: 4,
        mon_techs: 4,
        log_techs: 7,
        ..Default::default()
    };
    let mut cur = prev.clone();
    cur.has_specialization = true;
    cur.my_extended_techs = 1;
    cur.my_warships = 1;

    let r = compute_ai_step_reward(
        &prev,
        &cur,
        BotStrategicAction::TechScienceBranch,
        FormationType::Line,
        false,
        500.0,
        1800.0,
    );
    assert!(
        r > 200.0,
        "Reward phải thưởng lớn khi mở khóa chuyên hóa, tech mở rộng và xây Warship, got {}",
        r
    );
}

#[test]
fn test_ai_holds_shield_units_until_shield_full() {
    use crate::components::{BuildingType, UnitOrder, UnitType};
    let mut engine = GameEngine::new_headless();
    let team = Team::Enemy;
    engine.team_tech_mut(team).mage_arcane_barrier = true;

    let vg_id = engine.alloc_id();
    let mut vg = engine.config.create_unit(vg_id, team, UnitType::Vanguard, 2200.0, 2200.0);
    vg.shield = 0.0;
    vg.max_shield = 100.0;
    engine.units.push(vg);

    let wl_id = engine.alloc_id();
    let mut wl = engine
        .config
        .create_unit(wl_id, team, UnitType::VoidWarlock, 2220.0, 2220.0);
    wl.max_shield = 120.0;
    wl.shield = 0.0;
    engine.units.push(wl);

    let rf_id = engine.alloc_id();
    let rf = engine
        .config
        .create_unit(rf_id, team, UnitType::Rifleman, 2240.0, 2200.0);
    engine.units.push(rf);

    let la_id = engine.alloc_id();
    let mut la = engine
        .config
        .create_building(la_id, team, BuildingType::LaserArtillery, 2260.0, 2220.0, true);
    la.max_shield = 300.0;
    la.shield = 0.0;
    engine.buildings.push(la);

    let mut ai_state = AiState::default();
    super::macro_ops::update_team_recovery_states(&mut engine, team, &mut ai_state, 0.5);
    super::macro_ops::command_team_military_with_state(
        &mut engine,
        team,
        &ai_state,
        super::macro_ops::MilitaryCommand::AllOutAssault,
    );

    assert!(ai_state.recovering_units.contains_key(&vg_id));
    assert!(ai_state.recovering_units.contains_key(&wl_id));
    assert!(ai_state.recovering_units.contains_key(&la_id));

    assert!(matches!(
        engine.get_unit_by_id(vg_id).unwrap().order,
        UnitOrder::MoveTo { .. }
    ));
    assert!(matches!(
        engine.get_unit_by_id(wl_id).unwrap().order,
        UnitOrder::MoveTo { .. }
    ));
    assert!(matches!(
        engine.get_building_by_id(la_id).unwrap().order,
        UnitOrder::MoveTo { .. }
    ));
    assert!(matches!(
        engine.get_unit_by_id(rf_id).unwrap().order,
        UnitOrder::AttackMove { .. }
    ));

    // Nạp đầy giáp -> phải tiếp tục tiến công
    engine.get_unit_mut_by_id(vg_id).unwrap().shield = 100.0;
    engine.get_unit_mut_by_id(wl_id).unwrap().shield = 120.0;
    engine.get_building_mut_by_id(la_id).unwrap().shield = 300.0;

    super::macro_ops::update_team_recovery_states(&mut engine, team, &mut ai_state, 0.5);
    super::macro_ops::command_team_military_with_state(
        &mut engine,
        team,
        &ai_state,
        super::macro_ops::MilitaryCommand::AllOutAssault,
    );

    assert!(!ai_state.recovering_units.contains_key(&vg_id));
    assert!(!ai_state.recovering_units.contains_key(&wl_id));
    assert!(!ai_state.recovering_units.contains_key(&la_id));
    assert!(matches!(
        engine.get_unit_by_id(vg_id).unwrap().order,
        UnitOrder::AttackMove { .. }
    ));
    assert!(matches!(
        engine.get_unit_by_id(wl_id).unwrap().order,
        UnitOrder::AttackMove { .. }
    ));
    assert!(matches!(
        engine.get_building_by_id(la_id).unwrap().order,
        UnitOrder::AttackMove { .. }
    ));
}

#[test]
fn test_ai_holds_swordmaster_until_healed_and_swords_full() {
    use crate::components::{UnitOrder, UnitType};
    let mut engine = GameEngine::new_headless();
    let team = Team::Enemy;

    let sm_id = engine.alloc_id();
    let mut sm = engine.config.create_unit(
        sm_id,
        team,
        UnitType::TaoistSwordmaster,
        2000.0,
        2000.0,
    );
    sm.hp = sm.max_hp * 0.50;
    sm.flying_swords = 0;
    engine.units.push(sm);

    let mut ai_state = AiState::default();
    super::macro_ops::update_team_recovery_states(&mut engine, team, &mut ai_state, 0.5);
    super::macro_ops::command_team_military_with_state(
        &mut engine,
        team,
        &ai_state,
        super::macro_ops::MilitaryCommand::AllOutAssault,
    );
    assert!(ai_state.recovering_units.contains_key(&sm_id));
    assert!(matches!(
        engine.get_unit_by_id(sm_id).unwrap().order,
        UnitOrder::MoveTo { .. }
    ));

    // Đủ kiếm nhưng chưa đầy máu -> vẫn chờ (hysteresis)
    {
        let u = engine.get_unit_mut_by_id(sm_id).unwrap();
        u.flying_swords = 7;
        u.hp = u.max_hp * 0.80;
    }
    super::macro_ops::update_team_recovery_states(&mut engine, team, &mut ai_state, 0.5);
    assert!(ai_state.recovering_units.contains_key(&sm_id));

    // Hồi đầy máu + đủ kiếm -> tiến công tiếp
    {
        let u = engine.get_unit_mut_by_id(sm_id).unwrap();
        u.hp = u.max_hp;
    }
    super::macro_ops::update_team_recovery_states(&mut engine, team, &mut ai_state, 0.5);
    super::macro_ops::command_team_military_with_state(
        &mut engine,
        team,
        &ai_state,
        super::macro_ops::MilitaryCommand::AllOutAssault,
    );
    assert!(!ai_state.recovering_units.contains_key(&sm_id));
    assert!(matches!(
        engine.get_unit_by_id(sm_id).unwrap().order,
        UnitOrder::AttackMove { .. }
    ));
}

#[test]
fn test_ai_holds_golden_bell_wounded_unit_until_healed() {
    use crate::components::{UnitOrder, UnitType};
    let mut engine = GameEngine::new_headless();
    let team = Team::Enemy;
    engine.team_tech_mut(team).golden_bell_shield = true;

    let lm_id = engine.alloc_id();
    let mut lm =
        engine
            .config
            .create_unit(lm_id, team, UnitType::LaserMarksman, 2100.0, 2100.0);
    lm.hp = lm.max_hp * 0.40;
    engine.units.push(lm);

    let mut ai_state = AiState::default();
    super::macro_ops::update_team_recovery_states(&mut engine, team, &mut ai_state, 0.5);
    super::macro_ops::command_team_military_with_state(
        &mut engine,
        team,
        &ai_state,
        super::macro_ops::MilitaryCommand::AllOutAssault,
    );
    assert!(ai_state.recovering_units.contains_key(&lm_id));
    assert!(matches!(
        engine.get_unit_by_id(lm_id).unwrap().order,
        UnitOrder::MoveTo { .. }
    ));

    // Hồi tới 75% -> vẫn giữ chờ đầy >= 95%
    {
        let u = engine.get_unit_mut_by_id(lm_id).unwrap();
        u.hp = u.max_hp * 0.75;
    }
    super::macro_ops::update_team_recovery_states(&mut engine, team, &mut ai_state, 0.5);
    assert!(ai_state.recovering_units.contains_key(&lm_id));

    // Hồi đầy >= 95% -> xuất kích tiếp
    {
        let u = engine.get_unit_mut_by_id(lm_id).unwrap();
        u.hp = u.max_hp * 0.96;
    }
    super::macro_ops::update_team_recovery_states(&mut engine, team, &mut ai_state, 0.5);
    super::macro_ops::command_team_military_with_state(
        &mut engine,
        team,
        &ai_state,
        super::macro_ops::MilitaryCommand::AllOutAssault,
    );
    assert!(!ai_state.recovering_units.contains_key(&lm_id));
    assert!(matches!(
        engine.get_unit_by_id(lm_id).unwrap().order,
        UnitOrder::AttackMove { .. }
    ));
}

#[test]
fn test_ai_holds_brood_queen_and_warship_for_spawn_wave() {
    use crate::components::{BuildingType, UnitOrder, UnitType};
    let mut engine = GameEngine::new_headless();
    let team = Team::Enemy;
    engine.team_eco_mut(team).supply = 10;
    engine.team_eco_mut(team).max_supply = 50;

    let q_id = engine.alloc_id();
    let mut q = engine
        .config
        .create_unit(q_id, team, UnitType::BroodQueen, 2500.0, 2500.0);
    q.spawn_timer = 4.0;
    engine.units.push(q);

    let ws_id = engine.alloc_id();
    let mut ws = engine
        .config
        .create_building(ws_id, team, BuildingType::Warship, 2400.0, 2400.0, true);
    ws.spawn_timer = 15.0; // >= 45% của 25s -> dừng chờ đẻ xong đợt lính
    engine.buildings.push(ws);

    let mut ai_state = AiState::default();
    super::macro_ops::update_team_recovery_states(&mut engine, team, &mut ai_state, 0.5);
    super::macro_ops::command_team_military_with_state(
        &mut engine,
        team,
        &ai_state,
        super::macro_ops::MilitaryCommand::AllOutAssault,
    );

    assert!(ai_state.recovering_units.contains_key(&ws_id));
    assert!(matches!(
        engine.get_unit_by_id(q_id).unwrap().order,
        UnitOrder::MoveTo { .. }
    ));
    assert!(matches!(
        engine.get_building_by_id(ws_id).unwrap().order,
        UnitOrder::MoveTo { .. }
    ));

    // Khi Warship vừa đẻ xong đợt mới (spawn_timer reset về gần 0) -> tiến công cùng đợt lính
    engine.get_building_mut_by_id(ws_id).unwrap().spawn_timer = 0.2;
    super::macro_ops::update_team_recovery_states(&mut engine, team, &mut ai_state, 0.5);
    super::macro_ops::command_team_military_with_state(
        &mut engine,
        team,
        &ai_state,
        super::macro_ops::MilitaryCommand::AllOutAssault,
    );

    assert!(!ai_state.recovering_units.contains_key(&ws_id));
    assert!(matches!(
        engine.get_building_by_id(ws_id).unwrap().order,
        UnitOrder::AttackMove { .. }
    ));
    assert!(
        matches!(
            engine.get_unit_by_id(q_id).unwrap().order,
            UnitOrder::MoveTo { .. }
        ),
        "BroodQueen không bao giờ lao lên tấn công trực diện"
    );

    // Khi chạm trần supply -> Warship không bị kẹt chờ đẻ quân
    engine.get_building_mut_by_id(ws_id).unwrap().spawn_timer = 20.0;
    engine.team_eco_mut(team).supply = 50;
    super::macro_ops::update_team_recovery_states(&mut engine, team, &mut ai_state, 0.5);
    assert!(!ai_state.recovering_units.contains_key(&ws_id));
}

#[test]
fn test_ai_defend_base_overrides_non_critical_hold() {
    use crate::components::{UnitOrder, UnitType};
    let mut engine = GameEngine::new_headless();
    let team = Team::Enemy;
    let base_pos = engine.base_pos(team);

    let vg_id = engine.alloc_id();
    let mut vg = engine.config.create_unit(
        vg_id,
        team,
        UnitType::Vanguard,
        base_pos.0 - 50.0,
        base_pos.1 - 50.0,
    );
    vg.shield = 0.0;
    engine.units.push(vg);

    let q_id = engine.alloc_id();
    let q = engine.config.create_unit(
        q_id,
        team,
        UnitType::BroodQueen,
        base_pos.0 - 60.0,
        base_pos.1 - 60.0,
    );
    engine.units.push(q);

    // Địch áp sát căn cứ
    let enemy_id = engine.alloc_id();
    let enemy = engine.config.create_unit(
        enemy_id,
        Team::Player,
        UnitType::Rifleman,
        base_pos.0 + 180.0,
        base_pos.1 + 180.0,
    );
    engine.units.push(enemy);

    let mut ai_state = AiState::default();
    super::macro_ops::update_team_recovery_states(&mut engine, team, &mut ai_state, 0.5);
    assert!(ai_state.recovering_units.contains_key(&vg_id));

    super::macro_ops::command_team_military_with_state(
        &mut engine,
        team,
        &ai_state,
        super::macro_ops::MilitaryCommand::DefendBase,
    );

    assert!(
        matches!(
            engine.get_unit_by_id(vg_id).unwrap().order,
            UnitOrder::AttackMove { .. }
        ),
        "Vanguard phải tham gia phòng thủ khẩn cấp khi căn cứ bị uy hiếp"
    );
    assert!(
        matches!(
            engine.get_unit_by_id(q_id).unwrap().order,
            UnitOrder::MoveTo { .. }
        ),
        "BroodQueen không có sát thương vẫn giữ vị trí an toàn khi phòng thủ"
    );
}
