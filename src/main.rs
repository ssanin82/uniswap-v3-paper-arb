use std::{collections::HashMap, sync::Arc};
use std::env;

use ethers::{
    providers::{Provider, Ws, Middleware, StreamExt},
    types::{Address, Filter, H256, U256},
    utils::keccak256,
    contract::{EthEvent, EthLogDecode},
    abi::RawLog,
};
use tokio::sync::Mutex;

mod arbitrage;
mod logger;
mod pools;
mod pricing;
mod constants;

use arbitrage::find_arbitrage;
use logger::log_arbitrage;
use pools::POOLS;
use pricing::price_from_sqrt_x96;
use constants::{ARB_THRESHOLD, USDC_DECIMALS, ETH_DECIMALS};

/// Struct representing a Swap event
#[derive(Debug, EthEvent)]
#[ethevent(name = "Swap", abi = "Swap(address indexed sender,address indexed recipient,int256 amount0,int256 amount1,uint160 sqrtPriceX96,uint128 liquidity,int24 tick)")]
pub struct SwapEvent {
    #[ethevent(indexed)]
    pub sender: Address,
    #[ethevent(indexed)]
    pub recipient: Address,
    pub amount0: ethers::types::I256,
    pub amount1: ethers::types::I256,
    pub sqrt_price_x96: U256,
    pub liquidity: U256,
    pub tick: i32,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("📡 Starting Uniswap v3 paper arbitrage bot...");

    // Load Alchemy API key from environment
    let alchemy_key =
        env::var("ALCHEMY_API_KEY")
            .expect("ALCHEMY_API_KEY environment variable not set");
    let url = format!("wss://eth-mainnet.g.alchemy.com/v2/{}", alchemy_key);

    // Connect to Ethereum via WebSocket
    let ws = Ws::connect(url).await?;
    let provider = Arc::new(Provider::new(ws));

    // Shared prices map
    let prices = Arc::new(Mutex::new(HashMap::new()));

    // Precompute the Swap event signature hash (topic0)
    let swap_signature = "Swap(address,address,int256,int256,uint160,uint128,int24)";
    let swap_topic0: H256 = keccak256(swap_signature).into();

    for pool in POOLS {
        let pool_address: Address = pool.address.parse()?;
        let provider = provider.clone();
        let prices = prices.clone();
        let pool_name = pool.name.to_string();

        // Filter by contract address and Swap event topic0
        let filter = Filter::new()
            .address(pool_address)
            .topic0(swap_topic0);

        tokio::spawn(async move {
            println!("Spawned listener for pool '{}'", pool_name);

            let mut logs_stream = (&*provider)
                .subscribe_logs(&filter)
                .await
                .expect("Failed to subscribe logs");

            while let Some(log) = logs_stream.next().await {
                let raw_log = RawLog {
                    topics: log.topics.clone(),
                    data: log.data.0.to_vec(), // convert Bytes -> Vec<u8>
                };

                // Fully qualified decode_log to avoid ambiguity
                match <SwapEvent as EthLogDecode>::decode_log(&raw_log) {
                    Ok(swap) => {
                        // Compute price from sqrtPriceX96
                        let price = price_from_sqrt_x96(
                            swap.sqrt_price_x96, USDC_DECIMALS, ETH_DECIMALS
                        );

                        println!(
                            "Pool '{}': sender={}, recipient={}, amount0={}, amount1={}, sqrtPriceX96={}, liquidity={}, tick={}, price={}",
                            pool_name,
                            swap.sender,
                            swap.recipient,
                            swap.amount0,
                            swap.amount1,
                            swap.sqrt_price_x96,
                            swap.liquidity,
                            swap.tick,
                            price
                        );

                        // Update prices map
                        let mut prices_lock = prices.lock().await;
                        prices_lock.insert(pool_name.clone(), price);

                        // Check arbitrage
                        if let Some(arb) = find_arbitrage(&prices_lock, ARB_THRESHOLD) {
                            log_arbitrage(&arb);
                        }
                    }
                    Err(err) => eprintln!(
                        "Failed to decode Swap event: {:?}", err
                ),
                }
            }
        });
    }

    // Keep the process alive indefinitely
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(60)).await;
    }
}
