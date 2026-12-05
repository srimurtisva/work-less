// shared/src/ffi.rs
#![allow(clippy::used_underscore_items)]

use crux_core::bridge::BincodeFfiFormat;
use crux_core::effects::{EffectRouter, Routes, routes::Serialized};
use crux_core::{Core, bridge::EffectId, macros::effect, render::RenderOperation};
use p2p::iroh_capability::{NetworkResolution, NetworkResolver, Start};
use p2p::iroh_handler::NetworkShell;
use std::sync::{Arc, Weak};
// use crate::
use crate::WorkLessCore;

#[effect(facet_typegen)]
pub enum Effect {
    Render(RenderOperation),
    NetworkStart(Start),
}

impl From<crate::Effect> for Effect {
    fn from(effect: crate::Effect) -> Self {
        match effect {
            crate::Effect::Render(request) => Self::Render(request),
            crate::Effect::NetworkStart(request) => Self::NetworkStart(request),
        }
    }
}

#[boltffi::export]
pub trait CruxShell: Send + Sync {
    /// Called when any effects resulting from an asynchronous process
    /// need processing by the shell.
    ///
    /// The bytes are a serialized vector of requests.
    fn process_effects(&self, bytes: Vec<u8>);
}

#[derive(Clone)]
pub struct EffectRoutes {
    pub serialized: Arc<Serialized<WorkLessCore, Self, BincodeFfiFormat>>,
    pub sync_shell: Arc<NetworkShell>,
}

impl Routes<WorkLessCore> for EffectRoutes {
    fn new(router: Weak<EffectRouter<WorkLessCore, Self>>) -> Self {
        let resolver: Arc<dyn NetworkResolver> = Arc::new(RouterResolver::new(router.clone()));
        Self {
            serialized: Arc::new(Serialized::new(router.clone())),
            sync_shell: Arc::new(NetworkShell::new(resolver)),
        }
    }
}
pub struct RouterResolver {
    router: Weak<EffectRouter<WorkLessCore, EffectRoutes>>,
}

impl RouterResolver {
    fn new(router: Weak<EffectRouter<WorkLessCore, EffectRoutes>>) -> Self {
        Self { router }
    }
}
use crux_core::effects::ResolveSink;
impl NetworkResolver for RouterResolver {
    fn resolve(&self, resolution: NetworkResolution) {
        let Some(router) = self.router.upgrade() else {
            tracing::error!("EffectRouter was dropped.");
            return;
        };
        match resolution {
            NetworkResolution::Start {
                mut request,
                output,
            } => {
                if let Err(error) = router.resolve_request(&mut request, output) {
                    tracing::error!("Failed to resolve Start request: {error}");
                };
            }
            NetworkResolution::Connect {
                mut request,
                output,
            } => {
                if let Err(error) = router.resolve_request(&mut request, output) {
                    tracing::error!("Failed to resolve Connect request: {error}");
                };
            }
            NetworkResolution::Broadcast {mut  request, output } => {
                if let Err(error) = router.resolve_request(&mut request, output) {
                    tracing::error!("Failed to resolve Broadcast request: {error}");
                };
            },
        }
    }
}


/// The main interface used by the shell
// #[boltffi::export]
pub struct CoreFfi {
    pub router: Arc<EffectRouter<WorkLessCore, EffectRoutes>>,
}


#[boltffi::export]
impl CoreFfi {
    #[must_use]
    pub fn new(shell: Arc<dyn CruxShell>) -> Self {
        let router = EffectRouter::new(Core::<WorkLessCore>::new(), |routes: EffectRoutes| {
            let shell = shell.clone();

            move |effect| match effect {
                crate::Effect::NetworkStart(request) => {
                    let request = p2p::iroh_capability::NetworkRequest::Start(request);
                    routes.sync_shell.process_request(request);
                }
                effect => {
                    let serialized_effect = Effect::from(effect);

                    let bytes = routes
                        .serialized
                        .serialize(serialized_effect)
                        .expect("serialized effect request should encode");

                    shell.process_effects(bytes);
                }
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
        self.router
            .routes
            .serialized
            .update(data)
            .expect("event should deserialize");

        Vec::new()
    }

    #[must_use]
    pub fn resolve(&self, effect_id: u32, data: &[u8]) -> Vec<u8> {
        self.router
            .routes
            .serialized
            .resolve(EffectId(effect_id), data)
            .expect("failed to resolve effect");
        Vec::new()
    }

    /// Get the current `ViewModel`.
    /// # Panics
    /// If the view cannot be serialized.
    /// In production you should handle the error properly.
    #[must_use]
    pub fn view(&self) -> Vec<u8> {
        self.router
            .routes
            .serialized
            .view()
            .expect("view model should serialize")
        // let view_model = self.router.view();
        // bincode::serialize(&view_model).unwrap()
    }

    // /// Шелл вызывает этот метод, когда `Render`-эффект выполнен.
    // /// `id` — это `EffectId`, извлечённый из байтов.
    // pub fn resolve_render(&self, id: u32, data: &[u8]) -> Result<(), String> {
    //     let effect_id = EffectId(id);
    //     self.router
    //         .routes
    //         .serialized
    //         .resolve(effect_id, data)
    //         .map_err(|e| format!("{e:?}"))
    // }
}
