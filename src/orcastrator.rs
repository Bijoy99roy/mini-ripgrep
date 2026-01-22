use std::{
    path::PathBuf,
    sync::{Arc, Mutex, mpsc},
};

use anyhow::{Context, Result};

use crate::{processor::Processor, workers::spawn_workers};

pub fn orcastrate(
    files: Vec<PathBuf>,
    processor: Arc<dyn Processor>,
    workers: usize,
) -> Result<()> {
    let (snd_job, rcv_job) = mpsc::channel();
    let (snd_err, rcv_err) = mpsc::channel();
    let rcv_job = Arc::new(Mutex::new(rcv_job));

    for _ in 0..workers {
        spawn_workers(processor.clone(), rcv_job.clone(), snd_err.clone());
    }

    for file in files {
        snd_job.send(file).context("Failed to dispatch job")?;
    }

    drop(snd_job);
    drop(snd_err);

    for err in rcv_err {
        eprintln!("Error: {err}")
    }

    Ok(())
}
