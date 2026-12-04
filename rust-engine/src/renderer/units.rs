use crate::components::{Team, Unit, UnitAnimState, UnitType};
use crate::renderer::get_team_color;
use crate::renderer::gpu_cache::get_color_index;
use crate::GameEngine;
use web_sys::CanvasRenderingContext2d;

#[inline]
pub fn unit_sprite_dim(ut: UnitType) -> f32 {
    match ut {
        UnitType::BehemothTitan | UnitType::SuperTitan | UnitType::BroodQueen => 104.0,
        UnitType::ForbiddenWarlock
        | UnitType::Sage
        | UnitType::SwordmasterNascentSoul
        | UnitType::SwordmasterSpiritSevering
        | UnitType::SwordmasterTribulation => 80.0,
        _ => 64.0,
    }
}

#[inline]
pub fn unit_hp_bar_offset(ut: UnitType) -> f32 {
    match ut {
        UnitType::SuperTitan => 52.0,
        UnitType::BehemothTitan => 45.0,
        UnitType::BroodQueen => 41.0,
        UnitType::ForbiddenWarlock
        | UnitType::Sage
        | UnitType::SwordmasterNascentSoul
        | UnitType::SwordmasterSpiritSevering
        | UnitType::SwordmasterTribulation => 39.0,
        _ => 33.0,
    }
}

pub fn render_units(engine: &mut GameEngine) {
    let ctx = match engine.context.as_ref() {
        Some(c) => c.clone(),
        None => return,
    };
    let alpha = engine.render_alpha;

    // Tối ưu hóa: Tái sử dụng engine.visible_unit_indices để 0 cấp phát bộ nhớ mỗi frame
    engine.visible_unit_indices.clear();

    for (idx, u) in engine.units.iter().enumerate() {
        let draw_x = (u.prev_x + (u.x - u.prev_x) * alpha) as f64;
        let draw_y = (u.prev_y + (u.y - u.prev_y) * alpha) as f64;
        if !engine
            .camera
            .is_point_visible(draw_x as f32, draw_y as f32, 40.0)
        {
            continue;
        }
        let is_visible = engine.are_allies(Team::Player, u.team) || engine.fog.is_visible(u.x, u.y);
        if !is_visible {
            continue;
        }
        engine.visible_unit_indices.push((idx, draw_x, draw_y));
    }

    // Sắp xếp chiều sâu 2.5D theo trục Y
    engine
        .visible_unit_indices
        .sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal));

    let num_visible = engine.visible_unit_indices.len();
    for v_i in 0..num_visible {
        let (u_idx, draw_x, draw_y) = engine.visible_unit_indices[v_i];
        let u = &engine.units[u_idx];

        let is_selected = engine.selected_unit_set.contains(&u.id);
        let is_hit_flash = u.hit_flash_timer > 0.0;
        let color_idx = get_color_index(u.team, is_hit_flash);

        // 1. Vòng tròn chọn dưới chân
        if is_selected {
            ctx.set_stroke_style_str("#ffffff");
            ctx.set_line_width(1.5);
            ctx.begin_path();
            let _ = ctx.ellipse(
                draw_x,
                draw_y + 4.0,
                14.0,
                7.0,
                0.0,
                0.0,
                std::f64::consts::PI * 2.0,
            );
            ctx.stroke();
        }

        // Kiểm tra xem thợ có đang làm việc (khai thác mỏ hoặc xây dựng)
        let is_welding =
            u.unit_type == UnitType::Engineer && u.anim_state == UnitAnimState::Working;

        // 2. Render lính từ GPU Texture Atlas
        let mut rendered_from_cache = false;
        // Riêng Engineer khi đang hàn/khai quặng cần hiệu ứng tia lửa động theo thời gian thực (game_time)
        let can_use_cache = !is_welding;

        if can_use_cache {
            if let Some(ref cache) = engine.gpu_cache {
                let ut_idx = u.unit_type as usize;
                if ut_idx < cache.unit_sprites.len() {
                    let facing_idx = if u.facing_right { 1 } else { 0 };
                    let is_moving = u.anim_state == UnitAnimState::Moving;

                    let frame_idx = match u.anim_state {
                        UnitAnimState::Attacking => {
                            let p = (1.0 - u.attack_anim_timer).clamp(0.0, 1.0);
                            9 + ((p * 3.99) as usize).min(3)
                        }
                        UnitAnimState::Moving => {
                            let norm = (u.walk_cycle / std::f32::consts::TAU).fract();
                            1 + ((norm * 7.99) as usize).clamp(0, 7)
                        }
                        UnitAnimState::Idle | UnitAnimState::Working => 0,
                    };

                    let sprite_canvas =
                        &cache.unit_sprites[ut_idx][color_idx][facing_idx][frame_idx];
                    let sprite_dim = unit_sprite_dim(u.unit_type) as f64;
                    let dx = draw_x - sprite_dim * 0.5;
                    let dy = draw_y - sprite_dim * 0.75;
                    let _ = ctx.draw_image_with_html_canvas_element(sprite_canvas, dx, dy);
                    rendered_from_cache = true;

                    // Với TaoistSwordmaster (4 cảnh giới): Vẽ động số lượng phi kiếm thực tế còn lại (0..10) & vòng hào quang tu vi
                    if let Some(realm) = u.unit_type.swordmaster_realm() {
                        if realm > 0 {
                            let aura_col = match realm {
                                1 => "rgba(34, 211, 238, 0.70)",
                                2 => "rgba(250, 204, 21, 0.80)",
                                _ => "rgba(232, 121, 249, 0.90)",
                            };
                            ctx.set_stroke_style_str(aura_col);
                            ctx.set_line_width(1.6);
                            ctx.begin_path();
                            let _ = ctx.ellipse(
                                draw_x,
                                draw_y + 3.0,
                                12.0 + (realm as f64) * 2.5,
                                6.0 + (realm as f64) * 1.1,
                                0.0,
                                0.0,
                                std::f64::consts::TAU,
                            );
                            ctx.stroke();

                            if realm >= 3 {
                                // Vòng bát quái độ kiếp xoay chậm sau lưng
                                let rot = engine.game_time as f64 * 1.6;
                                ctx.set_stroke_style_str("rgba(232, 121, 249, 0.55)");
                                ctx.set_line_width(1.2);
                                ctx.begin_path();
                                for i in 0..8 {
                                    let a = rot + (i as f64) * std::f64::consts::FRAC_PI_4;
                                    let px = draw_x + a.cos() * 17.0;
                                    let py = draw_y - 17.0 + a.sin() * 17.0;
                                    if i == 0 {
                                        ctx.move_to(px, py);
                                    } else {
                                        ctx.line_to(px, py);
                                    }
                                }
                                ctx.close_path();
                                ctx.stroke();
                            }
                        }
                        let swords_count = u.flying_swords.min(10) as usize;
                        if swords_count > 0 {
                            let flip = if u.facing_right { 1.0 } else { -1.0 };
                            let spine_tilt = if is_moving { 1.5 * flip } else { 0.0 };
                            let chest_x = draw_x + spine_tilt;
                            let chest_y = draw_y - 18.0;
                            let shoulder_x = chest_x;
                            let shoulder_y = chest_y + 1.5;

                            for i in 0..swords_count {
                                let arc_offset =
                                    ((i as f64) - (swords_count as f64 - 1.0) * 0.5) * 4.8;
                                let bob = (engine.game_time as f64 * 3.5 + (i as f64) * 0.8).sin() * 1.8;
                                let sw_x = shoulder_x - (9.5 + (i as f64) * 1.3) * flip;
                                let sw_y = shoulder_y - 12.0 + arc_offset + bob;

                                // Thân phi kiếm theo cảnh giới
                                ctx.set_stroke_style_str(match realm {
                                    0 => "#38bdf8",
                                    1 => "#22d3ee",
                                    2 => "#facc15",
                                    _ => "#e879f9",
                                });
                                ctx.set_line_width(if realm >= 2 { 2.4 } else { 2.0 });
                                ctx.begin_path();
                                ctx.move_to(sw_x, sw_y);
                                ctx.line_to(sw_x + 12.0 * flip, sw_y - 4.8);
                                ctx.stroke();

                                ctx.set_stroke_style_str("#ffffff");
                                ctx.set_line_width(0.9);
                                ctx.begin_path();
                                ctx.move_to(sw_x + 1.5 * flip, sw_y - 0.6);
                                ctx.line_to(sw_x + 12.0 * flip, sw_y - 4.8);
                                ctx.stroke();

                                // Chuôi kiếm vàng
                                ctx.set_stroke_style_str("#facc15");
                                ctx.set_line_width(1.6);
                                ctx.begin_path();
                                ctx.move_to(sw_x - 1.0 * flip, sw_y + 1.0);
                                ctx.line_to(sw_x + 1.0 * flip, sw_y - 1.0);
                                ctx.stroke();
                            }
                        }
                    }

                    // Với ForbiddenWarlock đang niệm Cấm Chú 2s: vẽ vòng niệm phép đa lớp trên đầu
                    if u.unit_type == UnitType::ForbiddenWarlock && u.cast_timer > 0.0 {
                        let prog = (1.0 - u.cast_timer / 2.0).clamp(0.0, 1.0) as f64;
                        ctx.set_stroke_style_str("#f43f5e");
                        ctx.set_line_width(2.4);
                        ctx.begin_path();
                        let _ = ctx.arc(
                            draw_x,
                            draw_y - 17.0,
                            19.0,
                            -std::f64::consts::FRAC_PI_2,
                            -std::f64::consts::FRAC_PI_2 + std::f64::consts::TAU * prog,
                        );
                        ctx.stroke();
                        ctx.set_stroke_style_str("#e879f9");
                        ctx.set_line_width(1.2);
                        ctx.begin_path();
                        let _ = ctx.arc(draw_x, draw_y - 17.0, 14.0, 0.0, std::f64::consts::TAU);
                        ctx.stroke();
                    } else if u.unit_type == UnitType::Sage {
                        let pulse = 0.6 + 0.4 * (engine.game_time * 5.0).sin();
                        ctx.save();
                        ctx.set_global_alpha(0.75 * pulse as f64);
                        ctx.set_stroke_style_str("#38bdf8");
                        ctx.set_line_width(1.8);
                        ctx.begin_path();
                        let _ = ctx.ellipse(draw_x, draw_y + 2.0, 17.0, 7.5, 0.0, 0.0, std::f64::consts::TAU);
                        ctx.stroke();
                        ctx.set_stroke_style_str("#fde047");
                        ctx.set_line_width(1.1);
                        ctx.begin_path();
                        let _ = ctx.ellipse(draw_x, draw_y + 2.0, 12.0, 5.2, 0.0, 0.0, std::f64::consts::TAU);
                        ctx.stroke();
                        ctx.restore();
                    } else if u.unit_type == UnitType::SuperTitan && (is_moving || u.anim_state == UnitAnimState::Attacking) {
                        let pulse = 0.55 + 0.45 * (engine.game_time * 8.0).sin();
                        ctx.save();
                        ctx.set_global_alpha(0.65 * pulse as f64);
                        ctx.set_stroke_style_str("#f97316");
                        ctx.set_line_width(2.0);
                        ctx.begin_path();
                        let _ = ctx.ellipse(draw_x, draw_y + 3.0, 21.0, 8.5, 0.0, 0.0, std::f64::consts::TAU);
                        ctx.stroke();
                        ctx.restore();
                    }

                    // Nếu là LaserMarksman đang bắn, vẽ tia laser trực tiếp
                    if u.unit_type == UnitType::LaserMarksman {
                        if let Some((target_x, target_y)) = u.last_attack_pos {
                            let tx = target_x as f64;
                            let ty = target_y as f64;
                            let flip = if u.facing_right { 1.0 } else { -1.0 };
                            let gun_tip_x = draw_x + 23.0 * flip;
                            let gun_tip_y = draw_y - 17.5;
                            let stacks = u.laser_stacks.min(25) as f64;
                            let beam_width = 1.5 + stacks * 0.25;

                            ctx.set_stroke_style_str("#c084fc");
                            ctx.set_line_width(beam_width + 1.5);
                            ctx.begin_path();
                            ctx.move_to(gun_tip_x, gun_tip_y);
                            ctx.line_to(tx, ty);
                            ctx.stroke();

                            ctx.set_stroke_style_str("#ffffff");
                            ctx.set_line_width(beam_width * 0.6);
                            ctx.begin_path();
                            ctx.move_to(gun_tip_x, gun_tip_y);
                            ctx.line_to(tx, ty);
                            ctx.stroke();
                        }
                    }
                }
            }
        }

        if !rendered_from_cache {
            let base_color = get_team_color(engine, u.team).0;
            let color = if is_hit_flash { "#ffffff" } else { base_color };
            draw_procedural_stickman_direct(
                &ctx,
                u,
                color,
                engine.game_time as f64,
                is_welding,
                draw_x,
                draw_y,
            );
        }

        // 3. Thanh máu và thanh khiên trên đầu
        let hp_pct = (u.hp / u.max_hp).clamp(0.0, 1.0) as f64;
        let bar_w = if matches!(u.unit_type, UnitType::SuperTitan | UnitType::BehemothTitan | UnitType::BroodQueen) {
            32.0
        } else {
            24.0
        };
        let bar_h = 3.5;
        let bar_x = draw_x - bar_w * 0.5;
        let bar_y = draw_y - (unit_hp_bar_offset(u.unit_type) as f64);

        ctx.set_fill_style_str("#1e293b");
        ctx.fill_rect(bar_x, bar_y, bar_w, bar_h);
        let hp_color = if hp_pct > 0.4 {
            &engine.config.render.hp_high_color
        } else {
            &engine.config.render.hp_low_color
        };
        ctx.set_fill_style_str(hp_color);
        ctx.fill_rect(bar_x, bar_y, bar_w * hp_pct, bar_h);

        // Thanh khiên (Shield Bar) màu xanh băng phía trên thanh máu
        if u.max_shield > 0.0 && u.shield > 0.0 {
            let shield_pct = (u.shield / u.max_shield).clamp(0.0, 1.0) as f64;
            ctx.set_fill_style_str("#0369a1");
            ctx.fill_rect(bar_x, bar_y - 4.0, bar_w, 2.5);
            ctx.set_fill_style_str("#38bdf8");
            ctx.fill_rect(bar_x, bar_y - 4.0, bar_w * shield_pct, 2.5);
        }
    }
}

pub fn draw_procedural_stickman_direct(
    ctx: &CanvasRenderingContext2d,
    u: &Unit,
    color: &str,
    game_time: f64,
    is_welding: bool,
    x: f64,
    y: f64,
) {
    ctx.save();
    ctx.set_stroke_style_str(color);
    ctx.set_fill_style_str(color);
    ctx.set_line_width(2.0);
    ctx.set_line_cap("round");
    ctx.set_line_join("round");

    let flip = if u.facing_right { 1.0 } else { -1.0 };
    let is_moving = u.anim_state == UnitAnimState::Moving;
    let anim = if u.anim_state == UnitAnimState::Attacking {
        u.attack_anim_timer as f64 // 1.0 -> 0.0
    } else {
        0.0
    };

    // 1. Dạng bọ sinh học đặc thù: AcidBaneling & BroodQueen (Nâng cấp đa đốt + cánh năng lượng cho Queen)
    if u.unit_type == UnitType::AcidBaneling || u.unit_type == UnitType::BroodQueen {
        let is_queen = u.unit_type == UnitType::BroodQueen;
        let leg_phase = u.walk_cycle as f64;
        let bug_scale = if is_queen { 1.60 } else { 1.0 };

        // Cánh màng năng lượng sau lưng BroodQueen (vẽ trước thân)
        if is_queen {
            let wing_flutter = if is_moving {
                (leg_phase * 2.0).sin() * 2.2
            } else {
                0.0
            };
            ctx.set_fill_style_str("rgba(190, 242, 100, 0.16)");
            ctx.set_stroke_style_str("#d9f99d");
            ctx.set_line_width(1.3);
            for side in [-1.0_f64, 1.0_f64] {
                ctx.begin_path();
                ctx.move_to(x - 1.0 * flip * bug_scale, y - 14.0 * bug_scale);
                ctx.quadratic_curve_to(
                    x - 13.0 * flip * bug_scale,
                    y - (22.0 + wing_flutter) * bug_scale + side * 3.0,
                    x - 17.5 * flip * bug_scale,
                    y - 13.0 * bug_scale + side * 4.0,
                );
                ctx.quadratic_curve_to(
                    x - 10.0 * flip * bug_scale,
                    y - 10.0 * bug_scale,
                    x - 1.0 * flip * bug_scale,
                    y - 14.0 * bug_scale,
                );
                ctx.fill();
                ctx.stroke();
            }
        }

        // Chân bọ sau (lớp chìm)
        let num_legs = if is_queen { 6 } else { 4 };
        for i in 0..num_legs {
            let is_front_row = i >= num_legs / 2;
            let offset_x = (i as f64 - (num_legs as f64 - 1.0) * 0.5) * 3.8 * flip;
            let phase = leg_phase + (i as f64) * 1.45;
            let step_x = if is_moving { phase.cos() * 3.8 } else { 0.0 };
            let step_y = if is_moving { (-phase.sin()).max(0.0) * 2.0 } else { 0.0 };

            let root_x = x + offset_x;
            let root_y = y - 7.5 * bug_scale;
            let knee_x = root_x + (if is_front_row { 4.5 } else { -4.5 }) * flip + step_x * 0.5;
            let knee_y = root_y - 5.0 * bug_scale - step_y * 0.5;
            let foot_x = root_x + (if is_front_row { 7.5 } else { -7.5 }) * flip + step_x;
            let foot_y = y + 1.0 - step_y;

            ctx.set_stroke_style_str(if is_queen { "#84cc16" } else { "#a3e635" });
            ctx.set_line_width(if is_queen { 2.0 } else { 1.5 });
            ctx.begin_path();
            ctx.move_to(root_x, root_y);
            ctx.line_to(knee_x, knee_y);
            ctx.line_to(foot_x, foot_y);
            ctx.stroke();
        }

        // Bụng axit phát sáng (Abdomen)
        ctx.set_fill_style_str(if is_queen {
            "rgba(163, 230, 53, 0.36)"
        } else {
            "rgba(132, 204, 22, 0.42)"
        });
        ctx.set_stroke_style_str(if is_queen { "#bef264" } else { "#a3e635" });
        ctx.set_line_width(if is_queen { 2.2 } else { 1.6 });
        ctx.begin_path();
        let _ = ctx.ellipse(
            x - 4.5 * flip * bug_scale,
            y - 12.0 * bug_scale,
            8.5 * bug_scale,
            6.5 * bug_scale,
            -0.18 * flip,
            0.0,
            std::f64::consts::TAU,
        );
        ctx.fill();
        ctx.stroke();

        // Đốt phát quang bên trong túi axit / bọc trứng Nữ Hoàng
        ctx.set_fill_style_str(if is_queen { "#ecfccb" } else { "#bef264" });
        for j in 0..3 {
            let gx = x - (2.5 + (j as f64) * 2.8) * flip * bug_scale;
            let gy = y - (12.5 - (j as f64) * 0.5) * bug_scale;
            ctx.begin_path();
            let _ = ctx.arc(
                gx,
                gy,
                (1.8 - (j as f64) * 0.25) * bug_scale,
                0.0,
                std::f64::consts::TAU,
            );
            ctx.fill();
        }

        // Đốt ngực bọc giáp chitin (Thorax)
        ctx.set_fill_style_str("#1a2e05");
        ctx.set_stroke_style_str(color);
        ctx.set_line_width(if is_queen { 2.0 } else { 1.5 });
        ctx.begin_path();
        let _ = ctx.ellipse(
            x + 3.0 * flip * bug_scale,
            y - 10.0 * bug_scale,
            4.5 * bug_scale,
            4.2 * bug_scale,
            0.0,
            0.0,
            std::f64::consts::TAU,
        );
        ctx.fill();
        ctx.stroke();

        // Đầu bọ bọc giáp + mắt phát sáng
        ctx.set_fill_style_str("#365314");
        ctx.set_stroke_style_str(if is_queen { "#bef264" } else { "#a3e635" });
        ctx.begin_path();
        let _ = ctx.arc(
            x + 7.5 * flip * bug_scale,
            y - 8.5 * bug_scale,
            3.5 * bug_scale,
            0.0,
            std::f64::consts::TAU,
        );
        ctx.fill();
        ctx.stroke();

        // Mắt đơn sắc bén
        ctx.set_fill_style_str(if is_queen { "#facc15" } else { "#ef4444" });
        ctx.begin_path();
        let _ = ctx.arc(
            x + 9.0 * flip * bug_scale,
            y - 9.2 * bug_scale,
            1.2 * bug_scale,
            0.0,
            std::f64::consts::TAU,
        );
        ctx.fill();

        if is_queen {
            // Vương miện 3 gai hoàng kim của Bọ Nữ Hoàng
            ctx.set_stroke_style_str("#facc15");
            ctx.set_line_width(1.8);
            ctx.begin_path();
            ctx.move_to(x + 5.5 * flip * bug_scale, y - 11.5 * bug_scale);
            ctx.line_to(x + 7.0 * flip * bug_scale, y - 16.5 * bug_scale);
            ctx.line_to(x + 8.5 * flip * bug_scale, y - 12.0 * bug_scale);
            ctx.line_to(x + 10.5 * flip * bug_scale, y - 15.8 * bug_scale);
            ctx.line_to(x + 11.0 * flip * bug_scale, y - 10.8 * bug_scale);
            ctx.stroke();
        } else {
            // Cặp càng kẹp sắc nhọn phía trước cho AcidBaneling
            ctx.set_stroke_style_str("#ecfccb");
            ctx.set_line_width(1.6);
            ctx.begin_path();
            ctx.move_to(x + 9.0 * flip, y - 10.2);
            ctx.line_to(x + 13.8 * flip, y - 12.2);
            ctx.line_to(x + 15.2 * flip, y - 9.2);
            ctx.move_to(x + 9.0 * flip, y - 6.8);
            ctx.line_to(x + 13.8 * flip, y - 4.8);
            ctx.line_to(x + 15.2 * flip, y - 7.8);
            ctx.stroke();
        }

        ctx.restore();
        return;
    }

    // 2. Tỉ lệ scale nhân vật người que
    let scale = match u.unit_type {
        UnitType::BehemothTitan => 1.35,
        UnitType::SuperTitan => 1.56,
        UnitType::ForbiddenWarlock
        | UnitType::Sage
        | UnitType::SwordmasterNascentSoul
        | UnitType::SwordmasterSpiritSevering
        | UnitType::SwordmasterTribulation => 1.08,
        _ => 1.0,
    };

    // Tọa độ các khớp chính
    let pelvis_x = x;
    let pelvis_y = y - 7.5 * scale;
    let spine_tilt = if is_moving { 1.6 * flip * scale } else { 0.0 };
    let chest_x = x + spine_tilt;
    let chest_y = y - 17.5 * scale;
    let head_x = chest_x + 0.6 * flip * scale;
    let head_y = y - 24.5 * scale;
    let shoulder_x = chest_x;
    let shoulder_y = chest_y + 1.5 * scale;

    // 2.1. CHÂN NGƯỜI QUE CÓ KHỚP GỐI (Articulated Knee Legs)
    let leg_cycle = u.walk_cycle as f64;
    let is_heavy_leg = matches!(
        u.unit_type,
        UnitType::Vanguard | UnitType::BehemothTitan | UnitType::SuperTitan | UnitType::DarkRocketeer
    );
    for leg_idx in 0..2 {
        let is_front_leg = leg_idx == 1;
        let phase = if is_front_leg {
            leg_cycle
        } else {
            leg_cycle + std::f64::consts::PI
        };

        let hip_x = pelvis_x + (if is_front_leg { 1.3 } else { -1.3 }) * flip * scale;
        let hip_y = pelvis_y;

        let swing = if is_moving { phase.sin() * 0.42 } else { if is_front_leg { 0.12 } else { -0.12 } };
        let knee_lift = if is_moving { (-phase.cos()).max(0.0) * 2.4 * scale } else { 0.0 };
        let leg_len = 13.5 * scale;
        let foot_x = hip_x + (swing * flip) * leg_len;
        let foot_y = y + 1.0 - if is_moving { (-phase.sin()).max(0.0) * 1.4 * scale } else { 0.0 };
        let knee_x = (hip_x + foot_x) * 0.5 + 2.0 * flip * scale;
        let knee_y = (hip_y + foot_y) * 0.5 - knee_lift;

        // Đùi (hip -> knee)
        ctx.set_stroke_style_str(color);
        ctx.set_line_width(if is_front_leg { 2.0 * scale } else { 1.6 * scale });
        ctx.begin_path();
        ctx.move_to(hip_x, hip_y);
        ctx.line_to(knee_x, knee_y);
        ctx.stroke();

        // Ống chân / Giáp ống đồng (knee -> foot)
        ctx.set_line_width(if is_heavy_leg {
            (if is_front_leg { 2.8 } else { 2.3 }) * scale
        } else {
            (if is_front_leg { 2.0 } else { 1.6 }) * scale
        });
        ctx.begin_path();
        ctx.move_to(knee_x, knee_y);
        ctx.line_to(foot_x, foot_y);
        ctx.stroke();
    }

    // 2.2. ÁO CHOÀNG / ĐẠO BÀO / BALO PHÍA SAU THÂN
    let sway = if is_moving { (leg_cycle * 1.0).sin() * 1.6 } else { 0.0 };
    match u.unit_type {
        UnitType::TaoistSwordmaster
        | UnitType::SwordmasterNascentSoul
        | UnitType::SwordmasterSpiritSevering
        | UnitType::SwordmasterTribulation => {
            let realm = u.unit_type.swordmaster_realm().unwrap_or(0);
            let robe_fill = match realm {
                0 => "rgba(56, 189, 248, 0.16)",
                1 => "rgba(34, 211, 238, 0.24)",
                2 => "rgba(250, 204, 21, 0.22)",
                _ => "rgba(232, 121, 249, 0.26)",
            };
            let robe_edge = match realm {
                0 => color,
                1 => "#22d3ee",
                2 => "#facc15",
                _ => "#e879f9",
            };
            // Tà áo đạo bào bay nhẹ theo bước chân
            ctx.set_fill_style_str(robe_fill);
            ctx.set_stroke_style_str(robe_edge);
            ctx.set_line_width(1.3);
            ctx.begin_path();
            ctx.move_to(chest_x - 2.0 * flip, chest_y + 1.0);
            ctx.line_to(pelvis_x - (6.0 + realm as f64 * 0.8) * flip + sway, y - 2.0);
            ctx.line_to(pelvis_x + 3.5 * flip, y - 3.0);
            ctx.line_to(chest_x + 2.0 * flip, chest_y + 2.0);
            ctx.close_path();
            ctx.fill();
            ctx.stroke();

            // Dải lụa tiên khí cho Hóa Thần & Độ Kiếp
            if realm >= 2 {
                ctx.set_stroke_style_str(if realm >= 3 { "#f0abfc" } else { "#fde047" });
                ctx.set_line_width(1.4);
                ctx.begin_path();
                ctx.move_to(shoulder_x, shoulder_y);
                ctx.quadratic_curve_to(
                    shoulder_x - 9.0 * flip,
                    shoulder_y - 4.0 + sway,
                    shoulder_x - 13.0 * flip,
                    shoulder_y + 5.0 + sway,
                );
                ctx.stroke();
            }
        }
        UnitType::VoidWarlock | UnitType::ForbiddenWarlock | UnitType::Sage => {
            let is_forbidden = u.unit_type == UnitType::ForbiddenWarlock;
            let is_sage = u.unit_type == UnitType::Sage;
            let cloak_fill = if is_sage {
                "rgba(56, 189, 248, 0.24)"
            } else if is_forbidden {
                "rgba(244, 63, 94, 0.24)"
            } else {
                "rgba(168, 85, 247, 0.20)"
            };
            let cloak_stroke = if is_sage {
                "#7dd3fc"
            } else if is_forbidden {
                "#fb7185"
            } else {
                "#c084fc"
            };
            ctx.set_fill_style_str(cloak_fill);
            ctx.set_stroke_style_str(cloak_stroke);
            ctx.set_line_width(1.4);
            ctx.begin_path();
            ctx.move_to(chest_x - 1.5 * flip, chest_y);
            ctx.line_to(pelvis_x - (7.5 + if is_sage || is_forbidden { 2.0 } else { 0.0 }) * flip + sway, y - 1.5);
            ctx.line_to(pelvis_x + 3.0 * flip, y - 2.5);
            ctx.line_to(chest_x + 2.0 * flip, chest_y + 2.0);
            ctx.close_path();
            ctx.fill();
            ctx.stroke();
        }
        UnitType::Engineer => {
            // Bình khí hàn đôi sau lưng kỹ sư
            ctx.set_fill_style_str("#334155");
            ctx.set_stroke_style_str("#f59e0b");
            ctx.set_line_width(1.2);
            ctx.fill_rect(chest_x - 5.2 * flip, chest_y + 1.0, 3.6 * flip, 8.5);
            ctx.stroke_rect(chest_x - 5.2 * flip, chest_y + 1.0, 3.6 * flip, 8.5);
        }
        UnitType::LaserMarksman => {
            // Balo tụ điện tím sau lưng
            ctx.set_fill_style_str("#3b0764");
            ctx.set_stroke_style_str("#c084fc");
            ctx.set_line_width(1.2);
            ctx.fill_rect(chest_x - 5.2 * flip, chest_y + 1.0, 3.8 * flip, 8.0);
            ctx.stroke_rect(chest_x - 5.2 * flip, chest_y + 1.0, 3.8 * flip, 8.0);
        }
        UnitType::DarkRocketeer => {
            // Hộp đạn tên lửa sau lưng
            ctx.set_fill_style_str("#431407");
            ctx.set_stroke_style_str("#ea580c");
            ctx.set_line_width(1.2);
            ctx.fill_rect(chest_x - 5.5 * flip, chest_y + 1.0, 4.0 * flip, 9.0);
            ctx.stroke_rect(chest_x - 5.5 * flip, chest_y + 1.0, 4.0 * flip, 9.0);
        }
        _ => {}
    }

    // 2.3. THÂN & GIÁP NGỰC / ĐỆM VAI (Torso + Chestplate + Pauldrons)
    ctx.set_stroke_style_str(color);
    ctx.set_line_width(2.2 * scale);
    ctx.begin_path();
    ctx.move_to(pelvis_x, pelvis_y);
    ctx.line_to(chest_x, chest_y);
    ctx.stroke();

    match u.unit_type {
        UnitType::BehemothTitan | UnitType::SuperTitan => {
            let is_super = u.unit_type == UnitType::SuperTitan;
            // Khối giáp ngực đồ sộ + lò phản ứng ngực
            ctx.set_fill_style_str(if is_super { "rgba(127, 29, 29, 0.78)" } else { "rgba(30, 41, 59, 0.78)" });
            ctx.set_stroke_style_str(if is_super { "#f97316" } else { color });
            ctx.set_line_width(1.8 * scale);
            ctx.begin_path();
            ctx.move_to(chest_x - 5.5 * scale, chest_y - 1.0 * scale);
            ctx.line_to(chest_x + 5.5 * scale, chest_y - 1.0 * scale);
            ctx.line_to(pelvis_x + 3.2 * scale, pelvis_y + 1.0);
            ctx.line_to(pelvis_x - 3.2 * scale, pelvis_y + 1.0);
            ctx.close_path();
            ctx.fill();
            ctx.stroke();

            // Lõi năng lượng trên ngực Titan
            ctx.set_fill_style_str(if is_super { "#fde047" } else { "#f59e0b" });
            ctx.begin_path();
            let _ = ctx.arc(chest_x + 1.0 * flip * scale, chest_y + 3.2 * scale, 2.0 * scale, 0.0, std::f64::consts::TAU);
            ctx.fill();

            // Đệm vai gai bọc thép
            ctx.set_stroke_style_str(if is_super { "#facc15" } else { "#f59e0b" });
            ctx.set_line_width(2.0 * scale);
            ctx.begin_path();
            ctx.move_to(shoulder_x - 4.0 * flip * scale, shoulder_y);
            ctx.line_to(shoulder_x - 7.5 * flip * scale, shoulder_y - 3.5 * scale);
            ctx.stroke();

            if is_super {
                // 3 gai lưng dung nham phát sáng của Siêu Titan
                ctx.set_stroke_style_str("#f97316");
                ctx.set_line_width(2.4);
                ctx.begin_path();
                ctx.move_to(chest_x - 3.0 * flip * scale, chest_y - 1.5 * scale);
                ctx.line_to(chest_x - 8.5 * flip * scale, chest_y - 6.0 * scale);
                ctx.move_to(chest_x - 2.5 * flip * scale, chest_y + 2.5 * scale);
                ctx.line_to(chest_x - 7.5 * flip * scale, chest_y - 0.5 * scale);
                ctx.move_to(chest_x - 2.0 * flip * scale, chest_y + 6.0 * scale);
                ctx.line_to(chest_x - 6.5 * flip * scale, chest_y + 4.0 * scale);
                ctx.stroke();
            }
        }
        UnitType::Vanguard | UnitType::ShockTrooper | UnitType::Rifleman => {
            // Áo giáp chiến thuật gọn nhẹ & đệm vai
            ctx.set_fill_style_str("rgba(15, 23, 42, 0.72)");
            ctx.set_stroke_style_str(color);
            ctx.set_line_width(1.4);
            ctx.begin_path();
            ctx.move_to(chest_x - 3.2, chest_y);
            ctx.line_to(chest_x + 3.2, chest_y);
            ctx.line_to(pelvis_x + 1.8, pelvis_y);
            ctx.line_to(pelvis_x - 1.8, pelvis_y);
            ctx.close_path();
            ctx.fill();
            ctx.stroke();
        }
        _ => {}
    }

    // 2.4. ĐẦU NGƯỜI QUE, MŨ GIÁP & VISOR CHIẾN THUẬT
    let head_r = 4.5 * scale;
    let is_hooded = matches!(
        u.unit_type,
        UnitType::VoidWarlock | UnitType::ForbiddenWarlock
    );
    if is_hooded {
        // Mũ trùm tam giác pháp sư Hư Không / Cấm Chú
        ctx.set_fill_style_str("rgba(15, 23, 42, 0.92)");
        ctx.set_stroke_style_str(if u.unit_type == UnitType::ForbiddenWarlock {
            "#f43f5e"
        } else {
            "#a855f7"
        });
        ctx.set_line_width(1.8 * scale);
        ctx.begin_path();
        ctx.move_to(head_x - 5.2 * scale * flip, head_y + 3.5 * scale);
        ctx.line_to(head_x - 1.0 * scale * flip, head_y - 6.2 * scale);
        ctx.line_to(head_x + 4.8 * scale * flip, head_y - 1.5 * scale);
        ctx.line_to(head_x + 3.8 * scale * flip, head_y + 3.8 * scale);
        ctx.close_path();
        ctx.fill();
        ctx.stroke();

        // Đôi mắt phát sáng trong bóng tối mũ trùm
        ctx.set_fill_style_str(if u.unit_type == UnitType::ForbiddenWarlock {
            "#fb7185"
        } else {
            "#e879f9"
        });
        ctx.begin_path();
        let _ = ctx.arc(head_x + 2.2 * flip * scale, head_y - 0.5 * scale, 1.3 * scale, 0.0, std::f64::consts::TAU);
        ctx.fill();
    } else {
        ctx.set_fill_style_str("rgba(8, 12, 20, 0.82)");
        ctx.set_stroke_style_str(color);
        ctx.set_line_width(1.8 * scale);
        ctx.begin_path();
        let _ = ctx.arc(head_x, head_y, head_r, 0.0, std::f64::consts::TAU);
        ctx.fill();
        ctx.stroke();

        // Visor mắt phát sáng đặc trưng từng loại lính
        let visor_col = match u.unit_type {
            UnitType::Engineer => "#facc15",
            UnitType::DarkRocketeer => "#fb923c",
            UnitType::LaserMarksman => "#e879f9",
            UnitType::SuperTitan => "#ef4444",
            UnitType::BehemothTitan => "#f59e0b",
            UnitType::Sage => "#fde047",
            _ => "#ffffff",
        };
        ctx.set_stroke_style_str(visor_col);
        ctx.set_line_width(1.4 * scale);
        ctx.begin_path();
        ctx.move_to(head_x + 0.8 * flip * scale, head_y - 0.8 * scale);
        ctx.line_to(head_x + 3.8 * flip * scale, head_y - 0.8 * scale);
        ctx.stroke();

        // Chi tiết mũ / sừng riêng
        if u.unit_type == UnitType::SuperTitan {
            // Cặp sừng chiến giáp trên đầu Siêu Titan
            ctx.set_stroke_style_str("#facc15");
            ctx.set_line_width(2.0);
            ctx.begin_path();
            ctx.move_to(head_x - 2.0, head_y - head_r + 1.0);
            ctx.line_to(head_x - 4.5, head_y - head_r - 5.5);
            ctx.move_to(head_x + 2.0, head_y - head_r + 1.0);
            ctx.line_to(head_x + 4.5, head_y - head_r - 5.5);
            ctx.stroke();
        } else if u.unit_type == UnitType::Rifleman {
            // Ăng-ten liên lạc nhỏ trên mũ Rifleman
            ctx.set_stroke_style_str("#94a3b8");
            ctx.set_line_width(1.2);
            ctx.begin_path();
            ctx.move_to(head_x - 2.5 * flip, head_y - 2.0);
            ctx.line_to(head_x - 3.5 * flip, head_y - 7.5);
            ctx.stroke();
        }
    }
    ctx.set_stroke_style_str(color);

    // 2.5. VŨ KHÍ CẦM TAY CHI TIẾT & TƯ THẾ (Pose)
    match u.unit_type {
        UnitType::Engineer => {
            if is_welding {
                let hand_x = shoulder_x + 9.0 * flip;
                let hand_y = shoulder_y + 4.0;

                ctx.set_stroke_style_str(color);
                ctx.set_line_width(1.8);
                ctx.begin_path();
                ctx.move_to(shoulder_x, shoulder_y);
                ctx.line_to(shoulder_x + 5.0 * flip, shoulder_y + 5.0);
                ctx.line_to(hand_x, hand_y);
                ctx.stroke();
                ctx.begin_path();
                ctx.move_to(shoulder_x, shoulder_y);
                ctx.line_to(shoulder_x + 2.0 * flip, shoulder_y + 6.0);
                ctx.line_to(hand_x - 1.0 * flip, hand_y + 3.0);
                ctx.stroke();

                ctx.set_fill_style_str("#475569");
                ctx.fill_rect(hand_x - 3.0 * flip, hand_y - 2.5, 7.0 * flip, 5.0);

                let nozzle_x = hand_x + 9.0 * flip;
                let nozzle_y = hand_y;
                ctx.set_stroke_style_str("#cbd5e1");
                ctx.set_line_width(2.0);
                ctx.begin_path();
                ctx.move_to(hand_x + 4.0 * flip, hand_y);
                ctx.line_to(nozzle_x, nozzle_y);
                ctx.stroke();

                ctx.set_stroke_style_str("#f59e0b");
                ctx.set_line_width(1.2);
                ctx.begin_path();
                ctx.move_to(hand_x - 3.0 * flip, hand_y + 1.5);
                ctx.quadratic_curve_to(
                    shoulder_x - 3.0 * flip,
                    shoulder_y + 9.0,
                    pelvis_x,
                    pelvis_y,
                );
                ctx.stroke();

                let seed = (game_time * 25.0).floor();
                ctx.set_stroke_style_str("#ffffff");
                ctx.set_line_width(1.2);
                for i in 0..4 {
                    let ang = ((seed * 1.7 + (i as f64) * 1.6).sin() * 1.2) - 0.2;
                    let len = 4.0 + ((seed * 2.3 + (i as f64)).cos().abs() * 5.0);
                    let sp_x = nozzle_x + ang.cos() * len * flip;
                    let sp_y = nozzle_y + ang.sin() * len;
                    ctx.begin_path();
                    ctx.move_to(nozzle_x, nozzle_y);
                    ctx.line_to(sp_x, sp_y);
                    ctx.stroke();
                }
                ctx.set_fill_style_str("#fef08a");
                ctx.begin_path();
                let _ = ctx.arc(nozzle_x, nozzle_y, 1.8, 0.0, std::f64::consts::TAU);
                ctx.fill();
            } else {
                let hand_x = shoulder_x + 6.0 * flip;
                let hand_y = shoulder_y + 6.0;

                ctx.set_stroke_style_str(color);
                ctx.set_line_width(1.8);
                ctx.begin_path();
                ctx.move_to(shoulder_x, shoulder_y);
                ctx.line_to(shoulder_x + 3.0 * flip, shoulder_y + 5.0);
                ctx.line_to(hand_x, hand_y);
                ctx.stroke();
                ctx.begin_path();
                ctx.move_to(shoulder_x, shoulder_y);
                ctx.line_to(shoulder_x - 3.0 * flip, shoulder_y + 6.0);
                ctx.line_to(shoulder_x - 4.5 * flip, shoulder_y + 11.0);
                ctx.stroke();

                ctx.set_fill_style_str("#475569");
                ctx.fill_rect(hand_x - 2.0 * flip, hand_y - 2.0, 5.0 * flip, 4.0);

                ctx.set_stroke_style_str("#cbd5e1");
                ctx.set_line_width(1.8);
                ctx.begin_path();
                ctx.move_to(hand_x + 3.0 * flip, hand_y);
                ctx.line_to(hand_x + 7.0 * flip, hand_y + 2.5);
                ctx.stroke();

                ctx.set_stroke_style_str("#f59e0b");
                ctx.set_line_width(1.2);
                ctx.begin_path();
                ctx.move_to(hand_x - 2.0 * flip, hand_y + 1.0);
                ctx.quadratic_curve_to(
                    shoulder_x - 2.0 * flip,
                    shoulder_y + 8.0,
                    pelvis_x,
                    pelvis_y,
                );
                ctx.stroke();
            }
        }
        UnitType::ShockTrooper => {
            let (ang, arm_x, arm_y) = if anim > 0.0 {
                if anim > 0.55 {
                    let p = (1.0 - anim) / 0.45;
                    let a = -1.9 + p * 0.4;
                    (a, shoulder_x + 2.0 * flip, shoulder_y - 7.0)
                } else {
                    let p = (0.55 - anim) / 0.55;
                    let a = -1.5 + p * 2.4;
                    (
                        a,
                        shoulder_x + (4.0 + p * 4.0) * flip,
                        shoulder_y - 3.0 + p * 7.0,
                    )
                }
            } else {
                (0.45, shoulder_x + 6.0 * flip, shoulder_y + 4.0)
            };

            ctx.set_stroke_style_str(color);
            ctx.set_line_width(2.0);
            ctx.begin_path();
            ctx.move_to(shoulder_x, shoulder_y);
            ctx.line_to(arm_x, arm_y);
            ctx.stroke();

            ctx.begin_path();
            ctx.move_to(shoulder_x, shoulder_y);
            ctx.line_to(shoulder_x - 4.0 * flip, shoulder_y + 4.0);
            ctx.line_to(shoulder_x - 6.0 * flip, shoulder_y + 8.0);
            ctx.stroke();

            let pommel_x = arm_x - ang.cos() * 5.0 * flip;
            let pommel_y = arm_y - ang.sin() * 5.0;
            ctx.set_stroke_style_str("#64748b");
            ctx.set_line_width(2.0);
            ctx.begin_path();
            ctx.move_to(pommel_x, pommel_y);
            ctx.line_to(arm_x, arm_y);
            ctx.stroke();

            ctx.set_fill_style_str("#94a3b8");
            ctx.begin_path();
            let _ = ctx.arc(pommel_x, pommel_y, 1.5, 0.0, std::f64::consts::TAU);
            ctx.fill();

            let g1_x = arm_x + ang.sin() * 4.0;
            let g1_y = arm_y - ang.cos() * 4.0 * flip;
            let g2_x = arm_x - ang.sin() * 4.0;
            let g2_y = arm_y + ang.cos() * 4.0 * flip;
            ctx.set_stroke_style_str("#38bdf8");
            ctx.set_line_width(2.2);
            ctx.begin_path();
            ctx.move_to(g1_x, g1_y);
            ctx.line_to(g2_x, g2_y);
            ctx.stroke();

            let tip_x = arm_x + ang.cos() * 19.0 * flip;
            let tip_y = arm_y + ang.sin() * 19.0;
            ctx.set_stroke_style_str("#38bdf8");
            ctx.set_line_width(3.0);
            ctx.begin_path();
            ctx.move_to(arm_x, arm_y);
            ctx.line_to(tip_x, tip_y);
            ctx.stroke();

            ctx.set_stroke_style_str("#ffffff");
            ctx.set_line_width(1.1);
            ctx.begin_path();
            ctx.move_to(arm_x, arm_y);
            ctx.line_to(tip_x, tip_y);
            ctx.stroke();
        }
        UnitType::Rifleman => {
            let recoil = if anim > 0.0 { anim * 2.5 } else { 0.0 };

            let hand_rear_x = shoulder_x + (3.0 - recoil) * flip;
            let hand_rear_y = shoulder_y + 3.0;
            let hand_front_x = shoulder_x + (9.0 - recoil) * flip;
            let hand_front_y = shoulder_y + 3.5;

            ctx.set_stroke_style_str(color);
            ctx.set_line_width(1.8);
            ctx.begin_path();
            ctx.move_to(shoulder_x, shoulder_y);
            ctx.line_to(hand_rear_x, hand_rear_y);
            ctx.stroke();

            ctx.begin_path();
            ctx.move_to(shoulder_x, shoulder_y);
            ctx.line_to(shoulder_x + 5.0 * flip, shoulder_y + 6.0);
            ctx.line_to(hand_front_x, hand_front_y);
            ctx.stroke();

            ctx.set_stroke_style_str("#475569");
            ctx.set_line_width(2.5);
            ctx.begin_path();
            ctx.move_to(hand_rear_x - 5.0 * flip, hand_rear_y + 1.0);
            ctx.line_to(hand_rear_x, hand_rear_y);
            ctx.stroke();

            ctx.set_fill_style_str("#334155");
            ctx.fill_rect(hand_rear_x - 1.0 * flip, hand_rear_y - 2.0, 7.0 * flip, 3.5);

            ctx.set_stroke_style_str("#94a3b8");
            ctx.set_line_width(1.5);
            ctx.begin_path();
            ctx.move_to(hand_rear_x + 1.0 * flip, hand_rear_y - 3.2);
            ctx.line_to(hand_rear_x + 5.5 * flip, hand_rear_y - 3.2);
            ctx.stroke();

            ctx.set_stroke_style_str("#64748b");
            ctx.set_line_width(2.0);
            ctx.begin_path();
            ctx.move_to(hand_rear_x + 2.5 * flip, hand_rear_y + 1.5);
            ctx.line_to(hand_rear_x + 4.0 * flip, hand_rear_y + 6.0);
            ctx.stroke();

            let barrel_tip_x = hand_front_x + 9.5 * flip;
            let barrel_tip_y = hand_front_y - 1.0;
            ctx.set_stroke_style_str("#94a3b8");
            ctx.set_line_width(2.0);
            ctx.begin_path();
            ctx.move_to(hand_front_x - 1.0 * flip, hand_front_y - 1.0);
            ctx.line_to(barrel_tip_x, barrel_tip_y);
            ctx.stroke();

            if anim > 0.65 {
                ctx.set_fill_style_str("#fef08a");
                ctx.begin_path();
                ctx.move_to(barrel_tip_x + 5.0 * flip, barrel_tip_y);
                ctx.line_to(barrel_tip_x, barrel_tip_y - 2.2);
                ctx.line_to(barrel_tip_x, barrel_tip_y + 2.2);
                ctx.close_path();
                ctx.fill();
            }
        }
        UnitType::Vanguard => {
            let shield_push = if anim > 0.0 { anim * 3.5 } else { 0.0 };
            let s_hand_x = shoulder_x + (8.0 + shield_push) * flip;
            let s_hand_y = shoulder_y + 1.0;

            ctx.set_stroke_style_str(color);
            ctx.set_line_width(2.0);
            ctx.begin_path();
            ctx.move_to(shoulder_x, shoulder_y);
            ctx.line_to(shoulder_x + 4.0 * flip, shoulder_y + 3.0);
            ctx.line_to(s_hand_x, s_hand_y);
            ctx.stroke();

            // Tấm khiên năng lượng vát cạnh lục giác
            ctx.set_fill_style_str("rgba(56, 189, 248, 0.32)");
            ctx.set_stroke_style_str("#38bdf8");
            ctx.set_line_width(2.2);
            ctx.begin_path();
            ctx.move_to(s_hand_x - 2.0 * flip, s_hand_y - 13.5);
            ctx.line_to(s_hand_x + 3.0 * flip, s_hand_y - 10.0);
            ctx.line_to(s_hand_x + 3.0 * flip, s_hand_y + 10.0);
            ctx.line_to(s_hand_x - 2.0 * flip, s_hand_y + 13.5);
            ctx.line_to(s_hand_x - 3.5 * flip, s_hand_y + 9.0);
            ctx.line_to(s_hand_x - 3.5 * flip, s_hand_y - 9.0);
            ctx.close_path();
            ctx.fill();
            ctx.stroke();

            ctx.set_stroke_style_str("#ffffff");
            ctx.set_line_width(1.2);
            ctx.begin_path();
            ctx.move_to(s_hand_x - 1.5 * flip, s_hand_y - 4.0);
            ctx.line_to(s_hand_x + 2.5 * flip, s_hand_y - 4.0);
            ctx.stroke();

            let spear_thrust = if anim > 0.0 { anim * 6.0 } else { 0.0 };
            let spear_tip_x = s_hand_x + (6.5 + spear_thrust) * flip;
            let spear_tip_y = s_hand_y + 7.0;

            ctx.set_stroke_style_str(color);
            ctx.set_line_width(1.8);
            ctx.begin_path();
            ctx.move_to(shoulder_x, shoulder_y);
            ctx.line_to(shoulder_x - 3.0 * flip, shoulder_y + 5.0);
            ctx.line_to(shoulder_x + 2.0 * flip, shoulder_y + 8.0);
            ctx.stroke();

            ctx.set_stroke_style_str("#94a3b8");
            ctx.set_line_width(2.0);
            ctx.begin_path();
            ctx.move_to(shoulder_x - 5.0 * flip, shoulder_y + 8.0);
            ctx.line_to(spear_tip_x, spear_tip_y);
            ctx.stroke();

            ctx.set_fill_style_str("#38bdf8");
            ctx.begin_path();
            ctx.move_to(spear_tip_x + 3.5 * flip, spear_tip_y);
            ctx.line_to(spear_tip_x, spear_tip_y - 2.2);
            ctx.line_to(spear_tip_x, spear_tip_y + 2.2);
            ctx.close_path();
            ctx.fill();
        }
        UnitType::LaserMarksman => {
            let hand_x = shoulder_x + 10.0 * flip;
            let hand_y = shoulder_y + 2.5;

            ctx.set_stroke_style_str(color);
            ctx.set_line_width(1.8);
            ctx.begin_path();
            ctx.move_to(shoulder_x, shoulder_y);
            ctx.line_to(shoulder_x + 4.0 * flip, shoulder_y + 4.0);
            ctx.line_to(hand_x, hand_y);
            ctx.stroke();

            // Dây cáp nối từ balo tụ điện tới súng
            ctx.set_stroke_style_str("#a855f7");
            ctx.set_line_width(1.1);
            ctx.begin_path();
            ctx.move_to(chest_x - 3.5 * flip, chest_y + 6.0);
            ctx.quadratic_curve_to(shoulder_x, shoulder_y + 7.0, hand_x - 3.0 * flip, hand_y + 2.0);
            ctx.stroke();

            ctx.set_fill_style_str("#3b0764");
            ctx.set_stroke_style_str("#c084fc");
            ctx.set_line_width(1.4);
            ctx.fill_rect(hand_x - 5.0 * flip, hand_y - 3.0, 8.0 * flip, 6.0);
            ctx.stroke_rect(hand_x - 5.0 * flip, hand_y - 3.0, 8.0 * flip, 6.0);

            let gun_tip_x = hand_x + 13.0 * flip;
            let gun_tip_y = hand_y - 0.5;
            ctx.set_stroke_style_str("#c084fc");
            ctx.set_line_width(2.5);
            ctx.begin_path();
            ctx.move_to(hand_x + 3.0 * flip, gun_tip_y);
            ctx.line_to(gun_tip_x, gun_tip_y);
            ctx.stroke();

            ctx.set_stroke_style_str("#e879f9");
            ctx.set_line_width(1.5);
            for i in 1..4 {
                let rx = hand_x + (3.0 + (i as f64) * 2.5) * flip;
                ctx.begin_path();
                ctx.move_to(rx, gun_tip_y - 2.5);
                ctx.line_to(rx, gun_tip_y + 2.5);
                ctx.stroke();
            }

            if let Some((target_x, target_y)) = u.last_attack_pos {
                let tx = target_x as f64;
                let ty = target_y as f64;
                let stacks = u.laser_stacks.min(25) as f64;
                let beam_width = 1.5 + stacks * 0.25;

                ctx.set_stroke_style_str("#c084fc");
                ctx.set_line_width(beam_width + 1.5);
                ctx.begin_path();
                ctx.move_to(gun_tip_x, gun_tip_y);
                ctx.line_to(tx, ty);
                ctx.stroke();

                ctx.set_stroke_style_str("#ffffff");
                ctx.set_line_width(beam_width * 0.6);
                ctx.begin_path();
                ctx.move_to(gun_tip_x, gun_tip_y);
                ctx.line_to(tx, ty);
                ctx.stroke();
            }
        }
        UnitType::DarkRocketeer => {
            let hand_x = shoulder_x + 7.0 * flip;
            let hand_y = shoulder_y + 2.0;

            ctx.set_stroke_style_str(color);
            ctx.set_line_width(1.8);
            ctx.begin_path();
            ctx.move_to(shoulder_x, shoulder_y);
            ctx.line_to(hand_x, hand_y);
            ctx.stroke();

            let launch_y = shoulder_y - 4.5;
            let back_x = shoulder_x - 9.5 * flip;
            let front_x = shoulder_x + 12.5 * flip;

            ctx.set_stroke_style_str("#ea580c");
            ctx.set_line_width(4.0);
            ctx.begin_path();
            ctx.move_to(back_x, launch_y);
            ctx.line_to(front_x, launch_y);
            ctx.stroke();

            ctx.set_stroke_style_str("#fdba74");
            ctx.set_line_width(1.2);
            ctx.begin_path();
            ctx.move_to(back_x + 3.0 * flip, launch_y - 1.5);
            ctx.line_to(front_x - 2.0 * flip, launch_y - 1.5);
            ctx.stroke();

            ctx.set_stroke_style_str("#c2410c");
            ctx.set_line_width(2.0);
            ctx.begin_path();
            ctx.move_to(back_x + 1.5 * flip, launch_y - 3.0);
            ctx.line_to(back_x - 2.5 * flip, launch_y - 4.2);
            ctx.line_to(back_x - 2.5 * flip, launch_y + 4.2);
            ctx.line_to(back_x + 1.5 * flip, launch_y + 3.0);
            ctx.stroke();

            ctx.set_fill_style_str("#ef4444");
            ctx.begin_path();
            ctx.move_to(front_x + 4.8 * flip, launch_y);
            ctx.line_to(front_x, launch_y - 3.2);
            ctx.line_to(front_x, launch_y + 3.2);
            ctx.close_path();
            ctx.fill();
        }
        UnitType::TaoistSwordmaster
        | UnitType::SwordmasterNascentSoul
        | UnitType::SwordmasterSpiritSevering
        | UnitType::SwordmasterTribulation => {
            let realm = u.unit_type.swordmaster_realm().unwrap_or(0);
            let blade_color = match realm {
                0 => "#38bdf8",
                1 => "#22d3ee",
                2 => "#facc15",
                _ => "#e879f9",
            };
            let hand_x = shoulder_x + 8.5 * flip;
            let hand_y = shoulder_y + 2.0;

            // Mũ đạo quan phân cấp rõ 4 cảnh giới
            if realm == 1 {
                // Nguyên Anh: Trâm ngọc lam phát sáng trên búi tóc
                ctx.set_stroke_style_str("#22d3ee");
                ctx.set_line_width(1.6);
                ctx.begin_path();
                ctx.move_to(head_x - 4.0 * flip, head_y - 5.0);
                ctx.line_to(head_x + 4.0 * flip, head_y - 5.0);
                ctx.stroke();
                ctx.set_fill_style_str("#a5f3fc");
                ctx.begin_path();
                let _ = ctx.arc(head_x, head_y - 5.8, 1.8, 0.0, std::f64::consts::TAU);
                ctx.fill();
            } else if realm == 2 {
                // Hóa Thần: Đạo quan vàng kim
                ctx.set_stroke_style_str("#facc15");
                ctx.set_line_width(1.8);
                ctx.begin_path();
                ctx.move_to(head_x - 4.0, head_y - 4.2);
                ctx.line_to(head_x - 1.5, head_y - 9.0);
                ctx.line_to(head_x + 1.5, head_y - 9.0);
                ctx.line_to(head_x + 4.0, head_y - 4.2);
                ctx.stroke();
            } else if realm >= 3 {
                // Độ Kiếp: Vương miện lôi kiếp 3 chấu + hào quang sau gáy
                ctx.set_stroke_style_str("#e879f9");
                ctx.set_line_width(1.8);
                ctx.begin_path();
                ctx.move_to(head_x - 4.5, head_y - 4.0);
                ctx.line_to(head_x - 5.5, head_y - 9.0);
                ctx.line_to(head_x - 1.8, head_y - 6.0);
                ctx.line_to(head_x, head_y - 10.5);
                ctx.line_to(head_x + 1.8, head_y - 6.0);
                ctx.line_to(head_x + 5.5, head_y - 9.0);
                ctx.line_to(head_x + 4.5, head_y - 4.0);
                ctx.stroke();
            }

            // Tay trước cầm cổ kiếm
            ctx.set_stroke_style_str(color);
            ctx.set_line_width(1.8 * scale);
            ctx.begin_path();
            ctx.move_to(shoulder_x, shoulder_y);
            ctx.line_to(hand_x, hand_y);
            ctx.stroke();

            // Lưỡi kiếm cầm tay nâng cấp theo cảnh giới
            let sw_len = 14.0 + (realm as f64) * 1.5;
            let sw_tip_x = hand_x + sw_len * flip;
            let sw_tip_y = hand_y - 6.5 - (realm as f64) * 0.5;
            ctx.set_stroke_style_str(blade_color);
            ctx.set_line_width(2.2 + (realm as f64) * 0.35);
            ctx.begin_path();
            ctx.move_to(hand_x, hand_y);
            ctx.line_to(sw_tip_x, sw_tip_y);
            ctx.stroke();

            // Sống kiếm trắng
            ctx.set_stroke_style_str("#ffffff");
            ctx.set_line_width(0.9);
            ctx.begin_path();
            ctx.move_to(hand_x, hand_y);
            ctx.line_to(sw_tip_x, sw_tip_y);
            ctx.stroke();

            // Chắn kiếm chữ thập vàng
            ctx.set_stroke_style_str("#facc15");
            ctx.set_line_width(2.0);
            ctx.begin_path();
            ctx.move_to(hand_x - 2.2 * flip, hand_y - 2.2);
            ctx.line_to(hand_x + 2.2 * flip, hand_y + 2.2);
            ctx.stroke();

            // Tay sau kết kiếm quyết
            ctx.set_stroke_style_str(color);
            ctx.set_line_width(1.8 * scale);
            ctx.begin_path();
            ctx.move_to(shoulder_x, shoulder_y);
            ctx.line_to(shoulder_x - 5.0 * flip, shoulder_y + 3.0);
            ctx.line_to(shoulder_x - 8.5 * flip, shoulder_y - 2.5);
            ctx.stroke();

            // Các phi kiếm lơ lửng phía sau lưng (khi vẽ trực tiếp không qua atlas)
            let swords_count = u.flying_swords.min(10) as usize;
            for i in 0..swords_count {
                let arc_offset = ((i as f64) - (swords_count as f64 - 1.0) * 0.5) * 4.5;
                let sw_x = shoulder_x - (9.0 + (i as f64) * 1.2) * flip;
                let sw_y = shoulder_y - 12.0 + arc_offset;

                ctx.set_stroke_style_str(blade_color);
                ctx.set_line_width(2.0);
                ctx.begin_path();
                ctx.move_to(sw_x, sw_y);
                ctx.line_to(sw_x + 11.0 * flip, sw_y - 4.5);
                ctx.stroke();

                ctx.set_stroke_style_str("#facc15");
                ctx.set_line_width(1.5);
                ctx.begin_path();
                ctx.move_to(sw_x - 1.0 * flip, sw_y + 1.0);
                ctx.line_to(sw_x + 1.0 * flip, sw_y - 1.0);
                ctx.stroke();
            }
        }
        UnitType::VoidWarlock | UnitType::ForbiddenWarlock | UnitType::Sage => {
            let is_forbidden = u.unit_type == UnitType::ForbiddenWarlock;
            let is_sage = u.unit_type == UnitType::Sage;

            if is_sage {
                // Vòng Thánh Quang Nhật Nguyệt kép sau lưng đầu Hiền Giả
                ctx.set_stroke_style_str("#38bdf8");
                ctx.set_line_width(2.0);
                ctx.begin_path();
                let _ = ctx.arc(head_x, head_y - 3.0, 9.5, std::f64::consts::PI * 0.9, std::f64::consts::TAU + 0.3);
                ctx.stroke();
                ctx.set_stroke_style_str("#fde047");
                ctx.set_line_width(1.3);
                ctx.begin_path();
                let _ = ctx.arc(head_x, head_y - 3.0, 6.8, std::f64::consts::PI, 0.0);
                ctx.stroke();
                ctx.set_fill_style_str("#fef08a");
                ctx.begin_path();
                let _ = ctx.arc(head_x, head_y - 12.5, 2.2, 0.0, std::f64::consts::TAU);
                ctx.fill();
            } else if is_forbidden {
                // Vương miện sừng cong Cấm Chú Pháp Sư + ấn ký huyết nguyệt
                ctx.set_stroke_style_str("#f43f5e");
                ctx.set_line_width(2.0);
                ctx.begin_path();
                ctx.move_to(head_x - 3.5, head_y - 4.0);
                ctx.quadratic_curve_to(head_x - 7.5, head_y - 8.0, head_x - 5.5, head_y - 12.5);
                ctx.move_to(head_x + 3.5, head_y - 4.0);
                ctx.quadratic_curve_to(head_x + 7.5, head_y - 8.0, head_x + 5.5, head_y - 12.5);
                ctx.stroke();
            }

            let staff_lift = if anim > 0.0 { anim * 4.5 } else { 0.0 };
            let hand_x = shoulder_x + 7.5 * flip;
            let hand_y = shoulder_y - 2.0 - staff_lift;

            ctx.set_stroke_style_str(color);
            ctx.set_line_width(1.8 * scale);
            ctx.begin_path();
            ctx.move_to(shoulder_x, shoulder_y);
            ctx.line_to(hand_x, hand_y);
            ctx.stroke();

            ctx.begin_path();
            ctx.move_to(shoulder_x, shoulder_y);
            ctx.line_to(shoulder_x - 4.5 * flip, shoulder_y + 5.0);
            ctx.stroke();

            let staff_top_x = hand_x + 2.5 * flip;
            let staff_top_y = hand_y - (if is_sage || is_forbidden { 18.0 } else { 16.0 });
            let staff_bot_x = hand_x - 2.0 * flip;
            let staff_bot_y = hand_y + 13.0;
            ctx.set_stroke_style_str(if is_sage {
                "#0284c7"
            } else if is_forbidden {
                "#be123c"
            } else {
                "#7e22ce"
            });
            ctx.set_line_width(if is_sage || is_forbidden { 2.6 } else { 2.2 });
            ctx.begin_path();
            ctx.move_to(staff_bot_x, staff_bot_y);
            ctx.line_to(staff_top_x, staff_top_y);
            ctx.stroke();

            // Đầu trượng tinh xảo hơn cho từng bậc
            ctx.set_stroke_style_str(if is_sage {
                "#38bdf8"
            } else if is_forbidden {
                "#f43f5e"
            } else {
                "#c084fc"
            });
            ctx.set_line_width(1.9);
            ctx.begin_path();
            let orb_r = if is_sage { 7.2 } else if is_forbidden { 6.2 } else { 4.5 };
            let _ = ctx.arc(
                staff_top_x,
                staff_top_y,
                orb_r,
                if is_sage { 0.0 } else { -std::f64::consts::FRAC_PI_2 - 0.35 },
                if is_sage {
                    std::f64::consts::TAU
                } else {
                    std::f64::consts::FRAC_PI_2 + 0.35
                },
            );
            ctx.stroke();

            if is_forbidden {
                // Gai phụ đầu trượng huyết nguyệt
                ctx.set_stroke_style_str("#e879f9");
                ctx.set_line_width(1.3);
                ctx.begin_path();
                ctx.move_to(staff_top_x, staff_top_y - 8.5);
                ctx.line_to(staff_top_x, staff_top_y - 5.5);
                ctx.stroke();
            }

            ctx.set_fill_style_str(if is_sage {
                "#fde047"
            } else if is_forbidden {
                "#fb7185"
            } else {
                "#e879f9"
            });
            ctx.begin_path();
            ctx.move_to(staff_top_x, staff_top_y - 3.8);
            ctx.line_to(staff_top_x + 2.8 * flip, staff_top_y);
            ctx.line_to(staff_top_x, staff_top_y + 3.8);
            ctx.line_to(staff_top_x - 2.8 * flip, staff_top_y);
            ctx.close_path();
            ctx.fill();
        }
        UnitType::BehemothTitan | UnitType::SuperTitan => {
            let is_super = u.unit_type == UnitType::SuperTitan;
            let (arm_ang, hand_x, hand_y) = if anim > 0.0 {
                if anim > 0.5 {
                    let p = (1.0 - anim) / 0.5;
                    (
                        -1.8 + p * 0.3,
                        shoulder_x + 3.0 * scale * flip,
                        shoulder_y - 8.0 * scale,
                    )
                } else {
                    let p = (0.5 - anim) / 0.5;
                    (
                        -1.5 + p * 2.3,
                        shoulder_x + (5.0 + p * 5.0) * scale * flip,
                        shoulder_y - 2.0 * scale + p * 8.0 * scale,
                    )
                }
            } else {
                (
                    0.3,
                    shoulder_x + 8.0 * scale * flip,
                    shoulder_y + 4.0 * scale,
                )
            };

            // Tay sau giương giữ thế
            ctx.set_stroke_style_str(color);
            ctx.set_line_width(2.6 * scale);
            ctx.begin_path();
            ctx.move_to(shoulder_x, shoulder_y);
            ctx.line_to(shoulder_x - 4.5 * scale * flip, shoulder_y + 5.5 * scale);
            ctx.stroke();

            // Tay cầm búa cơ bắp
            ctx.set_line_width(3.2 * scale);
            ctx.begin_path();
            ctx.move_to(shoulder_x, shoulder_y);
            ctx.line_to(hand_x, hand_y);
            ctx.stroke();

            // Cán búa dài
            let club_head_x = hand_x + arm_ang.cos() * 16.0 * scale * flip;
            let club_head_y = hand_y + arm_ang.sin() * 16.0 * scale;
            ctx.set_stroke_style_str(if is_super { "#b91c1c" } else { "#92400e" });
            ctx.set_line_width(3.6 * scale);
            ctx.begin_path();
            ctx.move_to(
                hand_x - arm_ang.cos() * 5.5 * scale * flip,
                hand_y - arm_ang.sin() * 5.5 * scale,
            );
            ctx.line_to(club_head_x, club_head_y);
            ctx.stroke();

            // Đầu búa chiến bọc thép đa lớp (có lõi phản lực dung nham cho SuperTitan)
            ctx.set_fill_style_str(if is_super { "#7f1d1d" } else { "#78350f" });
            ctx.set_stroke_style_str(if is_super { "#f97316" } else { "#f59e0b" });
            ctx.set_line_width(1.8 * scale);
            ctx.fill_rect(
                club_head_x - 5.5 * scale,
                club_head_y - 5.5 * scale,
                11.0 * scale,
                11.0 * scale,
            );
            ctx.stroke_rect(
                club_head_x - 5.5 * scale,
                club_head_y - 5.5 * scale,
                11.0 * scale,
                11.0 * scale,
            );

            if is_super {
                ctx.set_fill_style_str("#fde047");
                ctx.begin_path();
                let _ = ctx.arc(club_head_x, club_head_y, 2.4 * scale, 0.0, std::f64::consts::TAU);
                ctx.fill();
            }

            // Gai nhọn 2 bên đầu búa
            ctx.set_stroke_style_str(if is_super { "#facc15" } else { "#d97706" });
            ctx.set_line_width(2.0 * scale);
            ctx.begin_path();
            ctx.move_to(club_head_x, club_head_y - 7.8 * scale);
            ctx.line_to(club_head_x, club_head_y + 7.8 * scale);
            ctx.stroke();
        }
        UnitType::AcidBaneling | UnitType::BroodQueen => {}
    }

    ctx.restore();
}
