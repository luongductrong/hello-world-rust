pub async fn run() {
    println!("\n=== PART 1: Lazy Future ===");
    let fut = lazy_task(99);

    println!("--> Created future 99 without calling .await yet!");
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;

    let result = fut.await;

    println!("Received result: {result}");

    println!("\n=== PART 2: tokio::join! Dashboard ===");
    (load_dashboard().await).unwrap();
}

async fn lazy_task(id: u32) -> String {
    println!("[Task {id}] Starting...");
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;

    format!("Result from task {id}")
}

async fn fetch_user_name() -> anyhow::Result<String> {
    tokio::time::sleep(std::time::Duration::from_millis(150)).await;
    Ok("Luong Duc Trong".to_string())
}

async fn fetch_notifications_count() -> anyhow::Result<u32> {
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    Ok(12)
}

async fn fetch_wallet_balance() -> anyhow::Result<u64> {
    tokio::time::sleep(std::time::Duration::from_millis(120)).await;
    Ok(25_000_000)
}

async fn load_dashboard() -> anyhow::Result<()> {
    let start = std::time::Instant::now();

    let (user_res, notif_res, balance_res) = tokio::join!(
        fetch_user_name(),
        fetch_notifications_count(),
        fetch_wallet_balance()
    );

    let user = user_res?;
    let notif = notif_res?;
    let balance = balance_res?;

    let duration = start.elapsed();

    println!("--- DASHBOARD ---");
    println!("User: {user}\nUnread notifications: {notif}\nWallet balance: {balance} VND");
    println!("Dashboard load time: {duration:?} (More than 2x faster than sequential 370ms!)");

    Ok(())
}
