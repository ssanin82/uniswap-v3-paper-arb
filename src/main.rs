use std::{collections::HashMap, sync::Arc};
use std::env;

use ethers::{
    providers::{Provider, Ws, Middleware, StreamExt},
    types::{Address, Filter, U256},
};
use tokio::sync::Mutex;

mod arbitrage;
mod logger;
mod pools;
mod pricing;

use arbitrage::find_arbitrage;
use logger::log_arbitrage;
use pools::POOLS;
use pricing::price_from_sqrt_x96;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("📡 Starting Uniswap v3 paper arbitrage bot...");

    let alchemy_key =
        env::var("ALCHEMY_API_KEY").expect("ALCHEMY_API_KEY environment variable not set");
    let url = format!("wss://eth-mainnet.g.alchemy.com/v2/{}", alchemy_key);

    // Connect to Ethereum via WebSocket
    let ws = Ws::connect(url).await?;
    let provider = Arc::new(Provider::new(ws));

    // Shared prices map
    let prices = Arc::new(Mutex::new(HashMap::new()));

    for pool in POOLS {
        let pool_address: Address = pool.address.parse()?;
        let provider = provider.clone();
        let prices = prices.clone();
        let pool_name = pool.name.to_string();

        let filter = Filter::new().address(pool_address);

        tokio::spawn(async move {
            let mut logs_stream = (&*provider)
                .subscribe_logs(&filter)
                .await
                .expect("Failed to subscribe logs");

            while let Some(log) = logs_stream.next().await {
                // log is already ethers::types::Log
                if log.data.0.len() >= 32 * 3 {
                    let sqrt_price_bytes = &log.data.0[32 * 2..32 * 3];
                    let sqrt_price = U256::from_big_endian(sqrt_price_bytes);

                    let price = price_from_sqrt_x96(sqrt_price);

                    // Update prices map
                    let mut prices_lock = prices.lock().await;
                    prices_lock.insert(pool_name.clone(), price);

                    // Check arbitrage
                    if let Some(arb) = find_arbitrage(&prices_lock, 0.003) {
                        log_arbitrage(&arb);
                    }
                }
            }
        });
    }

    // Keep process alive
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(60)).await;
    }
}
