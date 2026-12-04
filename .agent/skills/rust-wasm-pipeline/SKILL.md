---
name: rust-wasm-pipeline
description: "Quy trình can thiệp và phát triển Rust Engine cho RTS game Battlefield Blueprint: ECS, SimScratchpad Zero-Allocation, Spatial Grid O(1), Fog of War, Simulation 60Hz tách rời Render, cargo test, biên dịch WebAssembly và đồng bộ bridge.rs <-> wasmBridge.ts."
---

# SKILL: Rust Wasm Pipeline (Battlefield Blueprint)

Kỹ năng này hướng dẫn Agent cách can thiệp, mở rộng và bảo trì lõi mô phỏng Rust Engine và đường ống WebAssembly trong dự án **Battlefield Blueprint**.

---

## 1. Bản Đồ Cấu Trúc Rust Engine (`rust-engine/src/`)

```text
rust-engine/
├── assets/rl_model.json        # Trọng số RL 170,005 tham số được include_str! vào WASM
├── build.rs                    # Tự động phát hiện & biên dịch CUDA kernel (khi target != wasm32)
└── src/
    ├── ai/                     # State 64D (state.rs), Reward shaping, Macro Ops & Reflexes
    ├── autoplay/               # Loop Cards Executor, Turret Line Placement, 7 Archetypes
    ├── bin/train_bot.rs        # Trainer Headless đa luồng CPU & GPU Self-Play + Champion Pool
    ├── bridge.rs               # Enum ReactToEngineCommand & EngineToReactEvent (JSON/serde)
    ├── components.rs           # ECS structs: 17 UnitType, 8 BuildingType, 6 FormationType, Projectile...
    ├── config/                 # constants.rs, types.rs, defaults.rs (GameConfig)
    ├── cuda/rl_kernel.cu       # Kernel CUDA C++ Persistent VRAM Buffer cho Deep RL
    ├── cuda_accel.rs           # Rust FFI wrapper gọi CUDA (fallback CPU nếu không có GPU)
    ├── engine.rs               # GameEngine & SimScratchpad (bộ đệm tái sử dụng Zero-Allocation)
    ├── fog.rs                  # Ma trận sương mù Fog of War 96x96
    ├── formation.rs            # Tính toán tọa độ 6 đội hình (Line, Wedge, Box, Scatter, Circle, Column)
    ├── lib.rs                  # wasm-bindgen exports: init_engine_webgpu, engine_sim_step, engine_render_frame...
    ├── map.rs                  # Bản đồ 4800x4800, cụm mỏ khoáng sản, chướng ngại vật, 8 spawn slots
    ├── renderer/               # WebGPU/WebGL2 (wgpu 24.0), GPU Cache Atlas, WGSL & Canvas 2D HUD
    ├── resources.rs            # PlayerEconomy, TechTreeState (19+15 techs), SpecializationPath, CameraState
    ├── rl.rs                   # Mạng Deep Dual-Head MLP (RlBrain: 64 -> 512 -> 256 -> 15 + 6)
    ├── simulation/             # combat, economy, units, buildings, commands, input, hud_input, tests
    └── spatial_grid.rs         # Lưới không gian 33x33 (CELL_SIZE = 150.0) tối ưu truy vấn O(1)
```

---

## 2. Kỷ Luật Lập Trình Rust

1. **Tách 2 Vòng Lặp Độc Lập (`lib.rs` & `simulation/mod.rs`)**:
   - `engine_sim_step(now_ms)` gọi `simulation::advance_sim_accumulator(engine, delta_sec)` với `FIXED_TIMESTEP = 1.0 / 60.0` (tối đa `12` sub-steps/lần), nhân theo `game_speed` (`1.0x – 2.0x`).
   - `engine_render_frame(now_ms, mouse_x, mouse_y)` chỉ dựng hình và cập nhật `render_alpha` để nội suy giữa `prev_x/prev_y` và `x/y`. Không bao giờ cộng dồn thời gian mô phỏng trong hàm render.
2. **Zero-Allocation Với `SimScratchpad`**:
   - Trong `simulation::step()`, không cấp phát `Vec::new()` hoặc `format!()` bừa bãi trong vòng lặp từng entity.
   - Tái sử dụng các vector trong `engine.scratchpad` bằng mẫu `std::mem::take` $\to$ `.clear()` $\to$ trả lại vào `engine.scratchpad`.
3. **Truy Vấn Không Gian $O(1)$ Qua `SpatialGrid`**:
   ```rust
   // ĐÚNG: Đồng bộ và duyệt lân cận O(1) không cấp phát heap
   let factions = engine.team_factions();
   engine.spatial_grid.ensure_synced(&engine.units, &engine.buildings, &factions);

   engine.spatial_grid.for_each_hostile_in_radius(
       glam::Vec2::new(x, y),
       radius,
       my_faction,
       |entity, dist| {
           // Xử lý entity (is_building, index, id, pos, radius)
       },
   );

   // SAI: Duyệt lặp O(N^2) toàn bộ mảng units/buildings cho mỗi đơn vị
   ```
   *(Các helper khác trong `spatial_grid.rs`: `find_nearest_hostile`, `has_hostile_in_radius`, `get_unit_by_id`, `get_building_by_id`.)*
4. **An Toàn Runtime**:
   - Tránh `unwrap()` trên dữ liệu động/chuỗi JSON từ JS trong vòng lặp chính; không để WASM panic.

---

## 3. Quy Trình Kiểm Thử, Biên Dịch & Đồng Bộ WASM

### Bước 1: Kiểm thử Unit Test Rust
```bash
cargo test -p rust-engine
# Hoặc chạy theo module:
cargo test -p rust-engine -- simulation
cargo test -p rust-engine -- autoplay
```

### Bước 2: Biên dịch sang WebAssembly
```bash
./build-wasm.sh
# Hoặc: npm run build:wasm
```
Script sẽ chạy:
1. `cargo build -p rust-engine --target wasm32-unknown-unknown --release`
2. `wasm-bindgen --target web --out-dir src/wasm-pkg "$WASM_PATH"`

*(Không sửa tay bất kỳ file nào trong `src/wasm-pkg/`.)*

### Bước 3: Đồng bộ Bridge `bridge.rs` $\leftrightarrow$ `src/bridge/wasmBridge.ts`
- **Downlink (`ReactToEngineCommand`)**: `StartGame`, `SetPaused`, `SetGameSpeed`, `UpgradeTech`, `UpdateSettings`, `RestartGame`, `UpdateAutoPlayConfig`, `TogglePriorityTech`, `SetFormation`, `ChooseSpecialization`.
- **Uplink (`EngineToReactEvent`)**: `SyncState`, `OpenTechTreeModal`, `OpenSettingsModal`, `OpenAutoPlayModal`, `OpenGuideModal`, `PlaySound`, `GameOver`.
- **Input trực tiếp**: Điều khiển chuột/phím trên bản đồ & Command Card đi thẳng từ `wasmBridge` vào `handle_mouse_*` / `handle_key_*` $\to$ `simulation/input.rs` & `hud_input.rs` (không đi qua JSON command).
- Sau khi đồng bộ interface trong `src/bridge/wasmBridge.ts`, luôn xác minh bằng:
  ```bash
  npm run lint
  npm run build
  ```
