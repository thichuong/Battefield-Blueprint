---
name: gameplay-balancing-rl
description: "Quy trình cân bằng kinh tế 3 tài nguyên (30⚡ -> 10💎/s), ma trận 4 hệ sát thương & kháng, 17 đơn vị / 8 công trình / 34 công nghệ (19 cơ bản + 15 mở rộng sau chuyên hóa), Auto-Play Loop Cards và huấn luyện Deep RL Dual-Head MLP (170,005 tham số) trên GPU CUDA / CPU Self-Play."
---

# SKILL: Gameplay Balancing & Deep RL (Battlefield Blueprint)

Kỹ năng này hướng dẫn Agent hiệu chỉnh cân bằng chiến đấu/kinh tế/công nghệ, mở rộng hệ thống Auto-Play và huấn luyện mô hình Deep RL.

---

## 1. Ma Trận Cân Bằng Chiến Đấu, Kinh Tế & Thực Thể

### Công thức 4 Hệ Sát Thương & Kháng (`simulation/combat.rs`)
Mọi `Unit` và `Building` có 4 chỉ số kháng (`physical`, `energy`, `explosive`, `arcane`) trong `Resistances`:
- Hàm `calculate_effective_damage(raw_dmg, dmg_type, res)`:
  - Tra cứu trực tiếp kháng cùng hệ (`Physical -> res.physical`, `Energy -> res.energy`, `Explosive -> res.explosive`, `Arcane -> res.arcane`).
  - Công thức: `factor = (1.0 - r.clamp(-0.5, 0.85)).max(0.1)` $\implies$ `effective = (raw_dmg * factor).max(1.0)`.
- Cơ chế đặc biệt theo hệ/công nghệ:
  - **Physical**: Sát thương cơ bản (`Rifleman`, `Vanguard`, `CommandCenter`, `BehemothTitan`, `SuperTitan` với dậm chấn động AoE).
  - **Energy**: Kiếm Plasma (`ShockTrooper`), Laser tích stack sát thương (`LaserMarksman`, `LaserArtillery`), `TurretTower` cơ bản.
  - **Explosive**: Nổ lan AoE (`DarkRocketeer` `50px`, `AcidBaneling` `70px` + `x2` sát thương công trình, `Warship` `55px`, `TurretTower` sau `dark_matter_rockets`).
  - **Arcane**: Phi kiếm (`TaoistSwordmaster` 4 cảnh giới), pháp trận đốt `% Max HP/s` (`VoidWarlock`) và Cấm Chú (`ForbiddenWarlock`, `Sage`).
  - **Corrosive Curse (`corrosive_curse`)**: Giảm vĩnh viễn `-0.04` cả 4 chỉ số kháng của đơn vị địch mỗi lần trúng đòn/tick (tối thiểu `0.0`).
  - **SuperTitan Damage Cap**: Mỗi đòn đánh trúng `SuperTitan` chịu tối đa `5% Max HP` (`super_titan_max_damage_pct`).

### Hệ thống 3 Tài Nguyên & Chuyển Hóa (`constants.rs`, `types.rs`, `economy.rs`)
- **Khởi đầu (`EconomyConfig::default()`)**: `200 Minerals`, `50 Energy`, `4 / 10 Supply`, năng lượng nền `+2.0⚡/s`.
- **Minerals (💎)**: `Engineer` đào `10💎` trong `2.0s` (`15💎` trong `1.4s` với `optical_drills`).
- **Energy (⚡)**: Mỗi `PowerReactor` sinh `+8⚡/s` (`+50%` với `overcharged_reactors`).
- **Supply (👥)**: `base_max_supply = 10` + `8` cho mỗi `SupplyDepot` hoàn thành.
- **Energy Converter**: Khi `Energy > 1000.0` (`ENERGY_CONVERSION_THRESHOLD`), mỗi trạm tiêu thụ tối đa `30⚡/s` (`CONVERT_ENERGY_PER_SEC`) để tạo `10💎/s` (`CONVERT_MINERALS_PER_SEC`) — tỷ lệ **3:1**.

### Đơn vị, Công trình & Cây Công nghệ (`config/defaults.rs`, `resources.rs`, `commands.rs`)
- **17 `UnitType`**: 10 binh chủng chuẩn (`Engineer`, `ShockTrooper`, `Rifleman`, `Vanguard`, `LaserMarksman`, `DarkRocketeer`, `TaoistSwordmaster`, `VoidWarlock`, `BehemothTitan`, `AcidBaneling`) + `BroodQueen` (chuyên hóa `Monster`) + 6 cấp tiến hóa/đột phá (`SwordmasterNascentSoul`, `SwordmasterSpiritSevering`, `SwordmasterTribulation`, `ForbiddenWarlock`, `Sage`, `SuperTitan`).
- **8 `BuildingType`**: 6 công trình tĩnh + 2 công trình di động thuộc chuyên hóa `Science` (`Warship`, `LaserArtillery`).
- **34 Công nghệ**: `19` công nghệ cơ bản thuộc 4 nhánh (`science`: 4, `magic`: 4, `monster`: 4, `logistics`: 7; tối đa 1 nghiên cứu/nhánh, tổng 4 song song) + chọn 1 trong 3 `SpecializationPath` (`science`, `magic`, `monster`) mở khóa `15` công nghệ mở rộng (`5` Science, `4` Magic, `6` Monster).

---

## 2. Hệ Thống Auto-Play (Loop Cards Engine)

- **Cấu trúc (`rust-engine/src/autoplay/types.rs`)**:
  - `AutoCondition`: `Always`, `SupplyNearCap`, `UnitCountLessThan`, `UnitCountGreaterThan`, `MineralsGreaterThan`, `EnergyGreaterThan`, `ReactorPerConverterRatio`, `BuildingCountLessThan`.
  - `AutoAction`: `TrainUnit`, `BuildStructure`, `ResearchTech`, `AttackWave`, `Delay`.
  - `TurretDefenseLine`: Kéo tuyến phòng thủ `p1 -> p2`, cấu hình `spacing`, `rows`, `row_spacing`.
- **Các file liên quan**:
  - `rust-engine/src/autoplay/types.rs`, `executor.rs`, `placement.rs`, `archetypes.rs` (7 archetype mẫu).
  - `src/bridge/wasmBridge.ts`, `src/components/AutoPlayModal.tsx`, `src/components/TurretDefenseModal.tsx`.

---

## 3. Huấn Luyện AI Deep RL (`train_bot.sh` & `bin/train_bot.rs`)

### Kiến trúc Não bộ Duy nhất (`assets/rl_model.json` & `rust-engine/assets/rl_model.json`)
- **Đầu vào (`STATE_DIM = 64`)** trong `rust-engine/src/ai/state.rs`: Mã hóa giai đoạn trận đấu, kinh tế, sản lượng năng lượng & chuyển hóa, quân lực, tiến độ 19+15 công nghệ & chuyên hóa, cơ cấu đồng minh/địch, mức đe dọa căn cứ.
- **Mạng ẩn**: `512` neurons $\to$ `256` neurons (LeakyReLU $\alpha = 0.01$).
- **Đầu ra Kép (Dual-Head)**: `15` `BotStrategicAction` + `6` `FormationType`.
- **Tổng tham số**: Đúng `170,005` tham số.

### Lịch trình & Lệnh Huấn Luyện
`train_bot.rs` huấn luyện **100% Bot-vs-Bot Self-Play** kết hợp **Champion Pool** (tối đa 6 champion) và **Multi-Agent Experience Sharing** trên 6 kịch bản (`1v1`, `2v2`, `3v3`, `4v4`, `2v2v2`, `8-FFA`), tăng tốc bằng CUDA Persistent VRAM Buffer (`rust-engine/src/cuda/rl_kernel.cu`, fallback CPU nếu không có GPU):

```bash
# Mặc định (128 ván/kịch bản, dt=0.25s, max_time=1800s, threads = CPU_CORES/4, resume)
./train_bot.sh

# Huấn luyện lại từ đầu (trọng số ngẫu nhiên He/Xavier)
./train_bot.sh 128 0.25 1800 null false

# Chạy riêng 1 chế độ bằng CLI flags
cd rust-engine && cargo run --release --bin train_bot -- --mode 1v1 --episodes 64 --resume
```

### Quy tắc bắt buộc sau khi huấn luyện
Luôn chạy `./build-wasm.sh` để `include_str!("../assets/rl_model.json")` trong `rl.rs` nhúng trọng số mới nhất vào gói WebAssembly.
