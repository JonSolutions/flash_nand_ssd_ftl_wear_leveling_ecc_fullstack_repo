//! Module: `cmb_hmb_dramless_l2p_cache_prefetcher`
//! Domain: Enterprise PCIe Gen5 NVMe ZNS Flash Translation Layer & Soft-Decision LD
//! Purpose: Host Memory Buffer (HMB) and SRAM L2P translation table spatial stride p

use std::collections::BTreeMap;

pub const PAGE_SIZE_BYTES: f64 = 16384.000000;
pub const PAGES_PER_BLOCK: f64 = 1536.000000;
pub const TLC_BITS_PER_CELL: f64 = 3.000000;
pub const MAX_PE_CYCLES_TLC: f64 = 3000.000000;
pub const UBER_TARGET_CEILING: f64 = 0.000000;
pub const LDPC_CODE_RATE: f64 = 0.914000;
pub const OVERPROVISION_RATIO: f64 = 0.280000;
pub const PCIE_GEN5_GT_S: f64 = 32.000000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmbHmbDramlessL2pCachePrefetcherRegime {
    InitializingCalibration,
    NominalClosedLoop,
    HighGradientDamping,
    DegradedCovarianceHold,
    FailsafeInterlockLatched,
}

impl CmbHmbDramlessL2pCachePrefetcherRegime {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::InitializingCalibration => "INITIALIZING_CALIBRATION",
            Self::NominalClosedLoop => "NOMINAL_CLOSED_LOOP",
            Self::HighGradientDamping => "HIGH_GRADIENT_DAMPING",
            Self::DegradedCovarianceHold => "DEGRADED_COVARIANCE_HOLD",
            Self::FailsafeInterlockLatched => "FAILSAFE_INTERLOCK_LATCHED",
        }
