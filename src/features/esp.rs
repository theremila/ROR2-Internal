use hudhook::imgui::Ui;

use crate::core::config::{Config, EspCategory};
use crate::core::constants::colors;
use crate::game::entities::WorldMarker;
use crate::game::state::GameState;
use crate::ui::render::DrawUtil;
use crate::unity::CameraState;

pub fn render(ui: &Ui, cfg: &Config, state: &GameState) {
    let Some(cam) = state.camera else {
        return;
    };

    let screen = ui.io().display_size;
    let draw = DrawUtil::background(ui);
    let max_dist = cfg.esp.max_distance;

    if cfg.esp.enemies.any() {
        let cat = &cfg.esp.enemies;
        let tracer_col = cat.tracer_color();

        for enemy in &state.enemies {
            if enemy.distance > max_dist {
                continue;
            }
            let Some(feet) = cam.world_to_screen(enemy.position, screen) else {
                continue;
            };

            if cat.tracers {
                draw.tracer(screen, feet, tracer_col, 1.0);
            }

            if cat.esp {
                let head = cam
                    .world_to_screen(enemy.position.add_y(2.0), screen)
                    .unwrap_or([feet[0], feet[1] - 32.0]);
                let h = (feet[1] - head[1]).abs().clamp(14.0, 260.0);
                let w = h * 0.55;
                let min = [feet[0] - w * 0.5, feet[1] - h];
                let max = [feet[0] + w * 0.5, feet[1]];

                draw.rect(min, max, cat.color, 1.2);
                draw.health_bar(min, h, enemy.health / enemy.max_health.max(1.0));
                draw.text_outlined(
                    [min[0], max[1] + 2.0],
                    colors::TEXT,
                    &format!("{:.0}m", enemy.distance),
                );
            }
        }
    }

    draw_markers(&draw, &cam, screen, max_dist, &cfg.esp.chests, "Chest", &state.chests);
    draw_markers(&draw, &cam, screen, max_dist, &cfg.esp.printers, "Printer", &state.printers);
    draw_markers(&draw, &cam, screen, max_dist, &cfg.esp.scrappers, "Scrapper", &state.scrappers);
    draw_markers(&draw, &cam, screen, max_dist, &cfg.esp.barrels, "Barrel", &state.barrels);
    draw_markers(&draw, &cam, screen, max_dist, &cfg.esp.drones, "Drone", &state.drones);
    draw_markers(&draw, &cam, screen, max_dist, &cfg.esp.shrines, "Shrine", &state.shrines);
    draw_markers(&draw, &cam, screen, max_dist, &cfg.esp.lunar, "Lunar", &state.lunar);
    draw_markers(&draw, &cam, screen, max_dist, &cfg.esp.items, "Item", &state.items);

    if let Some(tp) = state.teleporter {
        draw_markers(&draw, &cam, screen, max_dist, &cfg.esp.teleporter, "Teleporter", &[tp]);
    }
}

fn draw_markers(
    draw: &DrawUtil<'_>,
    cam: &CameraState,
    screen: [f32; 2],
    max_dist: f32,
    cat: &EspCategory,
    label: &str,
    markers: &[WorldMarker],
) {
    if !cat.any() {
        return;
    }

    let tracer_col = cat.tracer_color();
    for m in markers {
        if m.distance > max_dist {
            continue;
        }
        let Some(pos) = cam.world_to_screen(m.position, screen) else {
            continue;
        };

        if cat.tracers {
            draw.tracer(screen, pos, tracer_col, 1.0);
        }

        if cat.esp {
            let top = cam
                .world_to_screen(m.position.add_y(1.2), screen)
                .unwrap_or([pos[0], pos[1] - 18.0]);
            let size = (pos[1] - top[1]).abs().clamp(10.0, 110.0);
            let min = [pos[0] - size * 0.6, pos[1] - size];
            let max = [pos[0] + size * 0.6, pos[1]];

            draw.rect(min, max, cat.color, 1.2);
            draw.text_outlined(
                [min[0], min[1] - 14.0],
                cat.color,
                &format!("{label} {:.0}m", m.distance),
            );
        }
    }
}
