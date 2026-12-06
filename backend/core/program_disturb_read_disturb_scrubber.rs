//! Module: `program_disturb_read_disturb_scrubber`
//! Domain: Enterprise PCIe Gen5 NVMe ZNS Flash Translation Layer & Soft-Decision LD
//! Purpose: Wordline pass-voltage V_pass read-disturb counter and background patrol-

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
pub enum ProgramDisturbReadDisturbScrubberRegime {
    InitializingCalibration,
    NominalClosedLoop,
    HighGradientDamping,
    DegradedCovarianceHold,
    FailsafeInterlockLatched,
}

impl ProgramDisturbReadDisturbScrubberRegime {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::InitializingCalibration => "INITIALIZING_CALIBRATION",
            Self::NominalClosedLoop => "NOMINAL_CLOSED_LOOP",
            Self::HighGradientDamping => "HIGH_GRADIENT_DAMPING",
            Self::DegradedCovarianceHold => "DEGRADED_COVARIANCE_HOLD",
            Self::FailsafeInterlockLatched => "FAILSAFE_INTERLOCK_LATCHED",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProgramDisturbReadDisturbScrubberTelemetryFrame {
    pub session_id: String,
    pub node_id: String,
    pub sequence_no: u64,
    pub timestamp_sec: f64,
    pub write_amplification_waf: f64,
    pub raw_bit_error_rber_ppm: f64,
    pub p99_99_read_latency_us: f64,
    pub block_erase_wear_std: f64,
    pub vth_read_shift_mv: f64,
    pub gc_free_superblocks_pct: f64,
    pub controller_junction_c: f64,
    pub ldpc_min_sum_iters: f64,
    pub innovation_residual: f64,
    pub covariance_trace: f64,
}

