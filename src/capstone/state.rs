use super::domain::{EngineError, Task, TaskStatus, TaskType};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::Display;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineState {
    pub tasks: HashMap<String, Task>,
    pub total_processed: u64,
    pub total_failed: u64,
    pub is_shutting_down: bool,
}

#[derive(Debug, Clone)]
pub struct SharedEngine {
    state: Arc<RwLock<EngineState>>,
}

#[derive(Debug, Clone)]
pub struct EngineStats {
    pub pending_tasks: u32,
    pub processing_tasks: u32,
    pub completed_tasks: u32,
    pub failed_tasks: u32,
    pub cancelled_tasks: u32,
}

impl Display for EngineState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Tasks: {}\nTotal processed: {}\nTotal Failed: {}\nShutting down: {}",
            self.tasks.len(),
            self.total_processed,
            self.total_failed,
            if self.is_shutting_down { "Yes" } else { "No" }
        )
    }
}

impl Display for EngineStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "System Stats -> Pending: {} | Processing: {} | Completed: {} | Failed: {} | Cancelled: {}",
            self.pending_tasks,
            self.processing_tasks,
            self.completed_tasks,
            self.failed_tasks,
            self.cancelled_tasks
        )
    }
}

impl EngineState {
    pub fn new() -> Self {
        Self {
            tasks: HashMap::new(),
            total_processed: 0,
            total_failed: 0,
            is_shutting_down: false,
        }
    }

    pub fn get_system_stats(&self) -> EngineStats {
        let mut stats = EngineStats {
            pending_tasks: 0,
            processing_tasks: 0,
            completed_tasks: 0,
            failed_tasks: 0,
            cancelled_tasks: 0,
        };

        for task in self.tasks.values() {
            match task.status() {
                TaskStatus::Pending => stats.pending_tasks = stats.pending_tasks.saturating_add(1),
                TaskStatus::Processing => {
                    stats.processing_tasks = stats.processing_tasks.saturating_add(1)
                }
                TaskStatus::Completed { .. } => {
                    stats.completed_tasks = stats.completed_tasks.saturating_add(1)
                }
                TaskStatus::Failed(_) => stats.failed_tasks = stats.failed_tasks.saturating_add(1),
                TaskStatus::Cancelled => {
                    stats.cancelled_tasks = stats.cancelled_tasks.saturating_add(1)
                }
            }
        }

        stats
    }
}

impl Default for EngineState {
    fn default() -> Self {
        Self::new()
    }
}

impl SharedEngine {
    pub fn new(initial_state: Option<EngineState>) -> Self {
        let state = initial_state.unwrap_or_default();
        Self {
            state: Arc::new(RwLock::new(state)),
        }
    }

    pub async fn is_shutting_down(&self) -> bool {
        let guard = self.state.read().await;
        guard.is_shutting_down
    }

    pub async fn mark_shutting_down(&self) {
        let mut guard = self.state.write().await;
        guard.is_shutting_down = true;
    }

    pub async fn is_busy(&self) -> bool {
        let guard = self.state.read().await;
        guard
            .tasks
            .values()
            .any(|t| matches!(t.status(), TaskStatus::Pending | TaskStatus::Processing))
    }

    pub async fn new_task(
        &self,
        id: &str,
        name: &str,
        task_type: TaskType,
    ) -> Result<(), EngineError> {
        let mut guard = self.state.write().await;
        let task = Task::new(id, name, task_type)?;
        guard.tasks.insert(task.id().to_string(), task);
        Ok(())
    }

    pub async fn claim_task(&self, id: &str) -> Result<TaskType, EngineError> {
        let mut guard = self.state.write().await;
        let task = guard
            .tasks
            .get_mut(id)
            .ok_or_else(|| EngineError::TaskNotFound(id.to_string()))?;

        task.start_processing()?;
        Ok(task.task_type().clone())
    }

    pub async fn finish_task(
        &self,
        id: &str,
        outcome: Result<(String, u64), String>,
    ) -> Result<(), EngineError> {
        let mut guard = self.state.write().await;
        let task = guard
            .tasks
            .get_mut(id)
            .ok_or_else(|| EngineError::TaskNotFound(id.to_string()))?;

        match outcome {
            Ok((result, checksum)) => {
                task.complete(result, checksum)?;
                guard.total_processed = guard.total_processed.saturating_add(1);
            }
            Err(err_msg) => {
                task.fail(&err_msg)?;
                guard.total_failed = guard.total_failed.saturating_add(1);
            }
        }
        Ok(())
    }

    pub async fn cancel_task(&self, id: &str) -> Result<(), EngineError> {
        let mut guard = self.state.write().await;
        let task = guard
            .tasks
            .get_mut(id)
            .ok_or_else(|| EngineError::TaskNotFound(id.to_string()))?;

        task.cancel()?;
        Ok(())
    }

    pub async fn get_system_stats(&self) -> EngineStats {
        let guard = self.state.read().await;
        guard.get_system_stats()
    }

    pub async fn get_snapshot(&self) -> EngineState {
        let guard = self.state.read().await;
        guard.clone()
    }
}

pub fn load_persist(storage_path: &str) -> Result<EngineState, EngineError> {
    if !Path::new(storage_path).exists() {
        return Ok(EngineState::new());
    }

    let content = fs::read_to_string(storage_path)?;
    if !content.trim().is_empty() {
        let mut snapshot: EngineState = serde_json::from_str(&content)?;
        // When reloading saved state from disk, always reset the shutdown flag to false so the system is ready to run
        snapshot.is_shutting_down = false;
        return Ok(snapshot);
    }

    Ok(EngineState::new())
}
