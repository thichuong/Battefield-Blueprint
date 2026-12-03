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
