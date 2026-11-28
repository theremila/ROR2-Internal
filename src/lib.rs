pub mod core;
pub mod features;
pub mod game;
pub mod hook;
pub mod memory;
pub mod mono;
pub mod ui;
pub mod unity;

use hudhook::hooks::dx11::ImguiDx11Hooks;

hudhook::hudhook!(ImguiDx11Hooks, hook::RenderLoop::new());
