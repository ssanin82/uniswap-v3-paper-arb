use ethers::types::U256;

/// Converts sqrtPriceX96 → token1/token0 price
/// If you want USD per ETH for USDC/ETH pool, invert the result.
pub fn price_from_sqrt_x96(sqrt_price: U256, token0_decimals: i32, token1_decimals: i32) -> f64 {
    let sqrt_price_f = sqrt_price.as_u128() as f64;
    let q96 = 2f64.powi(96);
    let raw_price = (sqrt_price_f / q96).powi(2);

    // Adjust for token decimals
    let mut price = raw_price * 10f64.powi(token0_decimals - token1_decimals);

    // If token0 < token1, you may want USD per ETH
    if price < 1.0 {
        price = 1.0 / price;
    }

    price
}