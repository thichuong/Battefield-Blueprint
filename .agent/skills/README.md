# BATTLEFIELD BLUEPRINT — AGENT SKILLS REGISTRY

Thư mục này chứa các kỹ năng chuyên biệt (Agent Skills) được đồng bộ theo kiến trúc thực tế của dự án **Battlefield Blueprint** (Rust 2021 + WASM + `wgpu` + React 19 + Deep RL CUDA).

---

## 🗂️ Danh Mục Kỹ Năng

| Tên Kỹ Năng | Đường Dẫn | Phạm Vi Trách Nhiệm |
| :--- | :--- | :--- |
| **`rust-wasm-pipeline`** | [`.agent/skills/rust-wasm-pipeline/SKILL.md`](./rust-wasm-pipeline/SKILL.md) | Rust RTS Engine (`simulation/`, `engine.rs`, `SimScratchpad`), `SpatialGrid` $O(1)$, Fog of War `96x96`, `cargo test -p rust-engine`, `./build-wasm.sh` và đồng bộ `bridge.rs` $\leftrightarrow$ `wasmBridge.ts`. |
| **`gameplay-balancing-rl`** | [`.agent/skills/gameplay-balancing-rl/SKILL.md`](./gameplay-balancing-rl/SKILL.md) | Ma trận 4 hệ sát thương & kháng, kinh tế 3 tài nguyên (`30⚡ -> 10💎/s`), 17 `UnitType`, 8 `BuildingType`, 34 công nghệ (`19+15`) & 3 hướng chuyên hóa, Auto-Play Loop Cards và huấn luyện Deep RL Dual-Head MLP (`170,005` tham số) trên GPU CUDA / CPU Self-Play. |
| **`procedural-render-audio`** | [`.agent/skills/procedural-render-audio/SKILL.md`](./procedural-render-audio/SKILL.md) | Đồ họa vector thủ tục 100% (`renderer/` Canvas 2D, `GpuCacheManager`, `wgpu 24.0` WebGPU/WebGL2 + WGSL shaders) và bộ tổng hợp âm thanh Web Audio API (`soundEngine.ts`, 14 presets). |
| **`react-blueprint-ui`** | [`.agent/skills/react-blueprint-ui/SKILL.md`](./react-blueprint-ui/SKILL.md) | Giao diện React 19 + Tailwind CSS phong cách Blueprint Neon, 6-canvas Multi-Canvas HUD, Frame Pacing (`screenRefreshRate.ts`), Modals (`MainMenu`, `TechTreeModal`, `AutoPlayModal`, `TurretDefenseModal`, `SettingsModal`, `GuideModal`, `GameOverModal`, `ConfirmModal`), Auto-Pause và phím tắt. |

---

## 🚀 Cách Kích Hoạt Kỹ Năng

- Khi làm việc với **Rust, ECS, SpatialGrid, Simulation hoặc WASM Bridge**: Đọc `rust-wasm-pipeline/SKILL.md`.
- Khi làm việc với **Cân bằng game, Công nghệ, Chuyên hóa, Auto-Play hoặc Deep RL**: Đọc `gameplay-balancing-rl/SKILL.md`.
- Khi làm việc với **Vẽ Stickman/Công trình, WebGPU Shaders, GPU Atlas hoặc Web Audio Synth**: Đọc `procedural-render-audio/SKILL.md`.
- Khi làm việc với **Giao diện React, Multi-Canvas HUD, Modals, Frame Pacing hoặc Phím tắt**: Đọc `react-blueprint-ui/SKILL.md`.
