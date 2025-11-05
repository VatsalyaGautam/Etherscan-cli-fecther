
use crate::models::TransactionsResponse;
use reqwest::Client;

pub async fn fetch_transactions(
    api_key: &str,
    address: &str,
    num_blocks: u64,
) -> Result<TransactionsResponse, reqwest::Error> {
    let client = Client::new();

    // 1️⃣ Get latest block number
    let block_url = "https://api.etherscan.io/v2/api";
    let block_params = [
        ("chainid","1"),
        ("module", "proxy"),
        ("action", "eth_blockNumber"),
        ("apikey", api_key),
    ];
    let block_resp = client.get(block_url).query(&block_params).send().await?;
    let block_json: serde_json::Value = block_resp.json().await?;
    let latest_block_hex = block_json["result"].as_str().unwrap_or("0x0");
    let latest_block = u64::from_str_radix(&latest_block_hex[2..], 16).unwrap_or(0);
    // dbg!(latest_block);



    let start_block = latest_block.saturating_sub(num_blocks);

    // 3️⃣ Fetch transactions (sorted by most recent first)
    let url = "https://api.etherscan.io/v2/api";
    let params = [
        ("chainid", "1"),
        ("module", "account"),
        ("action", "txlist"),
        ("startblock", &start_block.to_string()),
        ("endblock", &latest_block.to_string()),
        ("sort", "desc"),
        ("address", address),
        ("apikey", api_key),
    ];

    let response = client.get(url).query(&params).send().await?;
    let transactions: TransactionsResponse = response.json().await?;
    Ok(transactions)
}