---
name: react-blueprint-ui
description: "Quy trình phát triển giao diện React 19 + TypeScript + Tailwind CSS phong cách Blueprint Tactical Neon, 6-canvas Multi-Canvas HUD, Frame Pacing (screenRefreshRate.ts), Modals (MainMenu, TechTree, AutoPlay, TurretDefense, Settings, Guide, GameOver, Confirm), Auto-Pause và phím tắt."
---

# SKILL: React Blueprint UI (Battlefield Blueprint)

Kỹ năng này hướng dẫn Agent xây dựng và bảo trì lớp giao diện **React 19 + TypeScript + Tailwind CSS** trong **Battlefield Blueprint**.

---

## 1. Hệ Thống Kiến Trúc Giao Diện 2 Lớp

### Lớp 1: Multi-Canvas (6 thẻ `<canvas>` trong `src/App.tsx`)
1. **World Canvas**: Toàn màn hình (`w-full h-full`), nhận toàn bộ sự kiện chuột/bánh xe chuột và dựng thế giới game bằng WebGPU/WebGL2 (hoặc Canvas 2D fallback).
2. **Top Bar Canvas**: `100vw x 48px` (`top-0 left-0`, `pointer-events-none`).
3. **Minimap Canvas**: `220 x 220px` (`bottom-[10px] left-[10px]`, khớp `MINIMAP_SIZE`).
4. **Selection Panel Canvas**: `480 x 180px` (`bottom-[10px] left-1/2 -translate-x-1/2`, khớp `SELECTION_PANEL_*`).
5. **Command Card Canvas**: `285 x 238px` (`bottom-[10px] right-[10px]`, khớp `COMMAND_CARD_*`).
6. **Dynamic Overlay Canvas**: Toàn màn hình (`inset-0`), vẽ khung kéo chuột, con trỏ Attack-Move, chữ nổi và bảng Debug FPS.

### Lớp 2: React Overlay & Modals (`src/components/`)
- `MainMenu.tsx`: 8 slot người chơi, 6 preset (`1v1`, `2v2`, `3v3`, `4v4`, `3factions`, `ffa8`) + `custom`, 3 mức AI (`easy`, `normal`, `hard`).
- `TechTreeModal.tsx`: 19 công nghệ cơ bản trên 4 nhánh (`science`, `magic`, `monster`, `logistics`) + chọn 1 trong 3 hướng chuyên hóa (`science`, `magic`, `monster`) + 15 công nghệ mở rộng + đánh dấu ưu tiên `[★]` cho Auto-Play.
- `AutoPlayModal.tsx`: Bộ soạn thảo vòng lặp thẻ lệnh (`AutoLoop`, `AutoCard`, `AutoCondition`, `AutoAction`) và huy hiệu `AUTO RUNNING` ở góc trên phải khi trong trận.
- `TurretDefenseModal.tsx`: Bản đồ 480x480 tương tác để kéo vẽ tuyến tháp canh `p1 -> p2`, chỉnh `spacing`, `rows`, `row_spacing`.
- `SettingsModal.tsx`: Âm lượng, tốc độ camera, `autoPause`, `showGrid`, giới hạn FPS (`vsync`, `60`, `90`, `120`, `240`, `unlimited`), tốc độ game (`1.0x – 2.0x`), Restart & Back to Menu.
- `GuideModal.tsx`: Cẩm nang đơn vị, công trình, ma trận sát thương và phím tắt.
- `GameOverModal.tsx` & `ConfirmModal.tsx`: Tổng kết thắng/thua & hộp thoại xác nhận.

---

## 2. Ngôn Ngữ Thiết Kế: Blueprint Tactical Neon

- **Màu nền**: `bg-[#020813]`, `bg-[#030d1a]`, `bg-slate-950/90`.
- **Viền & Neon Glow**: `border-cyan-500/70`, `hover:border-cyan-400`, `shadow-[0_0_15px_rgba(6,182,212,0.15)]`.
- **Màu nhấn theo hệ**: Cyan/Sky (Khoa học / Năng lượng), Purple/Fuchsia (Ma thuật / Arcane), Orange/Rose (Nổ AoE / Cảnh báo), Amber/Yellow (Vật lý / Khoáng sản), Emerald (Kinh tế / Auto).
- **Kiểu chữ**: `font-mono` cho nhãn, số liệu, phím tắt; icon từ `lucide-react`.

---

## 3. Frame Pacing, Auto-Pause & Phím Tắt (`src/App.tsx`)

### Hai vòng lặp & Frame Pacing (`src/utils/screenRefreshRate.ts`)
- Mô phỏng chạy qua `setInterval(..., 8)` gọi `wasmBridge.simStep(performance.now())`.
- Render chạy độc lập qua `MessageChannel` / `requestAnimationFrame` / `setTimeout` với cơ chế anti-burst và `resolveEffectiveFps(settings.fpsLimit)` (chế độ `'vsync'` tự đo tần số quét thực tế của màn hình).

### Cơ chế Auto-Pause On Modal
Trong `src/App.tsx`, `isAnyPauseModalOpen = isTechTreeOpen || isGuideOpen || isSettingsOpen`:
```typescript
if (isAnyPauseModalOpen) {
  if (settings.autoPause) {
    wasmBridge.sendCommand({ type: 'SetPaused', paused: true });
    wasAutoPausedRef.current = true;
  }
} else if (wasAutoPausedRef.current) {
  wasmBridge.sendCommand({ type: 'SetPaused', paused: false });
  wasAutoPausedRef.current = false;
}
```

### Phím tắt toàn cục (`src/App.tsx` & `rust-engine/src/simulation/input.rs`)
- React xử lý trực tiếp: `KeyT` (Tech Tree), `KeyB` (Auto-Play), `KeyH` (Guide), `Escape` (đóng modal đang mở hoặc bật/tắt Settings).
- Các phím còn lại chuyển qua `wasmBridge.onKeyDown(e.code)` vào Rust: `Space` (Pause/Resume), `KeyA` (Attack-Move), `KeyC` (xây Command Center khi chọn Engineer), `KeyF` (đổi đội hình), `Equal`/`Minus` (tốc độ `1.0x–2.0x`), `WASD`/Arrows (camera), `F3`/`Backquote` (debug FPS overlay).
- Nếu bổ sung `<input>` hoặc `<textarea>` trong modal có thể mở khi nhấn phím tắt, nhớ chặn propagation hoặc bỏ qua khi đang focus vào phần tử nhập liệu.
