# Battlefield Blueprint — Tactical Stickman RTS

**Battlefield Blueprint** là tựa game Chiến thuật Thời gian thực (RTS) tốc độ cao chạy trực tiếp trên trình duyệt Web, mang phong cách đồ họa **Người Que trên Bản vẽ Kỹ thuật Số (Blueprint Tactical Neon)**.

Dự án kết hợp kiến trúc lai hiệu năng cao giữa **Rust 2021 + WebAssembly (`wgpu` WebGPU / WebGL2 + Canvas 2D fallback)** và **React 19 + TypeScript + Tailwind CSS**, tích hợp hệ thống **Auto-Play Loop Cards** và **AI Học Tăng Cường Sâu (Deep Reinforcement Learning)** tăng tốc trực tiếp trên **GPU NVIDIA CUDA**.

---

## ✨ Điểm nhấn Kiến trúc & Công nghệ

- **Kiến trúc Hybrid Rust Wasm + React 19**:
  - **Rust Engine (`rust-engine`)**: Đảm nhiệm toàn bộ mô phỏng RTS (ECS, `SpatialGrid` $33 \times 33$ truy vấn $O(1)$, di chuyển, khai thác, xây dựng, lãnh thổ, chiến đấu, đạn đạo, vòng ma thuật, Fog of War $96 \times 96$, 6 đội hình chiến thuật, Auto-Play Executor và mạng Deep RL `RlBrain`).
  - **2 Vòng Lặp Tách Rời (Decoupled Sim & Render)**: Vòng lặp logic chạy cố định **60Hz** (`engine_sim_step`, hỗ trợ tăng tốc độ trận đấu **1.0x – 2.0x**), tách biệt hoàn toàn khỏi vòng lặp dựng hình (`engine_render_frame`) với Frame Pacing độc lập (**V-Sync** tự đo tần số quét màn hình, **60 / 90 / 120 / 240 FPS**, hoặc **Unlimited**) và nội suy khung hình mượt mà.
  - **WebGPU / WebGL2 (`wgpu 24.0`) + Multi-Canvas HUD**: Dựng cảnh qua pipeline GPU (`TextureAtlas`, `SpriteBatch`, `FogPass`, WGSL Shaders) kèm chế độ fallback Canvas 2D tự động, kết hợp 5 lớp Canvas HUD tách biệt (`Top Bar`, `Minimap`, `Selection Panel`, `Command Card`, `Dynamic Overlay`).
  - **Đồ họa & Âm thanh Procedural 100%**: Toàn bộ nhân vật, công trình, đạn đạo và hiệu ứng hạt được vẽ từ công thức vector toán học; toàn bộ 14 hiệu ứng âm thanh chiến trường được tổng hợp thời gian thực qua **Web Audio API** (`src/audio/soundEngine.ts`) — không sử dụng bất kỳ file ảnh hay âm thanh tĩnh nào.
- **Chiến trường Đa phe Tối đa 8 Người chơi (`4800 x 4800`)**:
  - Hỗ trợ 8 vị trí xuất phát (8 Slots) với bảng màu Neon riêng biệt đồng bộ giữa chiến trường và Minimap.
  - 6 chế độ thiết lập nhanh (**1v1**, **2v2**, **3v3**, **4v4**, **3 Phe 2v2v2**, **8-FFA Hỗn chiến**) cùng chế độ **Tùy chỉnh (Custom)** và 3 mức độ khó AI (**Easy**, **Normal**, **Hard**).

---

## ⚔️ Cơ chế Chiến đấu & Kinh tế Chiến trường

### 1. Hệ thống Kinh tế 3 Tài nguyên & Chuyển hóa Vĩ mô
- 💎 **Khoáng sản (Minerals — khởi đầu `200`)**: Khai thác từ mỏ quặng bởi `ENGINEER // WORKER` (`10💎` mỗi chuyến trong `2.0s`, tăng lên `15💎` trong `1.4s` sau nâng cấp *Khoan Quang Học*).
- ⚡ **Năng lượng (Energy — khởi đầu `50`, nền `+2⚡/s`)**: Sản sinh liên tục `+8⚡/s` từ mỗi `POWER REACTOR` (`+50%` với *Lò Phản Ứng Siêu Nạp*). Dùng cho nghiên cứu công nghệ, binh chủng cấp cao và tháp phòng thủ.
- 👥 **Dân số (Supply — khởi đầu `4/10`)**: Mở rộng trần dân số thêm `+8 Supply` với mỗi `SUPPLY DEPOT` hoàn thành.
- 🔄 **Trạm Chuyển Hóa (`ENERGY CONVERTER`)**: Khi năng lượng dự trữ vượt ngưỡng **1000⚡**, mỗi trạm tự động tiêu thụ tối đa **30⚡/s** để chuyển hóa thành **10💎/s** (tỷ lệ **3:1**).

### 2. Ma trận 4 Hệ Sát thương & Chỉ số Kháng
Mọi đơn vị và công trình sở hữu 4 chỉ số kháng độc lập (`Physical`, `Energy`, `Explosive`, `Arcane`, kẹp trong khoảng `[-50%, 85%]`, tối thiểu nhận `10%` sát thương gốc hoặc `1 DMG`):

| Hệ sát thương | Màu hiển thị | Đặc tính chiến thuật |
| :--- | :--- | :--- |
| ⚔️ **Vật lý (Physical)** | Trắng `#f8fafc` | Sát thương tiêu chuẩn từ súng trường, pháo HQ và cự thú; giảm trừ theo `Kháng Vật Lý`. |
| ⚡ **Năng lượng (Energy)** | Xanh Cyan `#38bdf8` | Kiếm Plasma và tia Laser liên tục tích cộng dồn sát thương theo thời gian; giảm trừ theo `Kháng Năng Lượng`. |
| 💥 **Nổ AoE (Explosive)** | Cam Đỏ `#fb923c` | Tên lửa hắc ám, Chiến Hạm và bọ cảm tử gây sát thương lan diện rộng (bán kính `35px – 75px`); giảm trừ theo `Kháng Nổ`. |
| ✨ **Ma thuật (Arcane)** | Tím `#c084fc` | Phi kiếm chân khí, pháp trận hư không đốt `% Max HP/s` và Cấm Chú; giảm trừ theo `Kháng Ma Thuật`. |

> **Chú Ấn Ăn Mòn (`Corrosive Curse`)**: Khi nghiên cứu xong, mọi đòn đánh và tick sát thương làm giảm vĩnh viễn `-4%` cả 4 chỉ số kháng của đơn vị địch trúng đòn (tối thiểu `0%`).

---

## 👥 Hệ thống Binh chủng Người Que (17 `UnitType`)

### 10 Binh chủng Chuẩn & 1 Binh chủng Chuyên hóa (`BroodQueen`)

| Binh chủng | Nguồn & Mở khóa | Chi phí & Thời gian | Máu / Tốc độ | Sát thương & Tầm bắn | Đặc tính nổi bật |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 🔧 **Engineer // Worker** | HQ (Mặc định) | `50💎` • `5s` | `90 HP` / `120` | `5 Physical` (`30px` / `1.0s`) | Khai thác mỏ khoáng sản và tăng tốc thi công công trình. |
| ⚔️ **Striker // Shock Trooper** | Barracks (Mặc định) | `75💎` • `7s` | `160 HP` / `140` | `22 Energy` (`40px` / `0.8s`) | Kiếm sĩ Plasma cơ động cao, áp sát chém năng lượng tầm gần. |
| 🎯 **Marksman // Rifleman** | Barracks (Mặc định) | `100💎 20⚡` • `8s` | `120 HP` / `110` | `14 Physical` (`160px` / `1.1s`) | Xạ thủ tầm xa chủ lực đầu trận, hưởng lợi từ *Đạn Từ Tính*. |
| 🛡️ **Vanguard // Shielder** | Barracks (*Energy Shielding*) | `150💎 50⚡` • `12s` | `320 HP` / `90` | `18 Physical` (`45px` / `1.2s`) | Kháng đa hệ cao (`40–50%`); tự tái tạo lá chắn **100 Shield** mỗi `5s`. |
| ⚡ **Siege // Laser Marksman** | Barracks (*Focused Laser*) | `175💎 100⚡` • `15s` | `110 HP` / `95` | `1+ Energy` (`220px` / `0.2s`) | Chiếu Laser liên tục mỗi `0.2s`, cộng dồn sát thương khi khóa mục tiêu. |
| 🚀 **Dark Tech // Rocketeer** | Barracks (*Dark Matter Rockets*) | `160💎 80⚡` • `14s` | `140 HP` / `95` | `50 Explosive` (`200px` / `1.5s`) | Bắn Rocket nổ lan AoE `50px`, khắc chế đội hình co cụm. |
| 🗡️ **Celestial // Swordmaster** | Barracks (*Celestial Flying Swords*) | `180💎 90⚡` • `15s` | `170 HP` / `130` | `40 Arcane` (`140px` / `0.1s`) | Tích trữ tối đa **7 phi kiếm** (hồi `1 kiếm/s`), phóng liên thanh. |
| 💀 **Void // Shadow Warlock** | Barracks (*Void Cataclysm*) | `200💎 120⚡` • `16s` | `135 HP` / `100` | `5% Max HP/s` (`125px` / `2.0s`) | Triệu hồi pháp trận bán kính `75px` tồn tại `5s`, đốt `% Max HP/s` Arcane AoE. |
| 🦣 **Behemoth // Titan** | Barracks (*Behemoth Mutation*) | `250💎 100⚡` • `20s` | `650 HP` / `60` | `40 Physical` (`55px` / `1.5s`) | Cự thú siêu chống chịu (`50% Kháng Vật Lý`), dậm chấn động AoE `35px`. |
| 🦗 **Swarm // Acid Baneling** | Barracks (*Acid Banelings*) | `60💎 30⚡` • `6s` | `100 HP` / `160` | `90 Explosive` (`25px` / `0.5s`) | Bọ cảm tử nổ axit AoE `70px`, **gây x2 sát thương lên công trình**. |
| 👑 **Swarm // Brood Queen** | Barracks (*Chuyên hóa Quái vật*) | `280💎 180⚡` • `18s` | `420 HP` / `85` | Không tấn công trực tiếp | Liên tục đẻ miễn phí `Acid Baneling` mỗi `12s` (nhanh hơn khi nâng cấp). |

### 6 Cấp Tiến hóa & Đột phá Chuyên hóa (Khi mở khóa toàn bộ 19 công nghệ cơ bản & chọn nhánh)
- **Đột phá Cảnh giới Kiếm Tiên (Nhánh Ma thuật — `40%` xác suất khi diệt địch)**:
  `TaoistSwordmaster` $\to$ **Nguyên Anh (`Nascent Soul`, 210 HP, 8 kiếm)** $\to$ **Hóa Thần (`Spirit Severing`, 260 HP, 9 kiếm)** $\to$ **Độ Kiếp (`Tribulation`, 320 HP, 10 kiếm)** — tăng tốc hồi kiếm (`1 ➔ 4/s`) và tỉ lệ thu hồi phi kiếm (`0% ➔ 50%`).
- **Thăng cấp Pháp Sư (Nhánh Ma thuật — `30%` / `25%` xác suất khi diệt địch)**:
  `VoidWarlock` $\to$ **Cấm Chú Pháp Sư (`Forbidden Warlock`, 240 HP)** (niệm `2s` nổ tức thì `50% Max HP` + đốt `10%/s` bán kính `125px`) $\to$ **Hiền Giả (`Sage`, 340 HP)** (thi triển Cấm Chú tức thì, bán kính `140px`, đốt `12%/s`).
- **Biến dị Cự Thần (Nhánh Quái vật — `25%` tỉ lệ khi huấn luyện `BehemothTitan`)**:
  **Siêu Titan (`Apex // Super Titan`, 1400 HP)**: Giới hạn sát thương nhận vào tối đa **5% Max HP mỗi đòn**, tự dậm chấn động AoE `80px` khi di chuyển và tấn công.

---

## 🏢 Hệ thống Công trình Blueprint (8 `BuildingType`)

- 🏛️ **HQ Command Center** (`400💎` • `15s` • `2000 HP`): Trung tâm chỉ huy đầu não. Huấn luyện `Engineer`, điểm trả quặng, phạm vi lãnh thổ `550px` và pháo phòng vệ (`100 Physical DMG`, tầm `250px`).
- 📦 **Supply Depot** (`100💎` • `8s` • `800 HP`): Trạm tiếp vận hậu cần, tăng `+8 Supply`.
- 🔋 **Power Reactor** (`120💎` • `10s` • `700 HP`): Lò phản ứng sản sinh `+8⚡/s`.
- ⛺ **Barracks** (`150💎` • `12s` • `1200 HP`): Doanh trại huấn luyện toàn bộ binh chủng chiến đấu, hỗ trợ đặt điểm tập kết (`Rally Point`).
- 🗼 **Turret Tower** (`125💎 50⚡` • `10s` • `900 HP`): Tháp pháo phòng thủ (`85% Kháng Vật Lý`), bắn tia Energy `25 DMG` tầm `250px` (chuyển sang đạn Explosive AoE khi có *Dark Matter Rockets*).
- ⚡ **Energy Converter** (`150💎 50⚡` • `12s` • `850 HP`): Tự động quy đổi `30⚡ ➔ 10💎` mỗi giây khi tổng năng lượng vượt mốc `1000⚡`.
- 🚀 **Orbital // Warship** (*Chuyên hóa Khoa học*, `500💎 350⚡` • `25s` • `2400 HP` • Tốc độ `60`): Chiến hạm di động bắn Rocket (`65 Explosive`, AoE `55px`, tầm `280px`) và tự triệu hồi miễn phí đội quân Khoa học (`2 Vanguard`, `2 LaserMarksman`, `2 DarkRocketeer`) mỗi `25s`.
- 🔦 **Prism // Laser Artillery** (*Chuyên hóa Khoa học*, `320💎 220⚡` • `18s` • `1100 HP` • Tốc độ `80`): Xe pháo Laser di động có **300 Shield** (hồi mỗi `5s`), chiếu tia Laser cộng dồn sát thương ở tầm `260px`.

---

## 🔬 Cây Công Nghệ 4 Nhánh & Chuyên Hóa Tối Thượng (`[T]`)

Người chơi có thể **nghiên cứu đồng thời tối đa 4 công nghệ** (1 công nghệ mỗi nhánh) và gắn sao `[★]` để đưa vào hàng đợi ưu tiên cho Auto-Play:

- **19 Công nghệ Cơ bản** trải đều trên 4 nhánh:
  - **Khoa học (`Science`, 4)**: *Tụ Quang Lượng Tử*, *Khiên Lượng Tử Phản Xạ*, *Bệ Phóng Rocket Hắc Ám*, *Khung Xương Titan Cường Lực*.
  - **Ma thuật (`Magic`, 4)**: *Ngự Kiếm Thuật Chân Khí*, *Kim Cang Hộ Thể Linh Quang*, *Hắc Ám Chú Ấn Ăn Mòn*, *Bộc Phá Hư Không*.
  - **Quái vật (`Monster`, 4)**: *Vảy Cổ Đại Hóa Đá*, *Biến Dị Khổng Lồ*, *Bọ Độc Axit*, *Bầy Đàn Phân Hạch*.
  - **Kinh tế & Hậu cần (`Logistics`, 7)**: *Khoan Quang Học*, *Lò Phản Ứng Siêu Nạp*, *Bản Vẽ Gia Cố*, *Kích Nạp Quá Tải*, *Đạn Từ Tính*, *Động Cơ Tăng Tốc*, *Siêu Nhiệt Kiếm Plasma*.
- **15 Công nghệ Mở rộng Sau Chuyên hóa**: Khi nghiên cứu xong toàn bộ 19 công nghệ cơ bản, người chơi chọn 1 trong 3 hướng chuyên hóa (**Khoa học** +5 công nghệ, **Ma thuật** +4 công nghệ, hoặc **Quái vật** +6 công nghệ) — tổng cộng **34 công nghệ**.

---

## 🤖 Hệ thống Auto-Play (`[B]`) & AI Học Tăng Cường Sâu (Deep RL)

### 1. Auto-Play Loop Cards & Tuyến Tháp Canh (`TurretDefenseModal`)
- **Loop Cards Engine (`rust-engine/src/autoplay/`)**: Thiết lập chuỗi thẻ `ĐIỀU KIỆN (If) ➔ HÀNH ĐỘNG (Then)` song song cho Vòng lặp Sản xuất và Vòng lặp Quân sự (tự mua thợ mỏ, xây Depot/Reactor/Converter, nghiên cứu công nghệ ưu tiên `[★]`, chọn hướng chuyên hóa, phát động tấn công theo đội hình).
- **Tuyến Phòng Thủ Tháp Canh**: Vẽ trực tiếp đoạn thẳng A–B trên bản đồ chiến thuật trong modal; tùy chỉnh khoảng cách tháp (`spacing`), số hàng (`1–3 rows`) và khoảng cách giữa các hàng (`row_spacing`).

### 2. Não bộ Deep Dual-Head MLP & Huấn luyện GPU CUDA (`train_bot`)
- **Mô hình Hợp nhất Duy nhất (`assets/rl_model.json`)**:
  - **64 Chiều Đầu Vào (`STATE_DIM = 64`)**: Mã hóa kinh tế, dòng chảy năng lượng/chuyển hóa, tiến độ 19+15 công nghệ & chuyên hóa, cơ cấu quân lực đồng minh/đối phương và mức đe dọa căn cứ.
  - **2 Tầng Ẩn Sâu**: `512` neurons + `256` neurons (LeakyReLU $\alpha = 0.01$), tổng cộng **170,005 tham số**.
  - **Đầu ra Kép (Dual-Head)**: Dự đoán đồng thời Q-values cho **15 Hành động chiến lược** và **6 Đội hình tác chiến** (`Line`, `Wedge`, `Box`, `Scatter`, `Circle`, `Column`).
- **Tăng tốc CUDA & Self-Play**:
  - Kernel CUDA C++ (`rust-engine/src/cuda/rl_kernel.cu`) giữ Persistent VRAM Buffer cho Experience Replay & Backpropagation trên GPU (tự động fallback sang CPU nếu máy không có CUDA).
  - Huấn luyện **100% Bot-vs-Bot Self-Play** kết hợp **Champion Pool** và **Multi-Agent Experience Sharing** trên cả 6 kịch bản (`1v1`, `2v2`, `3v3`, `4v4`, `2v2v2`, `8-FFA`), kèm vòng đấu Evaluation Benchmark cuối đợt.

---

## 🎮 Bảng Điều khiển & Phím tắt

| Thao tác / Phím tắt | Chức năng |
| :--- | :--- |
| **Kéo / Click Chuột Trái** | Quét hộp chọn nhiều đơn vị, chọn đơn vị/công trình, hoặc click mỏ quặng khi đang chọn `Engineer`. |
| **Chuột Phải** | Di chuyển / Tấn công / Khai thác quặng / Đặt điểm tập kết (`Rally Point`) / Hủy đặt móng nhà. |
| **Chuột Phải (trên Command Card)** | Hủy bớt đơn vị trong hàng đợi sản xuất và hoàn lại `100%` tài nguyên. |
| **`W` `A` `S` `D` / Mũi tên / Rìa màn hình** | Di chuyển góc nhìn camera trên bản đồ. |
| **`A` + Chuột Trái** | **Attack-Move**: Hành quân tấn công mọi kẻ địch trên đường đi. |
| **`C`** | Đặt móng nhanh `HQ Command Center` (khi đang chọn `Engineer`). |
| **`F`** | Chuyển đổi luân phiên 6 Đội hình (`Line`, `Wedge`, `Box`, `Scatter`, `Circle`, `Column`). |
| **`T`** | Mở / Đóng **Cây Công Nghệ (Tech Tree)**. |
| **`B`** | Mở / Đóng bảng lập trình **Tự Động Hóa (Auto-Play)**. |
| **`H`** | Mở / Đóng **Cẩm Nang Chiến Thuật (Guide)**. |
| **`Space`** | Tạm dừng / Tiếp tục trận đấu. |
| **`=` / `+` và `-`** | Tăng / Giảm tốc độ trận đấu (`1.0x` – `2.0x`, bước `0.25x`). |
| **`ESC`** | Hủy Attack-Move / Hủy đặt móng / Đóng Modal hiện tại / Mở bảng **Cài Đặt (Settings)**. |
| **`F3` hoặc `` ` `` / `~`** | Bật / Tắt bảng giám sát hiệu năng (`FPS`, `Sim ms`, `Render ms`). |
| **Con lăn Chuột** | Thu phóng camera (`Zoom 0.5x – 2.0x`). |

---

## 🛠️ Hướng dẫn Cài đặt, Phát triển & Triển khai

### Yêu cầu môi trường
- **Node.js** `>= 18` & **npm**
- **Rust Toolchain** (`rustup`, `cargo`) với target WASM & `wasm-bindgen-cli`:
  ```bash
  rustup target add wasm32-unknown-unknown
  cargo install wasm-bindgen-cli
  ```
- *(Tùy chọn)* **NVIDIA CUDA Toolkit (`nvcc`)** để tăng tốc huấn luyện bot trên GPU.

### Các lệnh phát triển chính
```bash
# 1. Cài đặt dependencies frontend
npm install

# 2. Chạy unit tests của Rust Engine
cargo test -p rust-engine

# 3. Biên dịch Rust Engine sang WebAssembly (tạo src/wasm-pkg/)
./build-wasm.sh
# hoặc: npm run build:wasm

# 4. Chạy Dev Server (Vite)
npm run dev

# 5. Kiểm tra TypeScript & Đóng gói Production
npm run lint
npm run build
npm run preview

# 6. Chạy thử / Triển khai lên Cloudflare Workers (qua wrangler.jsonc)
npm run cf:dev
npm run deploy
```

---

## 🧠 Hướng dẫn Huấn luyện AI Bot (`train_bot.sh`)

```bash
# Cú pháp vị trí: ./train_bot.sh [EPISODES] [DT] [MAX_TIME] [THREADS] [RESUME] [DRIVE_DIR]

# 1. Mặc định (128 ván/chế độ, dt=0.25s, max_time=1800s, threads = CPU_CORES/4, tiếp tục từ model cũ)
./train_bot.sh

# 2. Huấn luyện lại từ đầu (khởi tạo trọng số He/Xavier mới)
./train_bot.sh 128 0.25 1800 null false

# 3. Chạy riêng một chế độ qua binary Rust (1v1, 2v2, 3v3, 4v4, 2v2v2, ffa8)
cd rust-engine && cargo run --release --bin train_bot -- --mode 1v1 --episodes 64 --resume
```

Sau khi huấn luyện ghi đè vào [`assets/rl_model.json`](./assets/rl_model.json) và [`rust-engine/assets/rl_model.json`](./rust-engine/assets/rl_model.json), hãy chạy lại `./build-wasm.sh` để nhúng trọng số mới vào gói WebAssembly.

---

## 📂 Cấu trúc Thư mục Chính

```text
├── assets/
│   └── rl_model.json              # Trọng số mạng Neural 170,005 tham số hợp nhất
├── rust-engine/                   # Lõi RTS Engine & RL Trainer viết bằng Rust 2021
│   ├── assets/rl_model.json       # Bản đồng bộ được nhúng trực tiếp vào WASM qua include_str!
│   ├── build.rs                   # Tự động phát hiện và biên dịch CUDA kernel (nếu có nvcc)
│   └── src/
│       ├── ai/                    # Trích xuất state 64D, Reward Shaping, Macro Ops & Reflexes
│       ├── autoplay/              # Loop Cards Engine, Tuyến tháp canh & 7 Archetypes
│       ├── bin/train_bot.rs       # Trình huấn luyện Headless đa luồng & Self-Play
│       ├── config/                # Hằng số (constants.rs), types.rs, chỉ số mặc định (defaults.rs)
│       ├── cuda/rl_kernel.cu      # Nhân CUDA C++ tăng tốc huấn luyện MLP trên GPU
│       ├── renderer/              # Pipeline WebGPU/WebGL2 (wgpu), GPU Cache Atlas & Canvas 2D HUD
│       ├── simulation/            # Combat, Economy, Units, Buildings, Commands, Input & Tests
│       ├── bridge.rs              # Giao thức ReactToEngineCommand & EngineToReactEvent
│       ├── components.rs          # ECS structs: 17 UnitType, 8 BuildingType, Projectile, MagicCircle...
│       ├── engine.rs              # GameEngine & SimScratchpad (Zero-Allocation)
│       ├── lib.rs                 # wasm-bindgen exports (engine_sim_step, engine_render_frame...)
│       └── rl.rs                  # Mạng Deep Dual-Head MLP (RlBrain)
├── src/                           # Giao diện React 19 + TypeScript + Tailwind CSS
│   ├── audio/soundEngine.ts       # Bộ tổng hợp âm thanh Web Audio API Procedural Synth (14 presets)
│   ├── bridge/wasmBridge.ts       # Cầu nối TypeScript <-> Rust Wasm
│   ├── components/                # MainMenu, TechTreeModal, AutoPlayModal, TurretDefenseModal, Guide, Settings...
│   ├── utils/screenRefreshRate.ts # Tự động phát hiện tần số quét màn hình cho V-Sync
│   └── App.tsx                    # Điều phối 2 vòng lặp tách rời, Multi-Canvas HUD, Hotkeys & Auto-Pause
├── build-wasm.sh                  # Script biên dịch Rust sang WebAssembly (src/wasm-pkg/)
├── train_bot.sh                   # Script huấn luyện Deep RL Bot
├── wrangler.jsonc                 # Cấu hình Cloudflare Workers Static Assets (./dist)
├── .cursorrules                   # Quy chuẩn kỹ thuật nhanh cho AI IDE
├── AGENTS.md                      # Đặc tả hệ thống chuẩn cho AI Coding Agents
├── AGENT_RULES.md                 # Quy tắc & Kỷ luật Kỹ thuật Tuyệt đối
├── AGENT_GUIDE.md                 # Cẩm nang 7 SOPs vận hành chuẩn cho Agent
└── .agent/skills/                 # 4 Agent Skills chuyên sâu của dự án
```

---

## 🤖 Tài liệu Dành Cho AI Coding Agents

- **[.cursorrules](./.cursorrules)**: Quy chuẩn tức thời cho AI IDE.
- **[AGENTS.md](./AGENTS.md)**: Tổng quan kiến trúc và 5 nguyên tắc bất di bất dịch.
- **[AGENT_RULES.md](./AGENT_RULES.md)**: Chi tiết kỷ luật Zero-Allocation, giao thức Bridge thực tế, ma trận cân bằng và điều cấm kỵ.
- **[AGENT_GUIDE.md](./AGENT_GUIDE.md)**: 7 quy trình vận hành tiêu chuẩn (SOP 1–7) và checklist xác minh.
- **[.agent/skills/](./.agent/skills/README.md)**: 4 kỹ năng chuyên biệt (`rust-wasm-pipeline`, `gameplay-balancing-rl`, `procedural-render-audio`, `react-blueprint-ui`).
