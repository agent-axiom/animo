use std::sync::Arc;

use animo_inference::TtsEngine;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

#[derive(Clone)]
pub struct EngineRuntime {
    engine: Arc<dyn TtsEngine>,
    gate: Arc<Semaphore>,
}

impl EngineRuntime {
    pub fn new(engine: Arc<dyn TtsEngine>) -> Self {
        Self {
            engine,
            gate: Arc::new(Semaphore::new(1)),
        }
    }

    pub fn engine(&self) -> Arc<dyn TtsEngine> {
        Arc::clone(&self.engine)
    }

    pub async fn acquire_execution(&self) -> OwnedSemaphorePermit {
        self.gate
            .clone()
            .acquire_owned()
            .await
            .expect("model execution semaphore closed")
    }
}
