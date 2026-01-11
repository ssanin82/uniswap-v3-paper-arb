use ethers::types::U256;

/// Converts sqrtPriceX96 → token1/token0 price
pub fn price_from_sqrt_x96(sqrt_price_x96: U256) -> f64 {
    let q96 = 2_f64.powi(96);
    let sqrt_price = sqrt_price_x96.as_u128() as f64 / q96;
    sqrt_price * sqrt_price
}
