use super::constants::VOID_WARLOCK_DEFAULT_MAX_HP_DPS;
use super::types::{
    BuildingStatsConfig, EconomyConfig, GameConfig, RenderConfig, SpecializationConfig,
    TechItemConfig, UnitStatsConfig,
};
use crate::components::{DamageType, Resistances};
use std::collections::HashMap;

impl Default for GameConfig {
    fn default() -> Self {
        let mut units = HashMap::new();
        let mut buildings = HashMap::new();
        let mut techs = HashMap::new();

        // 1. UNITS
        units.insert(
            "Engineer".to_string(),
            UnitStatsConfig {
                name: "ENGINEER // WORKER".to_string(),
                short_name: "WORKER".to_string(),
                description: "Huấn luyện thợ mỏ / kỹ sư xây dựng.".to_string(),
                hp: 90.0,
                speed: 120.0,
                attack_range: 30.0,
                attack_damage: 5.0,
                attack_cooldown: 1.0,
                damage_type: DamageType::Physical,
                aoe_radius: 0.0,
                resistances: Resistances {
                    physical: 0.05,
                    energy: 0.0,
                    explosive: 0.0,
                    arcane: 0.0,
                },
                cost_minerals: 50.0,
                cost_energy: 0.0,
                training_time: 5.0,
                percent_max_hp_dps: 0.0,
            },
        );

        units.insert(
            "ShockTrooper".to_string(),
            UnitStatsConfig {
                name: "STRIKER // SHOCK TROOPER".to_string(),
                short_name: "STRIKER".to_string(),
                description: "Kiếm sĩ Plasma, chạy nhanh, chém mạnh.".to_string(),
                hp: 160.0,
                speed: 140.0,
                attack_range: 40.0,
                attack_damage: 22.0,
                attack_cooldown: 0.8,
                damage_type: DamageType::Energy,
                aoe_radius: 0.0,
                resistances: Resistances {
                    physical: 0.15,
                    energy: 0.20,
                    explosive: 0.05,
                    arcane: 0.10,
                },
                cost_minerals: 75.0,
                cost_energy: 0.0,
                training_time: 7.0,
                percent_max_hp_dps: 0.0,
            },
        );

        units.insert(
            "Rifleman".to_string(),
            UnitStatsConfig {
                name: "MARKSMAN // RIFLEMAN".to_string(),
                short_name: "RIFLE".to_string(),
                description: "Xạ thủ súng trường tầm xa.".to_string(),
                hp: 120.0,
                speed: 110.0,
                attack_range: 160.0,
                attack_damage: 14.0,
                attack_cooldown: 1.1,
                damage_type: DamageType::Physical,
                aoe_radius: 0.0,
                resistances: Resistances {
                    physical: 0.10,
                    energy: 0.05,
                    explosive: 0.05,
                    arcane: 0.05,
                },
                cost_minerals: 100.0,
                cost_energy: 20.0,
                training_time: 8.0,
                percent_max_hp_dps: 0.0,
            },
        );

        units.insert(
            "Vanguard".to_string(),
            UnitStatsConfig {
                name: "VANGUARD // SHIELDER".to_string(),
                short_name: "SHIELD".to_string(),
                description: "Vệ binh khiên chắn năng lượng, mỗi 5s nhận khiên 100.".to_string(),
                hp: 320.0,
                speed: 90.0,
                attack_range: 45.0,
                attack_damage: 18.0,
                attack_cooldown: 1.2,
                damage_type: DamageType::Physical,
                aoe_radius: 0.0,
                resistances: Resistances {
                    physical: 0.40,
                    energy: 0.50,
                    explosive: 0.40,
                    arcane: 0.30,
                },
                cost_minerals: 150.0,
                cost_energy: 50.0,
                training_time: 12.0,
                percent_max_hp_dps: 0.0,
            },
        );

        units.insert(
            "LaserMarksman".to_string(),
            UnitStatsConfig {
                name: "SIEGE // LASER MARKSMAN".to_string(),
                short_name: "LASER".to_string(),
                description: "Tia Laser liên tục mỗi 0.2s, sát thương tăng dần theo thời gian."
                    .to_string(),
                hp: 110.0,
                speed: 95.0,
                attack_range: 220.0,
                attack_damage: 1.0,
                attack_cooldown: 0.2,
                damage_type: DamageType::Energy,
                aoe_radius: 0.0,
                resistances: Resistances {
                    physical: 0.05,
                    energy: 0.30,
                    explosive: 0.0,
                    arcane: 0.15,
                },
                cost_minerals: 175.0,
                cost_energy: 100.0,
                training_time: 15.0,
                percent_max_hp_dps: 0.0,
            },
        );

        units.insert(
            "DarkRocketeer".to_string(),
            UnitStatsConfig {
                name: "DARK TECH // ROCKETEER".to_string(),
                short_name: "ROCKET".to_string(),
                description: "Bệ phóng Rocket nổ AoE tầm xa.".to_string(),
                hp: 140.0,
                speed: 95.0,
                attack_range: 200.0,
                attack_damage: 50.0,
                attack_cooldown: 1.5,
                damage_type: DamageType::Explosive,
                aoe_radius: 50.0,
                resistances: Resistances {
                    physical: 0.20,
                    energy: 0.10,
                    explosive: 0.35,
                    arcane: 0.05,
                },
                cost_minerals: 160.0,
                cost_energy: 80.0,
                training_time: 14.0,
                percent_max_hp_dps: 0.0,
            },
        );

        units.insert(
            "TaoistSwordmaster".to_string(),
            UnitStatsConfig {
                name: "CELESTIAL // SWORDMASTER".to_string(),
                short_name: "SWORD".to_string(),
                description:
                    "Ngự phi kiếm chân khí Arcane, tích 1 kiếm/s (tối đa 7), hồi 3% MaxHP/s, tốc đánh 0.1s."
                        .to_string(),
                hp: 170.0,
                speed: 130.0,
                attack_range: 140.0,
                attack_damage: 40.0,
                attack_cooldown: 0.1,
                damage_type: DamageType::Arcane,
                aoe_radius: 10.0,
                resistances: Resistances {
                    physical: 0.15,
                    energy: 0.35,
                    explosive: 0.15,
                    arcane: 0.45,
                },
                cost_minerals: 180.0,
                cost_energy: 90.0,
                training_time: 15.0,
                percent_max_hp_dps: 0.0,
            },
        );

        units.insert(
            "SwordmasterNascentSoul".to_string(),
            UnitStatsConfig {
                name: "NASCENT SOUL // SWORDMASTER".to_string(),
                short_name: "NASCENT".to_string(),
                description:
                    "Kiếm Tiên tu vi Nguyên Anh: hồi 2 kiếm/s (tối đa 8), hồi 5% MaxHP/s, uy lực phi kiếm mạnh hơn."
                        .to_string(),
                hp: 210.0,
                speed: 135.0,
                attack_range: 150.0,
                attack_damage: 44.0,
                attack_cooldown: 0.1,
                damage_type: DamageType::Arcane,
                aoe_radius: 12.0,
                resistances: Resistances {
                    physical: 0.20,
                    energy: 0.40,
                    explosive: 0.20,
                    arcane: 0.55,
                },
                cost_minerals: 220.0,
                cost_energy: 120.0,
                training_time: 18.0,
                percent_max_hp_dps: 0.0,
            },
        );

        units.insert(
            "SwordmasterSpiritSevering".to_string(),
            UnitStatsConfig {
                name: "SPIRIT SEVERING // SWORDMASTER".to_string(),
                short_name: "SPIRIT".to_string(),
                description:
                    "Kiếm Tiên tu vi Hóa Thần: hồi 3 kiếm/s (tối đa 9), hồi 7% MaxHP/s, kiếm khí vàng xuyên giáp."
                        .to_string(),
                hp: 260.0,
                speed: 142.0,
                attack_range: 160.0,
                attack_damage: 48.0,
                attack_cooldown: 0.1,
                damage_type: DamageType::Arcane,
                aoe_radius: 14.0,
                resistances: Resistances {
                    physical: 0.25,
                    energy: 0.45,
                    explosive: 0.25,
                    arcane: 0.65,
                },
                cost_minerals: 280.0,
                cost_energy: 160.0,
                training_time: 22.0,
                percent_max_hp_dps: 0.0,
            },
        );

        units.insert(
            "SwordmasterTribulation".to_string(),
            UnitStatsConfig {
                name: "TRIBULATION // SWORDMASTER".to_string(),
                short_name: "TRIB".to_string(),
                description:
                    "Kiếm Tiên tu vi Độ Kiếp: hồi 4 kiếm/s (tối đa 10), hồi 10% MaxHP/s, kiếm trận tối thượng."
                        .to_string(),
                hp: 320.0,
                speed: 150.0,
                attack_range: 175.0,
                attack_damage: 52.0,
                attack_cooldown: 0.1,
                damage_type: DamageType::Arcane,
                aoe_radius: 16.0,
                resistances: Resistances {
                    physical: 0.30,
                    energy: 0.50,
                    explosive: 0.30,
                    arcane: 0.75,
                },
                cost_minerals: 360.0,
                cost_energy: 220.0,
                training_time: 26.0,
                percent_max_hp_dps: 0.0,
            },
        );

        units.insert(
            "VoidWarlock".to_string(),
            UnitStatsConfig {
                name: "VOID // SHADOW WARLOCK".to_string(),
                short_name: "WARLOCK".to_string(),
                description:
                    "Mỗi 2s triệu hồi vòng ma thuật tồn tại 5s, đốt 10% HP tối đa mỗi giây."
                        .to_string(),
                hp: 135.0,
                speed: 100.0,
                attack_range: 125.0,
                attack_damage: 0.0,
                attack_cooldown: 2.0,
                damage_type: DamageType::Arcane,
                aoe_radius: 75.0,
                resistances: Resistances {
                    physical: 0.10,
                    energy: 0.25,
                    explosive: 0.20,
                    arcane: 0.50,
                },
                cost_minerals: 200.0,
                cost_energy: 120.0,
                training_time: 16.0,
                percent_max_hp_dps: VOID_WARLOCK_DEFAULT_MAX_HP_DPS,
            },
        );

        units.insert(
            "BehemothTitan".to_string(),
            UnitStatsConfig {
                name: "BEHEMOTH // TITAN".to_string(),
                short_name: "TITAN".to_string(),
                description: "Cự thú HP khủng, dậm chấn động diện rộng.".to_string(),
                hp: 650.0,
                speed: 60.0,
                attack_range: 55.0,
                attack_damage: 40.0,
                attack_cooldown: 1.5,
                damage_type: DamageType::Physical,
                aoe_radius: 35.0,
                resistances: Resistances {
                    physical: 0.50,
                    energy: 0.20,
                    explosive: 0.20,
                    arcane: 0.10,
                },
                cost_minerals: 250.0,
                cost_energy: 100.0,
                training_time: 20.0,
                percent_max_hp_dps: 0.0,
            },
        );

        units.insert(
            "AcidBaneling".to_string(),
            UnitStatsConfig {
                name: "SWARM // ACID BANELING".to_string(),
                short_name: "BANELING".to_string(),
                description: "Bọ cảm tử tự nổ axit AoE cực lớn, x2 sát thương lên công trình."
                    .to_string(),
                hp: 100.0,
                speed: 160.0,
                attack_range: 25.0,
                attack_damage: 90.0,
                attack_cooldown: 0.5,
                damage_type: DamageType::Explosive,
                aoe_radius: 70.0,
                resistances: Resistances {
                    physical: 0.05,
                    energy: 0.05,
                    explosive: 0.20,
                    arcane: 0.20,
                },
                cost_minerals: 60.0,
                cost_energy: 30.0,
                training_time: 6.0,
                percent_max_hp_dps: 0.0,
            },
        );

        units.insert(
            "ForbiddenWarlock".to_string(),
            UnitStatsConfig {
                name: "ARCHMAGE // FORBIDDEN WARLOCK".to_string(),
                short_name: "FORBIDDEN".to_string(),
                description:
                    "Tiến hóa từ Warlock. Niệm 2s gọi Cấm Chú nổ 50% MaxHP + đốt 10%/s trong 5s."
                        .to_string(),
                hp: 240.0,
                speed: 105.0,
                attack_range: 210.0,
                attack_damage: 0.0,
                attack_cooldown: 3.0,
                damage_type: DamageType::Arcane,
                aoe_radius: 125.0,
                resistances: Resistances {
                    physical: 0.20,
                    energy: 0.35,
                    explosive: 0.25,
                    arcane: 0.65,
                },
                cost_minerals: 320.0,
                cost_energy: 220.0,
                training_time: 24.0,
                percent_max_hp_dps: 0.10,
            },
        );

        units.insert(
            "Sage".to_string(),
            UnitStatsConfig {
                name: "ASCENDED // SAGE".to_string(),
                short_name: "SAGE".to_string(),
                description:
                    "Hiền Giả tối thượng thăng cấp từ Cấm Chú Pháp Sư. Thi triển Cấm Chú tức thì không cần niệm phép."
                        .to_string(),
                hp: 340.0,
                speed: 112.0,
                attack_range: 240.0,
                attack_damage: 0.0,
                attack_cooldown: 2.8,
                damage_type: DamageType::Arcane,
                aoe_radius: 140.0,
                resistances: Resistances {
                    physical: 0.25,
                    energy: 0.45,
                    explosive: 0.30,
                    arcane: 0.75,
                },
                cost_minerals: 450.0,
                cost_energy: 320.0,
                training_time: 30.0,
                percent_max_hp_dps: 0.12,
            },
        );

        units.insert(
            "SuperTitan".to_string(),
            UnitStatsConfig {
                name: "APEX // SUPER TITAN".to_string(),
                short_name: "SUPERTITAN".to_string(),
                description:
                    "Cự thú tối thượng. Mỗi đòn nhận tối đa 5% MaxHP, dậm chấn động khi đi & đánh."
                        .to_string(),
                hp: 1400.0,
                speed: 65.0,
                attack_range: 65.0,
                attack_damage: 75.0,
                attack_cooldown: 1.3,
                damage_type: DamageType::Physical,
                aoe_radius: 55.0,
                resistances: Resistances {
                    physical: 0.60,
                    energy: 0.35,
                    explosive: 0.35,
                    arcane: 0.25,
                },
                cost_minerals: 450.0,
                cost_energy: 200.0,
                training_time: 28.0,
                percent_max_hp_dps: 0.0,
            },
        );

        units.insert(
            "BroodQueen".to_string(),
            UnitStatsConfig {
                name: "SWARM // BROOD QUEEN".to_string(),
                short_name: "QUEEN".to_string(),
                description: "Không có chỉ số tấn công. Liên tục đẻ ra AcidBaneling miễn phí."
                    .to_string(),
                hp: 420.0,
                speed: 85.0,
                attack_range: 0.0,
                attack_damage: 0.0,
                attack_cooldown: 6.0,
                damage_type: DamageType::Explosive,
                aoe_radius: 0.0,
                resistances: Resistances {
                    physical: 0.25,
                    energy: 0.20,
                    explosive: 0.30,
                    arcane: 0.30,
                },
                cost_minerals: 280.0,
                cost_energy: 180.0,
                training_time: 18.0,
                percent_max_hp_dps: 0.0,
            },
        );

        // 2. BUILDINGS
        buildings.insert(
            "CommandCenter".to_string(),
            BuildingStatsConfig {
                name: "HQ COMMAND CENTER".to_string(),
                short_name: "HQ CC".to_string(),
                description: "Trung tâm chỉ huy mở rộng.".to_string(),
                hp: 2000.0,
                cost_minerals: 400.0,
                cost_energy: 0.0,
                width: 90.0,
                height: 90.0,
                build_time: 15.0,
                resistances: Resistances {
                    physical: 0.80,
                    energy: 0.60,
                    explosive: 0.25,
                    arcane: 0.20,
                },
                supply_bonus: 10,
                energy_per_sec: 0.0,
                turret_range: 250.0,
                turret_damage: 100.0,
                turret_cooldown: 1.0,
                turret_damage_type: DamageType::Physical,
                turret_projectile_speed: 900.0,
                territory_radius: super::constants::TERRITORY_RADIUS_COMMAND_CENTER,
                speed: 0.0,
                max_shield: 0.0,
                shield_recharge_interval: 0.0,
                turret_aoe_radius: 0.0,
                auto_spawn_interval: 0.0,
                auto_spawn_units: Vec::new(),
            },
        );

        buildings.insert(
            "SupplyDepot".to_string(),
            BuildingStatsConfig {
                name: "SUPPLY DEPOT".to_string(),
                short_name: "SUPPLY".to_string(),
                description: "Tăng Giới hạn dân số (Supply).".to_string(),
                hp: 800.0,
                cost_minerals: 100.0,
                cost_energy: 0.0,
                width: 60.0,
                height: 60.0,
                build_time: 8.0,
                resistances: Resistances {
                    physical: 0.20,
                    energy: 0.15,
                    explosive: 0.10,
                    arcane: 0.05,
                },
                supply_bonus: 8,
                energy_per_sec: 0.0,
                turret_range: 0.0,
                turret_damage: 0.0,
                turret_cooldown: 0.0,
                turret_damage_type: DamageType::Physical,
                turret_projectile_speed: 900.0,
                territory_radius: super::constants::TERRITORY_RADIUS_STANDARD,
                speed: 0.0,
                max_shield: 0.0,
                shield_recharge_interval: 0.0,
                turret_aoe_radius: 0.0,
                auto_spawn_interval: 0.0,
                auto_spawn_units: Vec::new(),
            },
        );

        buildings.insert(
            "PowerReactor".to_string(),
            BuildingStatsConfig {
                name: "POWER REACTOR".to_string(),
                short_name: "REACTOR".to_string(),
                description: "Tăng tốc độ sản sinh Năng lượng.".to_string(),
                hp: 700.0,
                cost_minerals: 120.0,
                cost_energy: 0.0,
                width: 60.0,
                height: 60.0,
                build_time: 10.0,
                resistances: Resistances {
                    physical: 0.15,
                    energy: 0.25,
                    explosive: 0.05,
                    arcane: 0.15,
                },
                supply_bonus: 0,
                energy_per_sec: 8.0,
                turret_range: 0.0,
                turret_damage: 0.0,
                turret_cooldown: 0.0,
                turret_damage_type: DamageType::Physical,
                turret_projectile_speed: 900.0,
                territory_radius: super::constants::TERRITORY_RADIUS_STANDARD,
                speed: 0.0,
                max_shield: 0.0,
                shield_recharge_interval: 0.0,
                turret_aoe_radius: 0.0,
                auto_spawn_interval: 0.0,
                auto_spawn_units: Vec::new(),
            },
        );

        buildings.insert(
            "Barracks".to_string(),
            BuildingStatsConfig {
                name: "BARRACKS".to_string(),
                short_name: "BARRACKS".to_string(),
                description: "Trại huấn luyện lính chiến đấu.".to_string(),
                hp: 1200.0,
                cost_minerals: 150.0,
                cost_energy: 0.0,
                width: 80.0,
                height: 70.0,
                build_time: 12.0,
                resistances: Resistances {
                    physical: 0.35,
                    energy: 0.20,
                    explosive: 0.25,
                    arcane: 0.15,
                },
                supply_bonus: 0,
                energy_per_sec: 0.0,
                turret_range: 0.0,
                turret_damage: 0.0,
                turret_cooldown: 0.0,
                turret_damage_type: DamageType::Physical,
                turret_projectile_speed: 900.0,
                territory_radius: super::constants::TERRITORY_RADIUS_STANDARD,
                speed: 0.0,
                max_shield: 0.0,
                shield_recharge_interval: 0.0,
                turret_aoe_radius: 0.0,
                auto_spawn_interval: 0.0,
                auto_spawn_units: Vec::new(),
            },
        );

        buildings.insert(
            "TurretTower".to_string(),
            BuildingStatsConfig {
                name: "TURRET TOWER".to_string(),
                short_name: "TURRET".to_string(),
                description: "Tháp phòng thủ tự động bắn tỉa.".to_string(),
                hp: 900.0,
                cost_minerals: 125.0,
                cost_energy: 50.0,
                width: 50.0,
                height: 50.0,
                build_time: 10.0,
                resistances: Resistances {
                    physical: 0.85,
                    energy: 0.60,
                    explosive: 0.35,
                    arcane: 0.30,
                },
                supply_bonus: 0,
                energy_per_sec: 0.0,
                turret_range: 250.0,
                turret_damage: 25.0,
                turret_cooldown: 1.0,
                turret_damage_type: DamageType::Energy,
                turret_projectile_speed: 900.0,
                territory_radius: super::constants::TERRITORY_RADIUS_STANDARD,
                speed: 0.0,
                max_shield: 0.0,
                shield_recharge_interval: 0.0,
                turret_aoe_radius: 0.0,
                auto_spawn_interval: 0.0,
                auto_spawn_units: Vec::new(),
            },
        );

        buildings.insert(
            "EnergyConverter".to_string(),
            BuildingStatsConfig {
                name: "ENERGY CONVERTER".to_string(),
                short_name: "CONVERT".to_string(),
                description: "Tự động chuyển Năng lượng dư thừa thành Vàng.".to_string(),
                hp: 850.0,
                cost_minerals: 150.0,
                cost_energy: 50.0,
                width: 65.0,
                height: 65.0,
                build_time: 12.0,
                resistances: Resistances {
                    physical: 0.25,
                    energy: 0.35,
                    explosive: 0.10,
                    arcane: 0.25,
                },
                supply_bonus: 0,
                energy_per_sec: 0.0,
                turret_range: 0.0,
                turret_damage: 0.0,
                turret_cooldown: 0.0,
                turret_damage_type: DamageType::Physical,
                turret_projectile_speed: 900.0,
                territory_radius: super::constants::TERRITORY_RADIUS_STANDARD,
                speed: 0.0,
                max_shield: 0.0,
                shield_recharge_interval: 0.0,
                turret_aoe_radius: 0.0,
                auto_spawn_interval: 0.0,
                auto_spawn_units: Vec::new(),
            },
        );

        let spec_defaults = SpecializationConfig::default();

        buildings.insert(
            "Warship".to_string(),
            BuildingStatsConfig {
                name: "ORBITAL // WARSHIP".to_string(),
                short_name: "WARSHIP".to_string(),
                description:
                    "Chiến hạm di động bắn Rocket & tự sản xuất đội quân Khoa học miễn phí."
                        .to_string(),
                hp: 2400.0,
                cost_minerals: 500.0,
                cost_energy: 350.0,
                width: 100.0,
                height: 70.0,
                build_time: 25.0,
                resistances: Resistances {
                    physical: 0.55,
                    energy: 0.45,
                    explosive: 0.35,
                    arcane: 0.25,
                },
                supply_bonus: 0,
                energy_per_sec: 0.0,
                turret_range: 280.0,
                turret_damage: 65.0,
                turret_cooldown: 1.4,
                turret_damage_type: DamageType::Explosive,
                turret_projectile_speed: 750.0,
                territory_radius: 0.0,
                speed: 60.0,
                max_shield: 0.0,
                shield_recharge_interval: 0.0,
                turret_aoe_radius: 55.0,
                auto_spawn_interval: spec_defaults.warship_spawn_interval,
                auto_spawn_units: spec_defaults.warship_spawn_units.clone(),
            },
        );

        buildings.insert(
            "LaserArtillery".to_string(),
            BuildingStatsConfig {
                name: "PRISM // LASER ARTILLERY".to_string(),
                short_name: "LASER TANK".to_string(),
                description:
                    "Xe pháo laser di động tích stack sát thương theo thời gian & có khiên năng lượng."
                        .to_string(),
                hp: 1100.0,
                cost_minerals: 320.0,
                cost_energy: 220.0,
                width: 70.0,
                height: 55.0,
                build_time: 18.0,
                resistances: Resistances {
                    physical: 0.40,
                    energy: 0.50,
                    explosive: 0.25,
                    arcane: 0.20,
                },
                supply_bonus: 0,
                energy_per_sec: 0.0,
                turret_range: 260.0,
                turret_damage: 1.0,
                turret_cooldown: 0.2,
                turret_damage_type: DamageType::Energy,
                turret_projectile_speed: 2400.0,
                territory_radius: 0.0,
                speed: 80.0,
                max_shield: 300.0,
                shield_recharge_interval: 5.0,
                turret_aoe_radius: 0.0,
                auto_spawn_interval: 0.0,
                auto_spawn_units: Vec::new(),
            },
        );

        // 3. TECHS
        techs.insert(
            "focused_laser".to_string(),
            TechItemConfig {
                name: "Focused Laser".to_string(),
                branch: "science".to_string(),
                cost_minerals: 250.0,
                cost_energy: 200.0,
                research_time: 20.0,
            },
        );
        techs.insert(
            "energy_shielding".to_string(),
            TechItemConfig {
                name: "Energy Shielding".to_string(),
                branch: "science".to_string(),
                cost_minerals: 180.0,
                cost_energy: 150.0,
                research_time: 15.0,
            },
        );
        techs.insert(
            "dark_matter_rockets".to_string(),
            TechItemConfig {
                name: "Dark Matter Rockets".to_string(),
                branch: "science".to_string(),
                cost_minerals: 220.0,
                cost_energy: 120.0,
                research_time: 18.0,
            },
        );
        techs.insert(
            "titan_alloy_plating".to_string(),
            TechItemConfig {
                name: "Titan Alloy Plating".to_string(),
                branch: "science".to_string(),
                cost_minerals: 300.0,
                cost_energy: 180.0,
                research_time: 25.0,
            },
        );
        techs.insert(
            "celestial_flying_swords".to_string(),
            TechItemConfig {
                name: "Celestial Flying Swords".to_string(),
                branch: "magic".to_string(),
                cost_minerals: 260.0,
                cost_energy: 160.0,
                research_time: 22.0,
            },
        );
        techs.insert(
            "golden_bell_shield".to_string(),
            TechItemConfig {
                name: "Golden Bell Shield".to_string(),
                branch: "magic".to_string(),
                cost_minerals: 200.0,
                cost_energy: 140.0,
                research_time: 16.0,
            },
        );
        techs.insert(
            "corrosive_curse".to_string(),
            TechItemConfig {
                name: "Corrosive Curse".to_string(),
                branch: "magic".to_string(),
                cost_minerals: 180.0,
                cost_energy: 160.0,
                research_time: 16.0,
            },
        );
        techs.insert(
            "void_cataclysm".to_string(),
            TechItemConfig {
                name: "Void Cataclysm".to_string(),
                branch: "magic".to_string(),
                cost_minerals: 320.0,
                cost_energy: 240.0,
                research_time: 28.0,
            },
        );
        techs.insert(
            "primeval_scales".to_string(),
            TechItemConfig {
                name: "Primeval Scales".to_string(),
                branch: "monster".to_string(),
                cost_minerals: 220.0,
                cost_energy: 120.0,
                research_time: 18.0,
            },
        );
        techs.insert(
            "behemoth_mutation".to_string(),
            TechItemConfig {
                name: "Behemoth Mutation".to_string(),
                branch: "monster".to_string(),
                cost_minerals: 320.0,
                cost_energy: 180.0,
                research_time: 26.0,
            },
        );
        techs.insert(
            "acid_banelings".to_string(),
            TechItemConfig {
                name: "Acid Banelings".to_string(),
                branch: "monster".to_string(),
                cost_minerals: 160.0,
                cost_energy: 90.0,
                research_time: 14.0,
            },
        );
        techs.insert(
            "hive_proliferation".to_string(),
            TechItemConfig {
                name: "Hive Proliferation".to_string(),
                branch: "monster".to_string(),
                cost_minerals: 260.0,
                cost_energy: 160.0,
                research_time: 20.0,
            },
        );
        techs.insert(
            "optical_drills".to_string(),
            TechItemConfig {
                name: "Optical Drills".to_string(),
                branch: "logistics".to_string(),
                cost_minerals: 100.0,
                cost_energy: 50.0,
                research_time: 10.0,
            },
        );
        techs.insert(
            "overcharged_reactors".to_string(),
            TechItemConfig {
                name: "Overcharged Reactors".to_string(),
                branch: "logistics".to_string(),
                cost_minerals: 150.0,
                cost_energy: 100.0,
                research_time: 15.0,
            },
        );
        techs.insert(
            "fortified_blueprints".to_string(),
            TechItemConfig {
                name: "Fortified Blueprints".to_string(),
                branch: "logistics".to_string(),
                cost_minerals: 200.0,
                cost_energy: 150.0,
                research_time: 20.0,
            },
        );
        techs.insert(
            "magnetic_rounds".to_string(),
            TechItemConfig {
                name: "Magnetic Rounds".to_string(),
                branch: "logistics".to_string(),
                cost_minerals: 200.0,
                cost_energy: 150.0,
                research_time: 15.0,
            },
        );
        techs.insert(
            "exo_boosters".to_string(),
            TechItemConfig {
                name: "Exo Boosters".to_string(),
                branch: "logistics".to_string(),
                cost_minerals: 250.0,
                cost_energy: 200.0,
                research_time: 20.0,
            },
        );
        techs.insert(
            "superheated_blades".to_string(),
            TechItemConfig {
                name: "Superheated Blades".to_string(),
                branch: "logistics".to_string(),
                cost_minerals: 350.0,
                cost_energy: 300.0,
                research_time: 30.0,
            },
        );
        techs.insert(
            "overload_strike".to_string(),
            TechItemConfig {
                name: "Overload Strike".to_string(),
                branch: "logistics".to_string(),
                cost_minerals: 400.0,
                cost_energy: 350.0,
                research_time: 35.0,
            },
        );

        // === CÔNG NGHỆ MỞ RỘNG SAU CHUYÊN HÓA (EXTENDED SPECIALIZATION TECHS) ===
        // Khoa học (Science)
        techs.insert(
            "warship_rapid_deploy".to_string(),
            TechItemConfig {
                name: "Warship Rapid Deploy".to_string(),
                branch: "science".to_string(),
                cost_minerals: 350.0,
                cost_energy: 300.0,
                research_time: 22.0,
            },
        );
        techs.insert(
            "warship_heavy_ordnance".to_string(),
            TechItemConfig {
                name: "Warship Heavy Ordnance".to_string(),
                branch: "science".to_string(),
                cost_minerals: 400.0,
                cost_energy: 350.0,
                research_time: 24.0,
            },
        );
        techs.insert(
            "warship_reinforced_hull".to_string(),
            TechItemConfig {
                name: "Warship Reinforced Hull".to_string(),
                branch: "science".to_string(),
                cost_minerals: 380.0,
                cost_energy: 320.0,
                research_time: 22.0,
            },
        );
        techs.insert(
            "laser_artillery_rapid_assembly".to_string(),
            TechItemConfig {
                name: "Laser Artillery Rapid Assembly".to_string(),
                branch: "science".to_string(),
                cost_minerals: 320.0,
                cost_energy: 280.0,
                research_time: 18.0,
            },
        );
        techs.insert(
            "turret_long_range_optics".to_string(),
            TechItemConfig {
                name: "Turret Long-Range Optics".to_string(),
                branch: "science".to_string(),
                cost_minerals: 350.0,
                cost_energy: 300.0,
                research_time: 20.0,
            },
        );

        // Ma thuật (Magic)
        techs.insert(
            "forbidden_awakening".to_string(),
            TechItemConfig {
                name: "Forbidden Awakening".to_string(),
                branch: "magic".to_string(),
                cost_minerals: 340.0,
                cost_energy: 300.0,
                research_time: 20.0,
            },
        );
        techs.insert(
            "mage_arcane_barrier".to_string(),
            TechItemConfig {
                name: "Mage Arcane Barrier".to_string(),
                branch: "magic".to_string(),
                cost_minerals: 360.0,
                cost_energy: 320.0,
                research_time: 22.0,
            },
        );
        techs.insert(
            "swordmaster_enlightenment".to_string(),
            TechItemConfig {
                name: "Swordmaster Enlightenment".to_string(),
                branch: "magic".to_string(),
                cost_minerals: 350.0,
                cost_energy: 310.0,
                research_time: 20.0,
            },
        );
        techs.insert(
            "swordmaster_immortal_body".to_string(),
            TechItemConfig {
                name: "Swordmaster Immortal Body".to_string(),
                branch: "magic".to_string(),
                cost_minerals: 380.0,
                cost_energy: 340.0,
                research_time: 24.0,
            },
        );

        // Quái vật (Monster)
        techs.insert(
            "apex_mutation_boost".to_string(),
            TechItemConfig {
                name: "Apex Mutation Boost".to_string(),
                branch: "monster".to_string(),
                cost_minerals: 360.0,
                cost_energy: 300.0,
                research_time: 20.0,
            },
        );
        techs.insert(
            "super_titan_colossus".to_string(),
            TechItemConfig {
                name: "Super Titan Colossus".to_string(),
                branch: "monster".to_string(),
                cost_minerals: 420.0,
                cost_energy: 350.0,
                research_time: 25.0,
            },
        );
        techs.insert(
            "super_titan_earthshaker".to_string(),
            TechItemConfig {
                name: "Super Titan Earthshaker".to_string(),
                branch: "monster".to_string(),
                cost_minerals: 400.0,
                cost_energy: 340.0,
                research_time: 24.0,
            },
        );
        techs.insert(
            "queen_rapid_spawning".to_string(),
            TechItemConfig {
                name: "Queen Rapid Spawning".to_string(),
                branch: "monster".to_string(),
                cost_minerals: 320.0,
                cost_energy: 280.0,
                research_time: 20.0,
            },
        );
        techs.insert(
            "queen_carapace".to_string(),
            TechItemConfig {
                name: "Queen Carapace".to_string(),
                branch: "monster".to_string(),
                cost_minerals: 340.0,
                cost_energy: 290.0,
                research_time: 22.0,
            },
        );
        techs.insert(
            "titan_swift_stride".to_string(),
            TechItemConfig {
                name: "Titan Swift Stride".to_string(),
                branch: "monster".to_string(),
                cost_minerals: 350.0,
                cost_energy: 300.0,
                research_time: 20.0,
            },
        );

        Self {
            units,
            buildings,
            economy: EconomyConfig::default(),
            techs,
            render: RenderConfig::default(),
            specialization: spec_defaults,
        }
    }
}
