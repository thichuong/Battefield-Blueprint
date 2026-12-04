# AGENTS.md — Agent System Specification
## Project: Battlefield Blueprint (Tactical Stickman RTS)

> **Mục đích tài liệu:** Đặc tả kiến trúc tổng quan và các quy tắc bắt buộc dành cho mọi AI Coding Agents khi đọc, phân tích, chỉnh sửa hoặc mở rộng mã nguồn trong kho lưu trữ này.

---

## ⚡ Quick Reference Matrix for Agents

| Thành phần | Công nghệ chủ đạo | Thư mục / File chính | Trách nhiệm chính |
| :--- | :--- | :--- | :--- |
| **Simulation Core** | Rust 2021 + ECS | `rust-engine/src/simulation/`, `engine.rs`, `spatial_grid.rs` | Mô phỏng cố định `60Hz` (nhân tốc độ `1.0x–2.0x`), di chuyển, khai thác, xây dựng, combat, kinh tế, Fog of War |
| **WASM Bridge** | `wasm-bindgen` + JSON | `rust-engine/src/lib.rs`, `bridge.rs`, `src/bridge/wasmBridge.ts` | Tách vòng lặp `engine_sim_step` & `engine_render_frame`; kênh lệnh `ReactToEngineCommand` & sự kiện `EngineToReactEvent` |
| **GPU & 2D Rendering** | `wgpu 24.0` (WebGPU / WebGL2) + Canvas 2D | `rust-engine/src/renderer/`, `renderer/gpu/` | Vẽ vector thủ tục (Procedural), GPU Texture Atlas (`gpu_cache.rs`), Shader WGSL, Multi-Canvas HUD |
| **Audio Synthesizer** | Web Audio API | `src/audio/soundEngine.ts` | 100% âm thanh tổng hợp thủ tục theo sự kiện `PlaySound` từ Rust (14 hiệu ứng âm thanh) |
| **Auto-Play & Deep RL** | Loop Cards Engine + Dual-Head MLP + CUDA | `rust-engine/src/autoplay/`, `ai/`, `rl.rs`, `cuda/rl_kernel.cu`, `bin/train_bot.rs` | Tự động hóa thẻ lệnh, tuyến tháp canh, AI 170,005 tham số (`assets/rl_model.json`), huấn luyện Self-Play GPU/CPU |
| **HUD Overlay & Modals** | React 19 + TypeScript + Tailwind CSS + Vite 6 | `src/App.tsx`, `src/components/`, `src/utils/screenRefreshRate.ts` | MainMenu (8 slots), TechTree (19+15 công nghệ), AutoPlayModal, TurretDefenseModal, Settings, Guide, Frame Pacing |
| **Deploy** | Cloudflare Workers (Static Assets) | `wrangler.jsonc`, `public/_headers` | Phục vụ bundle `./dist` dưới dạng SPA (`npm run cf:dev`, `npm run deploy`) |

---

## 🧭 Bản đồ Tài liệu Agent

Khi thực hiện nhiệm vụ trên dự án, Agent cần tham khảo các tài liệu tương ứng:

1. **[AGENT_RULES.md](./AGENT_RULES.md)**: Hệ thống luật kỹ thuật bất biến (Single Source of Truth, giao thức Bridge thực tế, Zero-Allocation & `SimScratchpad`, ma trận cân bằng 17 đơn vị / 8 công trình / 34 công nghệ, quy chuẩn Deep RL & UI, điều cấm kỵ).
2. **[AGENT_GUIDE.md](./AGENT_GUIDE.md)**: Quy trình vận hành chuẩn (SOP 1 đến SOP 7, lệnh kiểm thử, biên dịch WASM, huấn luyện bot và checklist xác minh).
3. **[.cursorrules](./.cursorrules)**: Tóm tắt quy chuẩn nhanh cho IDE Agent.
4. **Thư mục Agent Skills ([`.agent/skills/README.md`](./.agent/skills/README.md))**:
   - [`rust-wasm-pipeline`](./.agent/skills/rust-wasm-pipeline/SKILL.md): Can thiệp Rust Engine, Spatial Grid $O(1)$, kiểm thử và biên dịch WASM.
   - [`gameplay-balancing-rl`](./.agent/skills/gameplay-balancing-rl/SKILL.md): Cân bằng RTS, Auto-Play Loop và huấn luyện Deep RL bằng GPU/CPU.
   - [`procedural-render-audio`](./.agent/skills/procedural-render-audio/SKILL.md): Vẽ vector thủ tục (`renderer/`) và tổng hợp âm thanh (`soundEngine.ts`).
   - [`react-blueprint-ui`](./.agent/skills/react-blueprint-ui/SKILL.md): Phát triển giao diện React 19 phong cách Tactical Blueprint Neon và Multi-Canvas HUD.

---

## 🚨 5 Quy Tắc Bất Di Bất Dịch (Non-Negotiable Rules)

1. **Không tạo asset media tĩnh (No Static Media Files)**: Tuyệt đối không thêm file ảnh (`.png`, `.jpg`, `.jpeg`, `.webp`, `.svg`, `.gif`) hay âm thanh (`.mp3`, `.wav`, `.ogg`, `.flac`). Toàn bộ đồ họa phải được tạo bằng code toán học trong `rust-engine/src/renderer/` (WebGPU WGSL / Canvas 2D / GPU Cache Atlas) và toàn bộ âm thanh phải tổng hợp qua `src/audio/soundEngine.ts`.
2. **Mô phỏng thuộc về Rust, Giao diện thuộc về React**: Mọi trạng thái trận đấu (vị trí, máu, khiên, giáp, sát thương, kinh tế, cây công nghệ, điều khiển chuột/phím trên bản đồ, Fog of War, AI) chỉ được tính toán trong `rust-engine/`. React (`src/`) chỉ hiển thị Modals/Overlay, điều phối vòng lặp và gửi `ReactToEngineCommand` qua `wasmBridge`.
3. **Hiệu năng Zero-Allocation & Spatial Grid $O(1)$**: Không cấp phát heap tràn lan trong vòng lặp `simulation::step(engine, dt)` và các vòng lặp duyệt entity mỗi tick — tái sử dụng bộ đệm trong `SimScratchpad` (`engine.scratchpad`) và truy vấn lân cận qua `SpatialGrid` (`CELL_SIZE = 150.0`), tuyệt đối tránh lặp lồng $O(N^2)$.
4. **Đồng bộ hóa WASM & Kiểm thử bắt buộc**: Mọi thay đổi trong `rust-engine/` đều phải vượt qua `cargo test -p rust-engine` và biên dịch lại sang `src/wasm-pkg/` bằng `./build-wasm.sh` (không sửa tay `src/wasm-pkg/`). Mọi thay đổi TypeScript/React phải vượt qua `npm run lint` (`tsc -b --noEmit`).
5. **Giữ vững kiến trúc mô hình Deep RL hợp nhất (`assets/rl_model.json`)**: Mạng `RlBrain` cố định ở Dual-Head MLP (`64 -> 512 -> 256 -> 15 Actions + 6 Formations`, `170,005` tham số). Nếu thay đổi chiều input/output, bắt buộc cập nhật đồng bộ `rl.rs`, `ai/state.rs`, `bin/train_bot.rs` và `cuda/rl_kernel.cu`, đồng thời giữ đồng bộ giữa `assets/rl_model.json` và `rust-engine/assets/rl_model.json`.
