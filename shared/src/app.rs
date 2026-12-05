use crux_core::{App, Command};
use facet::Facet;
use p2p::iroh_capability::{
    NetworkError, Start,
};
use serde::{Deserialize, Serialize};
pub mod crdt;

#[derive(Default)]
pub struct WorkLessCore {
    crdt: crdt::App,
    p2p: p2p::App,
}

#[derive(Facet, Serialize, Deserialize, Clone, Debug)]
#[repr(C)]
pub enum Event {
    StartNetwork,
    NetworkStartFinished(Result<(), NetworkError>),
    Crdt(crdt::Event),
    P2p(p2p::Event),
}

#[derive(Default, Debug)]
pub struct Model {
    pub crdt: crdt::Model,
    pub p2p: p2p::Model,
    pub network_started: bool,
}

#[derive(Facet, Serialize, Deserialize, Clone, Default)]
pub struct ViewModel {
    pub crdt: crdt::ViewModel,
    pub p2p: p2p::ViewModel,
    pub network_started: bool,
}

use crux_core::macros::effect;
use crux_core::render::{RenderOperation, render};

// use crate::Effect::NetworkStart;
#[effect(facet_typegen)]
#[derive(Debug)]
pub enum Effect {
    Render(RenderOperation),
    NetworkStart(Start),
}

impl crux_core::App for WorkLessCore {
    type Event = Event;
    type Model = Model;
    type ViewModel = ViewModel;
    type Effect = Effect;

    fn update(&self, app_event: Event, model: &mut Model) -> Command<Effect, Event> {
        tracing::trace!("Event: {:?}", app_event);
        match app_event {
            Event::Crdt(event) => self.event_crdt(model, event),

            Event::P2p(p2p::Event::DataReceived(data)) => self.event_data_received(model, data),

            Event::P2p(p2p::Event::PeerJoined(peer)) => self.event_peer_joined(model, peer),

            Event::P2p(event) => self
                .p2p
                .update(event, &mut model.p2p)
                .map_event(Event::P2p)
                .map_effect(Effect::from),

            Event::StartNetwork => Command::request_from_shell(p2p::iroh_capability::Start {})
                .then_send(Event::NetworkStartFinished),
            Event::NetworkStartFinished(Ok(())) => {
                println!("++++____)))))(((()))========  NETWORK HAS STARTED!!!!! ++=======");
                model.network_started = true;
                render()
            }
            Event::NetworkStartFinished(Err(error)) => {
                tracing::error!("Failed to start networl shell. {:?}", error);
                println!("1111111122222444=====  NETWORK HAS Failed!!!!! )999888888888");
                render()
            }
        }
    }

    fn view(&self, model: &Model) -> ViewModel {
        let crdt = self.crdt.view(&model.crdt);
        let p2p = self.p2p.view(&model.p2p);
        let network_started = model.network_started;
        ViewModel {
            crdt,
            p2p,
            network_started,
        }
    }
}

impl WorkLessCore {
    fn event_crdt(&self, model: &mut Model, event: crdt::Event) -> Command<Effect, Event> {
        let crdt_cmd = self
            .crdt
            .update(event, &mut model.crdt)
            .map_event(Event::Crdt)
            .map_effect(Effect::from);

        let snapshot = model.crdt.export_snapshot();

        let p2p_cmd = self
            .p2p
            .update(p2p::Event::Broadcast(snapshot), &mut model.p2p)
            .map_event(Event::P2p)
            .map_effect(Effect::from);

        Command::all(vec![crdt_cmd, p2p_cmd, render()])
    }

    fn event_data_received(&self, model: &mut Model, data: Vec<u8>) -> Command<Effect, Event> {
        let p2p_cmd = self
            .p2p
            .update(p2p::Event::DataReceived(data.clone()), &mut model.p2p)
            .map_event(Event::P2p)
            .map_effect(Effect::from);

        let crdt_cmd = self
            .crdt
            .update(crdt::Event::Import(data), &mut model.crdt)
            .map_event(Event::Crdt)
            .map_effect(Effect::from);

        Command::all(vec![p2p_cmd, crdt_cmd, render()])
    }

    fn event_peer_joined(&self, model: &mut Model, peer: String) -> Command<Effect, Event> {
        let p2p_cmd = self
            .p2p
            .update(p2p::Event::PeerJoined(peer), &mut model.p2p)
            .map_event(Event::P2p)
            .map_effect(Effect::from);

        let snapshot = model.crdt.export_snapshot();
        let broadcast_cmd = self
            .p2p
            .update(p2p::Event::Broadcast(snapshot), &mut model.p2p)
            .map_event(Event::P2p)
            .map_effect(Effect::from);

        Command::all(vec![p2p_cmd, broadcast_cmd, render()])
    }
}

impl From<crdt::Effect> for Effect {
    fn from(crdt::Effect::Render(r): crdt::Effect) -> Self {
        Effect::Render(r)
    }
}

impl From<p2p::Effect> for Effect {
    fn from(p2p::Effect::Render(r): p2p::Effect) -> Self {
        Effect::Render(r)
    }
}
