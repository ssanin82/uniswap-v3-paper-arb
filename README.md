# Uniswap V3 Paper Trading Arbitrage Bot

## Info

A bot, written in Rust, that detects arbitrage opportunities between two pools on Uniswap V3:
- ETH/USDC 0.05%
- ETH/USDC 0.30%

It will not execute the trade itself. Instead, it will only log the details how would it execute it.

It is not meant to be a production-ready bot, it is just a demo of Uniswap V3 arbitrage strategy, or DeFi trading strategies in general.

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

For simplicity I only use Swap event to monitor arbitrage opportunities:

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
