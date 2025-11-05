use crate::utils::wei_to_eth;
use crate::models::Transaction;

pub fn analyze_transactions(transactions: &[Transaction]) {
    let total_value: u128 = transactions
        .iter()
        .filter_map(|tx| tx.value.parse::<u128>().ok())
        .sum();

    let failed_count = transactions.iter().filter(|tx| tx.is_error == "1").count();

    println!("\n----------------------------------------");
    println!("📊 Analysis Summary:");
    println!("→ Total Transactions: {}", transactions.len());
    println!("→ Total Value Transferred: {:.6} ETH", wei_to_eth(&total_value.to_string()));
    println!("→ Failed Transactions: {}", failed_count);
}