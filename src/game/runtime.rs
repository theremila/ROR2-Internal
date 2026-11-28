use crate::game::entities::LocalPlayerPtrs;
use crate::game::sdk::Ror2Sdk;
use crate::mono::MonoApi;

pub struct GameRuntime {
    mono: Option<MonoApi>,
    mono_attached: bool,
    sdk: Option<Ror2Sdk>,
}

impl GameRuntime {
    pub fn new() -> Self {
        Self {
            mono: None,
            mono_attached: false,
            sdk: None,
        }
    }

    pub fn ensure_initialized(&mut self) {
        if self.mono.is_none() {
            self.mono = MonoApi::load();
        }
        let Some(mono) = &self.mono else {
            return;
        };
        if !self.mono_attached {
            self.mono_attached = !mono.attach_current_thread().is_null();
        }
        if self.mono_attached && self.sdk.is_none() {
            self.sdk = Ror2Sdk::resolve(mono);
        }
    }

    pub fn mono(&self) -> Option<&MonoApi> {
        self.mono.as_ref()
    }

    pub fn sdk(&self) -> Option<&Ror2Sdk> {
        self.sdk.as_ref()
    }

    pub fn local_player(&self) -> Option<LocalPlayerPtrs> {
        self.sdk.as_ref()?.local_player(self.mono.as_ref()?)
    }
}

impl Default for GameRuntime {
    fn default() -> Self {
        Self::new()
    }
}
