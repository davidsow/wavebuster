use crate::metrics::{MetricSource, MetricsEmitter};
use crate::waves::model::WaveGenerator;
use crate::waves::{SineWave, WaveBuilder, WaveSeed};

mod metrics;
mod waves;

fn main() {
    env_logger::init();
    let seed = WaveSeed {
        frequency_hz: 0.25,
        amplitude: 1.0,
    };
    let mut wave: SineWave = WaveBuilder::new().seed(seed).build();
    wave.start().expect("how");

    let emitter = MetricSource {
        source: Box::new(wave),
        port: 9190,
    };

    emitter.serve("sine");
}
