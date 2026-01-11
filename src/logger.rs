use crate::arbitrage::ArbitrageOpportunity;

pub fn log_arbitrage(arb: &ArbitrageOpportunity, current_capital: f64, gas_fee_usd: f64) {
    // Approximate capital after accounting for gas
    let capital_after = current_capital - gas_fee_usd;

    println!("==============================");
    println!("💰 Arbitrage Opportunity Detected!");
    println!("Buy from pool: {}", arb.buy_from);
    println!("Sell to pool: {}", arb.sell_to);
    println!("Trade amount: {:.2} USD", arb.trade_amount);
    println!("Net profit (before gas): {:.2} USD", arb.net_profit);
    println!("Approximate gas fee: {:.2} USD", gas_fee_usd);
    println!("Capital after trade & gas: {:.2} USD", capital_after);

    println!("\nSuggested UniswapV3Pool transactions (pseudo-code):");

    // Swap directly on Uniswap V3 pools
    println!(
        "1️⃣ Call `swap()` on pool '{}' to swap token0 → token1",
        arb.buy_from,
    );
    println!(
        "2️⃣ Call `swap()` on pool '{}' to swap token1 → token0",
        arb.sell_to,
    );

    // Provide a very rough gas estimate for both swaps
    let estimated_gas = 120_000 * 2; // two swaps, ~120k gas each (example)
    println!("Estimated total gas: ~{} units", estimated_gas);
    println!("==============================");
}
