use std::{
    path::PathBuf,
    sync::{Arc, Mutex, mpsc},
    thread,
};

use crate::{error::RipgrepError, processor::Processor};

pub fn spawn_workers(
    processor: Arc<dyn Processor>,
    rcv_job: Arc<Mutex<mpsc::Receiver<PathBuf>>>,
    snd_err: mpsc::Sender<RipgrepError>,
) {
    thread::spawn(move || {
        loop {
            let path = {
                let rcv = rcv_job.lock().unwrap();
                rcv.recv()
            };

            match (path) {
                Ok(path) => {
                    if let Err(e) = processor.process(&path) {
                        let _ = snd_err.send(e);
                    }
                }
                Err(_) => break,
            }
        }
    });
}
