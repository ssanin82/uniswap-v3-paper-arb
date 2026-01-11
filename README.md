# Uniswap V3 Paper Trading Arbitrage Bot

I spent half a day today trying to devise a simple Uniswap V3 arbitrage strategy in Rust. It would require two ETH/USDC pools with different fees, and monitor on-chain Swap events on the UniswapV3Pool smart contracts on the mainnet Ethereum (it will only monitor, not execute the actual trades). Conclusion: very encouraging from the start; however, once you start adjusting your arbitrage for the pool fees and estimated gas fees, the arbitrage disappears immediately. But who knows, maybe somebody will be able to optimize it and make it really profitable? On the other hand, the fact that this type of arbitrage is difficult indicates the markets are quite efficient on Uniswap V3.

![Screenshot](Screenshot.png)

## Info

A bot, written in Rust, that detects arbitrage opportunities between two pools on Uniswap V3:
- ETH/USDC 0.05%
- ETH/USDC 0.30%

It will not execute the trade itself. Instead, it will only log the details of how it would execute it.

It is not meant to be a production-ready bot; it is just a demo of Uniswap V3 arbitrage strategy, or DeFi trading strategies in general.

## How to run it

- It expects you to create `.env` file with the following content:
```
export ALCHEMY_API_KEY="<YOUR_KEY>"
```
Any Ethereum mainnet node will do for testing. It is better be specifically mainnet because the activity on Sepolia testnet may be minimal to none.
- `cargo build; cargo run`

# How does it work

UniswapV3Pool contract emits [these](https://github.com/Uniswap/v3-core/blob/main/contracts/interfaces/pool/IUniswapV3PoolEvents.sol) events.

Sophisticated bots subscribe to multiple events at the same time: e. g., Mint, Burn, Swap.

For simplicity, I only use the Swap event to monitor arbitrage opportunities:

```
event Swap(
    address indexed sender,
    address indexed recipient,
    int256 amount0,
    int256 amount1,
    uint160 sqrtPriceX96,
    uint128 liquidity,
    int24 tick
);
```

The pool addresses are hardcoded in `pools.rs` file.

Config - in `constants.rs`:
```
pub const ARB_THRESHOLD: f64 = 0.001;       // 0.1% min spread
pub const INITIAL_CAPITAL: f64 = 1000.0;    // starting capital in USD
pub const MIN_CAPITAL: f64 = 100.0;         // stop bot if below this
pub const CAPITAL_FRACTION: f64 = 0.10;     // use 10% of available capital per trade
pub const GAS_LIMIT: f64 = 210_000.0;       // typical ETH transaction

pub const USDC_DECIMALS: i32 = 6;
pub const ETH_DECIMALS: i32 = 18;

pub const GAS_ADJUST: bool = false;
pub const POOL_FEE_ADJUST: bool = false;
```
Key points:
- `ARB_THRESHOLD` is low - 0.1%. Originally, I thought to have 0.3%, but it was taking extremely long to wait for the arbitrage opportunity.
- `GAS_ADJUST`, `POOL_FEE_ADJUST` - any one of those set to `true` will increase arbitrage waiting time drastically. Maybe you'll have to leave it overnight.
