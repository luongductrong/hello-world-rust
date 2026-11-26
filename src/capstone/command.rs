use super::domain::TaskType;
use super::state::{EngineStats, SharedEngine};
use anyhow::{Context, Result, bail, ensure};
use std::fs;
use std::time::{Duration, Instant};
use tokio::sync::mpsc::Sender;

pub async fn cmd_submit_task(
    engine: &SharedEngine,
    sender: &Sender<String>,
    id: &str,
    name: &str,
    task_type: TaskType,
) -> Result<String> {
    ensure!(!name.trim().is_empty(), "Task name cannot be empty");

    if engine.is_shutting_down().await {
        bail!("Cannot accept new task: System is shutting down");
    }

    engine
        .new_task(id, name, task_type)
        .await
        .context("Failed to initialize new task in the engine")?;

    sender
        .send(id.to_string())
        .await
        .context("Queue is closed or overloaded (Queue Backpressure)")?;

    Ok(id.to_string())
}

pub async fn cmd_get_stats(engine: &SharedEngine) -> EngineStats {
    engine.get_system_stats().await
}

pub async fn cmd_cancel_task(engine: &SharedEngine, task_id: &str) -> Result<()> {
    engine
        .cancel_task(task_id)
        .await
        .with_context(|| format!("Failed to cancel task ID '{task_id}'"))
}

pub async fn cmd_shutdown_and_persist(engine: &SharedEngine, storage_path: &str) -> Result<()> {
    // 1. Activate shutdown flag to immediately reject new tasks
    engine.mark_shutting_down().await;
    println!("[Shutdown] Shutdown flag enabled, waiting for running tasks to complete...");

    // 2. Wait for in-flight tasks to finish (Drain queue)
    let start = Instant::now();
    let timeout = Duration::from_secs(3);

    loop {
        let is_busy = engine.is_busy().await;
        if !is_busy || start.elapsed() >= timeout {
            if is_busy {
                println!(
                    "[Shutdown] Warning: Wait timed out (3s Timeout), forcing current snapshot save!"
                );
            } else {
                println!("[Shutdown] All running tasks completed safely!");
            }
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    // 3. Serialize snapshot and write to disk
    let snapshot = engine.get_snapshot().await;
    let content = serde_json::to_string_pretty(&snapshot)
        .context("Failed to serialize snapshot data to JSON format")?;

    fs::write(storage_path, content)
        .with_context(|| format!("Failed to write snapshot data to file '{storage_path}'"))?;

    println!("[Shutdown] Successfully saved system snapshot to file: '{storage_path}'");
    Ok(())
}
