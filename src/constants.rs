pub const ARB_THRESHOLD: f64 = 0.001;       // 0.1% min spread
pub const INITIAL_CAPITAL: f64 = 1000.0;    // starting capital in USD
pub const MIN_CAPITAL: f64 = 100.0;         // stop bot if below this
pub const CAPITAL_FRACTION: f64 = 0.10;     // use 10% of available capital per trade
pub const GAS_LIMIT: f64 = 210_000.0;       // typical ETH transaction

pub const USDC_DECIMALS: i32 = 6;
pub const ETH_DECIMALS: i32 = 18;

pub const GAS_ADJUST: bool = false;
pub const POOL_FEE_ADJUST: bool = false;
