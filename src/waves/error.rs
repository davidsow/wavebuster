use thiserror::Error;

#[derive(Error, Debug)]
pub enum WaveError {
    #[error("Undefined behavior in wave generation")]
    Undefined,

    #[error("Tried to start a wave generator that was already running")]
    AlreadyStarted,

    #[error("Tried to sample a wave generator that was not running")]
    NotStarted,
}
