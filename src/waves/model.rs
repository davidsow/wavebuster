use crate::waves::error::WaveError;
use log::debug;
use std::time::Instant;

#[derive(Debug, Clone, Default)]
pub struct WaveSeed {
    pub frequency_hz: f64,
    pub amplitude: f64,
}

pub trait WaveGenerator {
    fn start(&mut self) -> Result<(), WaveError>;
    fn sample(&self) -> Result<f64, WaveError>;
    fn reset(&mut self) -> Option<WaveError> {
        debug!("wave generator reset requested");
        self.halt();
        self.start().err()
    }
    fn halt(&mut self);
}
