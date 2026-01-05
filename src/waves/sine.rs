use crate::waves::WaveSeed;
use crate::waves::error::WaveError;
use crate::waves::model::WaveGenerator;
use log::{debug, info};
use std::time::Instant;

pub struct SineWave {
    start_instant: Option<Instant>,
    seed: WaveSeed,
}

impl From<WaveSeed> for SineWave {
    fn from(seed: WaveSeed) -> Self {
        Self {
            start_instant: None,
            seed,
        }
    }
}

impl WaveGenerator for SineWave {
    fn start(&mut self) -> Result<(), WaveError> {
        debug!("starting sine wave generator");
        match self.start_instant {
            Some(_) => Err(WaveError::AlreadyStarted),
            None => {
                self.start_instant = Some(Instant::now());
                Ok(())
            }
        }
    }

    fn sample(&self) -> Result<f64, WaveError> {
        if self.start_instant.is_none() {
            return Err(WaveError::NotStarted);
        }
        let start = self.start_instant.unwrap();

        // y(t) = A*sin(2*pi*f*t + p)
        // where:
        //  A = amplitude
        //  t = time in seconds
        //  f = cycles per second
        //  p = phase in radians

        let t = Instant::now().duration_since(start).as_secs_f64();
        Ok(self.seed.amplitude * (2.0 * std::f64::consts::PI * self.seed.frequency_hz * t).sin())
    }

    fn halt(&mut self) {
        debug!("halting sine wave generator");
        self.start_instant = None;
    }
}
