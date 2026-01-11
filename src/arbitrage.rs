use std::collections::HashMap;
use crate::constants::POOL_FEE_ADJUST;

pub struct ArbitrageOpportunity {
    pub buy_from: String,
    pub sell_to: String,
    pub gross_spread: f64,
    pub net_profit: f64,
    pub trade_amount: f64, // USD used for this trade
}

/// prices: pool_name -> price
/// pool_fees: pool_name -> fee fraction (0.0005 = 0.05%)
pub fn find_arbitrage(
    prices: &HashMap<String, f64>,
    pool_fees: &HashMap<String, f64>,
    available_capital: f64,
    capital_fraction: f64,
    gas_fee_usd: f64,
    min_spread: f64,
) -> Option<ArbitrageOpportunity> {
    if prices.len() < 2 {
        println!("Insufficient data for arbitrage.");
        return None;
    }

    let mut entries: Vec<_> = prices.iter().collect();
    entries.sort_by(|a, b| a.1.partial_cmp(b.1).unwrap());

    let (buy_pool, buy_price) = entries.first().unwrap();
    let (sell_pool, sell_price) = entries.last().unwrap();

    let mut buy_price_adj = 0 as f64;
    let mut sell_price_adj = 0 as f64;
    if POOL_FEE_ADJUST {
        let buy_fee = pool_fees.get(*buy_pool).unwrap_or(&0.0);
        let sell_fee = pool_fees.get(*sell_pool).unwrap_or(&0.0);

        // Dereference &&f64
        buy_price_adj = *buy_price * (1.0 + buy_fee);
        sell_price_adj = *sell_price * (1.0 - sell_fee);
    }

    let gross_spread = (sell_price_adj - buy_price_adj) / buy_price_adj;

    let trade_capital = available_capital * capital_fraction;
    let volume = trade_capital / buy_price_adj;
    let net_profit = (sell_price_adj - buy_price_adj) * volume - gas_fee_usd;

    println!(
        "Checking arbitrage '{}'@{} vs price '{}'@{} => gross_spread: {}, min min_spread: {}, net_profit: {}",
        buy_pool, buy_price, sell_pool, sell_price, gross_spread, min_spread, net_profit
    );

    if gross_spread >= min_spread && net_profit > 0.0 {
        Some(ArbitrageOpportunity {
            buy_from: (*buy_pool).clone(),
            sell_to: (*sell_pool).clone(),
            gross_spread,
            net_profit,
            trade_amount: trade_capital,
        })
    } else {
        None
    }
}
