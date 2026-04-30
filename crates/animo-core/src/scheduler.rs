use std::sync::Arc;

use tokio::sync::{OwnedSemaphorePermit, Semaphore, TryAcquireError};

use crate::AnimoError;

#[derive(Clone)]
pub struct Scheduler {
    speech_requests: Arc<Semaphore>,
    speech_inferences: Arc<Semaphore>,
}

impl Scheduler {
    pub fn new(max_speech_requests: usize, max_speech_inferences: usize) -> Self {
        Self {
            speech_requests: Arc::new(Semaphore::new(max_speech_requests.max(1))),
            speech_inferences: Arc::new(Semaphore::new(max_speech_inferences.max(1))),
        }
    }

    pub fn try_acquire_speech_request(&self) -> Result<OwnedSemaphorePermit, AnimoError> {
        self.speech_requests
            .clone()
            .try_acquire_owned()
            .map_err(map_capacity_error)
    }

    pub fn try_acquire_speech_inference(&self) -> Result<OwnedSemaphorePermit, AnimoError> {
        self.speech_inferences
            .clone()
            .try_acquire_owned()
            .map_err(map_capacity_error)
    }
}

fn map_capacity_error(_: TryAcquireError) -> AnimoError {
    AnimoError::Overloaded
}
