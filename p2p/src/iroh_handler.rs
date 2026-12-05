//! # Networking shell
//! This is the entrance to the all iroh interaction.
//!
//! In this file shell starts a channel between syncronouse shell intarface and the background thread for communication.
use std::sync::Arc;

use crate::iroh_capability::{NetworkRequest, NetworkResolver};
use tokio::{
    runtime::Runtime,
    sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
};

mod worker;

/// Network shell
pub struct NetworkShell {
    /// Commands Sender to the background thread
    cmd_tx: UnboundedSender<NetworkRequest>,
}

impl NetworkShell {
    pub fn new(resolver: Arc<dyn NetworkResolver>) -> Self {
        // Channel between the shell and the background tasks
        let (cmd_tx, cmd_rx) = unbounded_channel::<NetworkRequest>();

        spawn_thread(cmd_rx, resolver);

        Self { cmd_tx }
    }

    fn send(&self, cmd: NetworkRequest) {
        if self.cmd_tx.send(cmd).is_err() {
            tracing::error!("NetworkShell: Background worker is not availible.");
        }
    }

    pub fn process_request(&self, request: NetworkRequest) {
        tracing::trace!(
            "Request to process received by the network shell: {:?}",
            request
        );
        self.send(request);
    }
}

fn spawn_thread(cmd_rx: UnboundedReceiver<NetworkRequest>, resolver: Arc<dyn NetworkResolver>) {
    std::thread::spawn(move || {
        let rt = Runtime::new().expect("Unable to create a runtime.");

        rt.block_on(go(cmd_rx, resolver));
    });
}

async fn go(mut cmd_rx: UnboundedReceiver<NetworkRequest>, resolver: Arc<dyn NetworkResolver>) {
    let mut worker = worker::Worker::new(resolver).await;
    // Commands receiving loop
    while let Some(cmd) = cmd_rx.recv().await {
        tracing::trace!("Network command received: {:?}", cmd);

        worker.handle_command(cmd).await;
    }
}
