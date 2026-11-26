use super::domain::TaskType;
use super::state::SharedEngine;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{Mutex, mpsc::Receiver};
use tokio::task::JoinHandle;

pub type SharedRx = Arc<Mutex<Receiver<String>>>;

pub async fn run_workers(rx: &SharedRx, engine: &SharedEngine) {
    for worker_id in 1..=2 {
        let rx_clone = Arc::clone(rx);
        let engine_clone = engine.clone();

        tokio::spawn(async move { worker(worker_id, rx_clone, engine_clone).await });
    }
}

async fn worker(worker_id: usize, rx: SharedRx, engine: SharedEngine) {
    loop {
        let task_id = {
            let mut guard = rx.lock().await;
            guard.recv().await
        };

        let Some(task_id) = task_id else {
            break;
        };

        let task_type = match engine.claim_task(&task_id).await {
            Ok(t) => t,
            Err(err) => {
                println!("[Worker {worker_id}] Skipping task {task_id}: {err}");
                continue;
            }
        };

        println!("[Worker {worker_id}] Starting to process task '{task_id}'...");

        let outcome = match task_type {
            TaskType::IoBound {
                url,
                simulated_delay_ms,
            } => {
                let checksum = cal_io_bound_checksum(&url, simulated_delay_ms).await;
                if checksum == 0 {
                    Err("Computation error: Invalid hash (checksum == 0)".to_string())
                } else {
                    Ok((format!("Finished downloading content from: {url}"), checksum))
                }
            }
            TaskType::CpuBound {
                payload_size,
                complexity,
            } => match cal_cpu_bound_checksum(payload_size, complexity).await {
                Ok(checksum) => Ok((
                    format!("Finished computing {payload_size} elements"),
                    checksum,
                )),
                Err(err) => Err(format!("CPU worker thread error: {err}")),
            },
        };

        if let Err(e) = engine.finish_task(&task_id, outcome).await {
            println!("[Worker {worker_id}] Error updating task {task_id}: {e}");
        } else {
            println!("[Worker {worker_id}] Finished updating task '{task_id}'.");
        }
    }
}

pub fn logger(engine: &SharedEngine) -> JoinHandle<()> {
    let engine_clone = engine.clone();

    tokio::spawn(async move {
        loop {
            tokio::time::sleep(tokio::time::Duration::from_millis(150)).await;
            let stats = engine_clone.get_system_stats().await;
            println!("[Monitor] {stats}");
        }
    })
}

async fn cal_io_bound_checksum(url: &str, delay_ms: u64) -> u64 {
    tokio::time::sleep(Duration::from_millis(delay_ms)).await;

    let mut checksum = 0_u64;
    for b in url.bytes() {
        checksum = checksum.saturating_add(b as u64);
    }
    checksum
}

fn cal_cpu_bound_checksum(payload_size: usize, complexity: u32) -> JoinHandle<u64> {
    tokio::task::spawn_blocking(move || {
        let mut checksum: u64 = 0;
        for i in 1..=payload_size {
            checksum = checksum.saturating_add((i as u64).saturating_mul(complexity as u64));
        }
        checksum
    })
}
