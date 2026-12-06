pub mod buildings;
pub mod combat;
pub mod commands;
pub mod economy;
pub mod hud_input;
pub mod input;
pub mod units;

#[cfg(test)]
mod tests;

pub use buildings::*;
pub use combat::*;
pub use commands::*;
pub use economy::*;
pub use hud_input::*;
pub use input::*;
pub use units::*;

use crate::components::Team;
use crate::GameEngine;

pub fn advance_sim_accumulator(engine: &mut GameEngine, delta_sec: f32) -> usize {
    const FIXED_TIMESTEP: f32 = 1.0 / 60.0;
    const MAX_SUB_STEPS: usize = 12;
    let speed = engine.settings.game_speed.clamp(1.0, 2.0);
    engine.sim_accumulator += delta_sec * speed;

    let mut sub_steps = 0;
    while engine.sim_accumulator >= FIXED_TIMESTEP && sub_steps < MAX_SUB_STEPS {
        step(engine, FIXED_TIMESTEP);
        engine.sim_accumulator -= FIXED_TIMESTEP;
        sub_steps += 1;
    }
    if sub_steps == MAX_SUB_STEPS {
        engine.sim_accumulator = 0.0;
    }
    sub_steps
}

pub fn step(engine: &mut GameEngine, dt: f32) {
    // 1. Xử lý các lệnh từ React
    if !engine.is_headless {
        process_commands(engine);
    }

    if engine.is_paused || engine.game_over {
        engine.sim_accumulator = 0.0;
        return;
    }

    let dt = if engine.is_headless { dt } else { dt.min(0.05) };
    engine.game_time += dt;

    // Lưu vị trí trước đó của đơn vị lính & công trình di động phục vụ nội suy khung hình (Frame Interpolation)
    for u in &mut engine.units {
        u.prev_x = u.x;
        u.prev_y = u.y;
    }
    for b in &mut engine.buildings {
        b.prev_x = b.x;
        b.prev_y = b.y;
    }

    // 2. Di chuyển Camera bằng phím WASD / Mũi tên và Edge Scrolling (giữ tốc độ camera theo thời gian thực)
    if !engine.is_headless {
        let speed = engine.settings.game_speed.clamp(1.0, 2.0);
        update_camera(engine, dt / speed);
    }

    // 3. Cập nhật Kinh tế tự nhiên & Đo tốc độ thu nhập
    update_economy(engine, dt);

    // 4. Cập nhật Tiến trình Nghiên cứu Cây Công Nghệ
    update_tech_research(engine, dt);

    // 5. Cập nhật Đơn vị Lính (Di chuyển, Khai mỏ, Tấn công mép nhà, Attack-Move)
    update_units(engine, dt);

    // 6. Cập nhật Công trình (Xây dựng, Huấn luyện lính, Tháp pháo bắn)
    update_buildings(engine, dt);

    // 6.5. Cập nhật Vòng ma thuật của VoidWarlock
    update_magic_circles(engine, dt);

    // 7. Cập nhật Đạn & Tia Laser (sát thương đơn vị & công trình)
    update_projectiles(engine, dt);

    // 8. Cập nhật Hiệu ứng Chữ nổi (Floating numbers), Hạt (Particles), Rung chấn Camera & Fog
    if !engine.is_headless {
        update_floating_texts(engine, dt);
        engine.fog.update_timer += dt;
        if engine.fog.update_timer >= 0.05 {
            engine.fog.update_timer = 0.0;
            update_fog(engine);
        }

        // Cập nhật hệ thống hạt (Particles) & Sóng xung kích (Shockwaves)
        for p in &mut engine.particles {
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vx *= 0.94;
            p.vy *= 0.94;
            p.lifetime -= dt;
        }
        engine.particles.retain(|p| p.lifetime > 0.0);

        for sw in &mut engine.shockwaves {
            sw.lifetime -= dt;
        }
        engine.shockwaves.retain(|sw| sw.lifetime > 0.0);

        for ci in &mut engine.click_indicators {
            ci.lifetime -= dt;
        }
        engine.click_indicators.retain(|ci| ci.lifetime > 0.0);

        // Giảm thời gian chớp sáng trúng đòn (Hit Flash)
        for u in &mut engine.units {
            if u.hit_flash_timer > 0.0 {
                u.hit_flash_timer = (u.hit_flash_timer - dt).max(0.0);
            }
        }
        for b in &mut engine.buildings {
            if b.hit_flash_timer > 0.0 {
                b.hit_flash_timer = (b.hit_flash_timer - dt).max(0.0);
            }
        }
    }

    // 10. Cập nhật AI Đối thủ (kinh tế + điều quân càn quét nhà)
    engine.ai_think_timer += dt;
    if engine.ai_think_timer >= 0.5 {
        let elapsed = engine.ai_think_timer;
        engine.ai_think_timer = 0.0;
        crate::ai::update_ai_with_dt(engine, elapsed);
    }

    // 10.5 Cập nhật Chế độ Tự Động (Auto-Play) cho tất cả team có autoplay bật
    for i in 0..crate::components::MAX_PLAYERS {
        let team = Team::from_index(i);
        if engine.is_slot_active(team) && engine.team_autoplay(team).config.enabled {
            crate::autoplay::update_team_autoplay(engine, team, dt);
        }
    }

    // 11. Kiểm tra Điều kiện Thắng / Thua
    check_game_over(engine);

    // 12. Bắn sự kiện định kỳ đồng bộ về React
    if !engine.is_headless {
        engine.sync_timer += dt;
        if engine.sync_timer >= 0.1 {
            engine.sync_timer = 0.0;
            send_sync_event(engine);
        }
    }
}
