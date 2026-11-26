mod command;
mod domain;
mod state;
mod worker;

use anyhow::Result;
use std::sync::Arc;
use tokio::sync::{Mutex, mpsc};

const STORAGE_FILE: &str = "nexus_data.json";

pub async fn run() {
    println!("========================================================================");
    println!("STARTING SYSTEM: NEXUS ASYNC TASK & STATE ENGINE");
    println!("========================================================================");

    // 1. Initialize mpsc channel (Buffer 100)
    let (tx, rx) = mpsc::channel::<String>(100);
    let shared_rx = Arc::new(Mutex::new(rx));

    // 2. Restore state from disk if available
    println!("\n[1. Initialization & Data Loading]");
    let loaded_state = match state::load_persist(STORAGE_FILE) {
        Ok(state) => {
            println!(
                "Successfully loaded previous snapshot: {} task(s), processed: {}",
                state.tasks.len(),
                state.total_processed
            );
            Some(state)
        }
        Err(err) => {
            println!("No previous data or failed to read file: {err:#}. Initializing new state.");
            None
        }
    };

    let engine = state::SharedEngine::new(loaded_state);

    // 3. Spawn 2 Background Workers
    println!("\n[2. Starting Worker Pool]");
    worker::run_workers(&shared_rx, &engine).await;
    println!("Started 2 Tokio Background Workers ready for tasks.");

    // 4. Start Background Monitor Logger
    let monitor_handle = worker::logger(&engine);

    // 5. Dispatch Workloads (Various tasks)
    println!("\n[3. Workload Dispatch]");

    submit_helper(
        "Download avatar",
        command::cmd_submit_task(
            &engine,
            &tx,
            "task-01",
            "Download user avatar",
            domain::TaskType::IoBound {
                url: "https://cdn.nexus.io/avatar.png".to_string(),
                simulated_delay_ms: 120,
            },
        )
        .await,
    );

    submit_helper(
        "Download tutorial video",
        command::cmd_submit_task(
            &engine,
            &tx,
            "task-02",
            "Download user tutorial video",
            domain::TaskType::IoBound {
                url: "https://cdn.nexus.io/intro.mp4".to_string(),
                simulated_delay_ms: 500,
            },
        )
        .await,
    );

    submit_helper(
        "Call payment webhook",
        command::cmd_submit_task(
            &engine,
            &tx,
            "task-03",
            "Call transaction verification webhook",
            domain::TaskType::IoBound {
                url: "https://api.payment.com/v1/verify".to_string(),
                simulated_delay_ms: 200,
            },
        )
        .await,
    );

    submit_helper(
        "Encrypt small data (CPU)",
        command::cmd_submit_task(
            &engine,
            &tx,
            "task-04",
            "Encrypt user data (light)",
            domain::TaskType::CpuBound {
                payload_size: 5_000,
                complexity: 10,
            },
        )
        .await,
    );

    submit_helper(
        "Hash large data (Heavy CPU)",
        command::cmd_submit_task(
            &engine,
            &tx,
            "task-05",
            "Hash large data with spawn_blocking",
            domain::TaskType::CpuBound {
                payload_size: 100_000,
                complexity: 250,
            },
        )
        .await,
    );

    // Test validation failure: empty name
    submit_helper(
        "Empty name error task",
        command::cmd_submit_task(
            &engine,
            &tx,
            "task-06",
            "   ",
            domain::TaskType::CpuBound {
                payload_size: 100,
                complexity: 1,
            },
        )
        .await,
    );

    // 6. Test task cancellation: Cancel task-02 (heavy 500ms video)
    println!("\n[4. Testing Task Cancellation]");
    tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
    match command::cmd_cancel_task(&engine, "task-02").await {
        Ok(_) => println!("Successfully sent cancel command for task: 'task-02'"),
        Err(err) => println!("Error cancelling task: {err:#}"),
    }

    // 7. Wait and perform Graceful Shutdown
    println!("\n[5. Starting Graceful Shutdown]");
    match command::cmd_shutdown_and_persist(&engine, STORAGE_FILE).await {
        Ok(_) => println!("System shutdown and state persistence to disk completed."),
        Err(err) => println!("Error during shutdown: {err:#}"),
    }

    // Stop monitor
    monitor_handle.abort();

    // 8. Final state summary
    println!("\n========================================================================");
    println!("FINAL SYSTEM SUMMARY AFTER SHUTDOWN:");
    let final_stats = command::cmd_get_stats(&engine).await;
    println!("{final_stats}");
    println!("========================================================================");
}

fn submit_helper(action_name: &str, result: Result<String>) {
    match result {
        Ok(id) => println!("  [OK] Accepted '{action_name}' -> Task ID: {id}"),
        Err(err) => println!("  [FAILED] Rejected '{action_name}' -> Reason: {err:#}"),
    }
}
