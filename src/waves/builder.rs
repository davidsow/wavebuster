use crate::waves::error::WaveError;
use crate::waves::{SineWave, WaveGenerator, WaveSeed};

#[derive(Debug, Clone, Default)]
pub struct WaveBuilder {
    frequency_hz: Option<f64>,
    amplitude: Option<f64>,
    seed: Option<WaveSeed>,
}

impl WaveBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn frequency_hz(self, frequency: f64) -> Self {
        let mut new = self.clone();
        new.frequency_hz = Some(frequency);
        new
    }

    pub fn amplitude(self, amplitude: f64) -> Self {
        let mut new = self.clone();
        new.amplitude = Some(amplitude);
        new
    }

    pub fn seed(self, seed: WaveSeed) -> Self {
        let mut new = self.clone();
        new.seed = Some(seed);
        new
    }

    pub fn build<G: WaveGenerator + From<WaveSeed>>(self) -> G {
        match self.seed {
            Some(seed) => seed.into(),
            None => WaveSeed {
                frequency_hz: self.frequency_hz.unwrap_or(1.0),
                amplitude: self.amplitude.unwrap_or(1.0),
            }
            .into(),
        }
    }
}
