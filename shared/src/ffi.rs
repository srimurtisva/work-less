// shared/src/ffi.rs
#![allow(clippy::used_underscore_items)]

use crux_core::{
    Core,
    bridge::EffectId,
};
use p2p::iroh_handler::SyncShell;

use crate::{App, Effect};

/// The main interface used by the shell
pub struct CoreFfi {
    router: Arc<EffectRouter<App, AppRoutes>>,
}

impl Default for CoreFfi {
    fn default() -> Self {
        Self::new()
    }
}

#[boltffi::export]
impl CoreFfi {
    #[must_use]
    pub fn new() -> Self {
        let router = EffectRouter::new(Core::<App>::new(), |routes: AppRoutes| {
            move |effect| match effect {
                Effect::Render(_) => {
                    if let Ok(bytes) = routes.serialized.serialize(effect) {
                        tracing::info!("Render effect serialized: {} bytes", bytes.len());
                    } else {
                        tracing::error!("Error serializing Render effect");
                    };
                }
                Effect::Iroh(request) => {
                    routes.sync_shell.process_request(request);
                },
            }
        });
        Self { router }
    }

    /// Send an event to the app and return the effects.
    /// # Panics
    /// If the event cannot be deserialized.
    /// In production you should handle the error properly.
    #[must_use]
    pub fn update(&self, data: &[u8]) -> Vec<u8> {
        let event: crate::Event = bincode::deserialize(data).unwrap();
        self.router.update(event);

        
        Vec::new()
        // match self.core.update(data, &mut effects) {
        //     Ok(()) => effects,
        //     Err(e) => panic!("{e}"),
        // }
    }

    /// Get the current `ViewModel`.
    /// # Panics
    /// If the view cannot be serialized.
    /// In production you should handle the error properly.
    #[must_use]
    pub fn view(&self) -> Vec<u8> {
        let view_model = self.router.view();
        bincode::serialize(&view_model).unwrap()
    }

    /// Шелл вызывает этот метод, когда `Render`-эффект выполнен.
    /// `id` — это `EffectId`, извлечённый из байтов.
    pub fn resolve_render(&self, id: u32, data: &[u8]) -> Result<(), String> {
        let effect_id = EffectId(id);
        self.router
            .routes
            .serialized
            .resolve(effect_id, data)
            .map_err(|e| format!("{e:?}"))
    }
}

use crux_core::bridge::BincodeFfiFormat;
use crux_core::effects::{EffectRouter, Routes, routes::Serialized};
use std::sync::{Arc, Weak};

#[derive(Clone)]
pub struct AppRoutes {
    pub serialized: Arc<Serialized<App, Self, BincodeFfiFormat>>,
    pub sync_shell: Arc<SyncShell>,
}

impl Routes<App> for AppRoutes {
    fn new(router: Weak<EffectRouter<App, Self>>) -> Self {
        Self {
            serialized: Arc::new(Serialized::new(router.clone())),
            sync_shell: Arc::new(SyncShell::new()),
        }
    }
}
