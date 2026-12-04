---
name: procedural-render-audio
description: "Quy trình phát triển đồ họa vector thủ tục 100% (17 UnitType, 8 BuildingType, Canvas 2D, GpuCacheManager Atlas và wgpu 24.0 WebGPU/WebGL2 WGSL shaders) cùng hệ thống âm thanh Web Audio API Procedural Synth trong soundEngine.ts (14 presets)."
---

# SKILL: Procedural Render & Audio (Battlefield Blueprint)

Kỹ năng này hướng dẫn Agent làm việc với hệ thống Đồ họa Vector Thủ tục (Procedural Vector Rendering / WebGPU Atlas) và Bộ Tổng hợp Âm thanh Thủ tục (Web Audio API Synthesizer) trong **Battlefield Blueprint**.

---

## 1. Nguyên Tắc Cốt Lõi: 100% Procedural (No Static Media)

- **Đồ họa**: Không thêm bất kỳ file ảnh tĩnh nào (`.png`, `.jpg`, `.jpeg`, `.webp`, `.svg`, `.gif`). Toàn bộ đơn vị, công trình, bản đồ, đạn đạo và hiệu ứng hạt đều được vẽ bằng hàm toán học.
- **Âm thanh**: Không dùng file âm thanh (`.mp3`, `.wav`, `.ogg`, `.flac`). Toàn bộ hiệu ứng âm thanh được tổng hợp thời gian thực bằng Web Audio API trong `src/audio/soundEngine.ts`.

---

## 2. Đường Ống Đồ Họa Vector & WebGPU (`rust-engine/src/renderer/`)

- `mod.rs`: Điều phối nhánh render chính — ưu tiên `WgpuRenderer` (kèm Multi-Canvas HUD hoặc Single UI Canvas), tự động fallback sang Canvas 2D (`render_blueprint_grid`, `render_buildings`, `render_units`, `render_projectiles`, `render_particles`, `render_shockwaves`, `render_fog_of_war`, `render_hud_layer`).
- `units.rs`: Vẽ vector 17 `UnitType` (từ `Engineer`, `Vanguard` đến 4 cảnh giới `Swordmaster`, `ForbiddenWarlock`, `Sage`, `SuperTitan`, `BroodQueen`).
- `buildings.rs`: Vẽ vector 8 `BuildingType` (6 công trình tĩnh + `Warship` & `LaserArtillery` cơ động), ranh giới lãnh thổ và bộ phận chuyển động (`draw_radar_dish_graphic`, `draw_reactor_rotor_graphic`, `draw_converter_crystal_graphic`, `draw_turret_gun_graphic`).
- `effects.rs`: Vẽ `MagicCircle`, đạn/rocket/phi kiếm/laser, ghost đặt móng công trình, chữ nổi (`FloatingText`), hạt (`Particle`) và sóng chấn động (`ShockwaveEffect`).
- `environment.rs`, `hud.rs`, `command_card.rs`: Lưới blueprint, mỏ khoáng sản, chướng ngại vật, Top Bar, Minimap, Selection Panel và Command Card 4x3.
- `gpu_cache.rs` & `gpu/`:
  - `GpuCacheManager` bake các hình vẽ vector thủ tục vào GPU Texture Atlas (`gpu/texture_atlas.rs`).
  - `wgpu_state.rs`: Khởi tạo `wgpu 24.0` (WebGPU hoặc WebGL2 fallback).
  - `gpu/mod.rs`, `sprite_batch.rs`, `fog_pass.rs`, `shaders.wgsl`: Render nền lưới thủ tục (`vs_grid`/`fs_grid`), instanced sprites (`vs_sprite`/`fs_sprite`) và sương mù chiến tranh trên GPU.

### Lưu ý khi thêm hiệu ứng hoặc Unit/Building mới:
- Cập nhật cả đường ống Canvas 2D (`units.rs` / `buildings.rs` / `effects.rs`) lẫn đường ống WebGPU (`gpu_cache.rs` / `gpu/texture_atlas.rs` / `gpu/mod.rs`) để đảm bảo hiển thị đồng nhất trên mọi trình duyệt.
- Tôn trọng các cờ dirty (`top_bar_dirty`, `minimap_dirty`, `selection_dirty`, `command_card_dirty`, `overlay_dirty`, `fog_dirty`) để tránh vẽ lại thừa mỗi frame.

---

## 3. Bộ Tổng Hợp Âm Thanh Thủ Tục (`src/audio/soundEngine.ts`)

Class `ProceduralAudioEngine` (export singleton `soundEngine`) khởi tạo `AudioContext` lười (lazy init) và tổng hợp âm thanh qua `OscillatorNode` + `GainNode`:

- **14 preset hiện có**:
  `click`, `order`, `attack_order`, `train_unit`, `place_building`, `research_start`, `research_complete`, `victory`, `defeat`, `error`, `forbidden_cast`, `tremor`, `ascension`, `warship_spawn`.

### Cách thêm & kích hoạt Preset âm thanh mới:
1. Thêm `case '<sound_id>':` trong `ProceduralAudioEngine.playSound(sound: string)` ở `src/audio/soundEngine.ts`:
   ```typescript
   case 'new_fx': {
     const osc = this.ctx.createOscillator();
     const gain = this.ctx.createGain();
     osc.type = 'sawtooth';
     osc.frequency.setValueAtTime(880, now);
     osc.frequency.exponentialRampToValueAtTime(110, now + 0.15);
     gain.gain.setValueAtTime(0.25, now);
     gain.gain.exponentialRampToValueAtTime(0.005, now + 0.15);
     osc.connect(gain);
     gain.connect(masterGain);
     osc.start(now);
     osc.stop(now + 0.16);
     break;
   }
   ```
2. Phát sự kiện từ Rust Simulation (`rust-engine/src/simulation/`):
   ```rust
   engine.outgoing_events.push(EngineToReactEvent::PlaySound {
       sound: "new_fx".to_string(),
   });
   ```
   `wasmBridge.pollEvents()` sẽ tự động bắt `ev.type === 'PlaySound'` và gọi `soundEngine.playSound(ev.sound)`.
