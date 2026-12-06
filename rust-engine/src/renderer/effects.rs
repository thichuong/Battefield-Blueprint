use crate::components::{BuildingType, ClickIndicatorKind, ProjectileVisual, Team};
use crate::renderer::buildings::draw_building_graphic;
use crate::GameEngine;
use web_sys::CanvasRenderingContext2d;

thread_local! {
    static RALLY_DASH_ARRAY: js_sys::Array = {
        let arr = js_sys::Array::new();
        arr.push(&wasm_bindgen::JsValue::from_f64(14.0));
        arr.push(&wasm_bindgen::JsValue::from_f64(10.0));
        arr
    };
    static EMPTY_DASH_ARRAY: js_sys::Array = js_sys::Array::new();
}

pub fn render_magic_circles(engine: &GameEngine) {
    let ctx = match engine.context.as_ref() {
        Some(c) => c,
        None => return,
    };
    for circle in &engine.magic_circles {
        if !engine
            .camera
            .is_point_visible(circle.x, circle.y, circle.radius + 20.0)
        {
            continue;
        }

        let is_visible = engine.are_allies(Team::Player, circle.team)
            || engine.fog.is_visible(circle.x, circle.y);
        if !is_visible {
            continue;
        }

        let life_ratio = (circle.lifetime / circle.max_lifetime).clamp(0.0, 1.0) as f64;
        let alpha = (life_ratio * 0.9).min(0.75);
        let rot = (engine.game_time * 1.5) as f64;
        let r = circle.radius as f64;
        let cx = circle.x as f64;
        let cy = circle.y as f64;

        if let Some(ref cache) = engine.gpu_cache {
            ctx.save();
            ctx.set_global_alpha(alpha);
            let _ = ctx.translate(cx, cy);
            let _ = ctx.rotate(rot);
            let scale = r / 85.0;
            let _ = ctx.scale(scale, scale);
            let _ =
                ctx.draw_image_with_html_canvas_element(&cache.magic_circle_canvas, -96.0, -96.0);
            ctx.restore();
            if circle.is_forbidden {
                ctx.save();
                ctx.set_stroke_style_str(&format!("rgba(244, 63, 94, {})", alpha));
                ctx.set_line_width(2.5);
                ctx.begin_path();
                let _ = ctx.arc(cx, cy, r, 0.0, std::f64::consts::PI * 2.0);
                ctx.stroke();
                ctx.restore();
            }
            continue;
        }

        ctx.save();

        // 1. Nền năng lượng tím hư không
        ctx.set_fill_style_str(&format!("rgba(168, 85, 247, {})", alpha * 0.22));
        ctx.begin_path();
        let _ = ctx.arc(cx, cy, r, 0.0, std::f64::consts::PI * 2.0);
        ctx.fill();

        // 2. Viền ngoài kép
        ctx.set_stroke_style_str(&format!("rgba(192, 132, 252, {})", alpha));
        ctx.set_line_width(2.0);
        ctx.begin_path();
        let _ = ctx.arc(cx, cy, r, 0.0, std::f64::consts::PI * 2.0);
        ctx.stroke();

        ctx.set_line_width(1.0);
        ctx.begin_path();
        let _ = ctx.arc(cx, cy, r - 5.0, 0.0, std::f64::consts::PI * 2.0);
        ctx.stroke();

        // 3. Hình lục giác cổ ngữ xoay
        ctx.set_stroke_style_str(&format!("rgba(232, 121, 249, {})", alpha * 0.85));
        ctx.set_line_width(1.5);
        ctx.begin_path();
        for i in 0..6 {
            let a = rot + (i as f64) * std::f64::consts::PI / 3.0;
            let px = cx + (r - 9.0) * a.cos();
            let py = cy + (r - 9.0) * a.sin();
            if i == 0 {
                ctx.move_to(px, py);
            } else {
                ctx.line_to(px, py);
            }
        }
        ctx.close_path();
        ctx.stroke();

        // 4. Ngôi sao 6 cánh lồng xoay ngược chiều
        let rev_rot = -rot * 0.8;
        ctx.set_stroke_style_str(&format!("rgba(168, 85, 247, {})", alpha * 0.7));
        ctx.begin_path();
        for i in 0..3 {
            let a = rev_rot + (i as f64) * std::f64::consts::PI * 2.0 / 3.0;
            let px = cx + (r * 0.62) * a.cos();
            let py = cy + (r * 0.62) * a.sin();
            if i == 0 {
                ctx.move_to(px, py);
            } else {
                ctx.line_to(px, py);
            }
        }
        ctx.close_path();
        ctx.stroke();

        ctx.begin_path();
        for i in 0..3 {
            let a = rev_rot + std::f64::consts::PI + (i as f64) * std::f64::consts::PI * 2.0 / 3.0;
            let px = cx + (r * 0.62) * a.cos();
            let py = cy + (r * 0.62) * a.sin();
            if i == 0 {
                ctx.move_to(px, py);
            } else {
                ctx.line_to(px, py);
            }
        }
        ctx.close_path();
        ctx.stroke();

        // 5. Tâm pháp trận tỏa sáng
        ctx.set_fill_style_str(&format!("rgba(244, 114, 182, {})", alpha));
        ctx.begin_path();
        let _ = ctx.arc(cx, cy, 4.5, 0.0, std::f64::consts::PI * 2.0);
        ctx.fill();

        ctx.restore();
    }
}

pub fn render_projectiles(engine: &GameEngine) {
    let ctx = match engine.context.as_ref() {
        Some(c) => c,
        None => return,
    };
    let alpha = engine.render_alpha;

    for p in &engine.projectiles {
        // Đòn cận chiến không hiển thị tia đạn
        if p.is_melee {
            continue;
        }

        // Tọa độ nội suy của đạn
        let draw_x = p.prev_x + (p.x - p.prev_x) * alpha;
        let draw_y = p.prev_y + (p.y - p.prev_y) * alpha;

        if !engine.camera.is_point_visible(draw_x, draw_y, 40.0)
            && !engine.camera.is_point_visible(p.target_x, p.target_y, 40.0)
        {
            continue;
        }

        // Không vẽ đạn nếu cả điểm xuất phát/hiện tại và đích đến đều nằm ngoài tầm nhìn sương mù
        let is_visible = engine.are_allies(Team::Player, p.team)
            || engine.fog.is_visible(draw_x, draw_y)
            || engine.fog.is_visible(p.target_x, p.target_y);
        if !is_visible {
            continue;
        }

        if p.is_laser || p.visual == ProjectileVisual::Laser {
            let (laser_color, _) = crate::renderer::get_team_color(engine, p.team);
            ctx.set_stroke_style_str(laser_color);
            ctx.set_line_width(2.5);
            ctx.begin_path();
            ctx.move_to(draw_x as f64, draw_y as f64);
            ctx.line_to(p.target_x as f64, p.target_y as f64);
            ctx.stroke();
            continue;
        }

        ctx.save();
        let _ = ctx.translate(draw_x as f64, draw_y as f64);
        let _ = ctx.rotate(p.angle as f64);

        if let Some(ref cache) = engine.gpu_cache {
            match p.visual {
                ProjectileVisual::Bullet => {
                    let _ =
                        ctx.draw_image_with_html_canvas_element(&cache.bullet_canvas, -20.0, -8.0);
                }
                ProjectileVisual::Rocket => {
                    let _ =
                        ctx.draw_image_with_html_canvas_element(&cache.rocket_canvas, -18.0, -9.0);
                }
                ProjectileVisual::FlyingSword => {
                    if p.is_returning {
                        ctx.set_stroke_style_str("rgba(250, 204, 21, 0.55)");
                        ctx.set_line_width(3.0);
                        ctx.begin_path();
                        ctx.move_to(-16.0, 0.0);
                        ctx.line_to(4.0, 0.0);
                        ctx.stroke();
                    }
                    let _ = ctx.draw_image_with_html_canvas_element(
                        &cache.flying_sword_canvas,
                        -18.0,
                        -8.0,
                    );
                }
                ProjectileVisual::Laser => {}
            }
            ctx.restore();
            continue;
        }

        match p.visual {
            ProjectileVisual::Bullet => {
                // 1. Rifleman & Đạn súng thường: Tia đạn (Bullet Tracer)
                // Vệt mờ đuôi đạn
                ctx.set_stroke_style_str("rgba(250, 204, 21, 0.45)");
                ctx.set_line_width(3.0);
                ctx.begin_path();
                ctx.move_to(-14.0, 0.0);
                ctx.line_to(0.0, 0.0);
                ctx.stroke();

                // Thân tia đạn vàng sáng
                ctx.set_stroke_style_str("#facc15");
                ctx.set_line_width(2.0);
                ctx.begin_path();
                ctx.move_to(-9.0, 0.0);
                ctx.line_to(3.0, 0.0);
                ctx.stroke();

                // Lõi sáng trắng rực tại đầu đạn
                ctx.set_stroke_style_str("#ffffff");
                ctx.set_line_width(1.2);
                ctx.begin_path();
                ctx.move_to(-3.0, 0.0);
                ctx.line_to(3.0, 0.0);
                ctx.stroke();

                // Đầu mũi đạn điểm sáng nhỏ
                ctx.set_fill_style_str("#ffffff");
                ctx.begin_path();
                let _ = ctx.arc(3.0, 0.0, 1.2, 0.0, std::f64::consts::PI * 2.0);
                ctx.fill();
            }
            ProjectileVisual::Rocket => {
                // 2. DarkRocketeer: Quả tên lửa (Rocket/Missile)
                // Luồng lửa phản lực ở đuôi
                ctx.set_fill_style_str("#ea580c");
                ctx.begin_path();
                ctx.move_to(-6.0, -2.2);
                ctx.line_to(-12.0, 0.0);
                ctx.line_to(-6.0, 2.2);
                ctx.close_path();
                ctx.fill();

                ctx.set_fill_style_str("#fef08a");
                ctx.begin_path();
                ctx.move_to(-6.0, -1.2);
                ctx.line_to(-9.5, 0.0);
                ctx.line_to(-6.0, 1.2);
                ctx.close_path();
                ctx.fill();

                // Cánh đuôi định hướng (Fins)
                ctx.set_stroke_style_str("#c2410c");
                ctx.set_line_width(1.6);
                ctx.begin_path();
                ctx.move_to(-6.0, -4.0);
                ctx.line_to(-3.0, -2.0);
                ctx.line_to(-3.0, 2.0);
                ctx.line_to(-6.0, 4.0);
                ctx.stroke();

                // Thân tên lửa hình khối trụ
                ctx.set_fill_style_str("#475569");
                ctx.fill_rect(-6.0, -2.0, 9.0, 4.0);
                ctx.set_stroke_style_str("#ea580c");
                ctx.set_line_width(1.2);
                ctx.stroke_rect(-6.0, -2.0, 9.0, 4.0);

                // Đầu đạn nhọn hình nón màu đỏ rực
                ctx.set_fill_style_str("#ef4444");
                ctx.begin_path();
                ctx.move_to(3.0, -2.2);
                ctx.line_to(7.5, 0.0);
                ctx.line_to(3.0, 2.2);
                ctx.close_path();
                ctx.fill();

                // Đốm sáng phản quang ở chóp đạn
                ctx.set_fill_style_str("#fca5a5");
                ctx.begin_path();
                let _ = ctx.arc(6.0, -0.6, 0.8, 0.0, std::f64::consts::PI * 2.0);
                ctx.fill();
            }
            ProjectileVisual::FlyingSword => {
                // 3. TaoistSwordmaster: Cổ phi kiếm ngự chân khí
                // Vệt kiếm khí hào quang lướt theo sau (vàng kim khi quay trở về)
                ctx.set_stroke_style_str(if p.is_returning {
                    "rgba(250, 204, 21, 0.55)"
                } else {
                    "rgba(56, 189, 248, 0.35)"
                });
                ctx.set_line_width(3.2);
                ctx.begin_path();
                ctx.move_to(-12.0, 0.0);
                ctx.line_to(0.0, 0.0);
                ctx.stroke();

                // Quả táo chuôi kiếm (Pommel)
                ctx.set_fill_style_str("#facc15");
                ctx.begin_path();
                let _ = ctx.arc(-6.5, 0.0, 1.2, 0.0, std::f64::consts::PI * 2.0);
                ctx.fill();

                // Chuôi kiếm
                ctx.set_stroke_style_str("#64748b");
                ctx.set_line_width(1.8);
                ctx.begin_path();
                ctx.move_to(-6.5, 0.0);
                ctx.line_to(-4.0, 0.0);
                ctx.stroke();

                // Thanh chắn kiếm chữ thập (Crossguard) vàng hoàng kim
                ctx.set_stroke_style_str("#facc15");
                ctx.set_line_width(1.8);
                ctx.begin_path();
                ctx.move_to(-4.0, -3.2);
                ctx.line_to(-4.0, 3.2);
                ctx.stroke();

                // Lưỡi phi kiếm xanh lam sắc nét
                ctx.set_stroke_style_str("#38bdf8");
                ctx.set_line_width(2.2);
                ctx.begin_path();
                ctx.move_to(-4.0, 0.0);
                ctx.line_to(7.5, 0.0);
                ctx.stroke();

                // Sống kiếm và mũi kiếm sáng trắng chân khí
                ctx.set_stroke_style_str("#ffffff");
                ctx.set_line_width(1.0);
                ctx.begin_path();
                ctx.move_to(-3.5, 0.0);
                ctx.line_to(7.5, 0.0);
                ctx.stroke();

                // Chân khí tỏa sáng nơi mũi kiếm
                ctx.set_fill_style_str("#e0f2fe");
                ctx.begin_path();
                let _ = ctx.arc(7.5, 0.0, 1.0, 0.0, std::f64::consts::PI * 2.0);
                ctx.fill();
            }
            ProjectileVisual::Laser => {}
        }

        ctx.restore();
    }
}

pub fn render_build_ghost(engine: &GameEngine, b_type: BuildingType) {
    let ctx = match engine.context.as_ref() {
        Some(c) => c,
        None => return,
    };
    let (wx, wy) = engine.screen_to_world(engine.mouse_screen_x, engine.mouse_screen_y);
    let (w, h) = engine.config.get_building_dimensions(b_type);

    let placement_ok =
        crate::simulation::validate_building_placement(engine, Team::Player, b_type, wx, wy)
            .is_ok();
    let (cost_min, cost_en) = engine.config.get_building_cost(b_type);
    let can_afford = engine.player_eco.minerals >= cost_min && engine.player_eco.energy >= cost_en;
    let is_valid = placement_ok && can_afford;

    let stroke_color = if is_valid {
        engine.config.render.player_color.as_str()
    } else {
        "#ef4444"
    };
    let fill_color = if is_valid {
        "rgba(0, 229, 255, 0.25)"
    } else {
        "rgba(239, 68, 68, 0.25)"
    };

    let bx = (wx - w * 0.5) as f64;
    let by = (wy - h * 0.5) as f64;

    ctx.set_fill_style_str(fill_color);
    ctx.fill_rect(bx, by, w as f64, h as f64);

    ctx.set_stroke_style_str(stroke_color);
    ctx.set_line_width(2.0);
    ctx.stroke_rect(bx, by, w as f64, h as f64);

    if !is_valid {
        ctx.begin_path();
        ctx.move_to(bx + 4.0, by + 4.0);
        ctx.line_to(bx + w as f64 - 4.0, by + h as f64 - 4.0);
        ctx.move_to(bx + w as f64 - 4.0, by + 4.0);
        ctx.line_to(bx + 4.0, by + h as f64 - 4.0);
        ctx.stroke();
    }

    // Vẽ hình 2D tĩnh bóng mờ + bộ phận trung tâm
    draw_building_graphic(
        ctx,
        b_type,
        wx as f64,
        wy as f64,
        w as f64,
        h as f64,
        stroke_color,
    );
    match b_type {
        BuildingType::CommandCenter => {
            let r = ((w.min(h) as f64) * 0.36 * 0.46).max(9.0);
            crate::renderer::buildings::draw_radar_dish_graphic(ctx, wx as f64, wy as f64, r, stroke_color);
        }
        BuildingType::PowerReactor => {
            let r = ((w.min(h) as f64) * 0.36 * 0.72).max(11.0);
            crate::renderer::buildings::draw_reactor_rotor_graphic(ctx, wx as f64, wy as f64, r, stroke_color);
        }
        BuildingType::EnergyConverter => {
            let r = ((w.min(h) as f64) * 0.38 * 0.62).max(10.0);
            crate::renderer::buildings::draw_converter_crystal_graphic(ctx, wx as f64, wy as f64, r, stroke_color);
        }
        BuildingType::TurretTower => {
            let r = ((w.min(h) as f64) * 0.36).max(12.0);
            crate::renderer::buildings::draw_turret_gun_graphic(ctx, wx as f64, wy as f64, r, stroke_color);
        }
        _ => {}
    }

    // Tên công trình bên dưới ghost (căn giữa chuẩn xác)
    ctx.set_font("bold 10px monospace");
    ctx.set_text_align("center");
    ctx.set_fill_style_str(stroke_color);
    let ghost_title = engine.config.get_building_short_name(b_type);
    let _ = ctx.fill_text(ghost_title, wx as f64, by + (h as f64) + 13.0);
    ctx.set_text_align("left");

    // Hiển thị vòng tròn phạm vi lãnh thổ dự kiến mà công trình sẽ mở sau khi xây xong
    let territory_r = engine.config.get_building_territory_radius(b_type);
    if territory_r > 0.0 {
        ctx.set_stroke_style_str(if is_valid {
            "rgba(16, 185, 129, 0.55)"
        } else {
            "rgba(239, 68, 68, 0.35)"
        });
        ctx.set_line_width(1.5);
        ctx.begin_path();
        let _ = ctx.arc(
            wx as f64,
            wy as f64,
            territory_r as f64,
            0.0,
            std::f64::consts::PI * 2.0,
        );
        ctx.stroke();
    }

    // Hiển thị vòng tròn tầm bắn của công trình khi đang đặt móng
    let range = engine
        .config
        .get_building(b_type)
        .map(|c| c.turret_range)
        .unwrap_or(0.0);
    if range > 0.0 {
        ctx.set_stroke_style_str(if is_valid {
            "rgba(0, 229, 255, 0.4)"
        } else {
            "rgba(239, 68, 68, 0.35)"
        });
        ctx.set_line_width(1.5);
        ctx.begin_path();
        let _ = ctx.arc(
            wx as f64,
            wy as f64,
            range as f64,
            0.0,
            std::f64::consts::PI * 2.0,
        );
        ctx.stroke();
    }
}

pub fn render_floating_texts_ctx(engine: &GameEngine, ctx: &CanvasRenderingContext2d) {
    ctx.set_font("bold 13px monospace");
    for ft in &engine.floating_texts {
        if !engine.camera.is_point_visible(ft.x, ft.y, 40.0) {
            continue;
        }
        if ft.color != "#ef4444" && !engine.fog.is_visible(ft.x, ft.y) {
            continue;
        }
        let (sx, sy) = engine.world_to_screen(ft.x, ft.y);
        let alpha = (ft.lifetime / ft.max_lifetime.max(0.01)).clamp(0.0, 1.0);
        ctx.save();
        ctx.set_global_alpha(alpha as f64);
        ctx.set_fill_style_str(&ft.color);
        let _ = ctx.fill_text(&ft.text, sx as f64 - 16.0, sy as f64);
        ctx.restore();
    }
}

pub fn render_floating_texts(engine: &GameEngine) {
    let ctx = match engine.ui_context.as_ref().or(engine.context.as_ref()) {
        Some(c) => c,
        None => return,
    };
    render_floating_texts_ctx(engine, ctx);
}

pub fn render_attack_move_cursor_ctx(engine: &GameEngine, ctx: &CanvasRenderingContext2d) {
    let mx = engine.mouse_screen_x as f64;
    let my = engine.mouse_screen_y as f64;

    ctx.set_stroke_style_str("#ef4444");
    ctx.set_line_width(2.0);
    ctx.begin_path();
    let _ = ctx.arc(mx, my, 14.0, 0.0, std::f64::consts::PI * 2.0);
    ctx.move_to(mx - 20.0, my);
    ctx.line_to(mx + 20.0, my);
    ctx.move_to(mx, my - 20.0);
    ctx.line_to(mx, my + 20.0);
    ctx.stroke();

    ctx.set_font("bold 11px monospace");
    ctx.set_fill_style_str("#ef4444");
    let _ = ctx.fill_text("ATTACK-MOVE", mx + 18.0, my + 4.0);
}

pub fn render_attack_move_cursor(engine: &GameEngine) {
    let ctx = match engine.ui_context.as_ref().or(engine.context.as_ref()) {
        Some(c) => c,
        None => return,
    };
    render_attack_move_cursor_ctx(engine, ctx);
}

pub fn render_particles(engine: &GameEngine) {
    let ctx = match engine.context.as_ref() {
        Some(c) => c,
        None => return,
    };
    for p in &engine.particles {
        if !engine.camera.is_point_visible(p.x, p.y, 20.0) {
            continue;
        }
        if !engine.fog.is_visible(p.x, p.y) {
            continue;
        }
        let alpha = (p.lifetime / p.max_lifetime).clamp(0.0, 1.0);
        let sz = (p.size * alpha).max(0.5) as f64;

        if let Some(ref cache) = engine.gpu_cache {
            use crate::components::ParticleColor;
            let p_canvas = match p.color {
                ParticleColor::Blue => &cache.particle_blue,
                ParticleColor::Cyan => &cache.particle_cyan,
                ParticleColor::Yellow => &cache.particle_yellow,
                ParticleColor::Orange => &cache.particle_orange,
                ParticleColor::Red => &cache.particle_red,
                ParticleColor::Purple => &cache.particle_purple,
                ParticleColor::Green => &cache.particle_green,
                ParticleColor::Slate => &cache.particle_slate,
                ParticleColor::White => &cache.particle_white,
            };
            let d = sz * 2.0;
            let _ = ctx.draw_image_with_html_canvas_element_and_dw_and_dh(
                p_canvas,
                (p.x as f64) - sz,
                (p.y as f64) - sz,
                d,
                d,
            );
            continue;
        }

        ctx.set_fill_style_str(p.color.to_hex());
        ctx.begin_path();
        let _ = ctx.arc(p.x as f64, p.y as f64, sz, 0.0, std::f64::consts::PI * 2.0);
        ctx.fill();
    }
}

pub fn render_shockwaves(engine: &GameEngine) {
    let ctx = match engine.context.as_ref() {
        Some(c) => c,
        None => return,
    };
    for sw in &engine.shockwaves {
        if !engine
            .camera
            .is_point_visible(sw.x, sw.y, sw.max_radius + 20.0)
        {
            continue;
        }
        if !engine.fog.is_visible(sw.x, sw.y) {
            continue;
        }
        let progress = (1.0 - sw.lifetime / sw.max_lifetime.max(0.01)).clamp(0.0, 1.0) as f64;
        let alpha = (1.0 - progress) * 0.85;
        let radius = (sw.max_radius as f64) * (0.2 + 0.8 * progress);

        ctx.save();
        ctx.set_global_alpha(alpha);
        ctx.set_stroke_style_str(sw.color.to_hex());
        ctx.set_line_width(3.0 * (1.0 - progress * 0.5));
        ctx.begin_path();
        let _ = ctx.arc(sw.x as f64, sw.y as f64, radius, 0.0, std::f64::consts::PI * 2.0);
        ctx.stroke();
        ctx.restore();
    }
}

pub fn render_tactical_overlays(engine: &GameEngine) {
    let ctx = match engine.context.as_ref() {
        Some(c) => c,
        None => return,
    };
    let alpha = engine.render_alpha;

    // 1. Đường điểm tập kết (Rally Point) cho công trình tạo lính đang chọn
    for b in &engine.buildings {
        if b.team != Team::Player || !b.building_type.is_unit_producer() {
            continue;
        }
        let is_selected = engine.selected_building_id == Some(b.id)
            || engine.selected_movable_building_ids.contains(&b.id);
        if !is_selected {
            continue;
        }
        let draw_bx = b.prev_x + (b.x - b.prev_x) * alpha;
        let draw_by = b.prev_y + (b.y - b.prev_y) * alpha;
        let rx = b.rally_x;
        let ry = b.rally_y;
        let dist_sq = (rx - draw_bx).powi(2) + (ry - draw_by).powi(2);
        if b.building_type == BuildingType::Warship && dist_sq <= 16.0 * 16.0 {
            continue;
        }
        let min_x = draw_bx.min(rx);
        let min_y = draw_by.min(ry);
        let seg_w = (draw_bx - rx).abs().max(1.0);
        let seg_h = (draw_by - ry).abs().max(1.0);
        if !engine.camera.is_rect_visible(min_x, min_y, seg_w, seg_h, 60.0) {
            continue;
        }

        let is_warship = b.building_type == BuildingType::Warship;
        let glow_color = if is_warship {
            "rgba(45, 212, 191, 0.28)"
        } else {
            "rgba(34, 197, 94, 0.28)"
        };
        let dash_color = if is_warship { "#2dd4bf" } else { "#22c55e" };

        ctx.save();
        ctx.set_stroke_style_str(glow_color);
        ctx.set_line_width(1.5);
        ctx.begin_path();
        ctx.move_to(draw_bx as f64, draw_by as f64);
        ctx.line_to(rx as f64, ry as f64);
        ctx.stroke();

        RALLY_DASH_ARRAY.with(|arr| {
            let _ = ctx.set_line_dash(arr);
        });
        ctx.set_line_dash_offset(-(engine.game_time * 48.0) as f64);
        ctx.set_stroke_style_str(dash_color);
        ctx.set_line_width(2.4);
        ctx.begin_path();
        ctx.move_to(draw_bx as f64, draw_by as f64);
        ctx.line_to(rx as f64, ry as f64);
        ctx.stroke();
        EMPTY_DASH_ARRAY.with(|arr| {
            let _ = ctx.set_line_dash(arr);
        });
        ctx.set_line_dash_offset(0.0);

        // Mốc Rally Beacon
        let pulse = 0.85 + 0.15 * ((engine.game_time * 5.0).sin() as f64);
        let ring_r = 12.0 + 2.5 * ((engine.game_time * 5.0).sin() as f64);
        ctx.set_global_alpha(0.85 * pulse);
        ctx.set_stroke_style_str(dash_color);
        ctx.set_line_width(1.6);
        ctx.begin_path();
        let _ = ctx.arc(rx as f64, ry as f64, ring_r, 0.0, std::f64::consts::PI * 2.0);
        ctx.stroke();

        ctx.set_global_alpha(0.95);
        let d_rad = 6.5;
        ctx.set_stroke_style_str("#bbf7d0");
        ctx.begin_path();
        ctx.move_to(rx as f64, ry as f64 - d_rad);
        ctx.line_to(rx as f64 + d_rad, ry as f64);
        ctx.line_to(rx as f64, ry as f64 + d_rad);
        ctx.line_to(rx as f64 - d_rad, ry as f64);
        ctx.close_path();
        ctx.stroke();

        ctx.set_stroke_style_str(dash_color);
        ctx.set_line_width(1.8);
        ctx.begin_path();
        ctx.move_to(rx as f64, ry as f64);
        ctx.line_to(rx as f64, ry as f64 - 18.0);
        ctx.stroke();
        ctx.set_fill_style_str(dash_color);
        ctx.fill_rect(rx as f64, ry as f64 - 18.0, 9.0, 5.5);
        ctx.restore();
    }

    // 2. Hiệu ứng phản hồi click chuột phải theo từng loại lệnh
    for ci in &engine.click_indicators {
        if !engine.camera.is_point_visible(ci.x, ci.y, 45.0) {
            continue;
        }
        let progress = (1.0 - ci.lifetime / ci.max_lifetime.max(0.01)).clamp(0.0, 1.0) as f64;
        let alpha_fade = (1.0 - progress).powf(0.75);
        let cx = ci.x as f64;
        let cy = ci.y as f64;

        ctx.save();
        ctx.set_global_alpha(alpha_fade);
        match ci.kind {
            ClickIndicatorKind::Move => {
                ctx.set_stroke_style_str("#00e5ff");
                ctx.set_line_width(2.0);
                let r = 24.0 * (1.0 - 0.65 * progress);
                ctx.begin_path();
                let _ = ctx.arc(cx, cy, r, 0.0, std::f64::consts::PI * 2.0);
                ctx.stroke();
                let arrow_d = 19.0 * (1.0 - 0.55 * progress);
                for i in 0..4 {
                    let a = std::f64::consts::FRAC_PI_4 + (i as f64) * std::f64::consts::FRAC_PI_2;
                    let tx = cx + a.cos() * (arrow_d - 5.0);
                    let ty = cy + a.sin() * (arrow_d - 5.0);
                    ctx.begin_path();
                    ctx.move_to(cx + (a - 0.25).cos() * arrow_d, cy + (a - 0.25).sin() * arrow_d);
                    ctx.line_to(tx, ty);
                    ctx.line_to(cx + (a + 0.25).cos() * arrow_d, cy + (a + 0.25).sin() * arrow_d);
                    ctx.stroke();
                }
            }
            ClickIndicatorKind::Attack => {
                ctx.set_stroke_style_str("#f43f5e");
                ctx.set_line_width(2.2);
                let outer_r = 25.0 * (1.0 - 0.58 * progress);
                let inner_r = 9.0 * (1.0 - 0.30 * progress);
                ctx.begin_path();
                let _ = ctx.arc(cx, cy, outer_r, 0.0, std::f64::consts::PI * 2.0);
                ctx.stroke();
                ctx.set_stroke_style_str("#fda4af");
                ctx.set_line_width(1.5);
                ctx.begin_path();
                let _ = ctx.arc(cx, cy, inner_r, 0.0, std::f64::consts::PI * 2.0);
                ctx.stroke();
                ctx.set_stroke_style_str("#f43f5e");
                ctx.set_line_width(2.2);
                let tick_out = 18.0 * (1.0 - 0.40 * progress);
                let tick_in = 6.0;
                for i in 0..4 {
                    let a = (i as f64) * std::f64::consts::FRAC_PI_2;
                    ctx.begin_path();
                    ctx.move_to(cx + a.cos() * tick_in, cy + a.sin() * tick_in);
                    ctx.line_to(cx + a.cos() * tick_out, cy + a.sin() * tick_out);
                    ctx.stroke();
                }
            }
            ClickIndicatorKind::Harvest => {
                let d_r = 22.0 * (1.0 - 0.45 * progress);
                let rot = progress * 1.1;
                ctx.set_stroke_style_str("#facc15");
                ctx.set_line_width(2.2);
                ctx.begin_path();
                for i in 0..4 {
                    let a = rot + (i as f64) * std::f64::consts::FRAC_PI_2;
                    let px = cx + a.cos() * d_r;
                    let py = cy + a.sin() * d_r;
                    if i == 0 {
                        ctx.move_to(px, py);
                    } else {
                        ctx.line_to(px, py);
                    }
                }
                ctx.close_path();
                ctx.stroke();
                ctx.set_stroke_style_str("#00e5ff");
                ctx.set_line_width(1.6);
                let exp_r = 6.0 + 15.0 * progress;
                ctx.begin_path();
                let _ = ctx.arc(cx, cy, exp_r, 0.0, std::f64::consts::PI * 2.0);
                ctx.stroke();
            }
            ClickIndicatorKind::Build => {
                let half = 20.0 * (1.0 - 0.50 * progress);
                let arm = 7.0;
                ctx.set_stroke_style_str("#f59e0b");
                ctx.set_line_width(2.2);
                for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    let x0 = cx + sx * half;
                    let y0 = cy + sy * half;
                    ctx.begin_path();
                    ctx.move_to(x0 - sx * arm, y0);
                    ctx.line_to(x0, y0);
                    ctx.line_to(x0, y0 - sy * arm);
                    ctx.stroke();
                }
                ctx.begin_path();
                ctx.move_to(cx - 6.0, cy);
                ctx.line_to(cx + 6.0, cy);
                ctx.move_to(cx, cy - 6.0);
                ctx.line_to(cx, cy + 6.0);
                ctx.stroke();
            }
            ClickIndicatorKind::Rally => {
                ctx.set_stroke_style_str("#22c55e");
                ctx.set_line_width(2.0);
                let exp_r = 8.0 + 20.0 * progress;
                ctx.begin_path();
                let _ = ctx.arc(cx, cy, exp_r, 0.0, std::f64::consts::PI * 2.0);
                ctx.stroke();
                let d_r = 15.0 * (1.0 - 0.45 * progress);
                ctx.begin_path();
                ctx.move_to(cx, cy - d_r);
                ctx.line_to(cx + d_r, cy);
                ctx.line_to(cx, cy + d_r);
                ctx.line_to(cx - d_r, cy);
                ctx.close_path();
                ctx.stroke();
            }
        }
        ctx.restore();
    }
}
