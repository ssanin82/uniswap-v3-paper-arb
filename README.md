# Uniswap V3 Paper Trading Arbitrage Bot

## Info

A bot, written in Rust, that detects arbitrage opportunities between two pools on Uniswap V3:
- ETH/USDC 0.05%
- ETH/USDC 0.30%

## How to run it

- It expects you to create `.env` file with the following content:
```
export ALCHEMY_API_KEY="<YOUR_KEY>"
```
Any Ethereum mainnet node will do for testing. It is better be specifically mainnet because the activity on Sepolia testnet may be minimal to none.
- `cargo build; cargo run`
