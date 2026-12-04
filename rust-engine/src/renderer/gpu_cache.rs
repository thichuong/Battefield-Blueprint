use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use crate::components::{BuildingType, Team, UnitType};
use crate::config::{GameConfig, DEFAULT_PLAYER_COLORS, MINIMAP_SIZE};
use crate::fog::{FOG_COLS, FOG_ROWS};

// Helper tạo offscreen HTML canvas element
fn create_offscreen_canvas(
    w: u32,
    h: u32,
) -> Option<(HtmlCanvasElement, CanvasRenderingContext2d)> {
    let window = web_sys::window()?;
    let document = window.document()?;
    let canvas: HtmlCanvasElement = document.create_element("canvas").ok()?.dyn_into().ok()?;
    canvas.set_width(w);
    canvas.set_height(h);
    let ctx: CanvasRenderingContext2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
    Some((canvas, ctx))
}

pub const COLOR_PLAYER_0: usize = 0;
pub const COLOR_PLAYER_1: usize = 1;
pub const COLOR_PLAYER_2: usize = 2;
pub const COLOR_PLAYER_3: usize = 3;
pub const COLOR_PLAYER_4: usize = 4;
pub const COLOR_PLAYER_5: usize = 5;
pub const COLOR_PLAYER_6: usize = 6;
pub const COLOR_PLAYER_7: usize = 7;
pub const COLOR_HIT_FLASH: usize = 8;
pub const NUM_COLOR_VARIANTS: usize = 9;

#[inline]
pub fn get_color_index(team: Team, hit_flash: bool) -> usize {
    if hit_flash {
        COLOR_HIT_FLASH
    } else {
        team.index() % 8
    }
}

pub struct GpuCacheManager {
    // 1. Grid Tile Pattern Cache (512x512)
    pub grid_canvas: HtmlCanvasElement,

    // 2. Mineral Sprite (64x64)
    pub mineral_canvas: HtmlCanvasElement,

    // 3. Magic Circle Texture (192x192)
    pub magic_circle_canvas: HtmlCanvasElement,

    // 4. Projectiles Atlas Canvas
    pub bullet_canvas: HtmlCanvasElement,
    pub rocket_canvas: HtmlCanvasElement,
    pub flying_sword_canvas: HtmlCanvasElement,
    pub flying_sword_tier_canvases: [HtmlCanvasElement; 4],
    pub thruster_flame_canvas: HtmlCanvasElement,

    // 5. Buildings Atlas: [BuildingType 0..8][ColorVariant 0..9]
    // Mỗi building sprite có kích thước (w + 20, h + 20) đối xứng để lật hướng không lệch tâm
    pub building_sprites: Vec<Vec<HtmlCanvasElement>>,
    // Nhãn tên công trình tách biệt: [BuildingType 0..8][ColorVariant 0..9] (không bao giờ bị lật ngược chữ)
    pub building_label_sprites: Vec<Vec<HtmlCanvasElement>>,

    // 5.5. Dynamic Sub-Sprites cho Công Trình [ColorVariant 0..9]
    pub radar_dish_sprites: Vec<HtmlCanvasElement>,
    pub reactor_rotor_sprites: Vec<HtmlCanvasElement>,
    pub converter_crystal_sprites: Vec<HtmlCanvasElement>,
    pub turret_gun_sprites: Vec<HtmlCanvasElement>,

    // 6. Units Sprite Atlas: [UnitType 0..17][ColorVariant 0..9][Facing: 0=Left, 1=Right][AnimFrame 0..13]
    // Frame 0: Idle | Frames 1..=8: Walk Cycle | Frames 9..=12: Attack Cycle
    // Kích thước chuẩn: 64x64 (Cơ bản), 80x80 (Extended Humanoid), 104x104 (Titans & BroodQueen)
    pub unit_sprites: Vec<Vec<Vec<Vec<HtmlCanvasElement>>>>,

    // 7. Fog of War Texture Canvas (120x120, được update động chỉ khi fog_dirty)
    pub fog_canvas: HtmlCanvasElement,
    pub fog_ctx: CanvasRenderingContext2d,

    // 8. Minimap Static Base Texture Canvas (160x160: chứa nền + mỏ quặng đã khám phá + tuyến phòng thủ)
    pub minimap_base_canvas: HtmlCanvasElement,
    pub minimap_base_ctx: CanvasRenderingContext2d,

    // 9. Particle Sprite Cache: mỗi màu 1 đốm sáng tròn
    pub particle_blue: HtmlCanvasElement,
    pub particle_cyan: HtmlCanvasElement,
    pub particle_yellow: HtmlCanvasElement,
    pub particle_orange: HtmlCanvasElement,
    pub particle_red: HtmlCanvasElement,
    pub particle_purple: HtmlCanvasElement,
    pub particle_green: HtmlCanvasElement,
    pub particle_slate: HtmlCanvasElement,
    pub particle_white: HtmlCanvasElement,
}

impl GpuCacheManager {
    pub fn new(config: &GameConfig) -> Option<Self> {
        // --- 1. Bake Grid Tile (512x512) ---
        let (grid_canvas, grid_ctx) = create_offscreen_canvas(512, 512)?;
        grid_ctx.set_stroke_style_str(&config.render.grid_line_color);
        grid_ctx.set_line_width(1.0);
        grid_ctx.begin_path();
        let grid_size = config.render.grid_size.max(10.0) as f64;
        let mut x = 0.0;
        while x <= 512.0 {
            grid_ctx.move_to(x, 0.0);
            grid_ctx.line_to(x, 512.0);
            x += grid_size;
        }
        let mut y = 0.0;
        while y <= 512.0 {
            grid_ctx.move_to(0.0, y);
            grid_ctx.line_to(512.0, y);
            y += grid_size;
        }
        grid_ctx.stroke();

        // --- 2. Bake Mineral Sprite (64x64) ---
        let (mineral_canvas, m_ctx) = create_offscreen_canvas(64, 64)?;
        let mx = 32.0;
        let my = 28.0;
        m_ctx.set_stroke_style_str("#38bdf8");
        m_ctx.set_fill_style_str("rgba(56, 189, 248, 0.28)");
        m_ctx.set_line_width(2.0);
        m_ctx.begin_path();
        m_ctx.move_to(mx, my - 18.0);
        m_ctx.line_to(mx + 16.0, my - 5.0);
        m_ctx.line_to(mx + 12.0, my + 16.0);
        m_ctx.line_to(mx - 12.0, my + 16.0);
        m_ctx.line_to(mx - 16.0, my - 5.0);
        m_ctx.close_path();
        m_ctx.fill();
        m_ctx.stroke();

        // --- 3. Bake Magic Circle Texture (192x192) ---
        let (magic_circle_canvas, mc_ctx) = create_offscreen_canvas(192, 192)?;
        let cx = 96.0;
        let cy = 96.0;
        let r = 85.0;
        mc_ctx.set_fill_style_str("rgba(168, 85, 247, 0.22)");
        mc_ctx.begin_path();
        let _ = mc_ctx.arc(cx, cy, r, 0.0, std::f64::consts::PI * 2.0);
        mc_ctx.fill();

        mc_ctx.set_stroke_style_str("rgba(192, 132, 252, 0.95)");
        mc_ctx.set_line_width(2.0);
        mc_ctx.begin_path();
        let _ = mc_ctx.arc(cx, cy, r, 0.0, std::f64::consts::PI * 2.0);
        mc_ctx.stroke();

        mc_ctx.set_line_width(1.0);
        mc_ctx.begin_path();
        let _ = mc_ctx.arc(cx, cy, r - 5.0, 0.0, std::f64::consts::PI * 2.0);
        mc_ctx.stroke();

        mc_ctx.set_stroke_style_str("rgba(232, 121, 249, 0.85)");
        mc_ctx.set_line_width(1.5);
        mc_ctx.begin_path();
        for i in 0..6 {
            let a = (i as f64) * std::f64::consts::PI / 3.0;
            let px = cx + (r - 9.0) * a.cos();
            let py = cy + (r - 9.0) * a.sin();
            if i == 0 {
                mc_ctx.move_to(px, py);
            } else {
                mc_ctx.line_to(px, py);
            }
        }
        mc_ctx.close_path();
        mc_ctx.stroke();

        mc_ctx.set_stroke_style_str("rgba(168, 85, 247, 0.7)");
        mc_ctx.begin_path();
        for i in 0..3 {
            let a = (i as f64) * std::f64::consts::PI * 2.0 / 3.0;
            let px = cx + (r * 0.62) * a.cos();
            let py = cy + (r * 0.62) * a.sin();
            if i == 0 {
                mc_ctx.move_to(px, py);
            } else {
                mc_ctx.line_to(px, py);
            }
        }
        mc_ctx.close_path();
        mc_ctx.stroke();

        mc_ctx.begin_path();
        for i in 0..3 {
            let a = std::f64::consts::PI + (i as f64) * std::f64::consts::PI * 2.0 / 3.0;
            let px = cx + (r * 0.62) * a.cos();
            let py = cy + (r * 0.62) * a.sin();
            if i == 0 {
                mc_ctx.move_to(px, py);
            } else {
                mc_ctx.line_to(px, py);
            }
        }
        mc_ctx.close_path();
        mc_ctx.stroke();

        mc_ctx.set_fill_style_str("rgba(244, 114, 182, 0.95)");
        mc_ctx.begin_path();
        let _ = mc_ctx.arc(cx, cy, 4.5, 0.0, std::f64::consts::PI * 2.0);
        mc_ctx.fill();

        // --- 4. Bake Projectiles (Bullet, Rocket, FlyingSword) ---
        // Bullet (32x16, origin at 20, 8)
        let (bullet_canvas, b_ctx) = create_offscreen_canvas(32, 16)?;
        b_ctx.set_stroke_style_str("rgba(250, 204, 21, 0.45)");
        b_ctx.set_line_width(3.0);
        b_ctx.begin_path();
        b_ctx.move_to(6.0, 8.0);
        b_ctx.line_to(20.0, 8.0);
        b_ctx.stroke();

        b_ctx.set_stroke_style_str("#facc15");
        b_ctx.set_line_width(2.0);
        b_ctx.begin_path();
        b_ctx.move_to(11.0, 8.0);
        b_ctx.line_to(23.0, 8.0);
        b_ctx.stroke();

        b_ctx.set_stroke_style_str("#ffffff");
        b_ctx.set_line_width(1.2);
        b_ctx.begin_path();
        b_ctx.move_to(17.0, 8.0);
        b_ctx.line_to(23.0, 8.0);
        b_ctx.stroke();

        b_ctx.set_fill_style_str("#ffffff");
        b_ctx.begin_path();
        let _ = b_ctx.arc(23.0, 8.0, 1.2, 0.0, std::f64::consts::PI * 2.0);
        b_ctx.fill();

        // Rocket (36x18, origin at 18, 9)
        let (rocket_canvas, rk_ctx) = create_offscreen_canvas(36, 18)?;
        rk_ctx.set_fill_style_str("#ea580c");
        rk_ctx.begin_path();
        rk_ctx.move_to(12.0, 6.8);
        rk_ctx.line_to(6.0, 9.0);
        rk_ctx.line_to(12.0, 11.2);
        rk_ctx.close_path();
        rk_ctx.fill();

        rk_ctx.set_fill_style_str("#fef08a");
        rk_ctx.begin_path();
        rk_ctx.move_to(12.0, 7.8);
        rk_ctx.line_to(8.5, 9.0);
        rk_ctx.line_to(12.0, 10.2);
        rk_ctx.close_path();
        rk_ctx.fill();

        rk_ctx.set_stroke_style_str("#c2410c");
        rk_ctx.set_line_width(1.6);
        rk_ctx.begin_path();
        rk_ctx.move_to(12.0, 5.0);
        rk_ctx.line_to(15.0, 7.0);
        rk_ctx.line_to(15.0, 11.0);
        rk_ctx.line_to(12.0, 13.0);
        rk_ctx.stroke();

        rk_ctx.set_fill_style_str("#475569");
        rk_ctx.fill_rect(12.0, 7.0, 9.0, 4.0);
        rk_ctx.set_stroke_style_str("#ea580c");
        rk_ctx.set_line_width(1.2);
        rk_ctx.stroke_rect(12.0, 7.0, 9.0, 4.0);

        rk_ctx.set_fill_style_str("#ef4444");
        rk_ctx.begin_path();
        rk_ctx.move_to(21.0, 6.8);
        rk_ctx.line_to(25.5, 9.0);
        rk_ctx.line_to(21.0, 11.2);
        rk_ctx.close_path();
        rk_ctx.fill();

        // Flying Swords (4 cảnh giới Kiếm Tiên: Base, Nguyên Anh, Hóa Thần, Độ Kiếp)
        let bake_flying_sword = |blade_col: &str, glow_col: &str, thick: f64| -> Option<HtmlCanvasElement> {
            let (c, fs_ctx) = create_offscreen_canvas(36, 16)?;
            fs_ctx.set_stroke_style_str(glow_col);
            fs_ctx.set_line_width(3.4 + thick * 0.4);
            fs_ctx.begin_path();
            fs_ctx.move_to(5.0, 8.0);
            fs_ctx.line_to(18.0, 8.0);
            fs_ctx.stroke();

            fs_ctx.set_fill_style_str("#facc15");
            fs_ctx.begin_path();
            let _ = fs_ctx.arc(11.0, 8.0, 1.3, 0.0, std::f64::consts::TAU);
            fs_ctx.fill();

            fs_ctx.set_stroke_style_str("#64748b");
            fs_ctx.set_line_width(1.8);
            fs_ctx.begin_path();
            fs_ctx.move_to(11.0, 8.0);
            fs_ctx.line_to(14.0, 8.0);
            fs_ctx.stroke();

            fs_ctx.set_stroke_style_str("#facc15");
            fs_ctx.set_line_width(1.9);
            fs_ctx.begin_path();
            fs_ctx.move_to(14.0, 4.5);
            fs_ctx.line_to(14.0, 11.5);
            fs_ctx.stroke();

            fs_ctx.set_stroke_style_str(blade_col);
            fs_ctx.set_line_width(2.2 + thick * 0.35);
            fs_ctx.begin_path();
            fs_ctx.move_to(14.0, 8.0);
            fs_ctx.line_to(27.0, 8.0);
            fs_ctx.stroke();

            fs_ctx.set_stroke_style_str("#ffffff");
            fs_ctx.set_line_width(1.0);
            fs_ctx.begin_path();
            fs_ctx.move_to(14.5, 8.0);
            fs_ctx.line_to(27.0, 8.0);
            fs_ctx.stroke();
            Some(c)
        };
        let flying_sword_tier_canvases = [
            bake_flying_sword("#38bdf8", "rgba(56, 189, 248, 0.35)", 0.0)?,
            bake_flying_sword("#22d3ee", "rgba(34, 211, 238, 0.45)", 0.5)?,
            bake_flying_sword("#facc15", "rgba(250, 204, 21, 0.50)", 1.0)?,
            bake_flying_sword("#e879f9", "rgba(232, 121, 249, 0.55)", 1.5)?,
        ];
        let flying_sword_canvas = bake_flying_sword("#38bdf8", "rgba(56, 189, 248, 0.35)", 0.0)?;

        // Thruster Flame (32x16, mũi hướng +X ở x=28, đuôi ở x=4)
        let (thruster_flame_canvas, tf_ctx) = create_offscreen_canvas(32, 16)?;
        tf_ctx.set_fill_style_str("rgba(56, 189, 248, 0.65)");
        tf_ctx.begin_path();
        tf_ctx.move_to(28.0, 4.0);
        tf_ctx.line_to(4.0, 8.0);
        tf_ctx.line_to(28.0, 12.0);
        tf_ctx.close_path();
        tf_ctx.fill();
        tf_ctx.set_fill_style_str("#ffffff");
        tf_ctx.begin_path();
        tf_ctx.move_to(28.0, 6.0);
        tf_ctx.line_to(13.0, 8.0);
        tf_ctx.line_to(28.0, 10.0);
        tf_ctx.close_path();
        tf_ctx.fill();

        // --- 5. Bake Particle Sprites (16x16) ---
        let bake_particle = |color: &str| -> Option<HtmlCanvasElement> {
            let (c, ctx) = create_offscreen_canvas(16, 16)?;
            ctx.set_fill_style_str(color);
            ctx.begin_path();
            let _ = ctx.arc(8.0, 8.0, 6.0, 0.0, std::f64::consts::PI * 2.0);
            ctx.fill();
            Some(c)
        };
        let particle_blue = bake_particle("#38bdf8")?;
        let particle_cyan = bake_particle("#00e5ff")?;
        let particle_yellow = bake_particle("#facc15")?;
        let particle_orange = bake_particle("#fb923c")?;
        let particle_red = bake_particle("#ef4444")?;
        let particle_purple = bake_particle("#c084fc")?;
        let particle_green = bake_particle("#84cc16")?;
        let particle_slate = bake_particle("#64748b")?;
        let particle_white = bake_particle("#ffffff")?;

        // --- 6. Bake Building Sprites ---
        let color_palette = [
            DEFAULT_PLAYER_COLORS[0],
            DEFAULT_PLAYER_COLORS[1],
            DEFAULT_PLAYER_COLORS[2],
            DEFAULT_PLAYER_COLORS[3],
            DEFAULT_PLAYER_COLORS[4],
            DEFAULT_PLAYER_COLORS[5],
            DEFAULT_PLAYER_COLORS[6],
            DEFAULT_PLAYER_COLORS[7],
            ("#ffffff", "rgba(255, 255, 255, 0.35)"), // Hit flash
        ];

        let all_buildings = [
            BuildingType::CommandCenter,
            BuildingType::SupplyDepot,
            BuildingType::PowerReactor,
            BuildingType::Barracks,
            BuildingType::TurretTower,
            BuildingType::EnergyConverter,
            BuildingType::Warship,
            BuildingType::LaserArtillery,
        ];

        let mut building_sprites = Vec::with_capacity(all_buildings.len());
        let mut building_label_sprites = Vec::with_capacity(all_buildings.len());
        for &bt in &all_buildings {
            let (w, h) = config.get_building_dimensions(bt);
            let cw = (w + 20.0).ceil() as u32;
            let ch = (h + 20.0).ceil() as u32;

            let mut variants = Vec::with_capacity(NUM_COLOR_VARIANTS);
            let mut label_variants = Vec::with_capacity(NUM_COLOR_VARIANTS);
            let title = config.get_building_short_name(bt);

            for &(stroke_col, fill_col) in &color_palette {
                let (c, ctx) = create_offscreen_canvas(cw, ch)?;
                let ox = 10.0;
                let oy = 10.0;

                // Nền nhà
                ctx.set_fill_style_str(fill_col);
                ctx.fill_rect(ox, oy, w as f64, h as f64);

                // Viền nhà + Hào quang Neon Glow khi bake
                ctx.set_shadow_color(stroke_col);
                ctx.set_shadow_blur(6.0);
                ctx.set_stroke_style_str(stroke_col);
                ctx.set_line_width(1.5);
                ctx.stroke_rect(ox, oy, w as f64, h as f64);

                // Ký hiệu góc kỹ thuật
                crate::renderer::buildings::draw_blueprint_brackets(
                    &ctx, ox, oy, w as f64, h as f64, stroke_col,
                );

                // Đồ họa lõi (chỉ phần thân tĩnh đối xứng, chữ & bộ phận động tách riêng)
                crate::renderer::buildings::draw_building_graphic(
                    &ctx,
                    bt,
                    ox + (w * 0.5) as f64,
                    oy + (h * 0.5) as f64,
                    w as f64,
                    h as f64,
                    stroke_col,
                );
                ctx.set_shadow_blur(0.0);
                variants.push(c);

                // Nhãn tên công trình tách biệt (96x16) để không bị lật ngược khi công trình quay trái
                let (lc, lctx) = create_offscreen_canvas(96, 16)?;
                lctx.set_font("bold 10px monospace");
                lctx.set_text_align("center");
                lctx.set_fill_style_str(stroke_col);
                let _ = lctx.fill_text(title, 48.0, 12.0);
                label_variants.push(lc);
            }
            building_sprites.push(variants);
            building_label_sprites.push(label_variants);
        }

        // --- 6.5. Bake Building Dynamic Sub-Sprites ---
        let mut radar_dish_sprites = Vec::with_capacity(NUM_COLOR_VARIANTS);
        let mut reactor_rotor_sprites = Vec::with_capacity(NUM_COLOR_VARIANTS);
        let mut converter_crystal_sprites = Vec::with_capacity(NUM_COLOR_VARIANTS);
        let mut turret_gun_sprites = Vec::with_capacity(NUM_COLOR_VARIANTS);

        let (cc_w, cc_h) = config.get_building_dimensions(BuildingType::CommandCenter);
        let cc_radar_r = (cc_w.min(cc_h) as f64 * 0.36 * 0.46).max(9.0);
        let (pr_w, pr_h) = config.get_building_dimensions(BuildingType::PowerReactor);
        let pr_rotor_r = (pr_w.min(pr_h) as f64 * 0.36 * 0.72).max(11.0);
        let (ec_w, ec_h) = config.get_building_dimensions(BuildingType::EnergyConverter);
        let ec_crystal_r = (ec_w.min(ec_h) as f64 * 0.38 * 0.62).max(10.0);
        let (tt_w, tt_h) = config.get_building_dimensions(BuildingType::TurretTower);
        let tt_turret_r = (tt_w.min(tt_h) as f64 * 0.36).max(12.0);

        for &(stroke_col, _) in &color_palette {
            let (rc, rctx) = create_offscreen_canvas(40, 40)?;
            rctx.set_shadow_color(stroke_col);
            rctx.set_shadow_blur(4.0);
            crate::renderer::buildings::draw_radar_dish_graphic(&rctx, 20.0, 20.0, cc_radar_r, stroke_col);
            radar_dish_sprites.push(rc);

            let (pc, pctx) = create_offscreen_canvas(48, 48)?;
            pctx.set_shadow_color(stroke_col);
            pctx.set_shadow_blur(4.0);
            crate::renderer::buildings::draw_reactor_rotor_graphic(&pctx, 24.0, 24.0, pr_rotor_r, stroke_col);
            reactor_rotor_sprites.push(pc);

            let (cc_c, cctx) = create_offscreen_canvas(48, 48)?;
            cctx.set_shadow_color(stroke_col);
            cctx.set_shadow_blur(4.0);
            crate::renderer::buildings::draw_converter_crystal_graphic(&cctx, 24.0, 24.0, ec_crystal_r, stroke_col);
            converter_crystal_sprites.push(cc_c);

            let (tc, tctx) = create_offscreen_canvas(64, 64)?;
            tctx.set_shadow_color(stroke_col);
            tctx.set_shadow_blur(4.0);
            crate::renderer::buildings::draw_turret_gun_graphic(&tctx, 32.0, 32.0, tt_turret_r, stroke_col);
            turret_gun_sprites.push(tc);
        }

        // --- 7. Bake Unit Sprites ---
        let all_units = [
            UnitType::Engineer,
            UnitType::ShockTrooper,
            UnitType::Rifleman,
            UnitType::Vanguard,
            UnitType::LaserMarksman,
            UnitType::DarkRocketeer,
            UnitType::TaoistSwordmaster,
            UnitType::VoidWarlock,
            UnitType::BehemothTitan,
            UnitType::AcidBaneling,
            UnitType::ForbiddenWarlock,
            UnitType::SuperTitan,
            UnitType::BroodQueen,
            UnitType::Sage,
            UnitType::SwordmasterNascentSoul,
            UnitType::SwordmasterSpiritSevering,
            UnitType::SwordmasterTribulation,
        ];

        let num_anim_frames = 13;
        let mut unit_sprites = Vec::with_capacity(all_units.len());

        for &ut in &all_units {
            let sprite_dim: u32 = crate::renderer::units::unit_sprite_dim(ut) as u32;
            let mut unit_variants = Vec::with_capacity(NUM_COLOR_VARIANTS);

            for &(col, _) in &color_palette {
                let mut facing_variants = Vec::with_capacity(2);
                for facing_idx in 0..2 {
                    let facing_right = facing_idx == 1;
                    let mut frame_variants = Vec::with_capacity(num_anim_frames);

                    for f_idx in 0..num_anim_frames {
                        let (c, ctx) = create_offscreen_canvas(sprite_dim, sprite_dim)?;
                        let cx = (sprite_dim as f64) * 0.5;
                        let cy = (sprite_dim as f64) * 0.75; // Đáy chân tại cy + 1

                        // Bóng đổ tiếp xúc (Contact Shadow) dưới chân lính
                        let shadow_scale = match ut {
                            UnitType::SuperTitan => 1.60,
                            UnitType::BehemothTitan | UnitType::BroodQueen => 1.40,
                            UnitType::ForbiddenWarlock
                            | UnitType::Sage
                            | UnitType::SwordmasterNascentSoul
                            | UnitType::SwordmasterSpiritSevering
                            | UnitType::SwordmasterTribulation => 1.12,
                            _ => 1.0,
                        };
                        ctx.set_fill_style_str("rgba(2, 6, 23, 0.55)");
                        ctx.begin_path();
                        let _ = ctx.ellipse(
                            cx,
                            cy + 1.5,
                            9.0 * shadow_scale,
                            3.5 * shadow_scale,
                            0.0,
                            0.0,
                            std::f64::consts::PI * 2.0,
                        );
                        ctx.fill();

                        // Tạo 1 mock unit để dùng lại code vẽ tinh vi với 3 nhóm frame tách biệt hoàn toàn
                        let mut mock_u = config.create_unit(0, Team::Player, ut, 0.0, 0.0);
                        mock_u.flying_swords = 0; // Để sprite cơ bản không chứa kiếm tĩnh, kiếm sẽ được vẽ động theo số lượng thực tế
                        mock_u.facing_right = facing_right;

                        if f_idx == 0 {
                            // Frame 0: Idle thuần túy
                            mock_u.anim_state = crate::components::UnitAnimState::Idle;
                            mock_u.order = crate::components::UnitOrder::Idle;
                            mock_u.walk_cycle = 0.0;
                            mock_u.attack_anim_timer = 0.0;
                        } else if f_idx <= 8 {
                            // Frames 1..=8: Chu kỳ bước đi (Walk Cycle), tuyệt đối không có attack_anim_timer
                            mock_u.anim_state = crate::components::UnitAnimState::Moving;
                            mock_u.order =
                                crate::components::UnitOrder::MoveTo { x: 100.0, y: 100.0 };
                            mock_u.walk_cycle =
                                ((f_idx - 1) as f32) * (std::f32::consts::TAU / 8.0);
                            mock_u.attack_anim_timer = 0.0;
                        } else {
                            // Frames 9..=12: Chu kỳ chiến đấu (Attack Cycle), đứng vững khi ra đòn
                            mock_u.anim_state = crate::components::UnitAnimState::Attacking;
                            mock_u.order = crate::components::UnitOrder::Idle;
                            mock_u.walk_cycle = 0.0;
                            mock_u.attack_anim_timer = (13 - f_idx) as f32 * 0.25;
                        }

                        // Hào quang Neon Glow khi bake (0ms runtime cost)
                        ctx.set_shadow_color(col);
                        ctx.set_shadow_blur(5.0);
                        crate::renderer::units::draw_procedural_stickman_direct(
                            &ctx, &mock_u, col, 0.0, false, cx, cy,
                        );
                        ctx.set_shadow_blur(0.0);

                        frame_variants.push(c);
                    }
                    facing_variants.push(frame_variants);
                }
                unit_variants.push(facing_variants);
            }
            unit_sprites.push(unit_variants);
        }

        // --- 8. Fog Texture Canvas & Minimap Canvas ---
        let (fog_canvas, fog_ctx) = create_offscreen_canvas(FOG_COLS as u32, FOG_ROWS as u32)?;
        let (minimap_base_canvas, minimap_base_ctx) =
            create_offscreen_canvas(MINIMAP_SIZE as u32, MINIMAP_SIZE as u32)?;

        Some(Self {
            grid_canvas,
            mineral_canvas,
            magic_circle_canvas,
            bullet_canvas,
            rocket_canvas,
            flying_sword_canvas,
            flying_sword_tier_canvases,
            thruster_flame_canvas,
            building_sprites,
            building_label_sprites,
            radar_dish_sprites,
            reactor_rotor_sprites,
            converter_crystal_sprites,
            turret_gun_sprites,
            unit_sprites,
            fog_canvas,
            fog_ctx,
            minimap_base_canvas,
            minimap_base_ctx,
            particle_blue,
            particle_cyan,
            particle_yellow,
            particle_orange,
            particle_red,
            particle_purple,
            particle_green,
            particle_slate,
            particle_white,
        })
    }

    /// Cập nhật Fog Texture Canvas (chỉ chạy khi fog_dirty = true)
    pub fn update_fog_texture(&self, fog_grid: &[crate::fog::Visibility]) {
        use crate::fog::Visibility;

        self.fog_ctx
            .clear_rect(0.0, 0.0, FOG_COLS as f64, FOG_ROWS as f64);

        for r in 0..FOG_ROWS {
            let ry = r as f64;
            let mut current_vis = Visibility::Visible;
            let mut start_c = 0;
            let mut count = 0;

            for c in 0..FOG_COLS {
                let vis = fog_grid[r * FOG_COLS + c];
                if vis == current_vis {
                    count += 1;
                } else {
                    if current_vis != Visibility::Visible && count > 0 {
                        let rx = start_c as f64;
                        let rw = count as f64;
                        if current_vis == Visibility::Hidden {
                            self.fog_ctx.set_fill_style_str("rgba(2, 6, 13, 0.96)");
                        } else {
                            self.fog_ctx.set_fill_style_str("rgba(3, 13, 26, 0.6)");
                        }
                        self.fog_ctx.fill_rect(rx, ry, rw, 1.0);
                    }
                    current_vis = vis;
                    start_c = c;
                    count = 1;
                }
            }

            if current_vis != Visibility::Visible && count > 0 {
                let rx = start_c as f64;
                let rw = count as f64;
                if current_vis == Visibility::Hidden {
                    self.fog_ctx.set_fill_style_str("rgba(2, 6, 13, 0.96)");
                } else {
                    self.fog_ctx.set_fill_style_str("rgba(3, 13, 26, 0.6)");
                }
                self.fog_ctx.fill_rect(rx, ry, rw, 1.0);
            }
        }
    }
}
