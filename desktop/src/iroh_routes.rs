use std::sync::{Weak, Arc};
use crux_core::effects::{EffectRouter, Routes};
use crux_core::effects::routes::Serialized;
use crux_core::bridge::BincodeFfiFormat;

#[derive(Clone)]
pub struct EffectRoutes {
    pub serialized: Arc<Serialized<shared::App, Self, BincodeFfiFormat>>,
}

impl Routes<shared::App> for EffectRoutes {
    fn new(router: Weak<EffectRouter<shared::App, Self>>) -> Self {
        Self {
            serialized: Arc::new(Serialized::new(router)),
        }
    }
}
