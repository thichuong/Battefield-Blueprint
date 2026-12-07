use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use crate::components::BuildingType;
use crate::renderer::gpu_cache::{GpuCacheManager, NUM_COLOR_VARIANTS};

pub const ATLAS_WIDTH: u32 = 4096;
pub const ATLAS_HEIGHT: u32 = 4096;

pub struct UvRect {
    pub min: [f32; 2],
    pub max: [f32; 2],
}

impl UvRect {
    pub fn new(x: f32, y: f32, w: f32, h: f32, atlas_w: f32, atlas_h: f32) -> Self {
        Self {
            min: [x / atlas_w, y / atlas_h],
            max: [(x + w) / atlas_w, (y + h) / atlas_h],
        }
    }
}

pub struct TextureAtlas {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub sampler: wgpu::Sampler,
    pub white_pixel_uv: [f32; 2],
    pub mineral_uv: UvRect,
    pub mineral_icon_uv: UvRect,
    pub digit_uvs: [UvRect; 10],
    pub magic_circle_uv: UvRect,
    pub bullet_uv: UvRect,
    pub rocket_uv: UvRect,
    pub flying_sword_uv: UvRect,
    pub flying_sword_tier_uvs: Vec<UvRect>,
    pub thruster_flame_uv: UvRect,
    pub particle_uvs: [UvRect; 9],
    pub building_uvs: Vec<Vec<UvRect>>,
    pub building_label_uvs: Vec<Vec<UvRect>>,
    pub radar_dish_uvs: Vec<UvRect>,
    pub reactor_rotor_uvs: Vec<UvRect>,
    pub converter_crystal_uvs: Vec<UvRect>,
    pub turret_gun_uvs: Vec<UvRect>,
    pub unit_uvs: Vec<Vec<Vec<UvRect>>>, // [unit_type 0..17][color 0..9][frame 0..13]
}

impl TextureAtlas {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        cache: &GpuCacheManager,
    ) -> Option<Self> {
        let window = web_sys::window()?;
        let document = window.document()?;
        let atlas_canvas: HtmlCanvasElement =
            document.create_element("canvas").ok()?.dyn_into().ok()?;
        atlas_canvas.set_width(ATLAS_WIDTH);
        atlas_canvas.set_height(ATLAS_HEIGHT);
        let ctx: CanvasRenderingContext2d =
            atlas_canvas.get_context("2d").ok()??.dyn_into().ok()?;

        let aw = ATLAS_WIDTH as f64;
        let ah = ATLAS_HEIGHT as f64;

        // Xóa atlas với màu trong suốt
        ctx.clear_rect(0.0, 0.0, aw, ah);

        // 1. Pixel trắng 4x4 tại (0, 0)
        ctx.set_fill_style_str("#ffffff");
        ctx.fill_rect(0.0, 0.0, 4.0, 4.0);
        let white_pixel_uv = [2.0 / (ATLAS_WIDTH as f32), 2.0 / (ATLAS_HEIGHT as f32)];

        let mut cur_x = 8.0;
        let cur_y = 8.0;
        let mut row_h: f64 = 0.0;

        // 2. Mỏ khoáng sản (64x64)
        let _ = ctx.draw_image_with_html_canvas_element(&cache.mineral_canvas, cur_x, cur_y);
        let mineral_uv = UvRect::new(
            cur_x as f32,
            cur_y as f32,
            64.0,
            64.0,
            ATLAS_WIDTH as f32,
            ATLAS_HEIGHT as f32,
        );
        cur_x += 70.0;
        row_h = row_h.max(70.0);

        // 3. Vòng ma thuật (192x192)
        let _ = ctx.draw_image_with_html_canvas_element(&cache.magic_circle_canvas, cur_x, cur_y);
        let magic_circle_uv = UvRect::new(
            cur_x as f32,
            cur_y as f32,
            192.0,
            192.0,
            ATLAS_WIDTH as f32,
            ATLAS_HEIGHT as f32,
        );
        cur_x += 200.0;
        row_h = row_h.max(200.0);

        // 4. Đạn / Tên lửa / Phi kiếm
        let _ = ctx.draw_image_with_html_canvas_element(&cache.bullet_canvas, cur_x, cur_y);
        let bullet_uv = UvRect::new(
            cur_x as f32,
            cur_y as f32,
            32.0,
            16.0,
            ATLAS_WIDTH as f32,
            ATLAS_HEIGHT as f32,
        );
        cur_x += 40.0;

        let _ = ctx.draw_image_with_html_canvas_element(&cache.rocket_canvas, cur_x, cur_y);
        let rocket_uv = UvRect::new(
            cur_x as f32,
            cur_y as f32,
            36.0,
            18.0,
            ATLAS_WIDTH as f32,
            ATLAS_HEIGHT as f32,
        );
        cur_x += 45.0;

        let _ = ctx.draw_image_with_html_canvas_element(&cache.flying_sword_canvas, cur_x, cur_y);
        let flying_sword_uv = UvRect::new(
            cur_x as f32,
            cur_y as f32,
            36.0,
            16.0,
            ATLAS_WIDTH as f32,
            ATLAS_HEIGHT as f32,
        );
        cur_x += 45.0;

        let mut flying_sword_tier_uvs = Vec::with_capacity(4);
        for sw_canvas in &cache.flying_sword_tier_canvases {
            let _ = ctx.draw_image_with_html_canvas_element(sw_canvas, cur_x, cur_y);
            flying_sword_tier_uvs.push(UvRect::new(
                cur_x as f32,
                cur_y as f32,
                36.0,
                16.0,
                ATLAS_WIDTH as f32,
                ATLAS_HEIGHT as f32,
            ));
            cur_x += 42.0;
        }

        let _ = ctx.draw_image_with_html_canvas_element(&cache.thruster_flame_canvas, cur_x, cur_y);
        let thruster_flame_uv = UvRect::new(
            cur_x as f32,
            cur_y as f32,
            32.0,
            16.0,
            ATLAS_WIDTH as f32,
            ATLAS_HEIGHT as f32,
        );
        cur_x += 38.0;

        // 5. Hạt hạt nổ (9 loại màu)
        let particle_canvases = [
            &cache.particle_blue,
            &cache.particle_cyan,
            &cache.particle_yellow,
            &cache.particle_orange,
            &cache.particle_red,
            &cache.particle_purple,
            &cache.particle_green,
            &cache.particle_slate,
            &cache.particle_white,
        ];
        let mut particle_uvs = [
            UvRect::new(0.0, 0.0, 0.0, 0.0, 1.0, 1.0),
            UvRect::new(0.0, 0.0, 0.0, 0.0, 1.0, 1.0),
            UvRect::new(0.0, 0.0, 0.0, 0.0, 1.0, 1.0),
            UvRect::new(0.0, 0.0, 0.0, 0.0, 1.0, 1.0),
            UvRect::new(0.0, 0.0, 0.0, 0.0, 1.0, 1.0),
            UvRect::new(0.0, 0.0, 0.0, 0.0, 1.0, 1.0),
            UvRect::new(0.0, 0.0, 0.0, 0.0, 1.0, 1.0),
            UvRect::new(0.0, 0.0, 0.0, 0.0, 1.0, 1.0),
            UvRect::new(0.0, 0.0, 0.0, 0.0, 1.0, 1.0),
        ];
        for (i, p_canvas) in particle_canvases.iter().enumerate() {
            let _ = ctx.draw_image_with_html_canvas_element(p_canvas, cur_x, cur_y);
            particle_uvs[i] = UvRect::new(
                cur_x as f32,
                cur_y as f32,
                16.0,
                16.0,
                ATLAS_WIDTH as f32,
                ATLAS_HEIGHT as f32,
            );
            cur_x += 20.0;
        }

        // 5.5. Bộ chữ số 0..9 và biểu tượng pha lê khoáng sản (hiển thị trữ lượng mỏ trong WebGPU)
        let mut digit_uvs: [UvRect; 10] =
            std::array::from_fn(|_| UvRect::new(0.0, 0.0, 0.0, 0.0, 1.0, 1.0));
        ctx.save();
        ctx.set_font("bold 20px monospace");
        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");
        ctx.set_line_join("round");
        for (d, slot) in digit_uvs.iter_mut().enumerate() {
            let ch = char::from_digit(d as u32, 10).unwrap_or('0');
            let mut buf = [0u8; 4];
            let s = ch.encode_utf8(&mut buf);
            let gx = cur_x + 10.0;
            let gy = cur_y + 14.5;
            ctx.set_stroke_style_str("rgba(2, 6, 13, 0.92)");
            ctx.set_line_width(3.5);
            let _ = ctx.stroke_text(s, gx, gy);
            ctx.set_fill_style_str("#ffffff");
            let _ = ctx.fill_text(s, gx, gy);
            *slot = UvRect::new(
                cur_x as f32 + 1.0,
                cur_y as f32 + 1.0,
                18.0,
                26.0,
                ATLAS_WIDTH as f32,
                ATLAS_HEIGHT as f32,
            );
            cur_x += 22.0;
        }
        ctx.restore();

        // Biểu tượng pha lê (24x24) vẽ thủ tục sắc nét
        let icx = cur_x + 12.0;
        let icy = cur_y + 12.0;
        ctx.save();
        ctx.begin_path();
        ctx.move_to(icx, icy - 8.5);
        ctx.line_to(icx + 6.8, icy - 2.0);
        ctx.line_to(icx, icy + 8.5);
        ctx.line_to(icx - 6.8, icy - 2.0);
        ctx.close_path();
        ctx.set_fill_style_str("#38bdf8");
        ctx.fill();
        ctx.set_stroke_style_str("rgba(2, 6, 13, 0.9)");
        ctx.set_line_width(2.2);
        ctx.stroke();
        ctx.set_stroke_style_str("#bae6fd");
        ctx.set_line_width(1.1);
        ctx.stroke();

        ctx.begin_path();
        ctx.move_to(icx, icy - 8.5);
        ctx.line_to(icx + 3.2, icy - 2.0);
        ctx.line_to(icx - 3.2, icy - 2.0);
        ctx.close_path();
        ctx.set_fill_style_str("rgba(224, 242, 254, 0.9)");
        ctx.fill();
        ctx.restore();
        let mineral_icon_uv = UvRect::new(
            cur_x as f32 + 1.0,
            cur_y as f32 + 1.0,
            22.0,
            22.0,
            ATLAS_WIDTH as f32,
            ATLAS_HEIGHT as f32,
        );
        cur_x += 26.0;
        let _ = cur_x;

        struct AtlasPacker<'a> {
            ctx: &'a CanvasRenderingContext2d,
            cur_x: f64,
            cur_y: f64,
            row_h: f64,
            aw: f64,
        }

        impl<'a> AtlasPacker<'a> {
            fn next_row(&mut self, gap_y: f64) {
                self.cur_x = 8.0;
                self.cur_y += self.row_h + gap_y;
                self.row_h = 0.0;
            }

            fn pack(&mut self, sprite: &HtmlCanvasElement, pad_y: f64) -> UvRect {
                let sw = sprite.width() as f64;
                let sh = sprite.height() as f64;
                if self.cur_x + sw + 4.0 > self.aw {
                    self.next_row(pad_y);
                }
                let _ = self.ctx.draw_image_with_html_canvas_element(sprite, self.cur_x, self.cur_y);
                let rect = UvRect::new(
                    self.cur_x as f32,
                    self.cur_y as f32,
                    sw as f32,
                    sh as f32,
                    ATLAS_WIDTH as f32,
                    ATLAS_HEIGHT as f32,
                );
                self.cur_x += sw + 4.0;
                self.row_h = self.row_h.max(sh);
                rect
            }
        }

        let mut packer = AtlasPacker {
            ctx: &ctx,
            cur_x: 8.0,
            cur_y: cur_y + row_h + 8.0,
            row_h: 0.0,
            aw,
        };

        let radar_dish_uvs: Vec<UvRect> = cache
            .radar_dish_sprites
            .iter()
            .map(|s| packer.pack(s, 4.0))
            .collect();
        let reactor_rotor_uvs: Vec<UvRect> = cache
            .reactor_rotor_sprites
            .iter()
            .map(|s| packer.pack(s, 4.0))
            .collect();
        let converter_crystal_uvs: Vec<UvRect> = cache
            .converter_crystal_sprites
            .iter()
            .map(|s| packer.pack(s, 4.0))
            .collect();
        let turret_gun_uvs: Vec<UvRect> = cache
            .turret_gun_sprites
            .iter()
            .map(|s| packer.pack(s, 4.0))
            .collect();

        // Nhãn công trình (96x16)
        packer.next_row(6.0);
        let building_label_uvs: Vec<Vec<UvRect>> = cache
            .building_label_sprites
            .iter()
            .map(|variants| variants.iter().map(|s| packer.pack(s, 4.0)).collect())
            .collect();

        // Xuống hàng tiếp theo cho Công trình
        packer.next_row(6.0);

        // 6. Công trình (8 types x 9 colors)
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

        let mut building_uvs = Vec::with_capacity(all_buildings.len());
        for b_type_idx in 0..cache.building_sprites.len() {
            let mut color_variants = Vec::with_capacity(NUM_COLOR_VARIANTS);
            for c_idx in 0..cache.building_sprites[b_type_idx].len() {
                color_variants.push(packer.pack(&cache.building_sprites[b_type_idx][c_idx], 6.0));
            }
            building_uvs.push(color_variants);
        }

        // Xuống hàng tiếp theo cho Quân lính (Units)
        packer.next_row(8.0);

        // 7. Quân lính (17 unit types x 9 colors x 13 animation frames)
        // Lưu ý: Chỉ cần lưu hướng facing_right = true (facing_idx = 1)
        // Hướng facing_left sẽ được lật UV tự động khi nạp SpriteBatch
        let mut unit_uvs = Vec::with_capacity(cache.unit_sprites.len());
        for u_type_idx in 0..cache.unit_sprites.len() {
            let mut color_variants = Vec::with_capacity(NUM_COLOR_VARIANTS);
            for c_idx in 0..cache.unit_sprites[u_type_idx].len() {
                let facing_idx = 1; // Luôn dùng facing_right
                let mut frame_variants = Vec::with_capacity(13);

                for f_idx in 0..cache.unit_sprites[u_type_idx][c_idx][facing_idx].len() {
                    let sprite = &cache.unit_sprites[u_type_idx][c_idx][facing_idx][f_idx];
                    frame_variants.push(packer.pack(sprite, 4.0));
                }
                color_variants.push(frame_variants);
            }
            unit_uvs.push(color_variants);
        }

        if packer.cur_y + packer.row_h > ah {
            return None;
        }

        // 8. Đọc toàn bộ buffer pixel RGBA từ canvas atlas
        let image_data = ctx.get_image_data(0.0, 0.0, aw, ah).ok()?.data();
        let pixel_bytes: Vec<u8> = image_data.0;

        // 9. Tạo GPU Texture và nạp pixel
        let texture_size = wgpu::Extent3d {
            width: ATLAS_WIDTH,
            height: ATLAS_HEIGHT,
            depth_or_array_layers: 1,
        };

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("WebGPU Atlas Texture"),
            size: texture_size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &pixel_bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * ATLAS_WIDTH),
                rows_per_image: Some(ATLAS_HEIGHT),
            },
            texture_size,
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("WebGPU Atlas Sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        Some(Self {
            texture,
            view,
            sampler,
            white_pixel_uv,
            mineral_uv,
            mineral_icon_uv,
            digit_uvs,
            magic_circle_uv,
            bullet_uv,
            rocket_uv,
            flying_sword_uv,
            flying_sword_tier_uvs,
            thruster_flame_uv,
            particle_uvs,
            building_uvs,
            building_label_uvs,
            radar_dish_uvs,
            reactor_rotor_uvs,
            converter_crystal_uvs,
            turret_gun_uvs,
            unit_uvs,
        })
    }
}
