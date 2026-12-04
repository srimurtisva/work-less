//! This file is meant for testing the ability of crux core to run with a native rust shell like iced or egui.
//!
//! We will use 'iced' as a target for this test.
//! Iced is very similar to crux so we will try to match parts of both of them.
//! We want the test to be small so we do not use the real iced. That means this test does not guarantee that the real iced app will work rather it is a fast way to check the expected requraments.

use crux_core::Core;
use crux_core::effects::{EffectRouter, Routes};
use p2p::iroh_handler::SyncShell;
use shared::{App, Effect, Event};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use tokio::time::timeout;
use tokio_stream::StreamExt;
use std::sync::{Arc, Weak};
use std::time::Duration;
use tokio_stream::wrappers::UnboundedReceiverStream;


#[derive(Clone)]
pub struct EffectRoutes {
    pub sync_shell: Arc<SyncShell>,
}

impl Routes<App> for EffectRoutes {
    fn new(_router: Weak<EffectRouter<App, Self>>) -> Self {
        Self {
            sync_shell: Arc::new(SyncShell::new()),
        }
    }
}

enum Message {
    Start,
    Render,
}

/// The data model of an iced app
struct Gui_model {
    /// Gui model owns the core of the crux app
    /// Here we have to choose the proper level of the core. We do not need the binary surface. We need the surface that is compatible with rust types.
    pub router: Arc<EffectRouter<App, EffectRoutes>>,
    render_rx: UnboundedReceiver<()>,
}

/// We combine iced methods in the model impl for convinience
impl Gui_model {
    /// Initialization of the gui model
    pub fn boot() -> Self {
        let (render_tx, render_rx) = unbounded_channel();

        let router = EffectRouter::new(Core::<App>::new(), |routes: EffectRoutes| {
            move |effect| match effect {
                crate::Effect::Iroh(request) => {
                    routes.sync_shell.process_request(request);
                }
                crate::Effect::Render(mut request) => {
                    render_tx.send(()).ok();
                    request.resolve(()).ok();
                }
            }
        });

        Self { router , render_rx}
    }

    /// Check what gui can see from the core
    pub fn view(&self) {
        let view_model = self.router.view();
        println!(" ++++++ View is running ++++++");
        println!("Status is {}", view_model.p2p.status_text);
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Start => {
                let event = Event::P2p(p2p::Event::Failed("Nothing happend. We are just testing.".to_string()));
                self.router.update(event);
            }
            Message::Render => {}
        }
    }
}

/// Check wather the app starts properly
#[tokio::test]
async fn core_starts() {
    init_log();

    let model = Gui_model::boot();
    // TODO: assert!(model.router.view().is_some());
}

/// Check what we can see from the core.
/// If we can see someting than it works
#[tokio::test]
async fn gui_views_core() {
    init_log();

    let model = Gui_model::boot();

    model.view();
}

/// Check the interaction with the core.
/// Looking at the model before and after the update should be enough for understanding of the process of interaction.
#[tokio::test]
async fn gui_updates_core() {
    init_log();

    let mut model = Gui_model::boot();

    // We look at the model before the update
    model.view();

    model.update(Message::Start);
    // assert!(model.render_rx.try_recv().is_ok());

    //We look at the model after update
    model.view();
}

#[tokio::test]
async fn gui_updates_core_and_renders() {
    init_log();
    let mut model = Gui_model::boot();

    model.update(Message::Start);

    let rx = model.render_rx;

    // Симулируем подписку iced: ждём сигнал рендера
    let mut stream = UnboundedReceiverStream::new(rx);
    let render_signal = timeout(Duration::from_secs(1), stream.next())
        .await
        .expect("render signal should arrive within 1s")
        .expect("render channel should not be closed");

    // Сигнал пришёл — iced бы вызвал update(Message::Render)
    // model.update(Message::Render);
    // model.view();
}

fn init_log() {
    /* let _ = tracing_subscriber::fmt()
        .with_env_filter("p2p=trace,shared=trace")
        .try_init(); */
}
