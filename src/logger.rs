use crate::arbitrage::ArbitrageOpportunity;

pub fn log_arbitrage(arb: &ArbitrageOpportunity) {
    println!("🚨 ARBITRAGE OPPORTUNITY (PAPER)");
    println!("Buy from : {}", arb.buy_from);
    println!("Sell to  : {}", arb.sell_to);
    println!("Spread   : {:.3}%", arb.spread * 100.0);
    println!("Action   : swapExactInputSingle(...)");
    println!("========================================");
}
