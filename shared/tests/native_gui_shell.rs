//! This file is meant for testing the ability of crux core to run with a native rust shell like iced or egui.
//!
//! We will use 'iced' as a target for this test.
//! Iced is very similar to crux so we will try to match parts of both of them.
//! We want the test to be small so we do not use the real iced. That means this test does not guarantee that the real iced app will work rather it is a fast way to check the expected requraments.

use crux_core::Core;
use crux_core::effects::{EffectRouter, Routes};
use p2p::iroh_capability::NetworkResolution;
use p2p::iroh_capability::NetworkResolver;
use p2p::iroh_handler::NetworkShell;
use shared::{Effect, Event, ViewModel, WorkLessCore};
use std::sync::{Arc, Weak};
use std::time::Duration;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use tokio::time::timeout;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::UnboundedReceiverStream;

#[derive(Clone)]
pub struct EffectRoutes {
    pub network_shell: Arc<NetworkShell>,
}

impl Routes<WorkLessCore> for EffectRoutes {
    fn new(router: Weak<EffectRouter<WorkLessCore, Self>>) -> Self {
        let resolver: Arc<dyn NetworkResolver> = Arc::new(RouterResolver::new(router.clone()));
        Self {
            network_shell: Arc::new(NetworkShell::new(resolver)),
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
            NetworkResolution::Broadcast {
                mut request,
                output,
            } => {
                if let Err(error) = router.resolve_request(&mut request, output) {
                    tracing::error!("Failed to resolve Broadcast request: {error}");
                };
            }
        }
    }
}

#[derive(Debug)]
enum Message {
    Start,
}

/// The data model of an iced app
struct GuiModel {
    /// Gui model owns the core of the crux app
    /// Here we have to choose the proper level of the core. We do not need the binary surface. We need the surface that is compatible with rust types.
    pub router: Arc<EffectRouter<WorkLessCore, EffectRoutes>>,
    render_rx: Option<UnboundedReceiver<()>>,
}

/// We combine iced methods in the model impl for convinience
impl GuiModel {
    /// Initialization of the gui model
    pub fn boot() -> Self {
        let (render_tx, render_rx) = unbounded_channel();

        let router = EffectRouter::new(Core::<WorkLessCore>::new(), |routes: EffectRoutes| {
            move |effect| {
                tracing::trace!("Effect: {:?}", effect);
                match effect {
                    crate::Effect::NetworkStart(request) => {
                        let request = p2p::iroh_capability::NetworkRequest::Start(request);
                        routes.network_shell.process_request(request);
                    }
                    crate::Effect::Render(mut request) => {
                        render_tx.send(()).ok();
                        request.resolve(()).ok();
                    }
                }
            }
        });

        let render_rx = Some(render_rx);
        Self { router, render_rx }
    }

    /// Check what gui can see from the core
    pub fn view(&self) -> ViewModel {
        let view_model = self.router.view();
        println!(" ++++++ View is running ++++++");
        println!("Network started: {}", view_model.network_started);

        view_model
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Start => {
                let event = Event::StartNetwork;
                tracing::info!("Sending event from test GUI to the core: {:?}", event);
                self.router.update(event);
            }
        }
    }
}

/// Check wather the app starts properly
#[tokio::test]
async fn core_starts() {
    init_log();

    let _model = GuiModel::boot();
    // TODO: assert!(model.router.view().is_some());
}

/// Check what we can see from the core.
/// If we can see someting than it works
#[tokio::test]
async fn gui_views_core() {
    init_log();

    let model = GuiModel::boot();

    model.view();
}

/// Check the interaction with the core.
/// Looking at the model before and after the update should be enough for understanding of the process of interaction.
#[tokio::test]
async fn gui_updates_core() {
    init_log();

    let mut model = GuiModel::boot();

    // We look at the model before the update
    assert!(!model.view().network_started);

    model.update(Message::Start);
    // assert!(model.render_rx.try_recv().is_ok());

    //We look at the model after update
    // assert!(model.view().network_started);
}

#[tokio::test]
async fn gui_updates_core_and_renders() {
    init_log();
    let mut model = GuiModel::boot();

    model.update(Message::Start);

    tracing::info!("Starting to wait for the response....");

    if let Some(rx) = model.render_rx.take() {
        // Симулируем подписку iced: ждём сигнал рендера
        let mut stream = UnboundedReceiverStream::new(rx);
        let signal = timeout(Duration::from_secs(4), stream.next())
            .await
            .expect("Timed out waiting for render.");

        assert!(signal.is_some(), "render channel was closed");
        assert!(model.view().network_started);
    } else {
        tracing::error!("There is no channel");
    };
    // Сигнал пришёл — iced бы вызвал update(Message::Render)
    // model.update(Message::Render);
    // model.view();
}

fn init_log() {
    let _ = tracing_subscriber::fmt()
        // .with_env_filter("p2p=trace,shared=trace")
        .try_init();
}
