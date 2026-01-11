use std::{collections::HashMap, env, sync::Arc};
use ethers::{
    providers::{Provider, StreamExt, Ws, Middleware},
    types::{Address, Filter, H256, U256},
    utils::keccak256,
};
use tokio::sync::Mutex;

mod arbitrage;
mod constants;
mod logger;
mod pools;
mod pricing;

use arbitrage::find_arbitrage;
use constants::*;
use logger::log_arbitrage;
use pools::POOLS;
use pricing::price_from_sqrt_x96;

/// Estimate gas fee in USD using the provider's current gas price
async fn estimate_gas_fee_usd(provider: &Provider<Ws>, eth_price_usd: f64) -> f64 {
    if !GAS_ADJUST {
        return 0.0;
    }
    let gas_price = provider.get_gas_price().await.unwrap(); // wei
    let gas_price_eth = gas_price.as_u128() as f64 / 1e18; // ETH
    GAS_LIMIT * gas_price_eth * eth_price_usd
}

/// Helper to decode 32-byte int from log data
fn decode_u256(data: &[u8]) -> U256 {
    U256::from_big_endian(data)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("📡 Starting Uniswap V3 paper arbitrage bot...");

    let alchemy_key = env::var("ALCHEMY_API_KEY")?;
    let url = format!("wss://eth-mainnet.g.alchemy.com/v2/{}", alchemy_key);

    // Connect WebSocket
    let ws = Ws::connect(url).await?;
    let provider = Arc::new(Provider::new(ws)); // Provider<Ws> exposes subscribe_logs

    // Shared state
    let prices = Arc::new(Mutex::new(HashMap::new()));
    let pool_fees: HashMap<String, f64> =
        POOLS.iter().map(|p| (p.name.to_string(), p.fee)).collect();
    let capital = Arc::new(Mutex::new(INITIAL_CAPITAL));

    // Swap event topic
    let swap_signature = "Swap(address,address,int256,int256,uint160,uint128,int24)";
    let swap_topic0: H256 = keccak256(swap_signature).into();

    for pool in POOLS {
        let pool_address: Address = pool.address.parse()?;
        let prices = prices.clone();
        let capital_clone = capital.clone();
        let pool_name = pool.name.to_string();
        let provider_clone = provider.clone();
        let pool_fees_clone = pool_fees.clone(); // ✅ Clone pool_fees for this async task

        let filter = Filter::new().address(pool_address).topic0(swap_topic0);

        tokio::spawn(async move {
            println!("🚀 Monitoring pool '{}'", pool_name);

            // ✅ Correct: call subscribe_logs on Provider<Ws>
            let mut logs_stream = (&*provider_clone)
                .subscribe_logs(&filter)
                .await
                .expect("Failed to subscribe logs");

            while let Some(log) = logs_stream.next().await {
                // log is ethers::types::Log
                if log.data.0.len() >= 32 * 3 {
                    // Decode Swap event fields from data
                    let amount0_bytes = &log.data.0[0..32];
                    let amount1_bytes = &log.data.0[32..64];
                    let sqrt_price_bytes = &log.data.0[64..96];
                    let liquidity_bytes = &log.data.0[96..128];
                    let tick_bytes = &log.data.0[128..160];

                    let amount0 = decode_u256(amount0_bytes);
                    let amount1 = decode_u256(amount1_bytes);
                    let sqrt_price = decode_u256(sqrt_price_bytes);
                    let liquidity = decode_u256(liquidity_bytes);
                    let tick = i32::from_be_bytes(tick_bytes[28..32].try_into().unwrap());

                    let price = price_from_sqrt_x96(sqrt_price, USDC_DECIMALS, ETH_DECIMALS);

                    println!(
                        "--- Swap Event --- | pool: {} | amount0: {} | amount1: {} | sqrtPriceX96: {} | liquidity: {} | tick: {} | price: {}",
                        pool_name, amount0, amount1, sqrt_price, liquidity, tick, price
                    );


                    let mut prices_lock = prices.lock().await;
                    prices_lock.insert(pool_name.clone(), price);

                    let mut capital_lock = capital_clone.lock().await;
                    if *capital_lock < MIN_CAPITAL {
                        println!("⚠️ Capital below ${}, stopping bot!", MIN_CAPITAL);
                        std::process::exit(0);
                    }

                    let gas_fee_usd = estimate_gas_fee_usd(&provider_clone, price).await;
                    println!("Current gas fee estimate: {} USD", gas_fee_usd);

                    if let Some(arb) = find_arbitrage(
                        &prices_lock,
                        &pool_fees_clone,
                        *capital_lock,
                        CAPITAL_FRACTION,
                        gas_fee_usd,
                        ARB_THRESHOLD,
                    ) {
                        *capital_lock -= arb.trade_amount - arb.net_profit;
                        log_arbitrage(&arb, *capital_lock, gas_fee_usd);
                    }
                }
            }
        });
    }

    loop {
        tokio::time::sleep(std::time::Duration::from_secs(60)).await;
    }
}
