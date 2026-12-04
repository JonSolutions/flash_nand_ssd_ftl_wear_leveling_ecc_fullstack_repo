//! Module: `cost_benefit_hot_cold_gc_victim_picker`
//! Domain: Enterprise PCIe Gen5 NVMe ZNS Flash Translation Layer & Soft-Decision LD
//! Purpose: Multi-stream write temperature K-means classifier and age-weighted cost-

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
pub enum CostBenefitHotColdGcVictimPickerRegime {
    InitializingCalibration,
    NominalClosedLoop,
    HighGradientDamping,
    DegradedCovarianceHold,
    FailsafeInterlockLatched,
}
