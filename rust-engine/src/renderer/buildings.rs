use super::get_team_color;
use crate::components::*;
use crate::renderer::gpu_cache::get_color_index;
use crate::GameEngine;
use web_sys::CanvasRenderingContext2d;

pub fn render_buildings(engine: &GameEngine) {
    let ctx = match engine.context.as_ref() {
        Some(c) => c,
        None => return,
    };

    let alpha = engine.render_alpha;
    for b in &engine.buildings {
        let draw_x = b.prev_x + (b.x - b.prev_x) * alpha;
        let draw_y = b.prev_y + (b.y - b.prev_y) * alpha;
        let bw = b.width;
        let bh = b.height;
        let bx_f32 = draw_x - bw * 0.5;
        let by_f32 = draw_y - bh * 0.5;
        if !engine.camera.is_rect_visible(bx_f32, by_f32, bw, bh, 50.0) {
            continue;
        }

        let is_visible =
            engine.are_allies(Team::Player, b.team) || engine.fog.is_visible(draw_x, draw_y);
        if !is_visible {
            continue;
        }

        let is_selected = engine.selected_building_id == Some(b.id)
            || engine.selected_movable_building_ids.contains(&b.id);
        let is_hit_flash = b.hit_flash_timer > 0.0;
        let color_idx = get_color_index(b.team, is_hit_flash);

        let bx = (draw_x - b.width * 0.5) as f64;
        let by = (draw_y - b.height * 0.5) as f64;
        let bw = b.width as f64;
        let bh = b.height as f64;

        // Vẽ từ GPU Texture Atlas
        let mut rendered_from_cache = false;
        if let Some(ref cache) = engine.gpu_cache {
            let bt_idx = b.building_type as usize;
            if bt_idx < cache.building_sprites.len()
                && color_idx < cache.building_sprites[bt_idx].len()
            {
                let sprite_canvas = &cache.building_sprites[bt_idx][color_idx];
                let should_flip = b.speed > 0.0 && !b.facing_right;
                if should_flip {
                    ctx.save();
                    let _ = ctx.translate(draw_x as f64, draw_y as f64);
                    let _ = ctx.scale(-1.0, 1.0);
                    let _ = ctx.draw_image_with_html_canvas_element(
                        sprite_canvas,
                        -(bw * 0.5 + 10.0),
                        -(bh * 0.5 + 10.0),
                    );
                    ctx.restore();
                } else {
                    let _ = ctx.draw_image_with_html_canvas_element(
                        sprite_canvas,
                        bx - 10.0,
                        by - 10.0,
                    );
                }

                // Vẽ nhãn tên công trình tách biệt (không bao giờ bị lật ngược chữ)
                if bt_idx < cache.building_label_sprites.len()
                    && color_idx < cache.building_label_sprites[bt_idx].len()
                {
                    let label_canvas = &cache.building_label_sprites[bt_idx][color_idx];
                    let lw = label_canvas.width() as f64;
                    let _ = ctx.draw_image_with_html_canvas_element(
                        label_canvas,
                        draw_x as f64 - lw * 0.5,
                        by + bh + 3.0,
                    );
                }
                rendered_from_cache = true;
            }
        }

        if !rendered_from_cache {
            let (base_neon, color_fill) = get_team_color(engine, b.team);
            let color_neon = if is_hit_flash { "#ffffff" } else { base_neon };

            // Khung nhà Blueprint
            ctx.set_fill_style_str(color_fill);
            ctx.fill_rect(bx, by, bw, bh);

            ctx.set_stroke_style_str(if is_selected {
                &engine.config.render.selection_color
            } else {
                color_neon
            });
            ctx.set_line_width(if is_selected { 2.5 } else { 1.5 });
            ctx.stroke_rect(bx, by, bw, bh);

            // Ký hiệu góc kỹ thuật
            draw_blueprint_brackets(ctx, bx, by, bw, bh, color_neon);

            // Đồ họa 2D Tĩnh Cho Công Trình (lật theo hướng đi với công trình di động)
            if b.speed > 0.0 && !b.facing_right {
                ctx.save();
                let _ = ctx.translate(draw_x as f64, draw_y as f64);
                let _ = ctx.scale(-1.0, 1.0);
                draw_building_graphic(ctx, b.building_type, 0.0, 0.0, bw, bh, color_neon);
                ctx.restore();
            } else {
                draw_building_graphic(
                    ctx,
                    b.building_type,
                    draw_x as f64,
                    draw_y as f64,
                    bw,
                    bh,
                    color_neon,
                );
            }

            // Tên công trình hiển thị bên dưới
            ctx.set_font("bold 10px monospace");
            ctx.set_text_align("center");
            ctx.set_fill_style_str(color_neon);
            let title = engine.config.get_building_short_name(b.building_type);
            let _ = ctx.fill_text(title, draw_x as f64, by + bh + 13.0);
            ctx.set_text_align("left");
        }

        // Các bộ phận chuyển động thời gian thực (Radar, Turbine, Tinh thể, Nòng pháo, Phản lực)
        let (base_neon, _) = get_team_color(engine, b.team);
        let dyn_color = if is_hit_flash { "#ffffff" } else { base_neon };
        draw_building_dynamic_parts(ctx, b, draw_x as f64, draw_y as f64, bw, bh, dyn_color, engine.game_time as f64);

        // Tia laser liên tục cho LaserArtillery (khớp chính xác đầu lăng kính hội tụ)
        if b.building_type == BuildingType::LaserArtillery {
            if let Some((tx, ty)) = b.last_attack_pos {
                let flip = if b.facing_right { 1.0 } else { -1.0 };
                let gx = draw_x as f64 + (bw * 0.45) * flip;
                let gy = draw_y as f64;
                let stacks = b.laser_stacks.min(25) as f64;
                let beam_w = 2.0 + stacks * 0.30;
                ctx.set_stroke_style_str("#06b6d4");
                ctx.set_line_width(beam_w + 2.0);
                ctx.begin_path();
                ctx.move_to(gx, gy);
                ctx.line_to(tx as f64, ty as f64);
                ctx.stroke();
                ctx.set_stroke_style_str("#ffffff");
                ctx.set_line_width(beam_w * 0.65);
                ctx.begin_path();
                ctx.move_to(gx, gy);
                ctx.line_to(tx as f64, ty as f64);
                ctx.stroke();
            }
        }

        // Viền chọn highlight nếu được chọn
        if is_selected {
            ctx.set_stroke_style_str(&engine.config.render.selection_color);
            ctx.set_line_width(2.5);
            ctx.stroke_rect(bx, by, bw, bh);

            // Hiển thị vòng tròn tầm bắn của công trình khi được chọn
            let b_cfg = engine.config.get_building(b.building_type);
            let range = b_cfg.map(|c| c.turret_range).unwrap_or(0.0);
            if range > 0.0 {
                ctx.set_stroke_style_str("rgba(0, 229, 255, 0.45)");
                ctx.set_line_width(1.5);
                ctx.begin_path();
                let _ = ctx.arc(
                    draw_x as f64,
                    draw_y as f64,
                    range as f64,
                    0.0,
                    std::f64::consts::PI * 2.0,
                );
                ctx.stroke();
            }
        }

        // Thanh tiến độ xây dựng hoặc Thanh máu + Khiên
        if b.build_progress < 1.0 {
            ctx.set_fill_style_str("#334155");
            ctx.fill_rect(bx, by - 12.0, bw, 6.0);
            let bar_color = if b.under_attack_timer > 0.0 {
                &engine.config.render.build_under_attack_color
            } else {
                &engine.config.render.build_progress_color
            };
            ctx.set_fill_style_str(bar_color);
            ctx.fill_rect(bx, by - 12.0, bw * (b.build_progress as f64), 6.0);
        } else {
            // Thanh máu HP bar
            let hp_pct = (b.hp / b.max_hp).clamp(0.0, 1.0) as f64;
            ctx.set_fill_style_str("#1e293b");
            ctx.fill_rect(bx, by - 10.0, bw, 5.0);
            let hp_color = if hp_pct > 0.4 {
                &engine.config.render.hp_high_color
            } else {
                &engine.config.render.hp_low_color
            };
            ctx.set_fill_style_str(hp_color);
            ctx.fill_rect(bx, by - 10.0, bw * hp_pct, 5.0);

            if b.max_shield > 0.0 && b.shield > 0.0 {
                let shield_pct = (b.shield / b.max_shield).clamp(0.0, 1.0) as f64;
                ctx.set_fill_style_str("#0369a1");
                ctx.fill_rect(bx, by - 15.0, bw, 3.5);
                ctx.set_fill_style_str("#38bdf8");
                ctx.fill_rect(bx, by - 15.0, bw * shield_pct, 3.5);
            }
        }

        // Vòng tròn điểm tập kết (Rally Point)
        if is_selected && b.team == Team::Player {
            ctx.set_stroke_style_str("#22c55e");
            ctx.set_line_width(1.0);
            ctx.begin_path();
            ctx.move_to(draw_x as f64, draw_y as f64);
            ctx.line_to(b.rally_x as f64, b.rally_y as f64);
            ctx.stroke();

            ctx.begin_path();
            let _ = ctx.arc(
                b.rally_x as f64,
                b.rally_y as f64,
                6.0,
                0.0,
                std::f64::consts::PI * 2.0,
            );
            ctx.stroke();
        }
    }
}

pub fn draw_blueprint_brackets(
    ctx: &CanvasRenderingContext2d,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    color: &str,
) {
    ctx.set_stroke_style_str(color);
    ctx.set_line_width(2.0);
    ctx.begin_path();
    let d = 8.0;
    ctx.move_to(x, y + d);
    ctx.line_to(x, y);
    ctx.line_to(x + d, y);
    ctx.move_to(x + w - d, y);
    ctx.line_to(x + w, y);
    ctx.line_to(x + w, y + d);
    ctx.move_to(x, y + h - d);
    ctx.line_to(x, y + h);
    ctx.line_to(x + d, y + h);
    ctx.move_to(x + w - d, y + h);
    ctx.line_to(x + w, y + h);
    ctx.line_to(x + w, y + h - d);
    ctx.stroke();
}

pub fn draw_radar_dish_graphic(
    ctx: &CanvasRenderingContext2d,
    cx: f64,
    cy: f64,
    r: f64,
    color: &str,
) {
    ctx.save();
    ctx.set_stroke_style_str(color);
    ctx.set_fill_style_str(color);
    ctx.set_line_width(1.6);

    // Chùm quét radar bán trong suốt hướng +X
    ctx.set_fill_style_str("rgba(56, 189, 248, 0.22)");
    ctx.begin_path();
    ctx.move_to(cx, cy);
    let _ = ctx.arc(cx, cy, r * 0.95, -0.35, 0.35);
    ctx.close_path();
    ctx.fill();

    // Thanh ăng-ten chính & 2 cánh thu sóng
    ctx.set_stroke_style_str("#ffffff");
    ctx.set_line_width(1.6);
    ctx.begin_path();
    ctx.move_to(cx - r * 0.45, cy);
    ctx.line_to(cx + r * 0.72, cy);
    ctx.stroke();

    ctx.set_stroke_style_str(color);
    ctx.set_line_width(1.8);
    ctx.begin_path();
    let _ = ctx.arc(cx + r * 0.22, cy, r * 0.48, -1.05, 1.05);
    ctx.stroke();

    // Điểm phát tín hiệu đầu radar
    ctx.set_fill_style_str("#ffffff");
    ctx.begin_path();
    let _ = ctx.arc(cx, cy, 2.6, 0.0, std::f64::consts::TAU);
    ctx.fill();
    ctx.restore();
}

pub fn draw_reactor_rotor_graphic(
    ctx: &CanvasRenderingContext2d,
    cx: f64,
    cy: f64,
    r: f64,
    color: &str,
) {
    ctx.save();
    // 3 cánh turbine cong năng lượng
    for i in 0..3 {
        let ang = (i as f64) * std::f64::consts::TAU / 3.0 - std::f64::consts::FRAC_PI_2;
        let tip_x = cx + ang.cos() * r;
        let tip_y = cy + ang.sin() * r;
        let ctrl_ang = ang + 0.42;
        let ctrl_x = cx + ctrl_ang.cos() * (r * 0.65);
        let ctrl_y = cy + ctrl_ang.sin() * (r * 0.65);

        ctx.set_stroke_style_str(color);
        ctx.set_line_width(2.4);
        ctx.begin_path();
        ctx.move_to(cx + ang.cos() * 4.0, cy + ang.sin() * 4.0);
        ctx.quadratic_curve_to(ctrl_x, ctrl_y, tip_x, tip_y);
        ctx.stroke();

        ctx.set_fill_style_str("#ffffff");
        ctx.begin_path();
        let _ = ctx.arc(tip_x, tip_y, 1.8, 0.0, std::f64::consts::TAU);
        ctx.fill();
    }

    // Lõi plasma trung tâm
    ctx.set_fill_style_str("rgba(56, 189, 248, 0.45)");
    ctx.begin_path();
    let _ = ctx.arc(cx, cy, 5.5, 0.0, std::f64::consts::TAU);
    ctx.fill();
    ctx.set_fill_style_str("#ffffff");
    ctx.begin_path();
    let _ = ctx.arc(cx, cy, 2.8, 0.0, std::f64::consts::TAU);
    ctx.fill();
    ctx.restore();
}

pub fn draw_converter_crystal_graphic(
    ctx: &CanvasRenderingContext2d,
    cx: f64,
    cy: f64,
    r: f64,
    color: &str,
) {
    ctx.save();
    let dw = r * 0.72;
    let dh = r * 0.92;

    // Thân tinh thể kim cương đa mặt
    ctx.set_fill_style_str("rgba(250, 204, 21, 0.25)");
    ctx.set_stroke_style_str(color);
    ctx.set_line_width(1.8);
    ctx.begin_path();
    ctx.move_to(cx, cy - dh);
    ctx.line_to(cx + dw, cy);
    ctx.line_to(cx, cy + dh);
    ctx.line_to(cx - dw, cy);
    ctx.close_path();
    ctx.fill();
    ctx.stroke();

    // Các cạnh cắt vát bên trong
    ctx.set_stroke_style_str("#fef08a");
    ctx.set_line_width(1.1);
    ctx.begin_path();
    ctx.move_to(cx, cy - dh);
    ctx.line_to(cx, cy + dh);
    ctx.move_to(cx - dw, cy);
    ctx.line_to(cx + dw, cy);
    ctx.stroke();

    ctx.set_fill_style_str("#ffffff");
    ctx.begin_path();
    let _ = ctx.arc(cx, cy, 2.8, 0.0, std::f64::consts::TAU);
    ctx.fill();
    ctx.restore();
}

pub fn draw_turret_gun_graphic(
    ctx: &CanvasRenderingContext2d,
    cx: f64,
    cy: f64,
    r: f64,
    color: &str,
) {
    ctx.save();
    // 2 nòng pháo hướng sang phải (+X = 0 rad) để xoay khớp atan2
    let barrel_len = r * 1.35;
    let barrel_w = 3.0;

    ctx.set_fill_style_str("#334155");
    ctx.set_stroke_style_str(color);
    ctx.set_line_width(1.2);
    ctx.fill_rect(cx + 2.0, cy - 4.8, barrel_len, barrel_w);
    ctx.stroke_rect(cx + 2.0, cy - 4.8, barrel_len, barrel_w);
    ctx.fill_rect(cx + 2.0, cy + 1.8, barrel_len, barrel_w);
    ctx.stroke_rect(cx + 2.0, cy + 1.8, barrel_len, barrel_w);

    // Loa hãm nòng sáng đầu súng
    ctx.set_fill_style_str("#ffffff");
    ctx.fill_rect(cx + barrel_len + 1.0, cy - 5.2, 2.5, 3.8);
    ctx.fill_rect(cx + barrel_len + 1.0, cy + 1.4, 2.5, 3.8);

    // Ụ pháo trung tâm bọc giáp vát cạnh
    ctx.set_fill_style_str("#0f172a");
    ctx.set_stroke_style_str(color);
    ctx.set_line_width(1.8);
    ctx.begin_path();
    let cr = r * 0.56;
    ctx.move_to(cx + cr, cy - cr * 0.5);
    ctx.line_to(cx + cr, cy + cr * 0.5);
    ctx.line_to(cx - cr * 0.6, cy + cr * 0.85);
    ctx.line_to(cx - cr * 1.0, cy);
    ctx.line_to(cx - cr * 0.6, cy - cr * 0.85);
    ctx.close_path();
    ctx.fill();
    ctx.stroke();

    // Vạch tụ năng lượng trên nóc ụ pháo
    ctx.set_stroke_style_str("#38bdf8");
    ctx.set_line_width(1.6);
    ctx.begin_path();
    ctx.move_to(cx - cr * 0.4, cy);
    ctx.line_to(cx + cr * 0.5, cy);
    ctx.stroke();
    ctx.restore();
}

pub fn draw_building_dynamic_parts(
    ctx: &CanvasRenderingContext2d,
    b: &Building,
    cx: f64,
    cy: f64,
    bw: f64,
    bh: f64,
    color: &str,
    game_time: f64,
) {
    if b.build_progress < 1.0 {
        // Khi đang xây dựng, vẽ khung lưới thi công nhấp nháy nhẹ
        let pulse = 0.45 + 0.35 * (game_time * 6.0).sin();
        ctx.save();
        ctx.set_global_alpha(pulse);
        ctx.set_stroke_style_str("#fbbf24");
        ctx.set_line_width(1.2);
        let h_prog = bh * (b.build_progress as f64);
        ctx.begin_path();
        ctx.move_to(cx - bw * 0.5, cy + bh * 0.5 - h_prog);
        ctx.line_to(cx + bw * 0.5, cy + bh * 0.5 - h_prog);
        ctx.stroke();
        ctx.restore();
        return;
    }

    match b.building_type {
        BuildingType::CommandCenter => {
            let r = (bw.min(bh) * 0.36 * 0.46).max(9.0);
            ctx.save();
            let _ = ctx.translate(cx, cy);
            let _ = ctx.rotate(game_time * 1.4);
            draw_radar_dish_graphic(ctx, 0.0, 0.0, r, color);
            ctx.restore();
        }
        BuildingType::PowerReactor => {
            let r = (bw.min(bh) * 0.36 * 0.72).max(11.0);
            ctx.save();
            let _ = ctx.translate(cx, cy);
            let _ = ctx.rotate(game_time * 2.6);
            draw_reactor_rotor_graphic(ctx, 0.0, 0.0, r, color);
            ctx.restore();
        }
        BuildingType::EnergyConverter => {
            let r = (bw.min(bh) * 0.38 * 0.62).max(10.0);
            ctx.save();
            let _ = ctx.translate(cx, cy);
            let _ = ctx.rotate(game_time * 1.2);
            draw_converter_crystal_graphic(ctx, 0.0, 0.0, r, color);
            ctx.restore();
        }
        BuildingType::TurretTower => {
            let r = (bw.min(bh) * 0.36).max(12.0);
            let aim_angle = if let Some((tx, ty)) = b.last_attack_pos {
                ((ty as f64) - cy).atan2((tx as f64) - cx)
            } else {
                (game_time * 0.75).sin() * 0.65 - std::f64::consts::FRAC_PI_2
            };
            ctx.save();
            let _ = ctx.translate(cx, cy);
            let _ = ctx.rotate(aim_angle);
            draw_turret_gun_graphic(ctx, 0.0, 0.0, r, color);
            ctx.restore();
        }
        BuildingType::Warship => {
            // Luồng lửa phản lực đôi phía đuôi tàu
            let flip = if b.facing_right { 1.0 } else { -1.0 };
            let flicker = 0.75 + 0.25 * (game_time * 28.0).sin().abs();
            let tail_x = cx - bw * 0.43 * flip;
            for side in [-1.0_f64, 1.0_f64] {
                let ny = cy + side * bh * 0.14;
                let flame_len = (10.0 + 7.0 * flicker) * flip;
                ctx.set_fill_style_str("rgba(56, 189, 248, 0.65)");
                ctx.begin_path();
                ctx.move_to(tail_x, ny - 3.5);
                ctx.line_to(tail_x - flame_len, ny);
                ctx.line_to(tail_x, ny + 3.5);
                ctx.close_path();
                ctx.fill();

                ctx.set_fill_style_str("#ffffff");
                ctx.begin_path();
                ctx.move_to(tail_x, ny - 1.5);
                ctx.line_to(tail_x - flame_len * 0.55, ny);
                ctx.line_to(tail_x, ny + 1.5);
                ctx.close_path();
                ctx.fill();
            }
        }
        BuildingType::LaserArtillery => {
            // Hào quang hội tụ lăng kính đầu nòng tỷ lệ theo laser_stacks
            let flip = if b.facing_right { 1.0 } else { -1.0 };
            let tip_x = cx + bw * 0.45 * flip;
            let pulse = 0.7 + 0.3 * (game_time * 9.0).sin();
            let glow_r = (3.5 + (b.laser_stacks.min(20) as f64) * 0.25) * pulse;
            ctx.set_fill_style_str("rgba(6, 182, 212, 0.55)");
            ctx.begin_path();
            let _ = ctx.arc(tip_x, cy, glow_r + 2.5, 0.0, std::f64::consts::TAU);
            ctx.fill();
            ctx.set_fill_style_str("#ffffff");
            ctx.begin_path();
            let _ = ctx.arc(tip_x, cy, glow_r * 0.55, 0.0, std::f64::consts::TAU);
            ctx.fill();
        }
        _ => {}
    }
}

pub fn draw_building_graphic(
    ctx: &CanvasRenderingContext2d,
    b_type: BuildingType,
    cx: f64,
    cy: f64,
    bw: f64,
    bh: f64,
    color: &str,
) {
    ctx.save();
    ctx.set_stroke_style_str(color);
    ctx.set_fill_style_str(color);
    ctx.set_line_width(1.8);

    match b_type {
        BuildingType::CommandCenter => {
            // 1. HQ CommandCenter: Pháo đài bát giác đa tầng + 4 ụ neo góc + lưới mạch lõi
            let r_outer = (bw.min(bh) * 0.37).max(20.0);
            let r_mid = r_outer * 0.74;
            let r_inner = r_outer * 0.44;

            // Vỏ giáp bát giác ngoài với nền tối công nghệ
            ctx.set_fill_style_str("rgba(15, 23, 42, 0.65)");
            ctx.begin_path();
            for i in 0..8 {
                let ang = (i as f64) * std::f64::consts::PI / 4.0 + std::f64::consts::FRAC_PI_8;
                let px = cx + ang.cos() * r_outer;
                let py = cy + ang.sin() * r_outer;
                if i == 0 {
                    ctx.move_to(px, py);
                } else {
                    ctx.line_to(px, py);
                }
            }
            ctx.close_path();
            ctx.fill();
            ctx.stroke();

            // Lớp giáp phụ lục giác bên trong
            ctx.set_line_width(1.2);
            ctx.begin_path();
            for i in 0..8 {
                let ang = (i as f64) * std::f64::consts::PI / 4.0 + std::f64::consts::FRAC_PI_8;
                let px = cx + ang.cos() * r_mid;
                let py = cy + ang.sin() * r_mid;
                if i == 0 {
                    ctx.move_to(px, py);
                } else {
                    ctx.line_to(px, py);
                }
            }
            ctx.close_path();
            ctx.stroke();

            // 4 ụ neo gia cố góc chéo 45 độ
            for i in 0..4 {
                let ang = (i as f64) * std::f64::consts::FRAC_PI_2 + std::f64::consts::FRAC_PI_4;
                let px = cx + ang.cos() * (r_outer + 3.0);
                let py = cy + ang.sin() * (r_outer + 3.0);
                ctx.set_fill_style_str("#0f172a");
                ctx.fill_rect(px - 3.5, py - 3.5, 7.0, 7.0);
                ctx.stroke_rect(px - 3.5, py - 3.5, 7.0, 7.0);
            }

            // 4 đường truyền năng lượng chính vào lõi trung tâm
            ctx.set_line_width(1.6);
            ctx.begin_path();
            ctx.move_to(cx - r_outer - 4.0, cy);
            ctx.line_to(cx - r_inner, cy);
            ctx.move_to(cx + r_inner, cy);
            ctx.line_to(cx + r_outer + 4.0, cy);
            ctx.move_to(cx, cy - r_outer - 4.0);
            ctx.line_to(cx, cy - r_inner);
            ctx.move_to(cx, cy + r_inner);
            ctx.line_to(cx, cy + r_outer + 4.0);
            ctx.stroke();

            // Bệ đỡ radar lõi trung tâm
            ctx.set_fill_style_str("rgba(15, 23, 42, 0.85)");
            ctx.begin_path();
            let _ = ctx.arc(cx, cy, r_inner, 0.0, std::f64::consts::TAU);
            ctx.fill();
            ctx.stroke();
        }
        BuildingType::SupplyDepot => {
            // 2. Supply Depot: 4 khoang container công nghiệp vát góc + bus nối trung tâm + đèn trạng thái
            let box_size = (bw.min(bh) * 0.30).max(12.0);
            let gap = 4.0;
            let offsets = [
                (-box_size - gap * 0.5, -box_size - gap * 0.5),
                (gap * 0.5, -box_size - gap * 0.5),
                (-box_size - gap * 0.5, gap * 0.5),
                (gap * 0.5, gap * 0.5),
            ];

            // Trục kết nối trung tâm chữ thập
            ctx.set_line_width(2.0);
            ctx.begin_path();
            ctx.move_to(cx - box_size, cy);
            ctx.line_to(cx + box_size, cy);
            ctx.move_to(cx, cy - box_size);
            ctx.line_to(cx, cy + box_size);
            ctx.stroke();

            for (ox, oy) in offsets {
                let rx = cx + ox;
                let ry = cy + oy;
                ctx.set_fill_style_str("rgba(15, 23, 42, 0.72)");
                ctx.fill_rect(rx, ry, box_size, box_size);
                ctx.set_line_width(1.6);
                ctx.stroke_rect(rx, ry, box_size, box_size);

                // Thanh giằng chéo & viền trong
                ctx.set_line_width(1.0);
                ctx.stroke_rect(rx + 2.5, ry + 2.5, box_size - 5.0, box_size - 5.0);
                ctx.begin_path();
                ctx.move_to(rx + 2.5, ry + 2.5);
                ctx.line_to(rx + box_size - 2.5, ry + box_size - 2.5);
                ctx.move_to(rx + box_size - 2.5, ry + 2.5);
                ctx.line_to(rx + 2.5, ry + box_size - 2.5);
                ctx.stroke();

                // Đèn LED trạng thái vàng/cyan nhỏ ở góc
                ctx.set_fill_style_str("#38bdf8");
                ctx.fill_rect(rx + box_size - 4.0, ry + 1.5, 2.5, 2.5);
            }

            // Nút phân phối năng lượng trung tâm
            ctx.set_fill_style_str("#0f172a");
            ctx.fill_rect(cx - 4.0, cy - 4.0, 8.0, 8.0);
            ctx.set_line_width(1.4);
            ctx.stroke_rect(cx - 4.0, cy - 4.0, 8.0, 8.0);
        }
        BuildingType::PowerReactor => {
            // 3. Power Reactor: Khung lục giác + 6 lá tản nhiệt hướng tâm + buồng phản ứng kép
            let r = (bw.min(bh) * 0.36).max(16.0);

            // 6 lá tản nhiệt tỏa ra từ vành ngoài
            ctx.set_line_width(2.0);
            for i in 0..6 {
                let ang = (i as f64) * std::f64::consts::TAU / 6.0;
                ctx.begin_path();
                ctx.move_to(cx + ang.cos() * (r * 0.78), cy + ang.sin() * (r * 0.78));
                ctx.line_to(cx + ang.cos() * (r + 4.5), cy + ang.sin() * (r + 4.5));
                ctx.stroke();
            }

            // Vỏ lục giác ngoài
            ctx.set_fill_style_str("rgba(15, 23, 42, 0.7)");
            ctx.set_line_width(1.6);
            ctx.begin_path();
            for i in 0..6 {
                let ang = (i as f64) * std::f64::consts::TAU / 6.0 + std::f64::consts::FRAC_PI_6;
                let px = cx + ang.cos() * r;
                let py = cy + ang.sin() * r;
                if i == 0 {
                    ctx.move_to(px, py);
                } else {
                    ctx.line_to(px, py);
                }
            }
            ctx.close_path();
            ctx.fill();
            ctx.stroke();

            // Buồng phản ứng tròn bên trong (phần rotor xoay vẽ động)
            ctx.set_line_width(1.4);
            ctx.begin_path();
            let _ = ctx.arc(cx, cy, r * 0.76, 0.0, std::f64::consts::TAU);
            ctx.stroke();
        }
        BuildingType::Barracks => {
            // 4. Barracks: Pháo đài huấn luyện đa tầng - Mái vòm bọc thép + 2 tháp canh + cửa xuất quân + huy hiệu
            let hw = bw * 0.38;
            let hh = bh * 0.36;

            // Thân trại chính
            ctx.set_fill_style_str("rgba(15, 23, 42, 0.7)");
            ctx.begin_path();
            ctx.move_to(cx - hw, cy + hh);
            ctx.line_to(cx - hw, cy - hh * 0.28);
            ctx.line_to(cx - hw * 0.45, cy - hh);
            ctx.line_to(cx + hw * 0.45, cy - hh);
            ctx.line_to(cx + hw, cy - hh * 0.28);
            ctx.line_to(cx + hw, cy + hh);
            ctx.close_path();
            ctx.fill();
            ctx.stroke();

            // 2 trụ tháp canh bên hông
            ctx.set_fill_style_str("#0f172a");
            ctx.fill_rect(cx - hw - 3.0, cy - hh * 0.45, 7.0, hh * 1.25);
            ctx.stroke_rect(cx - hw - 3.0, cy - hh * 0.45, 7.0, hh * 1.25);
            ctx.fill_rect(cx + hw - 4.0, cy - hh * 0.45, 7.0, hh * 1.25);
            ctx.stroke_rect(cx + hw - 4.0, cy - hh * 0.45, 7.0, hh * 1.25);

            // Cửa khoang xuất quân ở đáy
            ctx.set_fill_style_str("rgba(56, 189, 248, 0.18)");
            ctx.fill_rect(cx - hw * 0.42, cy + hh * 0.35, hw * 0.84, hh * 0.65);
            ctx.stroke_rect(cx - hw * 0.42, cy + hh * 0.35, hw * 0.84, hh * 0.65);

            // Huy hiệu khiên & hai thanh kiếm chéo trung tâm
            ctx.set_stroke_style_str("#ffffff");
            ctx.set_line_width(1.6);
            let sw_len = 9.0;
            ctx.begin_path();
            ctx.move_to(cx - sw_len, cy - sw_len * 0.75 - 3.0);
            ctx.line_to(cx + sw_len, cy + sw_len * 0.55 - 3.0);
            ctx.move_to(cx + sw_len, cy - sw_len * 0.75 - 3.0);
            ctx.line_to(cx - sw_len, cy + sw_len * 0.55 - 3.0);
            ctx.stroke();

            // Đèn báo cửa trại
            ctx.set_fill_style_str("#38bdf8");
            ctx.fill_rect(cx - hw - 1.5, cy - hh * 0.45 - 2.0, 4.0, 2.5);
            ctx.fill_rect(cx + hw - 2.5, cy - hh * 0.45 - 2.0, 4.0, 2.5);
        }
        BuildingType::TurretTower => {
            // 5. TurretTower: Bệ bát giác bọc giáp dày + 4 chân neo chéo + ray xoay (nòng pháo vẽ động)
            let r = (bw.min(bh) * 0.36).max(12.0);

            // 4 chân chống giật 45 độ
            ctx.set_line_width(2.4);
            for i in 0..4 {
                let ang = (i as f64) * std::f64::consts::FRAC_PI_2 + std::f64::consts::FRAC_PI_4;
                ctx.begin_path();
                ctx.move_to(cx + ang.cos() * (r * 0.65), cy + ang.sin() * (r * 0.65));
                ctx.line_to(cx + ang.cos() * (r + 4.5), cy + ang.sin() * (r + 4.5));
                ctx.stroke();
            }

            // Đế bát giác ngoài
            ctx.set_fill_style_str("rgba(15, 23, 42, 0.75)");
            ctx.set_line_width(1.6);
            ctx.begin_path();
            for i in 0..8 {
                let ang = (i as f64) * std::f64::consts::PI / 4.0 + std::f64::consts::FRAC_PI_8;
                let px = cx + ang.cos() * r;
                let py = cy + ang.sin() * r;
                if i == 0 {
                    ctx.move_to(px, py);
                } else {
                    ctx.line_to(px, py);
                }
            }
            ctx.close_path();
            ctx.fill();
            ctx.stroke();

            // Vòng ray xoay bên trong
            ctx.set_line_width(1.1);
            ctx.begin_path();
            let _ = ctx.arc(cx, cy, r * 0.68, 0.0, std::f64::consts::TAU);
            ctx.stroke();
        }
        BuildingType::EnergyConverter => {
            // 6. EnergyConverter: Khung bát giác + 4 trụ tụ điện 4 hướng + vòng hội tụ (tinh thể xoay vẽ động)
            let r = (bw.min(bh) * 0.38).max(16.0);

            ctx.set_fill_style_str("rgba(15, 23, 42, 0.7)");
            ctx.begin_path();
            for i in 0..8 {
                let ang = (i as f64) * std::f64::consts::PI / 4.0 + std::f64::consts::FRAC_PI_8;
                let px = cx + ang.cos() * r;
                let py = cy + ang.sin() * r;
                if i == 0 {
                    ctx.move_to(px, py);
                } else {
                    ctx.line_to(px, py);
                }
            }
            ctx.close_path();
            ctx.fill();
            ctx.stroke();

            // 4 cuộn thu phát năng lượng hướng tâm
            ctx.set_stroke_style_str("#facc15");
            ctx.set_line_width(1.8);
            for i in 0..4 {
                let ang = (i as f64) * std::f64::consts::FRAC_PI_2;
                ctx.begin_path();
                ctx.move_to(cx + ang.cos() * (r + 3.0), cy + ang.sin() * (r + 3.0));
                ctx.line_to(cx + ang.cos() * (r * 0.64), cy + ang.sin() * (r * 0.64));
                ctx.stroke();
            }

            ctx.set_stroke_style_str(color);
            ctx.set_line_width(1.3);
            ctx.begin_path();
            let _ = ctx.arc(cx, cy, r * 0.66, 0.0, std::f64::consts::TAU);
            ctx.stroke();
        }
        BuildingType::Warship => {
            // 7. Warship (Mở rộng Khoa Học): Tuần dương hạm không gian đa tầng giáp, cánh kép, buồng lái neon & 2 bệ phóng tên lửa
            let hw = bw * 0.45;
            let hh = bh * 0.38;

            // Cánh phụ phía sau
            ctx.set_fill_style_str("rgba(15, 23, 42, 0.78)");
            ctx.set_line_width(1.6);
            ctx.begin_path();
            ctx.move_to(cx - hw * 0.15, cy - hh * 0.5);
            ctx.line_to(cx - hw * 0.72, cy - hh * 1.05);
            ctx.line_to(cx - hw * 0.92, cy - hh * 0.85);
            ctx.line_to(cx - hw * 0.75, cy);
            ctx.line_to(cx - hw * 0.92, cy + hh * 0.85);
            ctx.line_to(cx - hw * 0.72, cy + hh * 1.05);
            ctx.line_to(cx - hw * 0.15, cy + hh * 0.5);
            ctx.close_path();
            ctx.fill();
            ctx.stroke();

            // Thân chính khí động học mũi nhọn
            ctx.set_fill_style_str("rgba(15, 23, 42, 0.9)");
            ctx.set_line_width(2.0);
            ctx.begin_path();
            ctx.move_to(cx + hw, cy);
            ctx.line_to(cx + hw * 0.38, cy - hh * 0.58);
            ctx.line_to(cx - hw * 0.45, cy - hh * 0.78);
            ctx.line_to(cx - hw * 0.88, cy - hh * 0.42);
            ctx.line_to(cx - hw * 0.96, cy);
            ctx.line_to(cx - hw * 0.88, cy + hh * 0.42);
            ctx.line_to(cx - hw * 0.45, cy + hh * 0.78);
            ctx.line_to(cx + hw * 0.38, cy + hh * 0.58);
            ctx.close_path();
            ctx.fill();
            ctx.stroke();

            // Đường gân giáp sống tàu & mũi tăng cường
            ctx.set_line_width(1.2);
            ctx.begin_path();
            ctx.move_to(cx + hw * 0.92, cy);
            ctx.line_to(cx - hw * 0.78, cy);
            ctx.move_to(cx + hw * 0.35, cy - hh * 0.45);
            ctx.line_to(cx - hw * 0.42, cy - hh * 0.45);
            ctx.move_to(cx + hw * 0.35, cy + hh * 0.45);
            ctx.line_to(cx - hw * 0.42, cy + hh * 0.45);
            ctx.stroke();

            // Buồng lái kính phát sáng (Canopy)
            ctx.set_fill_style_str("rgba(56, 189, 248, 0.35)");
            ctx.set_stroke_style_str("#38bdf8");
            ctx.begin_path();
            ctx.move_to(cx + hw * 0.58, cy);
            ctx.line_to(cx + hw * 0.22, cy - hh * 0.22);
            ctx.line_to(cx + hw * 0.08, cy);
            ctx.line_to(cx + hw * 0.22, cy + hh * 0.22);
            ctx.close_path();
            ctx.fill();
            ctx.stroke();

            // Lò phản ứng trung tâm thân tàu
            ctx.set_stroke_style_str(color);
            ctx.begin_path();
            let _ = ctx.arc(cx - hw * 0.16, cy, hh * 0.28, 0.0, std::f64::consts::TAU);
            ctx.stroke();
            ctx.set_fill_style_str("#ffffff");
            ctx.begin_path();
            let _ = ctx.arc(cx - hw * 0.16, cy, 3.0, 0.0, std::f64::consts::TAU);
            ctx.fill();

            // 2 bệ phóng tên lửa đa nòng hai bên cánh
            for side in [-1.0_f64, 1.0_f64] {
                let pod_y = cy + side * hh * 0.68 - 4.0;
                ctx.set_fill_style_str("#431407");
                ctx.fill_rect(cx - hw * 0.48, pod_y, 18.0, 8.0);
                ctx.set_stroke_style_str("#f97316");
                ctx.set_line_width(1.5);
                ctx.stroke_rect(cx - hw * 0.48, pod_y, 18.0, 8.0);
                // Đầu đạn đỏ trong khoang phóng
                ctx.set_fill_style_str("#ef4444");
                ctx.fill_rect(cx - hw * 0.48 + 13.0, pod_y + 1.5, 3.5, 2.0);
                ctx.fill_rect(cx - hw * 0.48 + 13.0, pod_y + 4.5, 3.5, 2.0);
            }

            // 2 hốc động cơ phản lực đuôi
            ctx.set_fill_style_str("#334155");
            ctx.fill_rect(cx - hw * 0.96, cy - hh * 0.42 - 3.5, 6.0, 7.0);
            ctx.fill_rect(cx - hw * 0.96, cy + hh * 0.42 - 3.5, 6.0, 7.0);
        }
        BuildingType::LaserArtillery => {
            // 8. LaserArtillery (Mở rộng Khoa Học): Xe pháo lăng kính hạng nặng, bánh xích mắt xích & ray hội tụ kép
            let hw = bw * 0.40;
            let hh = bh * 0.35;

            // Hai dải bánh xích có rãnh mắt xích
            for side_y in [cy - hh, cy + hh - 7.5] {
                ctx.set_fill_style_str("#1e293b");
                ctx.fill_rect(cx - hw, side_y, hw * 2.0, 7.5);
                ctx.set_stroke_style_str(color);
                ctx.set_line_width(1.4);
                ctx.stroke_rect(cx - hw, side_y, hw * 2.0, 7.5);
                // Mắt xích
                ctx.set_line_width(1.0);
                let cleats = 6;
                for i in 1..cleats {
                    let tx = cx - hw + (hw * 2.0) * (i as f64) / (cleats as f64);
                    ctx.begin_path();
                    ctx.move_to(tx, side_y);
                    ctx.line_to(tx, side_y + 7.5);
                    ctx.stroke();
                }
            }

            // Khung gầm bọc giáp vát mũi phía trước
            ctx.set_fill_style_str("rgba(15, 23, 42, 0.88)");
            ctx.set_stroke_style_str(color);
            ctx.set_line_width(1.8);
            ctx.begin_path();
            ctx.move_to(cx + hw * 0.88, cy - hh * 0.55);
            ctx.line_to(cx + hw * 1.02, cy);
            ctx.line_to(cx + hw * 0.88, cy + hh * 0.55);
            ctx.line_to(cx - hw * 0.88, cy + hh * 0.62);
            ctx.line_to(cx - hw * 0.98, cy);
            ctx.line_to(cx - hw * 0.88, cy - hh * 0.62);
            ctx.close_path();
            ctx.fill();
            ctx.stroke();

            // Khối tụ điện phía đuôi xe
            ctx.set_fill_style_str("#082f49");
            ctx.fill_rect(cx - hw * 0.78, cy - hh * 0.44, 10.0, hh * 0.88);
            ctx.set_stroke_style_str("#38bdf8");
            ctx.stroke_rect(cx - hw * 0.78, cy - hh * 0.44, 10.0, hh * 0.88);

            // Tháp pháo bát giác giữa
            ctx.set_fill_style_str("#0f172a");
            ctx.set_stroke_style_str(color);
            ctx.begin_path();
            let tr = hh * 0.56;
            for i in 0..8 {
                let ang = (i as f64) * std::f64::consts::PI / 4.0 + std::f64::consts::FRAC_PI_8;
                let px = cx - 4.0 + ang.cos() * tr;
                let py = cy + ang.sin() * tr;
                if i == 0 {
                    ctx.move_to(px, py);
                } else {
                    ctx.line_to(px, py);
                }
            }
            ctx.close_path();
            ctx.fill();
            ctx.stroke();

            // Ray nòng pháo lăng kính kép vươn đến đúng đầu nòng bw * 0.45
            let muzzle_x = cx + bw * 0.45;
            ctx.set_stroke_style_str("#38bdf8");
            ctx.set_line_width(1.6);
            ctx.begin_path();
            ctx.move_to(cx - 1.0, cy - 3.2);
            ctx.line_to(muzzle_x - 3.0, cy - 2.0);
            ctx.move_to(cx - 1.0, cy + 3.2);
            ctx.line_to(muzzle_x - 3.0, cy + 2.0);
            ctx.stroke();

            // Lõi tia năng lượng giữa 2 thanh ray
            ctx.set_stroke_style_str("#e0f2fe");
            ctx.set_line_width(1.8);
            ctx.begin_path();
            ctx.move_to(cx, cy);
            ctx.line_to(muzzle_x, cy);
            ctx.stroke();

            // 3 vòng cảm ứng dọc nòng pháo
            ctx.set_stroke_style_str("#06b6d4");
            ctx.set_line_width(1.5);
            for i in 1..4 {
                let rx = cx + 4.0 + (i as f64) * ((muzzle_x - cx - 8.0) / 4.0);
                ctx.begin_path();
                ctx.move_to(rx, cy - 4.5);
                ctx.line_to(rx, cy + 4.5);
                ctx.stroke();
            }

            // Đầu lăng kính kim cương hội tụ tại muzzle_x
            ctx.set_fill_style_str("#ffffff");
            ctx.set_stroke_style_str("#06b6d4");
            ctx.begin_path();
            ctx.move_to(muzzle_x + 3.5, cy);
            ctx.line_to(muzzle_x - 1.0, cy - 3.5);
            ctx.line_to(muzzle_x - 4.0, cy);
            ctx.line_to(muzzle_x - 1.0, cy + 3.5);
            ctx.close_path();
            ctx.fill();
            ctx.stroke();
        }
    }

    ctx.restore();
}

#[derive(Clone, Copy)]
struct AngleInterval {
    start: f32,
    end: f32,
}

fn subtract_angle_interval(
    arcs: &mut [AngleInterval; 64],
    arc_count: &mut usize,
    cut_start: f32,
    cut_end: f32,
) {
    if cut_end <= cut_start {
        return;
    }
    let mut i = 0;
    while i < *arc_count {
        let a = arcs[i];
        if cut_end <= a.start || cut_start >= a.end {
            i += 1;
            continue;
        }
        if cut_start <= a.start && cut_end >= a.end {
            arcs.copy_within(i + 1..*arc_count, i);
            *arc_count -= 1;
            continue;
        }
        if cut_start > a.start && cut_end < a.end {
            arcs[i].end = cut_start;
            if *arc_count < arcs.len() {
                arcs.copy_within(i + 1..*arc_count, i + 2);
                arcs[i + 1] = AngleInterval {
                    start: cut_end,
                    end: a.end,
                };
                *arc_count += 1;
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }
        if cut_start <= a.start {
            arcs[i].start = cut_end;
        } else {
            arcs[i].end = cut_start;
        }
        i += 1;
    }
}

/// Duyệt qua các đoạn thẳng tạo thành đường biên lãnh thổ hợp nhất của các công trình đã xây xong.
/// Sử dụng phép trừ cung theo giao điểm hình tròn chính xác để các đường biên nối khít liền mạch, không bị đứt nét.
pub fn for_each_territory_perimeter_segment(
    engine: &GameEngine,
    mut emit: impl FnMut(usize, [f32; 2], [f32; 2]),
) {
    const TAU: f32 = std::f32::consts::TAU;

    let len = engine.buildings.len();
    for b_idx in 0..len {
        let b = &engine.buildings[b_idx];
        if b.hp <= 0.0 || b.build_progress < 1.0 {
            continue;
        }
        let r = engine.config.get_building_territory_radius(b.building_type);
        if r <= 0.0 {
            continue;
        }

        let is_ally = engine.are_allies(Team::Player, b.team);
        if !is_ally && !engine.fog.is_explored(b.x, b.y) && !engine.fog.is_visible(b.x, b.y) {
            continue;
        }
        if !engine
            .camera
            .is_rect_visible(b.x - r, b.y - r, r * 2.0, r * 2.0, 20.0)
        {
            continue;
        }

        let my_faction = engine.get_faction(b.team);
        let team_idx = b.team.index() % 8;

        let mut arcs = [AngleInterval {
            start: 0.0,
            end: TAU,
        }; 64];
        let mut arc_count = 1usize;

        for o_idx in 0..len {
            if o_idx == b_idx {
                continue;
            }
            let ob = &engine.buildings[o_idx];
            if ob.hp <= 0.0 || ob.build_progress < 1.0 || engine.get_faction(ob.team) != my_faction
            {
                continue;
            }
            let or = engine.config.get_building_territory_radius(ob.building_type);
            if or <= 0.0 {
                continue;
            }

            let dx = ob.x - b.x;
            let dy = ob.y - b.y;
            let dist_sq = dx * dx + dy * dy;
            let sum_r = r + or;
            if dist_sq >= sum_r * sum_r {
                continue;
            }

            if dist_sq <= 1e-6 {
                if r < or - 1e-3 || ((r - or).abs() <= 1e-3 && o_idx < b_idx) {
                    arc_count = 0;
                    break;
                }
                continue;
            }

            let dist = dist_sq.sqrt();
            if dist + r <= or + 1e-3 {
                arc_count = 0;
                break;
            }
            if dist + or <= r + 1e-3 {
                continue;
            }

            let cos_delta = ((dist_sq + r * r - or * or) / (2.0 * dist * r)).clamp(-1.0, 1.0);
            let delta = cos_delta.acos();
            if delta <= 1e-4 {
                continue;
            }

            let alpha = dy.atan2(dx).rem_euclid(TAU);
            let raw_s = alpha - delta;
            let raw_e = alpha + delta;

            if raw_s < 0.0 {
                subtract_angle_interval(&mut arcs, &mut arc_count, raw_s + TAU, TAU);
                subtract_angle_interval(&mut arcs, &mut arc_count, 0.0, raw_e);
            } else if raw_e > TAU {
                subtract_angle_interval(&mut arcs, &mut arc_count, raw_s, TAU);
                subtract_angle_interval(&mut arcs, &mut arc_count, 0.0, raw_e - TAU);
            } else {
                subtract_angle_interval(&mut arcs, &mut arc_count, raw_s, raw_e);
            }

            if arc_count == 0 {
                break;
            }
        }

        if arc_count == 0 {
            continue;
        }

        let max_step = (16.0 / r).clamp(TAU / 128.0, TAU / 36.0);
        for arc in &arcs[..arc_count] {
            let span = arc.end - arc.start;
            if span <= 1e-4 {
                continue;
            }
            let steps = (span / max_step).ceil().max(1.0) as usize;
            let step = span / (steps as f32);
            for s in 0..steps {
                let a1 = arc.start + (s as f32) * step;
                let a2 = if s + 1 == steps {
                    arc.end
                } else {
                    arc.start + ((s + 1) as f32) * step
                };
                let p1 = [b.x + a1.cos() * r, b.y + a1.sin() * r];
                let p2 = [b.x + a2.cos() * r, b.y + a2.sin() * r];
                emit(team_idx, p1, p2);
            }
        }
    }
}

pub fn render_territory_borders(engine: &GameEngine) {
    let ctx = match engine.context.as_ref() {
        Some(c) => c,
        None => return,
    };

    let in_build_mode = engine.build_mode.is_some();
    ctx.save();
    ctx.set_line_cap("round");
    ctx.set_line_join("round");
    ctx.set_line_width(if in_build_mode { 2.0 } else { 1.3 });
    ctx.set_global_alpha(if in_build_mode { 0.50 } else { 0.25 });

    let mut current_team: Option<usize> = None;
    let mut prev_end: Option<[f32; 2]> = None;
    for_each_territory_perimeter_segment(engine, |team_idx, p1, p2| {
        if current_team != Some(team_idx) {
            if current_team.is_some() {
                ctx.stroke();
            }
            let color = get_team_color(engine, Team::from_index(team_idx)).0;
            ctx.set_stroke_style_str(color);
            ctx.begin_path();
            current_team = Some(team_idx);
            prev_end = None;
        }
        let is_contiguous = prev_end
            .map(|pe| (pe[0] - p1[0]).abs() < 0.01 && (pe[1] - p1[1]).abs() < 0.01)
            .unwrap_or(false);
        if !is_contiguous {
            ctx.move_to(p1[0] as f64, p1[1] as f64);
        }
        ctx.line_to(p2[0] as f64, p2[1] as f64);
        prev_end = Some(p2);
    });
    if current_team.is_some() {
        ctx.stroke();
    }

    ctx.restore();
}
