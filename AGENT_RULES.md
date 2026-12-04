# AGENT RULES // BATTLEFIELD BLUEPRINT
### Quy tắc & Kỷ luật Kỹ thuật Tuyệt đối Dành cho AI Agent

---

## MỤC LỤC
1. [Nguyên Tắc Kiến Trúc Cốt Lõi](#1-nguyên-tắc-kiến-trúc-cốt-lõi)
2. [Kỷ Luật Hiệu Năng & Quản Lý Bộ Nhớ](#2-kỷ-luật-hiệu-năng--quản-lý-bộ-nhớ)
3. [Quy Chuẩn Tài Nguyên & Đồ Họa / Âm Thanh Thủ Tục](#3-quy-chuẩn-tài-nguyên--đồ-họa--âm-thanh-thủ-tục)
4. [Quy Tắc Biên Dịch & Đồng Bộ WASM Bridge](#4-quy-tắc-biên-dịch--đồng-bộ-wasm-bridge)
5. [Ma Trận Cân Bằng Chiến Đấu, Kinh Tế & Tiến Hóa](#5-ma-trận-cân-bằng-chiến-đấu-kinh-tế--tiến-hóa)
6. [Hệ Thống Auto-Play & Deep RL](#6-hệ-thống-auto-play--deep-rl)
7. [Quy Chuẩn Giao Diện React 19 & Multi-Canvas Blueprint UI](#7-quy-chuẩn-giao-diện-react-19--multi-canvas-blueprint-ui)
8. [Danh Sách Điều Cấm Kỵ (Anti-Patterns)](#8-danh-sách-điều-cấm-kỵ)

---

## 1. NGUYÊN TẮC KIẾN TRÚC CỐT LÕI

### 1.1. Single Source of Truth
- Mọi logic trò chơi (tọa độ, di chuyển, khai thác, xây dựng, lãnh thổ, hàng đợi huấn luyện, máu, khiên, 4 chỉ số kháng, sát thương, đạn đạo, vòng ma thuật, tiến hóa/tu vi, nghiên cứu công nghệ 4 nhánh, chuyên hóa, Fog of War `96x96`, Auto-Play, AI RL) **CHỈ ĐƯỢC TÍNH TOÁN TRONG RUST ENGINE (`rust-engine/src/`)**.
- React 19 và TypeScript (`src/`) **KHÔNG** tự tính toán mô phỏng hay thay đổi trạng thái trận đấu cục bộ; React chỉ hiển thị các Modal/Overlay ngoài canvas và chuyển tiếp input/command sang WASM.

### 1.2. Kiến Trúc 2 Vòng Lặp Tách Rời (Decoupled Simulation & Render Loops)
- **Vòng lặp Mô phỏng (`engine_sim_step(now_ms)`)**: Được `App.tsx` gọi định kỳ (8ms interval) với bộ tích lũy bước thời gian cố định `FIXED_TIMESTEP = 1.0 / 60.0` (60Hz), nhân theo `game_speed` (`1.0x – 2.0x`), tối đa `12` sub-steps/lần (`advance_sim_accumulator`). Nhờ vậy tốc độ game luôn chuẩn xác bất kể FPS màn hình.
- **Vòng lặp Dựng hình (`engine_render_frame(now_ms, mouse_x, mouse_y)`)**: Chạy độc lập theo cơ chế Frame Pacing (`MessageChannel` / `requestAnimationFrame` / `setTimeout`), hỗ trợ `V-Sync` (tự đo tần số quét thực qua `screenRefreshRate.ts`), `60`, `90`, `120`, `240`, hoặc `unlimited` FPS. Có nội suy vị trí `render_alpha` từ `prev_x/prev_y` đến `x/y`.

### 1.3. Giao Thức Giao Tiếp 2 Chiều (Bridge Protocol)
- **Thao tác bản đồ & HUD canvas**: Chuyển trực tiếp từ React canvas handlers sang WASM qua `wasmBridge`:
  `onMouseDown`, `onMouseUp`, `onMouseMove` (lưu `mouseX`/`mouseY` và truyền vào `engine_render_frame`), `onMouseWheel`, `onKeyDown`, `onKeyUp`, `resize`.
- **Từ React sang Rust (`ReactToEngineCommand` trong `rust-engine/src/bridge.rs`)**:
  Gửi JSON qua `wasmBridge.sendCommand(cmd)` với các biến thể hợp lệ:
  - `StartGame { difficulty, slots }`
  - `SetPaused { paused }`
  - `SetGameSpeed { speed }`
  - `UpgradeTech { tech_id }`
  - `UpdateSettings { sound_volume, camera_speed, auto_pause, show_grid, fps_limit, game_speed }`
  - `RestartGame`
  - `UpdateAutoPlayConfig { config_json }`
  - `TogglePriorityTech { tech_id }`
  - `SetFormation { formation }`
  - `ChooseSpecialization { path }`
- **Từ Rust sang React (`EngineToReactEvent` trong `rust-engine/src/bridge.rs`)**:
  Thu thập qua `poll_events_from_engine()`:
  - `SyncState` (tài nguyên, dân số, đội hình, `tech_state` & `autoplay_state` khi dirty, `game_time`, `is_paused`, `game_speed`)
  - `OpenTechTreeModal`, `OpenSettingsModal`, `OpenAutoPlayModal`, `OpenGuideModal`
  - `PlaySound { sound }`
  - `GameOver { player_won, stats_json }`

---

## 2. KỶ LUẬT HIỆU NĂNG & QUẢN LÝ BỘ NHỚ

Trò chơi vận hành trên bản đồ $4800 \times 4800$ với tối đa 8 người chơi và hàng trăm thực thể đồng thời.

### 2.1. Zero-Allocation & `SimScratchpad` trong Vòng Lặp Tick
- **CẤM** cấp phát heap lặp đi lặp lại (`Vec::new()`, `Box::new()`, string formatting không cần thiết) trong các vòng lặp duyệt từng đơn vị/đạn/công trình bên trong `simulation::step()`.
- **BẮT BUỘC** tận dụng `engine.scratchpad` (`SimScratchpad` trong `engine.rs`) bằng mẫu `std::mem::take` -> `.clear()` -> xử lý -> trả lại vào `engine.scratchpad`.
- Tận dụng các dirty flags (`top_bar_dirty`, `minimap_dirty`, `selection_dirty`, `command_card_dirty`, `overlay_dirty`, `fog_dirty`, `tech_dirty`, `autoplay_dirty`) để không vẽ lại HUD canvas hoặc serialize JSON khi trạng thái chưa đổi.

### 2.2. Truy Vấn Không Gian $O(1)$ Qua `SpatialGrid`
- Bản đồ sử dụng lưới không gian $33 \times 33$ ô với `CELL_SIZE = 150.0` (`rust-engine/src/spatial_grid.rs`).
- Khi tìm mục tiêu tấn công, xử lý AoE, vòng ma thuật, dậm chấn động hoặc va chạm đơn vị: **BẮT BUỘC** gọi `spatial_grid.ensure_synced(...)` và truy vấn qua các phương thức của `SpatialGrid` (như `for_each_hostile_in_radius`, `find_nearest_hostile`, v.v.).
- **TUYỆT ĐỐI CẤM** viết vòng lặp $O(N^2)$ duyệt toàn bộ `engine.units` / `engine.buildings` để tìm mục tiêu cho từng đơn vị.

### 2.3. Tối Ưu Hóa Render & Tránh GC Spikes Phía JS
- Phía Rust WebGPU (`renderer/gpu/`): Dùng `GpuCacheManager` và `TextureAtlas` để bake các sprite vector thủ tục vào GPU atlas; dựng cảnh bằng instanced `SpriteBatch` + `FogPass` + `shaders.wgsl`.
- Phía React/TS (`App.tsx`): Không tạo object/closure dư thừa hoặc gây re-render React component ở tần số 60–240Hz; trạng thái HUD realtime chạy hoàn toàn trên các canvas chuyên biệt do Rust vẽ.

---

## 3. QUY CHUẨN TÀI NGUYÊN & ĐỒ HỌA / ÂM THANH THỦ TỤC

### 3.1. 100% Đồ Họa Vector & Procedural GPU Atlas
- Toàn bộ đơn vị Người Que (Stickman 2.5D), công trình, mỏ quặng, đạn đạo, tia laser, phi kiếm, vòng ma thuật và hiệu ứng hạt được dựng bằng hình học vector toán học trong `rust-engine/src/renderer/` (`units.rs`, `buildings.rs`, `effects.rs`, `environment.rs`, `gpu_cache.rs`, `gpu/`).
- **CẤM** thêm file ảnh bitmap hoặc vector tĩnh bên ngoài (`.png`, `.jpg`, `.jpeg`, `.webp`, `.svg`, `.gif`) vào dự án.

### 3.2. 100% Âm Thanh Tổng Hợp Web Audio API
- Mọi âm thanh được tạo thời gian thực bằng `OscillatorNode` và `GainNode` trong `src/audio/soundEngine.ts` (`ProceduralAudioEngine`), kích hoạt khi Rust đẩy `EngineToReactEvent::PlaySound { sound }`.
- Danh sách preset hiện có trong `soundEngine.ts`: `click`, `order`, `attack_order`, `train_unit`, `place_building`, `research_start`, `research_complete`, `victory`, `defeat`, `error`, `forbidden_cast`, `tremor`, `ascension`, `warship_spawn`.
- **CẤM** thêm file âm thanh tĩnh (`.mp3`, `.wav`, `.ogg`, `.flac`).

---

## 4. QUY TẮC BIÊN DỊCH & ĐỒNG BỘ WASM BRIDGE

### 4.1. Quy Trình Khi Sửa Mã Rust (`rust-engine/`)
1. **Kiểm tra Unit Tests**:
   ```bash
   cargo test -p rust-engine
   ```
2. **Biên dịch WebAssembly**:
   ```bash
   ./build-wasm.sh
   # hoặc: npm run build:wasm
   ```
   *(Lưu ý: `build-wasm.sh` chạy `cargo build -p rust-engine --target wasm32-unknown-unknown --release` và `wasm-bindgen --target web --out-dir src/wasm-pkg ...`.)*
3. **Đồng bộ TypeScript & Kiểm tra Build**:
   - Nếu sửa `bridge.rs`, `config/types.rs`, `resources.rs`, hoặc `autoplay/types.rs`: cập nhật interface tương ứng trong `src/bridge/wasmBridge.ts` và các modal liên quan.
   - Chạy kiểm tra type & bundle:
     ```bash
     npm run lint
     npm run build
     ```

### 4.2. Bảo Vệ Thư Mục Output WASM
- **KHÔNG** chỉnh sửa thủ công bất kỳ file nào trong `src/wasm-pkg/` vì toàn bộ sẽ bị ghi đè khi chạy `./build-wasm.sh`.

---

## 5. MA TRẬN CÂN BẰNG CHIẾN ĐẤU, KINH TẾ & TIẾN HÓA

### 5.1. Công Thức 4 Hệ Sát Thương (`simulation/combat.rs`)
Mọi đơn vị và công trình đều có 4 chỉ số kháng (`physical`, `energy`, `explosive`, `arcane`) trong `Resistances`:
- Công thức tính sát thương thực nhận trong `calculate_effective_damage(raw_dmg, dmg_type, res)`:
  - Mỗi hệ sát thương tra cứu trực tiếp chỉ số kháng tương ứng của hệ đó (`Physical -> res.physical`, `Energy -> res.energy`, `Explosive -> res.explosive`, `Arcane -> res.arcane`).
  - Hệ số nhận sát thương: `factor = (1.0 - r.clamp(-0.5, 0.85)).max(0.1)`, kết quả `(raw_dmg * factor).max(1.0)`.
- Cơ chế đặc biệt theo hệ/đơn vị:
  - **Energy**: Bắn tia Laser liên tục (`LaserMarksman`, `LaserArtillery`) tích cộng dồn `laser_stacks`, hoặc chém Plasma (`ShockTrooper`).
  - **Explosive**: Sát thương lan AoE (`DarkRocketeer` `50px`, `AcidBaneling` `70px` với `x2` sát thương lên công trình, `Warship` `55px`, `TurretTower` sau khi có `dark_matter_rockets`).
  - **Arcane**: Phi kiếm của dòng `TaoistSwordmaster` và pháp trận / Cấm Chú `% Max HP` của dòng `VoidWarlock` -> `ForbiddenWarlock` -> `Sage`.
  - **Corrosive Curse (`corrosive_curse`)**: Đòn đánh làm giảm vĩnh viễn `-0.04` cả 4 chỉ số kháng của đơn vị địch (tối thiểu `0.0`).
  - **SuperTitan Damage Cap**: Mỗi lần nhận sát thương, `SuperTitan` chịu tối đa `super_titan_max_damage_pct` (mặc định `5%` `max_hp`).

### 5.2. Cấu Trúc Kinh Tế 3 Tài Nguyên (`config/constants.rs`, `config/types.rs`, `simulation/economy.rs`)
- **Khởi đầu (`EconomyConfig::default()`)**: `200 Minerals`, `50 Energy`, `4 / 10 Supply`, sản lượng năng lượng nền `+2.0⚡/s`.
- **Minerals (💎)**: `Engineer` khai thác `10` quặng/chuyến trong `2.0s` (`15` quặng trong `1.4s` sau `optical_drills`).
- **Energy (⚡)**: Mỗi `PowerReactor` sinh `+8⚡/s` (`+50%` với `overcharged_reactors`).
- **Supply (👥)**: `base_max_supply = 10`, mỗi `SupplyDepot` hoàn thành cộng `+8` trần dân số.
- **Energy Converter**: Khi tổng `Energy > 1000.0` (`ENERGY_CONVERSION_THRESHOLD`), mỗi trạm tiêu thụ tối đa `30⚡/s` (`CONVERT_ENERGY_PER_SEC`) để tạo `10💎/s` (`CONVERT_MINERALS_PER_SEC`), tỷ lệ `3:1`.
- **Lãnh thổ xây dựng (`constants.rs`)**: `CommandCenter` tạo bán kính `550px`, các công trình thường tạo `220px`; `Warship` & `LaserArtillery` có `territory_radius = 0` và chỉ xây được khi đã chọn chuyên hóa `Science`.

### 5.3. Thực Thể Chiến Trường & Cây Công Nghệ
- **17 `UnitType`**:
  - 10 binh chủng cơ bản/nhánh (`Engineer`, `ShockTrooper`, `Rifleman`, `Vanguard`, `LaserMarksman`, `DarkRocketeer`, `TaoistSwordmaster`, `VoidWarlock`, `BehemothTitan`, `AcidBaneling`) + `BroodQueen` (mở khóa tại Barracks khi chọn chuyên hóa `Monster`).
  - 6 dạng tiến hóa / đột phá: 3 cảnh giới Kiếm Tiên (`SwordmasterNascentSoul`, `SwordmasterSpiritSevering`, `SwordmasterTribulation`), 2 cấp Pháp Sư (`ForbiddenWarlock`, `Sage`), và `SuperTitan` (biến dị từ `BehemothTitan`).
- **8 `BuildingType`**:
  - 6 công trình tĩnh (`CommandCenter`, `SupplyDepot`, `PowerReactor`, `Barracks`, `TurretTower`, `EnergyConverter`) + 2 công trình cơ động tối thượng thuộc chuyên hóa `Science` (`Warship`, `LaserArtillery`).
- **34 Công nghệ (`19` cơ bản + `15` mở rộng sau chuyên hóa)**:
  - 4 nhánh cơ bản: `science` (4), `magic` (4), `monster` (4), `logistics` (7). Tối đa `1` nghiên cứu/nhánh, tổng tối đa `4` nghiên cứu song song.
  - Sau khi mở đủ 19 công nghệ cơ bản, chọn 1 trong 3 hướng chuyên hóa (`science`, `magic`, `monster`) để mở khóa nhánh công nghệ mở rộng tương ứng (`5` Science, `4` Magic, `6` Monster).

---

## 6. HỆ THỐNG AUTO-PLAY & DEEP RL

### 6.1. Loop Cards Engine (`rust-engine/src/autoplay/`)
- Mỗi `AutoLoop` gồm danh sách `AutoCard` (`conditions: Vec<AutoCondition>`, `action: AutoAction`).
- `AutoCondition` hiện có: `Always`, `SupplyNearCap`, `UnitCountLessThan`, `UnitCountGreaterThan`, `MineralsGreaterThan`, `EnergyGreaterThan`, `ReactorPerConverterRatio`, `BuildingCountLessThan`.
- `AutoAction` hiện có: `TrainUnit`, `BuildStructure`, `ResearchTech`, `AttackWave`, `Delay`.
- Hỗ trợ `TurretDefenseLine` (`p1`, `p2`, `spacing`, `rows`, `row_spacing`) và `preferred_specialization` / `preferred_formation`.
- `archetypes.rs` lưu 7 archetype mẫu (`AutoTrainingArchetype`).

### 6.2. Mạng Deep Dual-Head MLP (`rust-engine/src/rl.rs`)
- **Kiến trúc cố định**: `STATE_DIM = 64` $\to$ `Hidden 1 (512, LeakyReLU 0.01)` $\to$ `Hidden 2 (256, LeakyReLU 0.01)` $\to$ Dual Head (`ACTION_DIM = 15` hành động chiến lược + `FORMATION_DIM = 6` đội hình: `Line`, `Wedge`, `Box`, `Scatter`, `Circle`, `Column`).
- **Tổng tham số**: Đúng `170,005` weights & biases.
- **Model hợp nhất**: `assets/rl_model.json` và `rust-engine/assets/rl_model.json` (được nhúng vào WASM qua `include_str!("../assets/rl_model.json")` trong `rl.rs`).
- **Huấn luyện (`train_bot.rs`, `train_bot.sh`, `cuda/rl_kernel.cu`)**:
  - Chạy **100% Bot-vs-Bot Self-Play** kết hợp **Champion Pool** (tối đa 6 champion) và **Multi-Agent Experience Sharing** trên cả 6 kịch bản (`1v1`, `2v2`, `3v3`, `4v4`, `2v2v2`, `8-FFA`), tăng tốc bằng CUDA Persistent VRAM Buffer (tự động fallback sang CPU nếu không có GPU).

---

## 7. QUY CHUẨN GIAO DIỆN REACT 19 & MULTI-CANVAS BLUEPRINT UI

### 7.1. Multi-Canvas HUD + Tactical Blueprint Theme
- Giao diện chiến trường gồm 6 thẻ `<canvas>` trong `src/App.tsx`:
  1. World Canvas (WebGPU/WebGL2 hoặc Canvas 2D fallback)
  2. Top Bar Canvas (`100vw x 48px`)
  3. Minimap Canvas (`220 x 220px`, góc dưới trái)
  4. Selection Info Panel Canvas (`480 x 180px`, đáy giữa)
  5. Command Card Canvas (`285 x 238px`, đáy phải)
  6. Dynamic Overlay Canvas (Box select, con trỏ Attack-Move, Floating text, Debug FPS overlay)
- Thẩm mỹ React Modals: Nền tối `#020813` / `bg-slate-950`, viền Cyan phát sáng, `font-mono`, chữ hoa kỹ thuật, icon `lucide-react`.

### 7.2. Cơ Chế Auto-Pause & Phím Tắt Toàn Cục
- Trong `src/App.tsx`, khi đang trong trận (`isInGame`) và mở `TechTreeModal`, `GuideModal`, hoặc `SettingsModal`: nếu `settings.autoPause === true`, React tự động gửi `{ type: 'SetPaused', paused: true }` sang WASM và tự bỏ tạm dừng khi đóng modal (nếu lần pause đó do auto-pause kích hoạt).
- **Bảo toàn đầy đủ phím tắt**: `Space` (Pause/Resume), `A` (Attack-Move), `C` (Đặt Command Center khi chọn Engineer), `F` (Đổi đội hình), `T` (Tech Tree), `B` (Auto-Play), `H` (Guide), `ESC` (Hủy lệnh / Đóng modal / Settings), `=`/`-` (Tốc độ game `1.0x–2.0x`), `WASD`/Mũi tên (Camera), `F3`/`~`/`` ` `` (Debug FPS overlay).

---

## 8. DANH SÁCH ĐIỀU CẤM KỴ

❌ **1. KHÔNG thêm file ảnh hoặc âm thanh tĩnh** vào dự án.  
❌ **2. KHÔNG đưa logic tính toán gameplay vào React**; React chỉ hiển thị và gửi `ReactToEngineCommand`.  
❌ **3. KHÔNG viết vòng lặp $O(N^2)$** duyệt toàn bộ đơn vị/công trình; luôn dùng `SpatialGrid`.  
❌ **4. KHÔNG cấp phát heap tràn lan trong vòng lặp tick**; luôn tái sử dụng `SimScratchpad`.  
❌ **5. KHÔNG sửa tay các file trong `src/wasm-pkg/`**; luôn sửa Rust rồi chạy `./build-wasm.sh`.  
❌ **6. KHÔNG thay đổi số chiều `64 -> 512 -> 256 -> 15 + 6` của `RlBrain`** mà không cập nhật đồng thời `rl.rs`, `ai/state.rs`, `bin/train_bot.rs` và `cuda/rl_kernel.cu`.  
❌ **7. KHÔNG phá vỡ chữ ký `ReactToEngineCommand` / `EngineToReactEvent`** giữa `bridge.rs` và `wasmBridge.ts`, hoặc làm mất các phím tắt mặc định.
