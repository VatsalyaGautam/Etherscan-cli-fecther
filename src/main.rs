mod api;
mod models;
mod analyzer;
mod utils;


use dotenv::dotenv;
use std::env;
use utils::read_input;
use analyzer::analyze_transactions;
use api::fetch_transactions;
use utils::wei_to_eth;

#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    dotenv().ok();
    let api_key = env::var("ETHERSCAN_API_KEY").expect("API key missing");

    let address = read_input("Search by address:");
    // dbg!(address);


    let num_blocks_input = read_input("How many recent blocks to fetch? (default: 10):");
    let num_blocks: u64 = num_blocks_input.trim().parse().unwrap_or(10);
    // dbg!(num_blocks);
 
    let limit_input = read_input("How many transactions to display? (default: 10):");
    let tx_display_limit: usize = limit_input.trim().parse().unwrap_or(10);
    //   dbg!(tx_display_limit);

    let transactions = fetch_transactions(&api_key, &address, num_blocks).await?;
    // dbg!(transactions);


    println!(
        "\nStatus: {}, Message: {}",
        transactions.status, transactions.message
    );

    let total = transactions.result.len();
    println!(
        "\nShowing up to {} most recent transactions (from the last {} blocks, total found: {}):",
        tx_display_limit, num_blocks, total
    );

    for tx in transactions.result.iter().take(tx_display_limit) {
        println!("----------------------------------------");
        println!("From: {} → To: {}", tx.from, tx.to);
        println!("Value: {} ETH", wei_to_eth(&tx.value));
        println!("Hash: {}", tx.hash);
        println!("Block: {}", tx.block_number);
    }

    analyze_transactions(&transactions.result);

    Ok(())
}
