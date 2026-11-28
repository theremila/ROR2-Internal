use hudhook::imgui::{Context, Io, Ui};
use hudhook::windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use hudhook::{BeforeWndProc, ImguiRenderLoop, MessageFilter, RenderContext};

use crate::core::config;
use crate::features::FeatureManager;
use crate::game::runtime::GameRuntime;
use crate::game::state::GameState;
use crate::hook::input::InputHandler;
use crate::ui;

#[derive(Default)]
pub struct RenderLoop {
    runtime: GameRuntime,
    state: GameState,
    features: FeatureManager,
    input: InputHandler,
}

impl RenderLoop {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ImguiRenderLoop for RenderLoop {
    fn initialize<'a>(
        &'a mut self,
        ctx: &mut Context,
        _render_context: &'a mut dyn RenderContext,
    ) {
        ui::setup_style(ctx);
        self.runtime.ensure_initialized();
    }

    fn before_render<'a>(
        &'a mut self,
        ctx: &mut Context,
        _render_context: &'a mut dyn RenderContext,
    ) {
        if self.input.take_menu_toggle() {
            let mut cfg = config::global().write();
            cfg.menu_open = !cfg.menu_open;
        }
        ctx.io_mut().mouse_draw_cursor = config::global().read().menu_open;
    }

    fn render(&mut self, ui_ctx: &mut Ui) {
        self.runtime.ensure_initialized();
        crate::hook::gameplay::ensure_installed(&self.runtime);

        let cfg = config::global().read().clone();
        self.state.update(&self.runtime, &cfg);

        let local_obj = self.state.local_player.map(|p| p.body_object).unwrap_or(0);
        crate::hook::gameplay::sync_context(local_obj, &self.state.friendlies, &self.state.enemies);

        self.features.tick(&cfg, &self.runtime, &self.state);
        self.features.render(ui_ctx, &cfg, &self.state);

        ui::render(ui_ctx);
    }

    fn before_wnd_proc(
        &self,
        hwnd: HWND,
        umsg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> BeforeWndProc {
        self.input.on_wnd_proc(hwnd, umsg, wparam, lparam)
    }

    fn message_filter(&self, _io: &Io) -> MessageFilter {
        InputHandler::message_filter(config::global().read().menu_open)
    }
}
