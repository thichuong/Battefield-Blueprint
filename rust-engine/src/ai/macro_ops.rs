use super::state::find_primary_hostile_team;
use crate::components::*;
use crate::GameEngine;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpecTacticalProfile {
    pub assault_threshold: usize,
    pub retreat_threshold: usize,
    pub preferred_formation: Option<FormationType>,
}

/// Hồ sơ chiến thuật đặc trưng cho từng hướng chuyên hóa sau khi mở khóa toàn bộ cây công nghệ cơ bản.
pub fn spec_tactical_profile(
    spec: Option<crate::resources::SpecializationPath>,
    has_endgame_tech: bool,
) -> SpecTacticalProfile {
    match spec {
        Some(crate::resources::SpecializationPath::Science) => SpecTacticalProfile {
            assault_threshold: 20,
            retreat_threshold: 10,
            preferred_formation: Some(FormationType::Box),
        },
        Some(crate::resources::SpecializationPath::Magic) => SpecTacticalProfile {
            assault_threshold: 22,
            retreat_threshold: 12,
            preferred_formation: Some(FormationType::Scatter),
        },
        Some(crate::resources::SpecializationPath::Monster) => SpecTacticalProfile {
            assault_threshold: 16,
            retreat_threshold: 7,
            preferred_formation: Some(FormationType::Wedge),
        },
        None => SpecTacticalProfile {
            assault_threshold: if has_endgame_tech { 20 } else { 24 },
            retreat_threshold: 10,
            preferred_formation: None,
        },
    }
}

pub fn ensure_team_specialization(engine: &mut GameEngine, team: Team) {
    let tech = engine.team_tech(team);
    if !crate::simulation::is_full_tech_tree_unlocked(tech) || tech.chosen_specialization.is_some()
    {
        return;
    }

    let action = engine.team_ai(team).current_action;
    let chosen = match action {
        crate::rl::BotStrategicAction::TechScienceBranch => {
            crate::resources::SpecializationPath::Science
        }
        crate::rl::BotStrategicAction::TechMagicBranch => {
            crate::resources::SpecializationPath::Magic
        }
        crate::rl::BotStrategicAction::TechMonsterBranch => {
            crate::resources::SpecializationPath::Monster
        }
        _ => match fastrand::usize(0..3) {
            0 => crate::resources::SpecializationPath::Science,
            1 => crate::resources::SpecializationPath::Magic,
            _ => crate::resources::SpecializationPath::Monster,
        },
    };
    crate::simulation::process_choose_specialization(engine.team_tech_mut(team), chosen);
}

pub fn execute_team_continuous_recruitment(engine: &mut GameEngine, team: Team) {
    ensure_team_specialization(engine, team);

    let (supply, max_supply) = {
        let eco = engine.team_eco(team);
        (eco.supply, eco.max_supply)
    };
    if supply >= max_supply {
        return;
    }

    let team_combat = engine
        .units
        .iter()
        .filter(|u| u.team == team && u.unit_type != UnitType::Engineer)
        .count();
    let tech = engine.team_tech(team);
    let total_unlocked = super::state::count_unlocked_techs(tech);

    // Kiểm tra căn cứ có đang bị đe dọa không
    let base_pos = engine.base_pos(team);
    let base_threat = engine.units.iter().any(|u| {
        engine.are_hostile(team, u.team)
            && ((u.x - base_pos.0).powi(2) + (u.y - base_pos.1).powi(2)) < 800.0_f32.powi(2)
    });

    // Dồn tài nguyên nâng cấp công nghệ & mở rộng kinh tế:
    // Nếu chưa xong toàn bộ công nghệ (< 19) và căn cứ không bị đe dọa, duy trì quỹ dự trữ lớn
    let (mineral_reserve, energy_reserve) = if base_threat {
        (0.0, 0.0)
    } else if total_unlocked < 12 {
        (250.0, 150.0)
    } else if total_unlocked < 19 {
        (180.0, 100.0)
    } else if team_combat >= 24 {
        (100.0, 50.0)
    } else {
        (0.0, 0.0)
    };

    let max_queue = if total_unlocked < 12 && !base_threat {
        1
    } else {
        2
    };

    let completed_barracks: Vec<u32> = engine
        .buildings
        .iter()
        .filter(|b| {
            b.team == team
                && b.building_type == BuildingType::Barracks
                && b.build_progress >= 1.0
                && b.training_queue.len() < max_queue
        })
        .map(|b| b.id)
        .collect();

    let count_units = |types: &[UnitType]| -> usize {
        engine
            .units
            .iter()
            .filter(|u| u.team == team && types.contains(&u.unit_type))
            .count()
    };
    let titans = count_units(&[UnitType::BehemothTitan, UnitType::SuperTitan]);
    let rockets = count_units(&[UnitType::DarkRocketeer]);
    let lasers = count_units(&[UnitType::LaserMarksman]);
    let warlocks = count_units(&[
        UnitType::VoidWarlock,
        UnitType::ForbiddenWarlock,
        UnitType::Sage,
    ]);
    let swords = count_units(&[
        UnitType::TaoistSwordmaster,
        UnitType::SwordmasterNascentSoul,
        UnitType::SwordmasterSpiritSevering,
        UnitType::SwordmasterTribulation,
    ]);
    let shields = count_units(&[UnitType::Vanguard]);
    let banelings = count_units(&[UnitType::AcidBaneling]);
    let queens = count_units(&[UnitType::BroodQueen]);
    let troopers = count_units(&[UnitType::ShockTrooper]);

    let eco = engine.team_eco(team);
    let chosen_spec = engine.team_tech(team).chosen_specialization;
    let baneling_quota = match chosen_spec {
        Some(crate::resources::SpecializationPath::Monster) => 6,
        Some(_) => 0,
        None => {
            if eco.minerals >= 450.0 && eco.energy >= 200.0 {
                2
            } else {
                1
            }
        }
    };

    // Cơ cấu binh chủng đặc trưng theo hướng chuyên hóa
    let mut candidate_order = match chosen_spec {
        Some(crate::resources::SpecializationPath::Science) => vec![
            (UnitType::DarkRocketeer, rockets, 8, 1),
            (UnitType::LaserMarksman, lasers, 7, 2),
            (UnitType::Vanguard, shields, 6, 3),
            (UnitType::BehemothTitan, titans, 2, 4),
            (UnitType::VoidWarlock, warlocks, 1, 5),
            (UnitType::TaoistSwordmaster, swords, 1, 6),
        ],
        Some(crate::resources::SpecializationPath::Magic) => vec![
            (UnitType::TaoistSwordmaster, swords, 9, 1),
            (UnitType::VoidWarlock, warlocks, 8, 2),
            (UnitType::Vanguard, shields, 5, 3),
            (UnitType::LaserMarksman, lasers, 2, 4),
            (UnitType::DarkRocketeer, rockets, 2, 5),
            (UnitType::BehemothTitan, titans, 2, 6),
        ],
        Some(crate::resources::SpecializationPath::Monster) => vec![
            (UnitType::BroodQueen, queens, 5, 1),
            (UnitType::BehemothTitan, titans, 8, 2),
            (UnitType::AcidBaneling, banelings, baneling_quota, 3),
            (UnitType::ShockTrooper, troopers, 4, 4),
            (UnitType::LaserMarksman, lasers, 2, 5),
            (UnitType::DarkRocketeer, rockets, 2, 6),
            (UnitType::Vanguard, shields, 2, 7),
            (UnitType::VoidWarlock, warlocks, 1, 8),
            (UnitType::TaoistSwordmaster, swords, 1, 9),
        ],
        None => vec![
            (UnitType::BehemothTitan, titans, 3, 1),
            (UnitType::DarkRocketeer, rockets, 4, 2),
            (UnitType::LaserMarksman, lasers, 4, 3),
            (UnitType::VoidWarlock, warlocks, 3, 4),
            (UnitType::TaoistSwordmaster, swords, 4, 5),
            (UnitType::Vanguard, shields, 4, 6),
            (UnitType::AcidBaneling, banelings, baneling_quota, 10),
        ],
    };
    candidate_order.sort_by_key(|&(_, cur, quota, prio)| {
        if cur >= quota {
            1000 + cur * 10 + prio
        } else {
            prio * 100 + cur
        }
    });

    for bid in completed_barracks {
        let (cur_supply, cur_max_supply) = {
            let eco = engine.team_eco(team);
            (eco.supply, eco.max_supply)
        };
        if cur_supply >= cur_max_supply {
            break;
        }

        let mut recruited = false;
        let tech = engine.team_tech(team).clone();

        for &(u_type, cur_cnt, quota, _) in &candidate_order {
            if !crate::autoplay::can_train_unit(&tech, u_type) {
                continue;
            }
            // Kiểm soát AcidBaneling: trước chuyên hóa giữ giới hạn chặt, nhánh Monster được thả bầy đàn
            if u_type == UnitType::AcidBaneling {
                let eco = engine.team_eco(team);
                let min_floor = if chosen_spec == Some(crate::resources::SpecializationPath::Monster)
                {
                    180.0
                } else {
                    350.0
                };
                if cur_cnt >= quota || (cur_cnt >= 1 && eco.minerals < min_floor) {
                    continue;
                }
            }

            if cur_cnt >= quota
                && candidate_order
                    .iter()
                    .any(|&(other_u, other_c, other_q, _)| {
                        other_c < other_q && crate::autoplay::can_train_unit(&tech, other_u)
                    })
            {
                continue;
            }

            let (mut min_cost, mut en_cost) = engine.config.get_unit_cost(u_type);
            if tech.hive_proliferation {
                min_cost *= 0.65;
                en_cost *= 0.65;
            }

            let eco = engine.team_eco_mut(team);
            if eco.minerals >= mineral_reserve + min_cost && eco.energy >= energy_reserve + en_cost
            {
                eco.minerals -= min_cost;
                eco.energy -= en_cost;
                if let Some(b) = engine.buildings.iter_mut().find(|b| b.id == bid) {
                    b.training_queue.push(u_type);
                    recruited = true;
                    break;
                }
            }
        }

        // Chỉ mua lính cơ bản nếu căn cứ đang bị đe dọa hoặc đã xong phần lớn công nghệ
        if !recruited && (base_threat || total_unlocked >= 12 || team_combat < 6) {
            let basic_units = [UnitType::ShockTrooper, UnitType::Rifleman];
            for &u_type in &basic_units {
                let (mut min_cost, _) = engine.config.get_unit_cost(u_type);
                if tech.hive_proliferation {
                    min_cost *= 0.65;
                }
                let eco = engine.team_eco_mut(team);
                if eco.minerals >= mineral_reserve + min_cost {
                    eco.minerals -= min_cost;
                    if let Some(b) = engine.buildings.iter_mut().find(|b| b.id == bid) {
                        b.training_queue.push(u_type);
                        break;
                    }
                }
            }
        }
    }
}

pub fn execute_team_eco(engine: &mut GameEngine, team: Team, try_expansion: bool) {
    let team_workers = engine
        .units
        .iter()
        .filter(|u| u.team == team && u.unit_type == UnitType::Engineer)
        .count();
    let team_ccs = engine
        .buildings
        .iter()
        .filter(|b| b.team == team && b.building_type == BuildingType::CommandCenter)
        .count();
    let worker_target = (12 + team_ccs * 6).min(36);

    let (supply, max_supply, minerals) = {
        let eco = engine.team_eco(team);
        (eco.supply, eco.max_supply, eco.minerals)
    };

    if team_workers < worker_target && supply < max_supply {
        let (w_cost, _) = engine.config.get_unit_cost(UnitType::Engineer);
        if minerals >= w_cost {
            let cc_id = engine
                .buildings
                .iter()
                .find(|b| {
                    b.team == team
                        && b.building_type == BuildingType::CommandCenter
                        && b.build_progress >= 1.0
                        && b.training_queue.len() < 2
                })
                .map(|b| b.id);
            if let Some(bid) = cc_id {
                let eco = engine.team_eco_mut(team);
                eco.minerals -= w_cost;
                if let Some(cc) = engine.buildings.iter_mut().find(|b| b.id == bid) {
                    cc.training_queue.push(UnitType::Engineer);
                }
            }
        }
    }

    if try_expansion && team_ccs < 5 && minerals >= 400.0 {
        let under_construction = engine.buildings.iter().any(|b| {
            b.team == team
                && b.building_type == BuildingType::CommandCenter
                && b.build_progress < 1.0
        });
        if !under_construction {
            if let Some((bx, by)) =
                crate::autoplay::find_team_build_spot(engine, team, BuildingType::CommandCenter)
            {
                crate::autoplay::try_team_auto_build(
                    engine,
                    team,
                    BuildingType::CommandCenter,
                    bx,
                    by,
                );
            }
        }
    }
}

pub fn execute_team_infrastructure(engine: &mut GameEngine, team: Team) {
    let team_ccs = engine
        .buildings
        .iter()
        .filter(|b| b.team == team && b.building_type == BuildingType::CommandCenter)
        .count();
    let reactors = engine
        .buildings
        .iter()
        .filter(|b| b.team == team && b.building_type == BuildingType::PowerReactor)
        .count();
    let converters = engine
        .buildings
        .iter()
        .filter(|b| b.team == team && b.building_type == BuildingType::EnergyConverter)
        .count();
    let barracks = engine
        .buildings
        .iter()
        .filter(|b| b.team == team && b.building_type == BuildingType::Barracks)
        .count();
    let turrets = engine
        .buildings
        .iter()
        .filter(|b| b.team == team && b.building_type == BuildingType::TurretTower)
        .count();

    let (minerals, energy) = {
        let eco = engine.team_eco(team);
        (eco.minerals, eco.energy)
    };

    // Mở rộng thêm CommandCenter nếu có đủ điều kiện tài nguyên
    if team_ccs < 5 && minerals >= 400.0 {
        let under_construction_cc = engine.buildings.iter().any(|b| {
            b.team == team
                && b.building_type == BuildingType::CommandCenter
                && b.build_progress < 1.0
        });
        if !under_construction_cc {
            if let Some((bx, by)) =
                crate::autoplay::find_team_build_spot(engine, team, BuildingType::CommandCenter)
            {
                crate::autoplay::try_team_auto_build(
                    engine,
                    team,
                    BuildingType::CommandCenter,
                    bx,
                    by,
                );
            }
        }
    }

    if barracks < 5 {
        let (barracks_cost, _) = engine.config.get_building_cost(BuildingType::Barracks);
        if minerals >= barracks_cost {
            let under_construction = engine.buildings.iter().any(|b| {
                b.team == team
                    && b.building_type == BuildingType::Barracks
                    && b.build_progress < 1.0
            });
            if !under_construction {
                if let Some((bx, by)) =
                    crate::autoplay::find_team_build_spot(engine, team, BuildingType::Barracks)
                {
                    crate::autoplay::try_team_auto_build(
                        engine,
                        team,
                        BuildingType::Barracks,
                        bx,
                        by,
                    );
                }
            }
        }
    }

    // Nếu Bot đã chọn nhánh Khoa học, xây dựng Chiến Hạm & Xe Pháo Laser khi đủ tài nguyên
    if engine.team_tech(team).chosen_specialization
        == Some(crate::resources::SpecializationPath::Science)
    {
        let warships = engine
            .buildings
            .iter()
            .filter(|b| b.team == team && b.building_type == BuildingType::Warship)
            .count();
        let laser_tanks = engine
            .buildings
            .iter()
            .filter(|b| b.team == team && b.building_type == BuildingType::LaserArtillery)
            .count();
        if warships < 2 && (warships == 0 || minerals >= 950.0) {
            let (wm, we) = engine.config.get_building_cost(BuildingType::Warship);
            if minerals >= wm && energy >= we {
                if let Some((bx, by)) =
                    crate::autoplay::find_team_build_spot(engine, team, BuildingType::Warship)
                {
                    crate::autoplay::try_team_auto_build(
                        engine,
                        team,
                        BuildingType::Warship,
                        bx,
                        by,
                    );
                }
            }
        }
        if laser_tanks < 3 && (laser_tanks < 2 || minerals >= 800.0) {
            let (lm, le) = engine.config.get_building_cost(BuildingType::LaserArtillery);
            if minerals >= lm && energy >= le {
                if let Some((bx, by)) = crate::autoplay::find_team_build_spot(
                    engine,
                    team,
                    BuildingType::LaserArtillery,
                ) {
                    crate::autoplay::try_team_auto_build(
                        engine,
                        team,
                        BuildingType::LaserArtillery,
                        bx,
                        by,
                    );
                }
            }
        }
    }

    if reactors < 36 {
        let (reactor_cost, _) = engine.config.get_building_cost(BuildingType::PowerReactor);
        if minerals >= reactor_cost {
            let under_construction = engine
                .buildings
                .iter()
                .filter(|b| {
                    b.team == team
                        && b.building_type == BuildingType::PowerReactor
                        && b.build_progress < 1.0
                })
                .count();
            let max_parallel = if minerals >= 300.0 { 2 } else { 1 };
            if under_construction < max_parallel {
                if let Some((bx, by)) =
                    crate::autoplay::find_team_build_spot(engine, team, BuildingType::PowerReactor)
                {
                    crate::autoplay::try_team_auto_build(
                        engine,
                        team,
                        BuildingType::PowerReactor,
                        bx,
                        by,
                    );
                }
            }
        }
    }

    if reactors >= 2 && converters < (reactors / 2).clamp(1, 16) {
        let (conv_m, conv_e) = engine
            .config
            .get_building_cost(BuildingType::EnergyConverter);
        if minerals >= conv_m && energy >= conv_e {
            let under_construction = engine
                .buildings
                .iter()
                .filter(|b| {
                    b.team == team
                        && b.building_type == BuildingType::EnergyConverter
                        && b.build_progress < 1.0
                })
                .count();
            let max_parallel = if minerals >= 350.0 && energy >= 200.0 {
                2
            } else {
                1
            };
            if under_construction < max_parallel {
                if let Some((bx, by)) = crate::autoplay::find_team_build_spot(
                    engine,
                    team,
                    BuildingType::EnergyConverter,
                ) {
                    crate::autoplay::try_team_auto_build(
                        engine,
                        team,
                        BuildingType::EnergyConverter,
                        bx,
                        by,
                    );
                }
            }
        }
    }

    // Bảo vệ hạ tầng bằng TurretTower
    let max_turrets = (10 + team_ccs * 6).min(32);
    if turrets < max_turrets {
        let (turret_m, turret_e) = engine.config.get_building_cost(BuildingType::TurretTower);
        if minerals >= turret_m && energy >= turret_e {
            let under_construction = engine.buildings.iter().any(|b| {
                b.team == team
                    && b.building_type == BuildingType::TurretTower
                    && b.build_progress < 1.0
            });
            if !under_construction {
                if let Some((bx, by)) =
                    crate::autoplay::find_team_build_spot(engine, team, BuildingType::TurretTower)
                {
                    crate::autoplay::try_team_auto_build(
                        engine,
                        team,
                        BuildingType::TurretTower,
                        bx,
                        by,
                    );
                }
            }
        }
    }
}

pub fn execute_team_defense(engine: &mut GameEngine, team: Team) {
    let team_ccs = engine
        .buildings
        .iter()
        .filter(|b| b.team == team && b.building_type == BuildingType::CommandCenter)
        .count();
    let turrets = engine
        .buildings
        .iter()
        .filter(|b| b.team == team && b.building_type == BuildingType::TurretTower)
        .count();
    let under_construction_turrets = engine
        .buildings
        .iter()
        .filter(|b| {
            b.team == team && b.building_type == BuildingType::TurretTower && b.build_progress < 1.0
        })
        .count();

    let max_turrets = (12 + team_ccs * 6).min(32);
    let (minerals, energy) = {
        let eco = engine.team_eco(team);
        (eco.minerals, eco.energy)
    };

    let max_parallel = if minerals >= 280.0 && energy >= 100.0 {
        2
    } else {
        1
    };

    if turrets < max_turrets && under_construction_turrets < max_parallel {
        let (turret_m, turret_e) = engine.config.get_building_cost(BuildingType::TurretTower);
        if minerals >= turret_m && energy >= turret_e {
            if let Some((bx, by)) =
                crate::autoplay::find_team_build_spot(engine, team, BuildingType::TurretTower)
            {
                crate::autoplay::try_team_auto_build(
                    engine,
                    team,
                    BuildingType::TurretTower,
                    bx,
                    by,
                );
            }
        }
    }
}

pub fn try_team_research(engine: &mut GameEngine, team: Team, tech_chain: &[&str]) {
    for &tech_id in tech_chain {
        let (needs_research, target) = {
            let team_tech = engine.team_tech(team);
            if !crate::simulation::is_tech_unlocked(team_tech, tech_id)
                && !team_tech
                    .active_researches
                    .iter()
                    .any(|r| r.tech_id == tech_id)
            {
                let mut t = tech_id.to_string();
                if let Some(req) = crate::autoplay::get_tech_prerequisite(tech_id) {
                    if !crate::simulation::is_tech_unlocked(team_tech, &req)
                        && !team_tech.active_researches.iter().any(|r| r.tech_id == req)
                    {
                        t = req;
                    }
                }
                (true, t)
            } else {
                (false, String::new())
            }
        };

        if needs_research {
            let (tech, eco, cfg) = match team {
                Team::Player => (
                    &mut engine.player_tech,
                    &mut engine.player_eco,
                    &engine.config,
                ),
                Team::Enemy => (
                    &mut engine.enemy_tech,
                    &mut engine.enemy_eco,
                    &engine.config,
                ),
                _ => {
                    let idx = team.index() - 2;
                    (
                        &mut engine.extra_techs[idx],
                        &mut engine.extra_ecos[idx],
                        &engine.config,
                    )
                }
            };
            if crate::simulation::process_start_research(tech, eco, cfg, &target) {
                return;
            }
        }
    }

    // Nếu đã hoàn thành chuỗi chỉ định, tự động nâng tiếp các công nghệ còn lại
    for &all_t in &crate::autoplay::ALL_TECH_IDS {
        let (needs_research, target) = {
            let team_tech = engine.team_tech(team);
            if !crate::simulation::is_tech_unlocked(team_tech, all_t)
                && !team_tech
                    .active_researches
                    .iter()
                    .any(|r| r.tech_id == all_t)
            {
                let mut t = all_t.to_string();
                if let Some(req) = crate::autoplay::get_tech_prerequisite(all_t) {
                    if !crate::simulation::is_tech_unlocked(team_tech, &req)
                        && !team_tech.active_researches.iter().any(|r| r.tech_id == req)
                    {
                        t = req;
                    }
                }
                (true, t)
            } else {
                (false, String::new())
            }
        };

        if needs_research {
            let (tech, eco, cfg) = match team {
                Team::Player => (
                    &mut engine.player_tech,
                    &mut engine.player_eco,
                    &engine.config,
                ),
                Team::Enemy => (
                    &mut engine.enemy_tech,
                    &mut engine.enemy_eco,
                    &engine.config,
                ),
                _ => {
                    let idx = team.index() - 2;
                    (
                        &mut engine.extra_techs[idx],
                        &mut engine.extra_ecos[idx],
                        &engine.config,
                    )
                }
            };
            if crate::simulation::process_start_research(tech, eco, cfg, &target) {
                return;
            }
        }
    }

    // Sau khi hoàn thành cây cơ bản, tự động chọn chuyên hóa và nghiên cứu công nghệ mở rộng
    ensure_team_specialization(engine, team);
    if let Some(spec) = engine.team_tech(team).chosen_specialization {
        for &ext_t in crate::autoplay::extended_techs_for_spec(spec) {
            let needs_research = {
                let team_tech = engine.team_tech(team);
                !crate::simulation::is_tech_unlocked(team_tech, ext_t)
                    && !team_tech
                        .active_researches
                        .iter()
                        .any(|r| r.tech_id == ext_t)
            };
            if needs_research {
                let (tech, eco, cfg) = match team {
                    Team::Player => (
                        &mut engine.player_tech,
                        &mut engine.player_eco,
                        &engine.config,
                    ),
                    Team::Enemy => (
                        &mut engine.enemy_tech,
                        &mut engine.enemy_eco,
                        &engine.config,
                    ),
                    _ => {
                        let idx = team.index() - 2;
                        (
                            &mut engine.extra_techs[idx],
                            &mut engine.extra_ecos[idx],
                            &engine.config,
                        )
                    }
                };
                if crate::simulation::process_start_research(tech, eco, cfg, ext_t) {
                    return;
                }
            }
        }
    }
}

pub fn execute_team_training(engine: &mut GameEngine, team: Team, candidate_units: &[UnitType]) {
    if engine.team_tech(team).chosen_specialization.is_some() {
        execute_team_continuous_recruitment(engine, team);
        return;
    }
    let (supply, max_supply) = {
        let eco = engine.team_eco(team);
        (eco.supply, eco.max_supply)
    };
    if supply >= max_supply {
        return;
    }

    let total_unlocked = super::state::count_unlocked_techs(engine.team_tech(team));
    let base_pos = engine.base_pos(team);
    let base_threat = engine.units.iter().any(|u| {
        engine.are_hostile(team, u.team)
            && ((u.x - base_pos.0).powi(2) + (u.y - base_pos.1).powi(2)) < 800.0_f32.powi(2)
    });
    let (mineral_reserve, energy_reserve) = if base_threat {
        (0.0, 0.0)
    } else if total_unlocked < 12 {
        (250.0, 150.0)
    } else if total_unlocked < 19 {
        (180.0, 100.0)
    } else {
        (0.0, 0.0)
    };

    let max_queue = if total_unlocked < 12 && !base_threat {
        1
    } else {
        2
    };

    let completed_barracks: Vec<u32> = engine
        .buildings
        .iter()
        .filter(|b| {
            b.team == team
                && b.building_type == BuildingType::Barracks
                && b.build_progress >= 1.0
                && b.training_queue.len() < max_queue
        })
        .map(|b| b.id)
        .collect();

    for bid in completed_barracks {
        let (cur_supply, cur_max_supply) = {
            let eco = engine.team_eco(team);
            (eco.supply, eco.max_supply)
        };
        if cur_supply >= cur_max_supply {
            break;
        }

        for &u_type in candidate_units {
            let tech = engine.team_tech(team);
            if u_type == UnitType::Engineer || !crate::autoplay::can_train_unit(tech, u_type) {
                continue;
            }

            let (mut min_cost, mut en_cost) = engine.config.get_unit_cost(u_type);
            if tech.hive_proliferation {
                min_cost *= 0.65;
                en_cost *= 0.65;
            }

            let eco = engine.team_eco_mut(team);
            if eco.minerals >= mineral_reserve + min_cost && eco.energy >= energy_reserve + en_cost
            {
                eco.minerals -= min_cost;
                eco.energy -= en_cost;
                if let Some(b) = engine.buildings.iter_mut().find(|b| b.id == bid) {
                    b.training_queue.push(u_type);
                    break;
                }
            }
        }
    }
}

pub enum MilitaryCommand {
    DefendBase,
    HarassWorkers,
    HarassOrAttack,
    AllOutAssault,
    Regroup,
    SiegePush,
    SupportAlly((f32, f32)),
    AttackSpecific((f32, f32)),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HoldMode {
    None,
    BacklineSpawner { holding_for_wave: bool },
    Recovering,
}

#[inline]
fn clamp_to_map(x: f32, y: f32) -> (f32, f32) {
    (
        x.clamp(120.0, crate::map::MAP_WIDTH - 120.0),
        y.clamp(120.0, crate::map::MAP_HEIGHT - 120.0),
    )
}

#[inline]
fn unit_is_swordmaster(ut: UnitType) -> bool {
    ut.swordmaster_realm().is_some()
}

/// Kiểm tra xem đội có Chiến hạm sắp hoàn tất chu kỳ đẻ đợt lính hay không.
pub fn has_imminent_spawner_wave(engine: &GameEngine, team: Team) -> bool {
    let eco = engine.team_eco(team);
    if eco.supply >= eco.max_supply {
        return false;
    }
    let tech = engine.team_tech(team);
    let base_interval = engine
        .config
        .get_building(BuildingType::Warship)
        .map(|c| c.auto_spawn_interval)
        .filter(|&v| v > 0.0)
        .unwrap_or(engine.config.specialization.warship_spawn_interval)
        .max(1.0);
    let warship_interval = if tech.warship_rapid_deploy {
        (base_interval * 0.65).max(3.0)
    } else {
        base_interval
    };

    engine.buildings.iter().any(|b| {
        b.team == team
            && b.building_type == BuildingType::Warship
            && b.build_progress >= 1.0
            && b.hp > 0.0
            && b.spawn_timer >= warship_interval * 0.75
    })
}

/// Cập nhật trạng thái dừng chờ hồi máu, nạp giáp, hồi phi kiếm hoặc đẻ đợt lính mới.
/// Sử dụng hysteresis qua `ai_state.recovering_units` để tránh giật trạng thái giữa các tick.
pub fn update_team_recovery_states(
    engine: &mut GameEngine,
    team: Team,
    ai_state: &mut super::reward::AiState,
    dt: f32,
) {
    let factions = engine.team_factions();
    engine
        .spatial_grid
        .ensure_synced(&engine.units, &engine.buildings, &factions);

    ai_state.recovering_units.retain(|&id, _| {
        engine
            .get_unit_by_id(id)
            .is_some_and(|u| u.team == team && u.hp > 0.0)
            || engine
                .get_building_by_id(id)
                .is_some_and(|b| b.team == team && b.hp > 0.0)
    });
    ai_state.spawner_last_timer.retain(|&id, _| {
        engine
            .get_unit_by_id(id)
            .is_some_and(|u| u.team == team && u.hp > 0.0)
            || engine
                .get_building_by_id(id)
                .is_some_and(|b| b.team == team && b.hp > 0.0)
    });

    let tech = engine.team_tech(team).clone();
    let has_bell = tech.golden_bell_shield;
    let has_queen_rapid = tech.queen_rapid_spawning;
    let has_warship_rapid = tech.warship_rapid_deploy;

    let eco = engine.team_eco(team);
    let supply_available = eco.supply < eco.max_supply;

    let spec_cfg = engine.config.specialization.clone();
    let queen_interval = if has_queen_rapid {
        (spec_cfg.brood_queen_spawn_interval.max(1.0) * 0.65).max(1.0)
    } else {
        spec_cfg.brood_queen_spawn_interval.max(1.0)
    };
    let warship_base_interval = engine
        .config
        .get_building(BuildingType::Warship)
        .map(|c| c.auto_spawn_interval)
        .filter(|&v| v > 0.0)
        .unwrap_or(spec_cfg.warship_spawn_interval)
        .max(1.0);
    let warship_interval = if has_warship_rapid {
        (warship_base_interval * 0.65).max(3.0)
    } else {
        warship_base_interval
    };

    let elapsed_step = dt.max(0.0);

    for u in &engine.units {
        if u.team != team || u.unit_type == UnitType::Engineer || u.hp <= 0.0 {
            continue;
        }

        let prev_elapsed = ai_state.recovering_units.get(&u.id).copied();
        let next_elapsed = prev_elapsed.map(|t| t + elapsed_step).unwrap_or(0.0);

        let should_hold = match u.unit_type {
            UnitType::BroodQueen => {
                let prev_timer = ai_state
                    .spawner_last_timer
                    .insert(u.id, u.spawn_timer)
                    .unwrap_or(u.spawn_timer);
                let spawned_just_now = u.spawn_timer + 0.1 < prev_timer;

                if prev_elapsed.is_some() {
                    let wait_spawn = supply_available
                        && !spawned_just_now
                        && u.spawn_timer >= queen_interval * 0.20;
                    let wait_heal =
                        has_bell && u.hp < u.max_hp * 0.95 && next_elapsed < 18.0;
                    wait_spawn || wait_heal
                } else {
                    (supply_available && u.spawn_timer >= queen_interval * 0.40)
                        || (has_bell && u.hp < u.max_hp * 0.85)
                }
            }
            _ if u.unit_type.swordmaster_realm().is_some() => {
                let realm = u.unit_type.swordmaster_realm().unwrap_or(0).min(3);
                let max_swords = spec_cfg.swordmaster_max_swords_per_realm[realm];
                if prev_elapsed.is_some() {
                    if u.flying_swords == 0 {
                        true
                    } else if next_elapsed >= 25.0 {
                        false
                    } else {
                        u.hp < u.max_hp * 0.98 || u.flying_swords < max_swords
                    }
                } else {
                    u.hp < u.max_hp * 0.65 || u.flying_swords == 0
                }
            }
            _ if u.max_shield > 0.0 => {
                if prev_elapsed.is_some() {
                    let shield_ready = u.shield >= u.max_shield * 0.99;
                    let hp_ready =
                        !has_bell || u.hp >= u.max_hp * 0.95 || next_elapsed >= 18.0;
                    !(shield_ready && hp_ready) && next_elapsed < 20.0
                } else {
                    let shield_broken = if u.unit_type == UnitType::Vanguard {
                        let in_melee = matches!(u.order, UnitOrder::AttackTarget { .. });
                        u.shield <= u.max_shield * 0.15
                            && (!in_melee || u.hp < u.max_hp * 0.70)
                    } else {
                        u.shield <= u.max_shield * 0.25
                    };
                    let hp_low = has_bell && u.hp < u.max_hp * 0.55;
                    shield_broken || hp_low
                }
            }
            UnitType::AcidBaneling => false,
            _ if has_bell => {
                let enter_ratio = if u.max_hp > 450.0 { 0.35 } else { 0.55 };
                if prev_elapsed.is_some() {
                    u.hp < u.max_hp * 0.95 && next_elapsed < 18.0
                } else {
                    u.hp < u.max_hp * enter_ratio
                }
            }
            _ => false,
        };

        if should_hold {
            ai_state.recovering_units.insert(u.id, next_elapsed);
        } else {
            ai_state.recovering_units.remove(&u.id);
        }
    }

    for b in &engine.buildings {
        if b.team != team || b.speed <= 0.0 || b.build_progress < 1.0 || b.hp <= 0.0 {
            continue;
        }

        let prev_elapsed = ai_state.recovering_units.get(&b.id).copied();
        let next_elapsed = prev_elapsed.map(|t| t + elapsed_step).unwrap_or(0.0);

        let should_hold = match b.building_type {
            BuildingType::LaserArtillery => {
                if b.max_shield > 0.0 {
                    if prev_elapsed.is_some() {
                        b.shield < b.max_shield * 0.99 && next_elapsed < 10.0
                    } else {
                        b.shield <= b.max_shield * 0.25
                    }
                } else {
                    false
                }
            }
            BuildingType::Warship => {
                let prev_timer = ai_state
                    .spawner_last_timer
                    .insert(b.id, b.spawn_timer)
                    .unwrap_or(b.spawn_timer);
                let spawned_just_now = b.spawn_timer + 0.1 < prev_timer;

                if prev_elapsed.is_some() {
                    if !supply_available || spawned_just_now || next_elapsed >= 22.0 {
                        false
                    } else {
                        b.spawn_timer >= 2.0 || b.hp < b.max_hp * 0.50
                    }
                } else {
                    supply_available
                        && (b.spawn_timer >= warship_interval * 0.45
                            || b.hp < b.max_hp * 0.50)
                }
            }
            _ => false,
        };

        if should_hold {
            ai_state.recovering_units.insert(b.id, next_elapsed);
        } else {
            ai_state.recovering_units.remove(&b.id);
        }
    }
}

#[inline]
fn unit_hold_mode(
    u: &Unit,
    ai_state: &super::reward::AiState,
    is_defend_base: bool,
) -> HoldMode {
    if u.unit_type == UnitType::BroodQueen {
        return HoldMode::BacklineSpawner {
            holding_for_wave: ai_state.recovering_units.contains_key(&u.id),
        };
    }
    if is_defend_base && !(unit_is_swordmaster(u.unit_type) && u.flying_swords == 0) {
        return HoldMode::None;
    }
    if ai_state.recovering_units.contains_key(&u.id) {
        HoldMode::Recovering
    } else {
        HoldMode::None
    }
}

#[inline]
fn default_team_rally(base_pos: (f32, f32)) -> (f32, f32) {
    let center = (crate::map::MAP_WIDTH * 0.5, crate::map::MAP_HEIGHT * 0.5);
    let dx = center.0 - base_pos.0;
    let dy = center.1 - base_pos.1;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    clamp_to_map(base_pos.0 + dx / len * 350.0, base_pos.1 + dy / len * 350.0)
}

#[inline]
fn compute_safe_hold_pos(
    base_pos: (f32, f32),
    ready_center: (f32, f32),
    is_regroup_or_defend: bool,
) -> (f32, f32) {
    let rally = default_team_rally(base_pos);
    if is_regroup_or_defend {
        return rally;
    }
    let dx = ready_center.0 - base_pos.0;
    let dy = ready_center.1 - base_pos.1;
    let dist_from_base = (dx * dx + dy * dy).sqrt();
    if dist_from_base <= 650.0 {
        rally
    } else {
        let back_x = ready_center.0 - (dx / dist_from_base) * 420.0;
        let back_y = ready_center.1 - (dy / dist_from_base) * 420.0;
        clamp_to_map(back_x, back_y)
    }
}

#[inline]
fn axis_projection(origin: (f32, f32), dir: (f32, f32), point: (f32, f32)) -> f32 {
    (point.0 - origin.0) * dir.0 + (point.1 - origin.1) * dir.1
}

/// Tính vị trí hỗ trợ trung tuyến an toàn cho đơn vị/công trình tạo lính (Warship, BroodQueen):
/// tiến lên một phần theo trục chiến trường để lính sinh ra gần mặt trận, nhưng luôn giữ
/// khoảng cách phía sau đội hình và không vượt quá trần an toàn trước căn cứ địch.
fn compute_spawner_support_pos(
    base_pos: (f32, f32),
    ready_center: (f32, f32),
    target_pos: (f32, f32),
    is_regroup_or_defend: bool,
    back_offset: f32,
    min_enemy_standoff: f32,
    max_forward_ratio: f32,
) -> ((f32, f32), f32, (f32, f32)) {
    let dx = target_pos.0 - base_pos.0;
    let dy = target_pos.1 - base_pos.1;
    let total_dist = (dx * dx + dy * dy).sqrt().max(1.0);
    let dir = (dx / total_dist, dy / total_dist);

    let rally = default_team_rally(base_pos);
    let min_stage = 350.0_f32.min(total_dist * 0.40);
    let max_stage = (total_dist - min_enemy_standoff)
        .min(total_dist * max_forward_ratio)
        .max(min_stage);

    if is_regroup_or_defend {
        return (rally, min_stage, dir);
    }

    let army_proj = axis_projection(base_pos, dir, ready_center).clamp(0.0, total_dist);
    let desired_proj = (army_proj - back_offset).clamp(min_stage, max_stage);
    let pos = clamp_to_map(
        base_pos.0 + dir.0 * desired_proj,
        base_pos.1 + dir.1 * desired_proj,
    );
    (pos, max_stage, dir)
}

/// Giữ các đơn vị đang hồi phục hoặc tạo lính ở vị trí an toàn (tiến một phần ra gần chiến trường khi an toàn, lùi về hậu tuyến nếu gần địch).
pub fn enforce_team_recovery_holds(
    engine: &mut GameEngine,
    team: Team,
    ai_state: &super::reward::AiState,
    is_defend_base: bool,
    is_regroup: bool,
    ready_center_override: Option<(f32, f32)>,
) {
    enforce_team_recovery_holds_with_target(
        engine,
        team,
        ai_state,
        is_defend_base,
        is_regroup,
        ready_center_override,
        None,
    );
}

fn enforce_team_recovery_holds_with_target(
    engine: &mut GameEngine,
    team: Team,
    ai_state: &super::reward::AiState,
    is_defend_base: bool,
    is_regroup: bool,
    ready_center_override: Option<(f32, f32)>,
    attack_target_override: Option<(f32, f32)>,
) {
    let factions = engine.team_factions();
    let my_faction = engine.get_faction(team);
    engine
        .spatial_grid
        .ensure_synced(&engine.units, &engine.buildings, &factions);

    let base_pos = engine.base_pos(team);
    let opp_team = find_primary_hostile_team(engine, team);
    let target_pos = attack_target_override.unwrap_or_else(|| engine.base_pos(opp_team));
    let ready_center = ready_center_override.unwrap_or_else(|| {
        let mut sum_x = 0.0;
        let mut sum_y = 0.0;
        let mut cnt = 0usize;
        for u in &engine.units {
            if u.team == team
                && u.unit_type != UnitType::Engineer
                && unit_hold_mode(u, ai_state, is_defend_base) == HoldMode::None
            {
                sum_x += u.x;
                sum_y += u.y;
                cnt += 1;
            }
        }
        if cnt > 0 {
            (sum_x / cnt as f32, sum_y / cnt as f32)
        } else {
            default_team_rally(base_pos)
        }
    });

    let retreat_hold_pos = compute_safe_hold_pos(base_pos, ready_center, is_defend_base || is_regroup);
    let rally_pos = default_team_rally(base_pos);
    let (queen_support_pos, _, _) = compute_spawner_support_pos(
        base_pos,
        ready_center,
        target_pos,
        is_defend_base || is_regroup,
        480.0,
        850.0,
        0.58,
    );
    let (warship_support_pos, warship_max_proj, battle_dir) = compute_spawner_support_pos(
        base_pos,
        ready_center,
        target_pos,
        is_defend_base || is_regroup,
        360.0,
        700.0,
        0.65,
    );

    for u in engine.units.iter_mut() {
        if u.team != team || u.unit_type == UnitType::Engineer {
            continue;
        }
        let mode = unit_hold_mode(u, ai_state, is_defend_base);
        match mode {
            HoldMode::None => {}
            HoldMode::BacklineSpawner { holding_for_wave } => {
                let near_hostile = engine.spatial_grid.has_hostile_in_radius(
                    glam::Vec2::new(u.x, u.y),
                    480.0,
                    my_faction,
                );
                if near_hostile {
                    u.order = UnitOrder::MoveTo {
                        x: rally_pos.0,
                        y: rally_pos.1,
                    };
                } else {
                    let dist_sq =
                        (u.x - queen_support_pos.0).powi(2) + (u.y - queen_support_pos.1).powi(2);
                    if dist_sq > 120.0_f32.powi(2) {
                        u.order = UnitOrder::MoveTo {
                            x: queen_support_pos.0,
                            y: queen_support_pos.1,
                        };
                    } else if holding_for_wave || dist_sq <= 120.0_f32.powi(2) {
                        u.order = UnitOrder::MoveTo { x: u.x, y: u.y };
                    }
                }
            }
            HoldMode::Recovering => {
                let near_hostile = engine.spatial_grid.has_hostile_in_radius(
                    glam::Vec2::new(u.x, u.y),
                    380.0,
                    my_faction,
                );
                if near_hostile {
                    u.order = UnitOrder::MoveTo {
                        x: retreat_hold_pos.0,
                        y: retreat_hold_pos.1,
                    };
                } else {
                    u.order = UnitOrder::MoveTo { x: u.x, y: u.y };
                }
            }
        }
    }

    for b in engine.buildings.iter_mut() {
        if b.team != team || b.speed <= 0.0 || b.build_progress < 1.0 {
            continue;
        }
        if !is_defend_base && ai_state.recovering_units.contains_key(&b.id) {
            let near_hostile = engine.spatial_grid.has_hostile_in_radius(
                glam::Vec2::new(b.x, b.y),
                420.0,
                my_faction,
            );
            if near_hostile {
                b.order = UnitOrder::MoveTo {
                    x: rally_pos.0,
                    y: rally_pos.1,
                };
            } else if b.building_type == BuildingType::Warship {
                let dist_sq = (b.x - warship_support_pos.0).powi(2)
                    + (b.y - warship_support_pos.1).powi(2);
                if dist_sq > 140.0_f32.powi(2) {
                    b.order = UnitOrder::MoveTo {
                        x: warship_support_pos.0,
                        y: warship_support_pos.1,
                    };
                } else {
                    b.order = UnitOrder::MoveTo { x: b.x, y: b.y };
                }
            } else {
                b.order = UnitOrder::MoveTo { x: b.x, y: b.y };
            }
        } else if b.building_type == BuildingType::Warship && !is_defend_base && !is_regroup {
            // Hạn chế Warship lên quá cao: nếu vượt trần trung tuyến hoặc AttackMove trỏ sâu vào căn cứ địch thì kéo về vị trí hỗ trợ
            let b_proj = axis_projection(base_pos, battle_dir, (b.x, b.y));
            if b_proj > warship_max_proj + 100.0 {
                let near_hostile = engine.spatial_grid.has_hostile_in_radius(
                    glam::Vec2::new(b.x, b.y),
                    380.0,
                    my_faction,
                );
                b.order = if near_hostile {
                    UnitOrder::MoveTo {
                        x: warship_support_pos.0,
                        y: warship_support_pos.1,
                    }
                } else {
                    UnitOrder::AttackMove {
                        x: warship_support_pos.0,
                        y: warship_support_pos.1,
                    }
                };
            } else if let UnitOrder::AttackMove { x, y } = b.order {
                let dest_proj = axis_projection(base_pos, battle_dir, (x, y));
                if dest_proj > warship_max_proj + 80.0 {
                    b.order = UnitOrder::AttackMove {
                        x: warship_support_pos.0,
                        y: warship_support_pos.1,
                    };
                }
            }
        }
    }
}

pub fn command_team_military(engine: &mut GameEngine, team: Team, cmd: MilitaryCommand) {
    let ai_state = std::mem::take(engine.team_ai_mut(team));
    command_team_military_with_state(engine, team, &ai_state, cmd);
    *engine.team_ai_mut(team) = ai_state;
}

pub fn command_team_military_with_state(
    engine: &mut GameEngine,
    team: Team,
    ai_state: &super::reward::AiState,
    cmd: MilitaryCommand,
) {
    let opp_team = find_primary_hostile_team(engine, team);
    let is_defend_base = matches!(cmd, MilitaryCommand::DefendBase);
    let is_regroup = matches!(cmd, MilitaryCommand::Regroup);

    let factions = engine.team_factions();
    engine
        .spatial_grid
        .ensure_synced(&engine.units, &engine.buildings, &factions);

    let mut ready_pairs: Vec<(u32, UnitType)> = Vec::new();
    let mut any_combat = false;
    for u in &engine.units {
        if u.team != team || u.unit_type == UnitType::Engineer {
            continue;
        }
        any_combat = true;
        if unit_hold_mode(u, ai_state, is_defend_base) == HoldMode::None {
            ready_pairs.push((u.id, u.unit_type));
        }
    }

    if !any_combat
        && !engine
            .buildings
            .iter()
            .any(|b| b.team == team && b.speed > 0.0 && b.build_progress >= 1.0)
    {
        return;
    }

    let base_pos = engine.base_pos(team);
    let default_opp_base = engine.base_pos(opp_team);
    let default_opp_worker_pos = (default_opp_base.0 + 50.0, default_opp_base.1 + 50.0);
    let default_rally = default_team_rally(base_pos);

    let form = engine.team_formation(team);

    let start_center = if !ready_pairs.is_empty() {
        let mut sum_x = 0.0;
        let mut sum_y = 0.0;
        for (uid, _) in &ready_pairs {
            if let Some(u) = engine.get_unit_by_id(*uid) {
                sum_x += u.x;
                sum_y += u.y;
            }
        }
        (
            sum_x / ready_pairs.len() as f32,
            sum_y / ready_pairs.len() as f32,
        )
    } else {
        default_rally
    };

    if !ready_pairs.is_empty() {
        match cmd {
            MilitaryCommand::DefendBase => {
                let nearest_threat = engine
                    .units
                    .iter()
                    .filter(|u| engine.are_hostile(team, u.team))
                    .min_by(|a, b| {
                        let da = (a.x - base_pos.0).powi(2) + (a.y - base_pos.1).powi(2);
                        let db = (b.x - base_pos.0).powi(2) + (b.y - base_pos.1).powi(2);
                        da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .map(|u| (u.x, u.y))
                    .unwrap_or(base_pos);

                let form_pos = crate::formation::compute_formation_positions(
                    &ready_pairs,
                    start_center,
                    nearest_threat,
                    form,
                );

                for (uid, tx, ty, off_x, off_y) in form_pos {
                    if let Some(u) = engine.get_unit_mut_by_id(uid) {
                        if let UnitOrder::AttackTarget { .. } = u.order {
                            continue;
                        }
                        u.formation_offset = (off_x, off_y);
                        u.order = UnitOrder::AttackMove { x: tx, y: ty };
                    }
                }
            }
            MilitaryCommand::HarassWorkers => {
                let opp_worker_pos = engine
                    .units
                    .iter()
                    .find(|u| engine.are_hostile(team, u.team) && u.unit_type == UnitType::Engineer)
                    .map(|u| (u.x, u.y))
                    .unwrap_or(default_opp_worker_pos);

                let form_pos = crate::formation::compute_formation_positions(
                    &ready_pairs,
                    start_center,
                    opp_worker_pos,
                    form,
                );

                for (uid, tx, ty, off_x, off_y) in form_pos {
                    if let Some(u) = engine.get_unit_mut_by_id(uid) {
                        if let UnitOrder::AttackTarget { .. } = u.order {
                            continue;
                        }
                        u.formation_offset = (off_x, off_y);
                        u.order = UnitOrder::AttackMove { x: tx, y: ty };
                    }
                }
            }
            MilitaryCommand::HarassOrAttack | MilitaryCommand::AllOutAssault => {
                let target = engine
                    .buildings
                    .iter()
                    .find(|b| {
                        engine.are_hostile(team, b.team)
                            && b.building_type == BuildingType::CommandCenter
                    })
                    .map(|b| (b.x, b.y))
                    .unwrap_or(default_opp_base);

                let form_pos = crate::formation::compute_formation_positions(
                    &ready_pairs,
                    start_center,
                    target,
                    form,
                );

                for (uid, tx, ty, off_x, off_y) in form_pos {
                    if let Some(u) = engine.get_unit_mut_by_id(uid) {
                        if let UnitOrder::AttackTarget { .. } = u.order {
                            continue;
                        }
                        if let UnitOrder::AttackMove { x, y } = u.order {
                            let d_sq = (x - target.0).powi(2) + (y - target.1).powi(2);
                            if d_sq < 90.0_f32.powi(2) {
                                continue;
                            }
                        }

                        u.formation_offset = (off_x, off_y);
                        u.order = UnitOrder::AttackMove { x: tx, y: ty };
                    }
                }
            }
            MilitaryCommand::SiegePush => {
                // Nhắm thẳng vào tháp pháo hoặc nhà chính đối phương
                let target = engine
                    .buildings
                    .iter()
                    .find(|b| {
                        engine.are_hostile(team, b.team)
                            && b.building_type == BuildingType::TurretTower
                    })
                    .map(|b| (b.x, b.y))
                    .or_else(|| {
                        engine
                            .buildings
                            .iter()
                            .find(|b| {
                                engine.are_hostile(team, b.team)
                                    && b.building_type == BuildingType::CommandCenter
                            })
                            .map(|b| (b.x, b.y))
                    })
                    .unwrap_or(default_opp_base);

                let form_pos = crate::formation::compute_formation_positions(
                    &ready_pairs,
                    start_center,
                    target,
                    form,
                );

                for (uid, tx, ty, off_x, off_y) in form_pos {
                    if let Some(u) = engine.get_unit_mut_by_id(uid) {
                        if let UnitOrder::AttackTarget { .. } = u.order {
                            continue;
                        }
                        u.formation_offset = (off_x, off_y);
                        u.order = UnitOrder::AttackMove { x: tx, y: ty };
                    }
                }
            }
            MilitaryCommand::SupportAlly(target) | MilitaryCommand::AttackSpecific(target) => {
                let form_pos = crate::formation::compute_formation_positions(
                    &ready_pairs,
                    start_center,
                    target,
                    form,
                );

                for (uid, tx, ty, off_x, off_y) in form_pos {
                    if let Some(u) = engine.get_unit_mut_by_id(uid) {
                        if let UnitOrder::AttackTarget { .. } = u.order {
                            continue;
                        }
                        u.formation_offset = (off_x, off_y);
                        u.order = UnitOrder::AttackMove { x: tx, y: ty };
                    }
                }
            }
            MilitaryCommand::Regroup => {
                let form_pos = crate::formation::compute_formation_positions(
                    &ready_pairs,
                    start_center,
                    default_rally,
                    form,
                );

                for (uid, tx, ty, off_x, off_y) in form_pos {
                    if let Some(u) = engine.get_unit_mut_by_id(uid) {
                        if let UnitOrder::AttackTarget { .. } = u.order {
                            continue;
                        }
                        if let UnitOrder::MoveTo { x, y } = u.order {
                            let d_sq =
                                (x - default_rally.0).powi(2) + (y - default_rally.1).powi(2);
                            if d_sq < 100.0_f32.powi(2) {
                                continue;
                            }
                        }

                        u.formation_offset = (off_x, off_y);
                        u.order = UnitOrder::MoveTo { x: tx, y: ty };
                    }
                }
            }
        }
    }

    // Điều phối các công trình di động của team AI:
    // - LaserArtillery tiến công theo cánh quân tới mục tiêu
    // - Warship chỉ lên một phần tới vị trí hỗ trợ trung tuyến để tạo lính gần chiến trường mà không lao sâu vào căn cứ địch
    let movable_target = match cmd {
        MilitaryCommand::DefendBase => base_pos,
        MilitaryCommand::Regroup => default_rally,
        MilitaryCommand::SupportAlly(t) | MilitaryCommand::AttackSpecific(t) => t,
        _ => default_opp_base,
    };
    let attack_axis_target = match cmd {
        MilitaryCommand::SupportAlly(t) | MilitaryCommand::AttackSpecific(t) => t,
        _ => default_opp_base,
    };
    let (warship_support_pos, _, _) = compute_spawner_support_pos(
        base_pos,
        start_center,
        attack_axis_target,
        is_regroup || is_defend_base,
        360.0,
        700.0,
        0.65,
    );
    let forward_rally = if is_regroup || is_defend_base {
        default_rally
    } else {
        start_center
    };

    for b in engine.buildings.iter_mut() {
        if b.team == team && b.speed > 0.0 && b.build_progress >= 1.0 {
            let is_warship = b.building_type == BuildingType::Warship;
            if is_warship {
                b.rally_x = forward_rally.0;
                b.rally_y = forward_rally.1;
            }
            if !is_defend_base && ai_state.recovering_units.contains_key(&b.id) {
                continue;
            }
            let target_pos = if is_warship {
                warship_support_pos
            } else {
                movable_target
            };
            if !matches!(b.order, UnitOrder::AttackTarget { .. }) {
                b.order = if is_regroup {
                    UnitOrder::MoveTo {
                        x: target_pos.0,
                        y: target_pos.1,
                    }
                } else {
                    UnitOrder::AttackMove {
                        x: target_pos.0,
                        y: target_pos.1,
                    }
                };
            }
        }
    }

    enforce_team_recovery_holds_with_target(
        engine,
        team,
        ai_state,
        is_defend_base,
        is_regroup,
        Some(start_center),
        Some(attack_axis_target),
    );
}
