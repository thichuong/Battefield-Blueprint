# HƯỚNG DẪN AGENT HOẠT ĐỘNG (AGENT OPERATIONAL GUIDE)
## Battlefield Blueprint — Tactical Stickman RTS

> **Dành cho:** AI Coding Agents tham gia phát triển, cân bằng, tối ưu và bảo trì dự án.  
> **Mục tiêu:** Cung cấp cây quyết định và 7 quy trình vận hành chuẩn (SOP) khớp chính xác với kiến trúc thực tế của kho mã nguồn.

---

## 🧭 PHẦN 1: CÂY QUYẾT ĐỊNH & VÒNG ĐỜI XỬ LÝ NHIỆM VỤ

```text
                          [YÊU CẦU CỦA NGƯỜI DÙNG]
                                     │
         ┌───────────────────────────┼───────────────────────────┐
         ▼                           ▼                           ▼
[NHÓM I: SIMULATION & AI]    [NHÓM II: GRAPHICS/AUDIO]   [NHÓM III: UI & DEPLOY]
- Unit, Building, Tech       - Vector Stickman/Building  - MainMenu, Modals
- Combat, Economy, Map       - WebGPU WGSL / TextureAtlas- Multi-Canvas layout
- Chuyên hóa (Spec Paths)    - HUD / Minimap / Effects   - Phím tắt, Frame Pacing
- Auto-Play & Deep RL        - Web Audio Synth FX        - Cloudflare Wrangler
         │                           │                           │
         ▼                           ▼                           ▼
 Sửa Rust (`rust-engine/`)   Sửa `renderer/` hoặc        Sửa React 19 + TS
                             `src/audio/soundEngine.ts`  (`src/App.tsx`, `components/`)
         │                           │                           │
         ▼                           │                           │
 `cargo test -p rust-engine`         │                           │
         │                           │                           │
         ▼                           │                           │
 `./build-wasm.sh` (nếu sửa Rust) ◄──┘                           │
         │                                                       │
         └───────────────────────────┬───────────────────────────┘
                                     ▼
                    [ĐỒNG BỘ BRIDGE & KIỂM TRA TYPE]
                    `src/bridge/wasmBridge.ts` (nếu đổi schema)
                    `npm run lint` (`tsc -b --noEmit`)
                                     │
                                     ▼
                        [XÁC MINH BUNDLE TOÀN DIỆN]
                        `npm run build` (`build:wasm` + `tsc -b` + `vite build`)
```

---

## 📋 PHẦN 2: CÁC QUY TRÌNH VẬN HÀNH TIÊU CHUẨN (7 SOPS)

### 🔹 SOP 1: Thêm Mới Hoặc Chỉnh Sửa Binh Chủng (Unit) & Công Trình (Building)

1. **Khai báo Type & Stats trong Rust**:
   - `rust-engine/src/components.rs`: Cập nhật enum `UnitType` (17 biến thể hiện tại) hoặc `BuildingType` (8 biến thể hiện tại) cùng các helper (`cost`, `training_time`, `button_label`, `display_name`, `formation_role_tier`).
   - `rust-engine/src/config/types.rs`: Bổ sung trường cấu hình nếu cần vào `UnitStatsConfig` / `BuildingStatsConfig` / `SpecializationConfig`.
   - `rust-engine/src/config/defaults.rs`: Khai báo thông số mặc định (`hp`, `speed`, `attack_range`, `attack_damage`, `damage_type`, `aoe_radius`, `resistances`, `cost_minerals`, `cost_energy`, `training_time`/`build_time`, v.v.).
2. **Logic Mô Phỏng & Điều Khiển**:
   - `rust-engine/src/simulation/units.rs` / `buildings.rs` / `combat.rs`: Xử lý hành vi di chuyển, chiến đấu, kỹ năng riêng và áp dụng bonus công nghệ (`apply_tech_bonuses_to_unit`, `apply_tech_bonuses_to_building`).
   - `rust-engine/src/simulation/hud_input.rs` & `renderer/command_card.rs`: Cập nhật nút Command Card nếu sản xuất/xây dựng được trực tiếp (và chuột phải để hoàn tiền `try_cancel_unit`).
   - `rust-engine/src/ai/state.rs` & `ai/macro_ops.rs`: Phân loại đơn vị/công trình vào `TacticalSnapshot` nếu AI cần nhận biết.
3. **Vẽ Vector Thủ Tục**:
   - `rust-engine/src/renderer/units.rs` hoặc `buildings.rs` (Canvas 2D) và `rust-engine/src/renderer/gpu_cache.rs` + `gpu/texture_atlas.rs` + `gpu/mod.rs` (WebGPU atlas & batching).
4. **Đồng bộ TypeScript & UI**:
   - `src/bridge/wasmBridge.ts`: Đồng bộ interface nếu thay đổi `GameConfigData`.
   - `src/components/AutoPlayModal.tsx` (`ALL_UNIT_TYPES` / cấu trúc xây dựng) và `src/components/GuideModal.tsx` / `TechTreeModal.tsx` nếu có công nghệ mở khóa đi kèm.
5. **Kiểm thử & Build**:
   ```bash
   cargo test -p rust-engine
   ./build-wasm.sh
   npm run lint
   ```

---

### 🔹 SOP 2: Cân Bằng Chỉ Số Chiến Đấu & Kinh Tế

- **Các file trọng tâm**:
  - Hằng số hệ thống: `rust-engine/src/config/constants.rs` (`MAP_WIDTH`, `CELL_SIZE`, `ENERGY_CONVERSION_THRESHOLD`, `CONVERT_ENERGY_PER_SEC`, `CONVERT_MINERALS_PER_SEC`, `TERRITORY_RADIUS_*`, `VOID_WARLOCK_*`).
  - Chỉ số đơn vị, công trình, công nghệ, chuyên hóa: `rust-engine/src/config/defaults.rs` & `types.rs`.
  - Công thức sát thương & hiệu ứng: `rust-engine/src/simulation/combat.rs` (`calculate_effective_damage`, `apply_damage_to_unit_with_cap`, `handle_magic_kill_triggers`, `update_magic_circles`, `update_projectiles`).
  - Kinh tế & chuyển hóa: `rust-engine/src/simulation/economy.rs` (`update_economy`, `calculate_energy_conversion`).
- **Lưu ý quan trọng khi cân bằng**:
  - `calculate_effective_damage` đối chiếu trực tiếp `DamageType` với trường `Resistances` cùng tên (`factor = (1.0 - r.clamp(-0.5, 0.85)).max(0.1)`).
  - `EnergyConverter` trong `economy.rs` đọc hằng số `ENERGY_CONVERSION_THRESHOLD = 1000.0`, `CONVERT_ENERGY_PER_SEC = 30.0`, `CONVERT_MINERALS_PER_SEC = 10.0` từ `constants.rs` (tỷ lệ thực tế `30⚡ -> 10💎 / s`).
  - `max_supply` được tính bằng `base_max_supply + team_supply_depots * depot.supply_bonus`.
  - Sau khi sửa số liệu, luôn chạy `cargo test -p rust-engine` và `./build-wasm.sh`.

---

### 🔹 SOP 3: Mở Rộng Cây Công Nghệ & Hướng Chuyên Hóa (Tech Tree & Specialization)

1. **Khai báo State & Config trong Rust**:
   - `rust-engine/src/resources.rs`: Thêm trường `bool` vào `TechTreeState` (hiện gồm 19 công nghệ cơ bản + 15 công nghệ mở rộng sau chuyên hóa `SpecializationPath`).
   - `rust-engine/src/config/defaults.rs`: Thêm `TechItemConfig` với `branch` (`"science"`, `"magic"`, `"monster"`, hoặc `"logistics"`).
2. **Xử lý Nghiên cứu & Hiệu ứng**:
   - `rust-engine/src/simulation/commands.rs`: Cập nhật `is_tech_unlocked`, `process_update_tech_research`, `get_extended_tech_specialization` (nếu là công nghệ mở rộng), và `is_full_tech_tree_unlocked` (nếu thêm công nghệ cơ bản).
   - `rust-engine/src/autoplay/executor.rs`: Cập nhật `ALL_TECH_IDS` / logic auto research nếu cần AI/Auto-Play tự nghiên cứu.
   - `rust-engine/src/ai/state.rs`: Cập nhật `count_branch_techs` / `count_extended_techs` nếu ảnh hưởng tới vector trạng thái RL.
3. **Đồng bộ Frontend React**:
   - `src/bridge/wasmBridge.ts`: Thêm trường vào `TechState`.
   - `src/App.tsx`: Khởi tạo mặc định trong `initialGameState.tech_state`.
   - `src/components/TechTreeModal.tsx`: Thêm `TechNode` vào `TECH_NODES` (kèm `requires`, `requiredSpecialization`, `damageTypeBadge`/`resistanceBadge`).
4. **Xác minh**: `cargo test -p rust-engine && ./build-wasm.sh && npm run lint`.

---

### 🔹 SOP 4: Bổ Sung Điều Kiện, Hành Động Auto-Play & Tuyến Phòng Thủ

1. **Khai báo Rust Types**:
   - `rust-engine/src/autoplay/types.rs`: Thêm biến thể vào `AutoCondition` hoặc `AutoAction` (serde tag `"type"`), hoặc cập nhật `TurretDefenseLine`.
2. **Triển khai Thực thi**:
   - `rust-engine/src/autoplay/executor.rs`: Bổ sung xử lý điều kiện & hành động trong vòng lặp thực thi thẻ lệnh.
   - `rust-engine/src/autoplay/placement.rs`: Xử lý vị trí đặt móng nhà / rải tuyến `TurretTower` theo vector `p1 -> p2`.
   - `rust-engine/src/autoplay/archetypes.rs`: Cập nhật các archetype mẫu nếu cần.
3. **Đồng bộ TypeScript & UI**:
   - `src/bridge/wasmBridge.ts`: Cập nhật `AutoCondition`, `AutoAction`, `TurretDefenseLine`, `AutoPlayConfig`.
   - `src/components/AutoPlayModal.tsx` & `src/components/TurretDefenseModal.tsx`: Bổ sung giao diện cấu hình tương ứng.
   - `src/App.tsx`: Cập nhật `defaultAutoPlay` nếu thay đổi cấu trúc bắt buộc.
4. **Kiểm thử**:
   ```bash
   cargo test -p rust-engine -- autoplay
   ./build-wasm.sh
   npm run lint
   ```

---

### 🔹 SOP 5: Huấn Luyện & Cập Nhật Deep RL Brain (`train_bot.sh`)

Mô hình AI hợp nhất (`RlBrain`) sử dụng kiến trúc `64 -> 512 -> 256 -> (15 Actions + 6 Formations)` với `170,005` tham số.

1. **Điểm chạm kiến trúc (nếu sửa State / Action / Network)**:
   - `rust-engine/src/ai/state.rs`: Hàm trích xuất vector 64 chiều `extract_state_vector_for_team`.
   - `rust-engine/src/ai/reward.rs` & `macro_ops.rs` & `reflexes.rs`: Reward shaping, thực thi 15 `BotStrategicAction`, phản xạ vi mô.
   - `rust-engine/src/rl.rs`: Cấu trúc `RlBrain` (`STATE_DIM`, `ACTION_DIM`, `FORMATION_DIM`, `DEFAULT_HIDDEN_SIZE`, `DEFAULT_HIDDEN2_SIZE`).
   - `rust-engine/src/cuda/rl_kernel.cu` & `cuda_accel.rs`: Nhân CUDA GPU Persistent VRAM Buffer & FFI wrapper.
   - `rust-engine/src/bin/train_bot.rs`: Trình huấn luyện Headless đa luồng (100% Bot-vs-Bot Self-Play + Champion Pool + Multi-Agent Sharing).
2. **Chạy huấn luyện**:
   ```bash
   # Mặc định: 128 ván/kịch bản, dt=0.25s, max_time=1800s, threads = CPU_CORES/4, resume từ model hiện tại
   ./train_bot.sh

   # Tùy chỉnh tham số hoặc huấn luyện mới hoàn toàn từ đầu (scratch):
   ./train_bot.sh 128 0.25 1800 null false
   ```
   *(Cũng hỗ trợ CLI flags qua `cargo run --release --bin train_bot -- --mode 1v1 --episodes 64 --scratch`.)*
3. **Nhúng trọng số mới vào Game**:
   - `train_bot` ghi đồng bộ ra `assets/rl_model.json` và `rust-engine/assets/rl_model.json`.
   - Bắt buộc chạy `./build-wasm.sh` để `include_str!("../assets/rl_model.json")` trong `rl.rs` đóng gói trọng số mới vào WASM.

---

### 🔹 SOP 6: Hiệu Ứng Vector Procedural & Tổng Hợp Âm Thanh Web Audio API

1. **Đồ họa Vector & WebGPU**:
   - Hiệu ứng hạt, sóng chấn động, đạn đạo, vòng ma thuật: `rust-engine/src/renderer/effects.rs` và `rust-engine/src/renderer/gpu/mod.rs` / `shaders.wgsl`.
   - Sprite mới trong GPU Atlas: cập nhật `rust-engine/src/renderer/gpu_cache.rs` và `renderer/gpu/texture_atlas.rs`.
   - Không dùng file ảnh tĩnh.
2. **Âm thanh Thủ tục (`src/audio/soundEngine.ts`)**:
   - Thêm nhánh `case '<sound_id>':` trong `ProceduralAudioEngine.playSound(sound: string)` dùng `OscillatorNode` + `GainNode`.
   - Từ Rust (`rust-engine/src/simulation/`), phát sự kiện:
     ```rust
     engine.outgoing_events.push(EngineToReactEvent::PlaySound {
         sound: "<sound_id>".to_string(),
     });
     ```

---

### 🔹 SOP 7: Giao Diện React 19, Modals, Phím Tắt & Triển Khai Cloudflare

1. **Component Modal & HUD**:
   - Tạo hoặc sửa component trong `src/components/`, dùng phong cách Tactical Blueprint (`bg-[#020813]` / `bg-slate-950`, `border-cyan-500/...`, `font-mono`, icon `lucide-react`).
   - Lưu ý giữ nguyên kích thước 6 lớp `<canvas>` trong `src/App.tsx` khớp với `rust-engine/src/config/constants.rs` (`MINIMAP_SIZE = 220`, `SELECTION_PANEL = 480x180`, `COMMAND_CARD = 285x238`, Top Bar `48px`).
2. **Phím tắt & Auto-Pause**:
   - Đăng ký phím tắt ở `src/App.tsx` (`onKeyDown` -> gửi lên React modal state hoặc chuyển xuống `wasmBridge.onKeyDown(e.code)` -> `simulation::handle_hotkeys`).
   - Nếu mở Modal tạm dừng trận đấu, bổ sung vào `isAnyPauseModalOpen` trong `src/App.tsx` để đồng bộ với `settings.autoPause` (`SetPaused`).
3. **Kiểm tra Build & Deploy Cloudflare Workers**:
   - Cấu hình deploy tĩnh nằm trong `wrangler.jsonc` (`assets.directory = "./dist"`, SPA fallback).
   - Chạy `npm run lint`, `npm run build`, và kiểm thử local với `npm run cf:dev` (hoặc `npm run preview`).

---

## 🔍 PHẦN 3: BẢNG KIỂM TRA ĐỘ HOÀN THIỆN (VERIFICATION CHECKLIST)

Trước khi hoàn tất tác vụ, Agent cần kiểm tra:

- [ ] **Rust Tests**: `cargo test -p rust-engine` (hoặc `cargo test` tại `rust-engine/`) đạt 100% pass.
- [ ] **WASM Rebuild**: Đã chạy `./build-wasm.sh` nếu có bất kỳ sửa đổi nào trong `rust-engine/`.
- [ ] **Bridge Sync**: `ReactToEngineCommand`, `EngineToReactEvent`, `TechState`, `AutoPlayConfig`, `GameConfigData` khớp giữa `rust-engine/src/` và `src/bridge/wasmBridge.ts`.
- [ ] **TypeScript Check**: `npm run lint` (`tsc -b --noEmit`) báo 0 lỗi.
- [ ] **Production Build**: `npm run build` hoàn tất thành công ra `./dist`.
- [ ] **No Static Media**: `git status` không chứa file `.png`, `.jpg`, `.svg`, `.mp3`, `.wav` mới.
- [ ] **Performance & Hotkeys**: Không tạo allocation/O(N²) mới trong tick loop; giữ nguyên đầy đủ phím tắt (`Space`, `A`, `C`, `F`, `T`, `B`, `H`, `ESC`, `=`/`-`, `WASD`, `F3`/`~`).
