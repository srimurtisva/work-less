use std::sync::Arc;

use crate::{
    iroh_capability::{NetworkError, NetworkRequest, NetworkResolution, NetworkResolver}, node_identity::NodeIdentityManager,
};
use iroh::endpoint::presets;

pub struct Worker {
    resolver: Arc<dyn NetworkResolver>,
    endpoint: Option<iroh::Endpoint>,
    router: Option<iroh::protocol::Router>,
}

impl Worker {
    pub async fn new(resolver: Arc<dyn NetworkResolver>) -> Self {
        Self {
            endpoint: None,
            router: None,
            resolver,
        }
    }

    pub async fn handle_command(&mut self, cmd: NetworkRequest) {
        match cmd {
            NetworkRequest::Connect(_request) => {
                tracing::error!("Connect network request is not implemented yet.");
            }
            NetworkRequest::Broadcast(_request) => {
                tracing::error!("Broadcast network request is not implemented yet.");
            }
            NetworkRequest::Start(request) => {
                tracing::info!("Starting to resolve reqest");
                let output: Result<(), NetworkError> = self.start().await;
                self.resolver.resolve(NetworkResolution::Start { request, output });
            }
        }
    }

    pub async fn start(&mut self) -> Result<(), NetworkError> {
        let key = NodeIdentityManager::auto().acquire_identity().key;
        tracing::info!("Starting iroh endpoint");
        if let Ok(endpoint) = bind_endpoint(key).await {
            let  builder = iroh::protocol::Router::builder(endpoint.clone());
            let router = builder.spawn();

            self.router = Some(router);
            self.endpoint = Some(endpoint);

            Ok(())
        } else {
            Err(NetworkError::FailedToStart)
        }
    }
}

/// Bind iroh endpoint with the given secret key.
pub(crate) async fn bind_endpoint(
    key: iroh::SecretKey,
) -> Result<iroh::Endpoint, iroh::endpoint::BindError> {
    tracing::trace!("SyncShell: starting to bind endpoint");

    let dht = iroh_mainline_address_lookup::DhtAddressLookup::builder();
    let mdns = iroh_mdns_address_lookup::MdnsAddressLookup::builder();

    iroh::Endpoint::builder(presets::N0)
        .secret_key(key)
        .address_lookup(dht)
        .address_lookup(mdns)
        .bind()
        .await
}
