use iroh::endpoint::presets;

/// Bind iroh endpoint with the given secret key.
pub(crate) async fn bind_endpoint(
    key: iroh::SecretKey,
) -> Result<iroh::Endpoint, iroh::endpoint::BindError> {
    tracing::trace!("SyncShell: starting to bind endpoint");

    let dht = iroh_mainline_address_lookup::DhtAddressLookup::builder();
    let mdns = iroh_mdns_address_lookup::MdnsAddressLookup::builder();

    let endpoint = iroh::Endpoint::builder(presets::N0)
        .secret_key(key)
        .address_lookup(dht)
        .address_lookup(mdns)
        .bind()
        .await;

    endpoint
}
