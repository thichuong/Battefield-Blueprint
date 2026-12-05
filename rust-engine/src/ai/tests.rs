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

fn unlock_all_base_techs(tech: &mut crate::resources::TechTreeState) {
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
fn test_ensure_team_specialization_random_diversity() {
    use crate::resources::SpecializationPath;
    let mut saw_science = false;
    let mut saw_magic = false;
    let mut saw_monster = false;

    for _ in 0..80 {
        let mut engine = GameEngine::new_headless();
        let team = Team::Enemy;
        engine.team_ai_mut(team).current_action = BotStrategicAction::AllOutAssault;
        unlock_all_base_techs(engine.team_tech_mut(team));

        super::macro_ops::ensure_team_specialization(&mut engine, team);
        match engine.team_tech(team).chosen_specialization {
            Some(SpecializationPath::Science) => saw_science = true,
            Some(SpecializationPath::Magic) => saw_magic = true,
            Some(SpecializationPath::Monster) => saw_monster = true,
            None => panic!("Specialization must be selected once all 19 base techs are unlocked"),
        }
        if saw_science && saw_magic && saw_monster {
            break;
        }
    }

    assert!(
        saw_science && saw_magic && saw_monster,
        "Bot AI phải chọn ngẫu nhiên đa dạng cả 3 nhánh (sci={}, mag={}, mon={})",
        saw_science,
        saw_magic,
        saw_monster
    );
}

#[test]
fn test_specialization_distinct_recruitment_and_tactics() {
    use crate::components::{BuildingType, UnitOrder, UnitType};
    use crate::resources::SpecializationPath;

    let cases = [
        (
            SpecializationPath::Science,
            UnitType::DarkRocketeer,
            FormationType::Box,
            20usize,
            10usize,
        ),
        (
            SpecializationPath::Magic,
            UnitType::TaoistSwordmaster,
            FormationType::Scatter,
            22usize,
            12usize,
        ),
        (
            SpecializationPath::Monster,
            UnitType::BroodQueen,
            FormationType::Wedge,
            16usize,
            7usize,
        ),
    ];

    for (spec, expected_top_unit, expected_form, exp_atk, exp_ret) in cases {
        let profile = super::macro_ops::spec_tactical_profile(Some(spec), true);
        assert_eq!(profile.preferred_formation, Some(expected_form));
        assert_eq!(profile.assault_threshold, exp_atk);
        assert_eq!(profile.retreat_threshold, exp_ret);

        let mut engine = GameEngine::new_headless();
        let team = Team::Enemy;
        engine.enemy_eco.minerals = 3000.0;
        engine.enemy_eco.energy = 3000.0;
        engine.enemy_eco.max_supply = 100;
        unlock_all_base_techs(engine.team_tech_mut(team));
        assert!(crate::simulation::process_choose_specialization(
            engine.team_tech_mut(team),
            spec
        ));

        let bk_id = engine.alloc_id();
        let base_pos = engine.base_pos(team);
        let bk = engine.config.create_building(
            bk_id,
            team,
            BuildingType::Barracks,
            base_pos.0 + 90.0,
            base_pos.1 + 90.0,
            true,
        );
        engine.buildings.push(bk);

        super::macro_ops::execute_team_continuous_recruitment(&mut engine, team);
        let queued = &engine.get_building_by_id(bk_id).unwrap().training_queue;
        assert_eq!(
            queued.first().copied(),
            Some(expected_top_unit),
            "Nhánh {:?} phải ưu tiên tuyển đơn vị chủ lực {:?}",
            spec,
            expected_top_unit
        );
    }

    // Kiểm tra AcidBaneling không dừng hồi máu dù có golden_bell_shield
    let mut engine = GameEngine::new_headless();
    let team = Team::Enemy;
    engine.team_tech_mut(team).golden_bell_shield = true;
    let b_id = engine.alloc_id();
    let mut baneling =
        engine
            .config
            .create_unit(b_id, team, UnitType::AcidBaneling, 2100.0, 2100.0);
    baneling.hp = baneling.max_hp * 0.25;
    engine.units.push(baneling);

    let mut ai_state = AiState::default();
    super::macro_ops::update_team_recovery_states(&mut engine, team, &mut ai_state, 0.5);
    assert!(
        !ai_state.recovering_units.contains_key(&b_id),
        "AcidBaneling là đơn vị cảm tử, không lùi về hồi máu"
    );

    // Kiểm tra phản xạ điều quân áp dụng đội hình đặc trưng của nhánh Monster (Wedge) ở ngưỡng 16 quân
    unlock_all_base_techs(engine.team_tech_mut(team));
    assert!(crate::simulation::process_choose_specialization(
        engine.team_tech_mut(team),
        SpecializationPath::Monster
    ));
    let enemy_base = engine.base_pos(Team::Player);
    let mut monster_ids = Vec::new();
    for i in 0..16 {
        let uid = engine.alloc_id();
        let mut u = engine.config.create_unit(
            uid,
            team,
            UnitType::ShockTrooper,
            2400.0 + (i as f32) * 8.0,
            2400.0,
        );
        u.order = UnitOrder::Idle;
        engine.units.push(u);
        monster_ids.push(uid);
    }
    super::reflexes::maintain_continuous_ai_reflexes_for_team_with_state(
        &mut engine,
        team,
        &ai_state,
    );
    assert_eq!(engine.team_formation(team), FormationType::Wedge);
    assert!(
        monster_ids.iter().all(|id| matches!(
            engine.get_unit_by_id(*id).unwrap().order,
            UnitOrder::AttackMove { .. }
        )),
        "Nhánh Monster phải phát động tấn công ngay khi đủ 16 quân sẵn sàng (hướng về {:?})",
        enemy_base
    );
}

#[test]
fn test_warship_and_brood_queen_stage_partway_without_diving_enemy_base() {
    use crate::components::{BuildingType, UnitOrder, UnitType};
    let mut engine = GameEngine::new_headless();
    let team = Team::Enemy;
    let base_pos = engine.base_pos(team);
    let opp_base = engine.base_pos(Team::Player);

    // Quân chủ lực đang vây sát căn cứ đối phương
    let dx = opp_base.0 - base_pos.0;
    let dy = opp_base.1 - base_pos.1;
    let total_dist = (dx * dx + dy * dy).sqrt().max(1.0);
    let dir = (dx / total_dist, dy / total_dist);
    let frontline = (
        base_pos.0 + dir.0 * (total_dist - 300.0),
        base_pos.1 + dir.1 * (total_dist - 300.0),
    );

    for i in 0..4 {
        let uid = engine.alloc_id();
        let u = engine.config.create_unit(
            uid,
            team,
            UnitType::Vanguard,
            frontline.0 + (i as f32) * 10.0,
            frontline.1,
        );
        engine.units.push(u);
    }

    // BroodQueen đang ở gần nhà chính và có holding_for_wave -> vẫn tiến lên 1 phần ra trung tuyến
    let q_id = engine.alloc_id();
    let mut q = engine.config.create_unit(
        q_id,
        team,
        UnitType::BroodQueen,
        base_pos.0 + dir.0 * 300.0,
        base_pos.1 + dir.1 * 300.0,
    );
    q.spawn_timer = 4.5;
    engine.units.push(q);

    // Warship sẵn sàng tiến công -> chỉ tiến lên vị trí hỗ trợ trung tuyến, không lao vào căn cứ địch
    let ws_id = engine.alloc_id();
    let mut ws = engine.config.create_building(
        ws_id,
        team,
        BuildingType::Warship,
        base_pos.0 + dir.0 * 400.0,
        base_pos.1 + dir.1 * 400.0,
        true,
    );
    ws.spawn_timer = 1.0;
    engine.buildings.push(ws);

    let mut ai_state = AiState::default();
    super::macro_ops::update_team_recovery_states(&mut engine, team, &mut ai_state, 0.5);
    super::macro_ops::command_team_military_with_state(
        &mut engine,
        team,
        &ai_state,
        super::macro_ops::MilitaryCommand::AllOutAssault,
    );

    let q_order = engine.get_unit_by_id(q_id).unwrap().order;
    if let UnitOrder::MoveTo { x, y } = q_order {
        let q_proj = (x - base_pos.0) * dir.0 + (y - base_pos.1) * dir.1;
        assert!(
            q_proj > total_dist * 0.40 && q_proj <= total_dist * 0.60,
            "BroodQueen phải tiến lên 1 phần (~40%-58% bản đồ) gần chiến trường, got ratio {}",
            q_proj / total_dist
        );
    } else {
        panic!("Expected BroodQueen MoveTo forward support pos, got {:?}", q_order);
    }

    let ws_order = engine.get_building_by_id(ws_id).unwrap().order;
    if let UnitOrder::AttackMove { x, y } = ws_order {
        let ws_proj = (x - base_pos.0) * dir.0 + (y - base_pos.1) * dir.1;
        assert!(
            ws_proj > total_dist * 0.45 && ws_proj <= total_dist * 0.67,
            "Warship chỉ được tiến lên 1 phần (~45%-65% bản đồ), không lao vào căn cứ địch, got ratio {}",
            ws_proj / total_dist
        );
    } else {
        panic!("Expected Warship AttackMove to forward support pos, got {:?}", ws_order);
    }

    // Nếu Warship lỡ trôi quá sâu sát căn cứ địch -> phải bị kéo lùi về vị trí trung tuyến
    {
        let ws_mut = engine.get_building_mut_by_id(ws_id).unwrap();
        ws_mut.x = base_pos.0 + dir.0 * (total_dist * 0.85);
        ws_mut.y = base_pos.1 + dir.1 * (total_dist * 0.85);
        ws_mut.order = UnitOrder::AttackTarget {
            target_id: 999999,
            is_building: true,
        };
    }
    super::macro_ops::enforce_team_recovery_holds(
        &mut engine,
        team,
        &ai_state,
        false,
        false,
        Some(frontline),
    );
    match engine.get_building_by_id(ws_id).unwrap().order {
        UnitOrder::AttackMove { x, y } | UnitOrder::MoveTo { x, y } => {
            let clamped_proj = (x - base_pos.0) * dir.0 + (y - base_pos.1) * dir.1;
            assert!(
                clamped_proj <= total_dist * 0.67,
                "Warship trôi quá cao phải bị kéo về trần trung tuyến, got ratio {}",
                clamped_proj / total_dist
            );
        }
        other => panic!("Expected Warship to be pulled back, got {:?}", other),
    }
}
