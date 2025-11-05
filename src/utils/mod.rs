use std::io;
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;

pub fn read_input(prompt: &str) -> String {
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");
    input.trim().to_string()
}


/// Converts a value in Wei (as string) to ETH (as f64)
pub fn wei_to_eth(wei: &str) -> f64 {
    if let Ok(wei_decimal) = Decimal::from_str_exact(wei) {
        // 1 ETH = 10^18 Wei
        let divisor = Decimal::new(1, 0) * Decimal::from(10u64.pow(18));
        let eth_value = wei_decimal / divisor;
        eth_value.to_f64().unwrap_or(0.0)
    } else {
        0.0
    }
}