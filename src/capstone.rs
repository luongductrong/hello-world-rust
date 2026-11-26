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
    println!("KHỞI ĐỘNG HỆ THỐNG: NEXUS ASYNC TASK & STATE ENGINE");
    println!("========================================================================");

    // 1. Khởi tạo Kênh truyền mpsc (Buffer 100)
    let (tx, rx) = mpsc::channel::<String>(100);
    let shared_rx = Arc::new(Mutex::new(rx));

    // 2. Khôi phục trạng thái từ đĩa nếu có
    println!("\n[1. Khởi tạo & Tải Dữ Liệu]");
    let loaded_state = match state::load_persist(STORAGE_FILE) {
        Ok(state) => {
            println!(
                "Đã tải thành công snapshot cũ: {} task(s), đã xử lý: {}",
                state.tasks.len(),
                state.total_processed
            );
            Some(state)
        }
        Err(err) => {
            println!("Chưa có dữ liệu cũ hoặc lỗi đọc file: {err:#}. Khởi tạo state mới.");
            None
        }
    };

    let engine = state::SharedEngine::new(loaded_state);

    // 3. Khởi chạy 2 Background Workers
    println!("\n[2. Khởi Chạy Worker Pool]");
    worker::run_workers(&shared_rx, &engine).await;
    println!("Đã khởi chạy 2 Tokio Background Workers sẵn sàng nhận việc.");

    // 4. Bật Background Monitor Logger
    let monitor_handle = worker::logger(&engine);

    // 5. Gửi Workloads (Các tác vụ đa dạng)
    println!("\n[3. Đẩy Tác Vụ Vào Hệ Thống (Workload Dispatch)]");

    submit_helper(
        "Tải ảnh đại diện",
        command::cmd_submit_task(
            &engine,
            &tx,
            "task-01",
            "Tải ảnh đại diện người dùng",
            domain::TaskType::IoBound {
                url: "https://cdn.nexus.io/avatar.png".to_string(),
                simulated_delay_ms: 120,
            },
        )
        .await,
    );

    submit_helper(
        "Tải video hướng dẫn",
        command::cmd_submit_task(
            &engine,
            &tx,
            "task-02",
            "Tải video hướng dẫn sử dụng",
            domain::TaskType::IoBound {
                url: "https://cdn.nexus.io/intro.mp4".to_string(),
                simulated_delay_ms: 500,
            },
        )
        .await,
    );

    submit_helper(
        "Gọi Webhook thanh toán",
        command::cmd_submit_task(
            &engine,
            &tx,
            "task-03",
            "Gọi Webhook xác thực giao dịch",
            domain::TaskType::IoBound {
                url: "https://api.payment.com/v1/verify".to_string(),
                simulated_delay_ms: 200,
            },
        )
        .await,
    );

    submit_helper(
        "Mã hóa dữ liệu nhỏ (CPU)",
        command::cmd_submit_task(
            &engine,
            &tx,
            "task-04",
            "Mã hóa dữ liệu người dùng (nhẹ)",
            domain::TaskType::CpuBound {
                payload_size: 5_000,
                complexity: 10,
            },
        )
        .await,
    );

    submit_helper(
        "Băm dữ liệu lớn (CPU Nặng)",
        command::cmd_submit_task(
            &engine,
            &tx,
            "task-05",
            "Băm dữ liệu lớn với spawn_blocking",
            domain::TaskType::CpuBound {
                payload_size: 100_000,
                complexity: 250,
            },
        )
        .await,
    );

    // Test validation thất bại: Tên rỗng
    submit_helper(
        "Task lỗi tên rỗng",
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

    // 6. Test hủy task: Hủy task-02 (video nặng 500ms)
    println!("\n[4. Thử Nghiệm Hủy Task (Cancellation)]");
    tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
    match command::cmd_cancel_task(&engine, "task-02").await {
        Ok(_) => println!("Đã gửi lệnh hủy thành công task: 'task-02'"),
        Err(err) => println!("Lỗi hủy task: {err:#}"),
    }

    // 7. Chờ và thực hiện Graceful Shutdown
    println!("\n[5. Bắt Đầu Tiến Trình Graceful Shutdown]");
    match command::cmd_shutdown_and_persist(&engine, STORAGE_FILE).await {
        Ok(_) => println!("Đã hoàn tất tắt hệ thống và đồng bộ trạng thái xuống đĩa."),
        Err(err) => println!("Lỗi trong quá trình shutdown: {err:#}"),
    }

    // Tắt monitor
    monitor_handle.abort();

    // 8. Tổng kết trạng thái cuối cùng
    println!("\n========================================================================");
    println!("TỔNG KẾT HỆ THỐNG SAU KHI TẮT:");
    let final_stats = command::cmd_get_stats(&engine).await;
    println!("{final_stats}");
    println!("========================================================================");
}

fn submit_helper(action_name: &str, result: Result<String>) {
    match result {
        Ok(id) => println!("  [OK] Đã tiếp nhận '{action_name}' -> Task ID: {id}"),
        Err(err) => println!("  [FAILED] Từ chối '{action_name}' -> Lý do: {err:#}"),
    }
}
