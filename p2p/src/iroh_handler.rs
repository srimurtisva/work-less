use std::rc::Weak;

use crux_core::{
    Request, effects::{EffectRouter, ParkedEffectId, ResolveSink},
};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use crate::{
    
    iroh_capability::{IrohOperation, IrohOperationDone},
};

pub struct SyncShell {
    // core: Arc<Core
    cmd_tx: UnboundedSender<Request<IrohOperation>>,
    // router: Weak<EffectRouter<App, Self>>,
}

impl SyncShell {
    pub fn new() -> Self {
        let (cmd_tx, mut cmd_rx) = unbounded_channel::<Request<IrohOperation>>();

        std::thread::spawn(move || {
            // Здесь позже будет инициализация endpoint, gossip и т.д.
            while let Some(mut cmd) = cmd_rx.blocking_recv() {
                tracing::info!("Sync shell: Iroh Operation");
                let _ = cmd.resolve(IrohOperationDone::Connected(
                    crate::iroh_capability::IrohConnected {
                        public_key: "".to_string(),
                    },
                ));
                // match cmd {
                //     IrohCommand::Connect(mut req) => {
                //         tracing::info!("Worker: Connect {:?}", req.operation);
                //         // ЗАГЛУШКА
                //         let _ = req.resolve(IrohConnected {
                //             public_key: "stub-peer".to_string(),
                //         });
                //     }
                //     IrohCommand::Broadcast(mut req) => {
                //         tracing::info!("Worker: Broadcast {:?}", req.operation);
                //         let _ = req.resolve(IrohBroadcasted);
                //     }
                // }
            }
        });

        Self { cmd_tx ,/* router */}
    }

    fn send(&self, cmd: Request<IrohOperation>) {
        if self.cmd_tx.send(cmd).is_err() {
            tracing::error!("IrohWorker: воркер недоступен");
        }
    }

    pub fn process_request(&self, request: Request<IrohOperation>) {
        self.send(request);
    }
}

/* impl ResolveSink<IrohOperation> for SyncShell {
    fn resolve_request(
        &self,
        request: &mut Request<IrohOperation>,
        output: IrohOperationDone,
    ) -> Result<(), crux_core::ResolveError> {
        request.resolve(output)
    }
} */

// pub trait SyncResolver: Send + Sync {
//     fn resolve(&self, id: ParkedEffectId, output: SyncOutput);
// }
