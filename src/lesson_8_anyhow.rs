use anyhow::{Context, Result, bail, ensure};

pub fn run() {
    fn matcher(input: Result<()>) {
        if let Err(err) = input {
            println!("\n{err:#}");
        } else {
            println!("\nTransaction completed successfully!");
        }
    }

    matcher(handle_checkout_command(
        "ghost_user.json",
        "cart-001",
        70_000,
        100_000,
    ));
    matcher(handle_checkout_command(
        "data.json",
        "cart-001",
        70_000,
        100_000,
    ));
    matcher(handle_checkout_command(
        "data-2.json",
        "cart-001",
        200_000,
        50_000,
    ));
    matcher(handle_checkout_command(
        "data-2.json",
        "cart-001",
        200_000,
        500_000,
    ));
}

fn load_user_profile(path: &str) -> Result<String> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to open profile file at: '{path}'"))?;

    ensure!(
        !content.trim().is_empty(), // negated condition: passes if true, returns error if false
        "User profile is empty, no data found"
    );
    Ok(content)
}

fn checkout_cart(cart_id: &str, total_amount: u64, balance: u64) -> Result<()> {
    ensure!(
        total_amount > 0,
        "Cart '{cart_id}' has no items to check out"
    );
    if balance < total_amount {
        bail!(
            "Checkout failed for cart '{cart_id}': short by {} VND (wallet has {balance} VND, requires {total_amount} VND)",
            total_amount - balance
        );
    }
    Ok(())
}

fn handle_checkout_command(
    profile_path: &str,
    cart_id: &str,
    amount: u64,
    balance: u64,
) -> Result<()> {
    load_user_profile(profile_path).context("Step 1: Failed to load user profile")?;
    checkout_cart(cart_id, amount, balance).context("Step 2: Failed to process cart transaction")?;

    Ok(())
}
