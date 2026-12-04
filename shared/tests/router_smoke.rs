// shared/tests/router_smoke.rs
use p2p::Event as P2pEvent;
use shared::{CoreFfi, Event};
use std::sync::Arc;

#[tokio::test]
async fn connect_event_reaches_worker() {
    // Инициализируем tracing, чтобы видеть логи SyncShell.
    let _ = tracing_subscriber::fmt()
        .with_env_filter("p2p=trace,shared=trace")
        .try_init();

    pub struct MyShell;

    impl shared::ffi::CruxShell for MyShell {
        fn process_effects(&self, bytes: Vec<u8>) {
            println!("Received {} bytes", bytes.len());
        }
    }

    let core_ffi = CoreFfi::new(Arc::new(MyShell));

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
