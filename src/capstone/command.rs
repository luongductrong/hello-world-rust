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
    ensure!(!name.trim().is_empty(), "Tên task không được để trống");

    if engine.is_shutting_down().await {
        bail!("Không thể nhận task mới: Hệ thống đang trong tiến trình tắt");
    }

    engine
        .new_task(id, name, task_type)
        .await
        .context("Lỗi khởi tạo task mới trong hệ thống")?;

    sender
        .send(id.to_string())
        .await
        .context("Hàng đợi đã bị đóng hoặc quá tải (Queue Backpressure)")?;

    Ok(id.to_string())
}

pub async fn cmd_get_stats(engine: &SharedEngine) -> EngineStats {
    engine.get_system_stats().await
}

pub async fn cmd_cancel_task(engine: &SharedEngine, task_id: &str) -> Result<()> {
    engine
        .cancel_task(task_id)
        .await
        .with_context(|| format!("Không thể hủy task ID '{task_id}'"))
}

pub async fn cmd_shutdown_and_persist(engine: &SharedEngine, storage_path: &str) -> Result<()> {
    // 1. Kích hoạt cờ tắt hệ thống để chặn ngay lập tức các task mới
    engine.mark_shutting_down().await;
    println!("[Shutdown] Đã bật cờ shutdown, bắt đầu chờ các tác vụ đang chạy hoàn tất...");

    // 2. Chờ các task đang xử lý dở dang về đích (Drain queue)
    let start = Instant::now();
    let timeout = Duration::from_secs(3);

    loop {
        let is_busy = engine.is_busy().await;
        if !is_busy || start.elapsed() >= timeout {
            if is_busy {
                println!(
                    "[Shutdown] Cảnh báo: Hết thời gian chờ (Timeout 3s), buộc phải lưu snapshot hiện tại!"
                );
            } else {
                println!("[Shutdown] Tất cả các task đang chạy đã hoàn thành an toàn!");
            }
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    // 3. Kết xuất snapshot và ghi xuống đĩa
    let snapshot = engine.get_snapshot().await;
    let content = serde_json::to_string_pretty(&snapshot)
        .context("Lỗi chuyển đổi dữ liệu snapshot sang định dạng JSON")?;

    fs::write(storage_path, content)
        .with_context(|| format!("Lỗi khi ghi dữ liệu snapshot vào file '{storage_path}'"))?;

    println!("[Shutdown] Đã lưu thành công snapshot hệ thống vào file: '{storage_path}'");
    Ok(())
}
