use crate::waves::WaveGenerator;
use prometheus::Encoder;
use std::io::Write;
use std::net::TcpListener;

pub struct MetricSource {
    pub source: Box<dyn WaveGenerator>,
    pub port: u16,
}

impl MetricsEmitter for MetricSource {
    fn attach(&mut self, source: Box<dyn WaveGenerator>) {
        self.source = source;
    }

    fn serve(self, metric_name: &str) -> ! {
        let met =
            prometheus::register_gauge!(format!("wavebuster_{}", metric_name), "Kleo is very cool")
                .unwrap();
        let encoder = prometheus::TextEncoder::new();
        let mut buffer = Vec::new();

        let listener = TcpListener::bind(format!("127.0.0.1:{}", self.port)).unwrap();

        loop {
            for stream_res in listener.incoming() {
                let mut stream = stream_res.unwrap();
                let samp = self.source.sample().expect("owch");
                met.set(samp);
                //println!("{}", graph_linear(samp, 30));
                let families = prometheus::gather();
                encoder.encode(&families, &mut buffer).unwrap();
                let metric_str = format!("{}", String::from_utf8(buffer.clone()).unwrap());

                let status_line = "HTTP/1.1 200 OK";
                let ctype = "Content-Type: text/plain";
                let clen = format!("Content-Length: {}", metric_str.len());
                let response = format!(
                    "{}\r\n{}\r\n{}\r\n\r\n{}",
                    status_line,
                    ctype,
                    clen,
                    metric_str
                );

                stream.write_all(response.as_bytes()).unwrap();
                buffer.clear();
            }
        }
    }
}

pub trait MetricsEmitter {
    fn attach(&mut self, source: Box<dyn WaveGenerator>);
    fn serve(self, metric_name: &str) -> !;
}

fn graph_linear(samp: f64, width: i8) -> String {
    let samp_norm = (samp + 1.0) / 2.0;
    let level = (width as f64 * samp_norm) as i8;
    let mut line = String::new();
    for i in 0..width {
        if i == level {
            line.push('#');
        } else {
            line.push('.');
        }
    }
    line
}
