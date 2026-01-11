#[derive(Debug, Clone)]
pub struct PoolConfig {
    pub name: &'static str,
    pub address: &'static str,
    pub fee: u32,
}

pub const POOLS: &[PoolConfig] = &[
    PoolConfig {
        name: "ETH/USDC 0.05%",
        address: "0x88e6A0c2dDD26FEEb64F039a2c41296FcB3f5640",
        fee: 500,
    },
    PoolConfig {
        name: "ETH/USDC 0.30%",
        address: "0x8ad599c3a0ff1de082011efddc58f1908eb6e6d8",
        fee: 3000,
    },
];
