use serde::{Deserialize, Serialize};

#[derive(thiserror::Error, Debug)]
pub enum EngineError {
    #[error("Task not found with ID: {0}")]
    TaskNotFound(String),

    #[error("Invalid status transition: {0}")]
    InvalidStatusTransition(String),

    #[error("File read/write error: {0}")]
    StorageError(#[from] std::io::Error),

    #[error("JSON serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("System error: {0}")]
    SystemError(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TaskType {
    IoBound {
        url: String,
        simulated_delay_ms: u64,
    },
    CpuBound {
        payload_size: usize,
        complexity: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskStatus {
    Pending,
    Processing,
    Completed { result: String, checksum: u64 },
    Failed(String),
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub name: String,
    pub task_type: TaskType,
    pub created_at_epoch_ms: u64,
    pub status: TaskStatus,
    pub retry_count: u32,
}

impl Task {
    pub fn new(id: &str, name: &str, task_type: TaskType) -> Result<Self, EngineError> {
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| EngineError::SystemError(e.to_string()))?
            .as_millis() as u64;

        Ok(Self {
            id: id.to_string(),
            name: name.to_string(),
            task_type,
            created_at_epoch_ms: now_ms,
            status: TaskStatus::Pending,
            retry_count: 0,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn task_type(&self) -> &TaskType {
        &self.task_type
    }

    pub fn status(&self) -> &TaskStatus {
        &self.status
    }

    pub fn start_processing(&mut self) -> Result<(), EngineError> {
        if !matches!(self.status, TaskStatus::Pending) {
            return Err(EngineError::InvalidStatusTransition(format!(
                "Can only start processing a task in Pending status (current: {:?})",
                self.status
            )));
        }
        self.status = TaskStatus::Processing;
        Ok(())
    }

    pub fn complete(&mut self, result: String, checksum: u64) -> Result<(), EngineError> {
        if !matches!(self.status, TaskStatus::Processing) {
            return Err(EngineError::InvalidStatusTransition(format!(
                "Can only complete a task in Processing status (current: {:?})",
                self.status
            )));
        }
        self.status = TaskStatus::Completed { result, checksum };
        Ok(())
    }

    pub fn fail(&mut self, reason: &str) -> Result<(), EngineError> {
        if !matches!(self.status, TaskStatus::Processing) {
            return Err(EngineError::InvalidStatusTransition(format!(
                "Can only fail a task in Processing status (current: {:?})",
                self.status
            )));
        }
        self.status = TaskStatus::Failed(reason.to_string());
        Ok(())
    }

    pub fn cancel(&mut self) -> Result<(), EngineError> {
        if !matches!(self.status, TaskStatus::Pending | TaskStatus::Processing) {
            return Err(EngineError::InvalidStatusTransition(format!(
                "Cannot cancel a finished or already cancelled task (current: {:?})",
                self.status
            )));
        }
        self.status = TaskStatus::Cancelled;
        Ok(())
    }
}
