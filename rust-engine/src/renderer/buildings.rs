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
                let dx = bx - 10.0;
                let dy = by - 5.0;
                let _ = ctx.draw_image_with_html_canvas_element(sprite_canvas, dx, dy);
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

            // Đồ họa 2D Tĩnh Cho Công Trình
            draw_building_graphic(
                ctx,
                b.building_type,
                draw_x as f64,
                draw_y as f64,
                bw,
                bh,
                color_neon,
            );

            // Tên công trình hiển thị bên dưới
            ctx.set_font("bold 10px monospace");
            ctx.set_text_align("center");
            ctx.set_fill_style_str(color_neon);
            let title = engine.config.get_building_short_name(b.building_type);
            let _ = ctx.fill_text(title, draw_x as f64, by + bh + 13.0);
            ctx.set_text_align("left");
        }

        // Tia laser liên tục cho LaserArtillery
        if b.building_type == BuildingType::LaserArtillery {
            if let Some((tx, ty)) = b.last_attack_pos {
                let flip = if b.facing_right { 1.0 } else { -1.0 };
                let gx = draw_x as f64 + 22.0 * flip;
                let gy = draw_y as f64 - 6.0;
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
            // 1. HQ CommandCenter: Khối tháp pháo đài chỉ huy bát giác kiên cố + ăng-ten radar ở giữa
            let r_outer = (bw.min(bh) * 0.32).max(18.0);
            let r_inner = r_outer * 0.6;

            // Viền bát giác ngoài
            ctx.begin_path();
            for i in 0..8 {
                let ang = (i as f64) * std::f64::consts::PI / 4.0;
                let px = cx + ang.cos() * r_outer;
                let py = cy + ang.sin() * r_outer;
                if i == 0 {
                    ctx.move_to(px, py);
                } else {
                    ctx.line_to(px, py);
                }
            }
            ctx.close_path();
            ctx.stroke();

            // Khối phòng ngự lõi trung tâm
            ctx.stroke_rect(cx - r_inner, cy - r_inner, r_inner * 2.0, r_inner * 2.0);

            // Ăng-ten radar trung tâm
            ctx.begin_path();
            let _ = ctx.arc(cx, cy, 3.5, 0.0, std::f64::consts::PI * 2.0);
            ctx.fill();

            // 4 chấu tiếp đất bảo vệ ở 4 hướng chính
            ctx.begin_path();
            ctx.move_to(cx - r_outer - 5.0, cy);
            ctx.line_to(cx - r_inner, cy);
            ctx.move_to(cx + r_inner, cy);
            ctx.line_to(cx + r_outer + 5.0, cy);
            ctx.move_to(cx, cy - r_outer - 5.0);
            ctx.line_to(cx, cy - r_inner);
            ctx.move_to(cx, cy + r_inner);
            ctx.line_to(cx, cy + r_outer + 5.0);
            ctx.stroke();
        }
        BuildingType::SupplyDepot => {
            // 2. Supply Depot: 4 kiện hàng công-te-nơ tiếp vận (2x2) có dây chằng chéo X
            let box_size = (bw.min(bh) * 0.30).max(12.0);
            let gap = 3.5;
            let offsets = [
                (-box_size - gap * 0.5, -box_size - gap * 0.5),
                (gap * 0.5, -box_size - gap * 0.5),
                (-box_size - gap * 0.5, gap * 0.5),
                (gap * 0.5, gap * 0.5),
            ];

            for (ox, oy) in offsets {
                let rx = cx + ox;
                let ry = cy + oy;
                ctx.stroke_rect(rx, ry, box_size, box_size);

                // Dây chằng chéo chữ X trên từng kiện hàng
                ctx.begin_path();
                ctx.move_to(rx, ry);
                ctx.line_to(rx + box_size, ry + box_size);
                ctx.move_to(rx + box_size, ry);
                ctx.line_to(rx, ry + box_size);
                ctx.stroke();
            }
        }
        BuildingType::PowerReactor => {
            // 3. Power Reactor: Lõi lò phản ứng hạt nhân tĩnh - Vòng tròn đồng tâm + 3 cánh quạt năng lượng
            let r = (bw.min(bh) * 0.35).max(15.0);

            // Vòng tròn ngoài
            ctx.begin_path();
            let _ = ctx.arc(cx, cy, r, 0.0, std::f64::consts::PI * 2.0);
            ctx.stroke();

            // Lõi phát điện trung tâm
            ctx.begin_path();
            let _ = ctx.arc(cx, cy, 4.0, 0.0, std::f64::consts::PI * 2.0);
            ctx.fill();

            // 3 cánh quạt / thanh năng lượng hạt nhân phân kỳ 120 độ
            for i in 0..3 {
                let ang =
                    (i as f64) * std::f64::consts::PI * 2.0 / 3.0 - std::f64::consts::FRAC_PI_2;
                ctx.begin_path();
                ctx.move_to(cx + ang.cos() * 5.0, cy + ang.sin() * 5.0);
                ctx.line_to(cx + ang.cos() * (r - 2.5), cy + ang.sin() * (r - 2.5));
                ctx.stroke();
            }
        }
        BuildingType::Barracks => {
            // 4. Barracks: Doanh trại huấn luyện - Mái che/khung trại + biểu tượng 2 kiếm chéo tĩnh
            let hw = bw * 0.36;
            let hh = bh * 0.34;

            // Khung lều trại quân đội
            ctx.begin_path();
            ctx.move_to(cx - hw, cy + hh);
            ctx.line_to(cx - hw, cy - hh * 0.3);
            ctx.line_to(cx, cy - hh);
            ctx.line_to(cx + hw, cy - hh * 0.3);
            ctx.line_to(cx + hw, cy + hh);
            ctx.close_path();
            ctx.stroke();

            // Biểu tượng kiếm chéo quân đội ở giữa
            let sw_len = 9.0;
            ctx.begin_path();
            ctx.move_to(cx - sw_len, cy - sw_len * 0.7);
            ctx.line_to(cx + sw_len, cy + sw_len * 0.7);
            ctx.move_to(cx + sw_len, cy - sw_len * 0.7);
            ctx.line_to(cx - sw_len, cy + sw_len * 0.7);
            ctx.stroke();
        }
        BuildingType::TurretTower => {
            // 5. TurretTower: Bệ pháo phòng thủ tự động - Đế tròn/bát giác + Ụ pháo 2 nòng súng
            let r = (bw.min(bh) * 0.34).max(12.0);

            // Đế tháp pháo
            ctx.begin_path();
            let _ = ctx.arc(cx, cy + 2.0, r, 0.0, std::f64::consts::PI * 2.0);
            ctx.stroke();

            // Ụ xoay pháo
            ctx.begin_path();
            let _ = ctx.arc(cx, cy + 2.0, r * 0.55, 0.0, std::f64::consts::PI * 2.0);
            ctx.fill();

            // 2 nòng pháo vươn lên trên
            let gun_w = 3.2;
            let gun_h = r * 1.1;
            ctx.fill_rect(cx - gun_w * 1.5, cy + 2.0 - gun_h, gun_w, gun_h);
            ctx.fill_rect(cx + gun_w * 0.5, cy + 2.0 - gun_h, gun_w, gun_h);
        }
        BuildingType::EnergyConverter => {
            // 6. EnergyConverter: Trạm chuyển hóa - Hình thoi tinh thể kim cương nằm trong vòng tròn tĩnh
            let r = (bw.min(bh) * 0.36).max(15.0);

            // Vòng tròn chuyển hóa
            ctx.begin_path();
            let _ = ctx.arc(cx, cy, r, 0.0, std::f64::consts::PI * 2.0);
            ctx.stroke();

            // Tinh thể kim cương hình thoi tĩnh ở trung tâm
            let dw = r * 0.7;
            let dh = r * 0.85;
            ctx.begin_path();
            ctx.move_to(cx, cy - dh);
            ctx.line_to(cx + dw, cy);
            ctx.line_to(cx, cy + dh);
            ctx.line_to(cx - dw, cy);
            ctx.close_path();
            ctx.stroke();

            // Tâm năng lượng
            ctx.begin_path();
            let _ = ctx.arc(cx, cy, 3.0, 0.0, std::f64::consts::PI * 2.0);
            ctx.fill();
        }
        BuildingType::Warship => {
            // 7. Warship: Chiến hạm không gian blueprint - Thân tàu hình thoi nhọn, 2 khoang phóng Rocket & lò phản ứng
            let hw = bw * 0.44;
            let hh = bh * 0.34;
            ctx.begin_path();
            ctx.move_to(cx + hw, cy);
            ctx.line_to(cx + hw * 0.35, cy - hh);
            ctx.line_to(cx - hw * 0.85, cy - hh * 0.8);
            ctx.line_to(cx - hw, cy);
            ctx.line_to(cx - hw * 0.85, cy + hh * 0.8);
            ctx.line_to(cx + hw * 0.35, cy + hh);
            ctx.close_path();
            ctx.stroke();

            // Cầu chỉ huy & lõi năng lượng
            ctx.begin_path();
            let _ = ctx.arc(cx + hw * 0.1, cy, hh * 0.38, 0.0, std::f64::consts::PI * 2.0);
            ctx.stroke();
            ctx.begin_path();
            let _ = ctx.arc(cx + hw * 0.1, cy, 3.5, 0.0, std::f64::consts::PI * 2.0);
            ctx.fill();

            // 2 bệ phóng tên lửa bên cánh
            ctx.set_stroke_style_str("#f97316");
            ctx.stroke_rect(cx - hw * 0.45, cy - hh * 0.65, 16.0, 7.0);
            ctx.stroke_rect(cx - hw * 0.45, cy + hh * 0.65 - 7.0, 16.0, 7.0);
        }
        BuildingType::LaserArtillery => {
            // 8. LaserArtillery: Xe pháo laser bánh xích + lăng kính hội tụ + khiên bảo vệ
            let hw = bw * 0.38;
            let hh = bh * 0.32;
            // Hai dải bánh xích
            ctx.stroke_rect(cx - hw, cy - hh, hw * 2.0, 6.0);
            ctx.stroke_rect(cx - hw, cy + hh - 6.0, hw * 2.0, 6.0);

            // Tháp pháo bát giác giữa
            ctx.begin_path();
            let _ = ctx.arc(cx - 4.0, cy, hh * 0.6, 0.0, std::f64::consts::PI * 2.0);
            ctx.stroke();

            // Nòng pháo lăng kính laser vươn về phía trước
            ctx.set_stroke_style_str("#38bdf8");
            ctx.set_line_width(3.0);
            ctx.begin_path();
            ctx.move_to(cx, cy);
            ctx.line_to(cx + hw * 1.15, cy);
            ctx.stroke();

            // Lăng kính hội tụ ở đầu nòng
            ctx.begin_path();
            let _ = ctx.arc(cx + hw * 1.15, cy, 3.5, 0.0, std::f64::consts::PI * 2.0);
            ctx.fill();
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
