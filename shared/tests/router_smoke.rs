// shared/tests/router_smoke.rs
use shared::{CoreFfi, Event};
use p2p::Event as P2pEvent;

#[tokio::test]
async fn connect_event_reaches_worker() {
    // Инициализируем tracing, чтобы видеть логи SyncShell.
    let _ = tracing_subscriber::fmt()
        .with_env_filter("p2p=trace,shared=trace")
        .try_init();

    let core_ffi = CoreFfi::new();

    // Даём SyncShell время на bootstrap endpoint'а.
    tokio::time::sleep(std::time::Duration::from_secs(3)).await;

    let event = Event::P2p(P2pEvent::Connect("test-ticket".to_string()));
    let bytes = bincode::serialize(&event).unwrap();
    let _effects = core_ffi.update(&bytes);

    tokio::time::sleep(std::time::Duration::from_millis(200)).await;

    let _view_bytes = core_ffi.view();

    // Не даём SyncShell дропнуться внутри async-контекста.
    std::mem::forget(core_ffi);
}
