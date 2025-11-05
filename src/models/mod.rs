#![allow(dead_code)]
use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Transaction {

    #[serde(rename = "blockNumber")]
    pub block_number: String,
    #[serde(rename = "blockHash")]
    pub block_hash: String,
    #[serde(rename = "timeStamp")]
    pub time_stamp: String,
    pub hash: String,
    #[serde(rename = "transactionIndex")]
    pub transaction_index: String,
    pub from: String,
    pub to: String,
    pub value: String,
    pub gas: String,
    #[serde(rename = "gasPrice")]
    pub gas_price: String,
    pub input: String,
    #[serde(rename = "methodId")]
    pub method_id: String,
    #[serde(rename = "functionName")]
    pub function_name: String,
    #[serde(rename = "contractAddress")]
    pub contract_address: String,
    #[serde(rename = "cumulativeGasUsed")]
    pub cumulative_gas_used: String,
    #[serde(rename = "txreceipt_status")]
    pub txreceipt_status: String,
    #[serde(rename = "gasUsed")]
    pub gas_used: String,
    pub confirmations: String,
    #[serde(rename = "isError")]
    pub is_error: String,
}

#[derive(Deserialize, Debug)]
pub struct TransactionsResponse {
    pub status: String,
    pub message: String,
    pub result: Vec<Transaction>,
}