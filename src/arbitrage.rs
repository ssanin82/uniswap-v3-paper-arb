use std::collections::HashMap;

#[derive(Debug)]
pub struct ArbitrageOpportunity {
    pub buy_from: String,
    pub sell_to: String,
    pub spread: f64,
}

pub fn find_arbitrage(
    prices: &HashMap<String, f64>, min_spread: f64,
) -> Option<ArbitrageOpportunity> {
    if prices.len() < 2 {
        return None;
    }

    let mut entries: Vec<_> = prices.iter().collect();
    entries.sort_by(|a, b| a.1.partial_cmp(b.1).unwrap());

    let (buy_pool, buy_price) = entries.first().unwrap();
    let (sell_pool, sell_price) = entries.last().unwrap();

    let spread = (*sell_price - *buy_price) / *buy_price;
    println!(
        "Checking arbitrage '{}'@{} vs price '{}'@{} => spread: {}, min spread: {}",
        buy_pool, buy_price, sell_pool, sell_price, spread, min_spread
    );

    if spread >= min_spread {
        Some(ArbitrageOpportunity {
            buy_from: (*buy_pool).clone(),
            sell_to: (*sell_pool).clone(),
            spread,
        })
    } else {
        None
    }
}
