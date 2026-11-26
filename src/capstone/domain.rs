use serde::{Deserialize, Serialize};

#[derive(thiserror::Error, Debug)]
pub enum EngineError {
    #[error("Không tìm thấy task với ID: {0}")]
    TaskNotFound(String),

    #[error("Thay đổi trạng thái không hợp lệ: {0}")]
    InvalidStatusTransition(String),

    #[error("Lỗi đọc/ghi file: {0}")]
    StorageError(#[from] std::io::Error),

    #[error("Lỗi chuyển đổi dữ liệu JSON: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("Lỗi hệ thống: {0}")]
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
                "Chỉ có thể bắt đầu xử lý task đang ở trạng thái Pending (hiện tại: {:?})",
                self.status
            )));
        }
        self.status = TaskStatus::Processing;
        Ok(())
    }

    pub fn complete(&mut self, result: String, checksum: u64) -> Result<(), EngineError> {
        if !matches!(self.status, TaskStatus::Processing) {
            return Err(EngineError::InvalidStatusTransition(format!(
                "Chỉ có thể hoàn thành task đang ở trạng thái Processing (hiện tại: {:?})",
                self.status
            )));
        }
        self.status = TaskStatus::Completed { result, checksum };
        Ok(())
    }

    pub fn fail(&mut self, reason: &str) -> Result<(), EngineError> {
        if !matches!(self.status, TaskStatus::Processing) {
            return Err(EngineError::InvalidStatusTransition(format!(
                "Chỉ có thể đánh dấu thất bại task đang ở trạng thái Processing (hiện tại: {:?})",
                self.status
            )));
        }
        self.status = TaskStatus::Failed(reason.to_string());
        Ok(())
    }

    pub fn cancel(&mut self) -> Result<(), EngineError> {
        if !matches!(self.status, TaskStatus::Pending | TaskStatus::Processing) {
            return Err(EngineError::InvalidStatusTransition(format!(
                "Không thể hủy task đã kết thúc hoặc đã hủy (hiện tại: {:?})",
                self.status
            )));
        }
        self.status = TaskStatus::Cancelled;
        Ok(())
    }
}
