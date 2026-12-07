//! Module: `arrhenius_data_retention_charge_leakage`
//! Domain: Enterprise PCIe Gen5 NVMe ZNS Flash Translation Layer & Soft-Decision LD
//! Purpose: Arrhenius activation-energy floating-gate / charge-trap detrapping dwell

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
pub enum ArrheniusDataRetentionChargeLeakageRegime {
    InitializingCalibration,
    NominalClosedLoop,
    HighGradientDamping,
    DegradedCovarianceHold,
    FailsafeInterlockLatched,
}

impl ArrheniusDataRetentionChargeLeakageRegime {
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
pub struct ArrheniusDataRetentionChargeLeakageTelemetryFrame {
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

impl ArrheniusDataRetentionChargeLeakageTelemetryFrame {
    pub fn default_nominal(session_id: &str, node_id: &str, seq: u64) -> Self {
        Self {
            session_id: session_id.to_string(),
            node_id: node_id.to_string(),
            sequence_no: seq,
            timestamp_sec: 1700000000.0 + (seq as f64) * 0.02,
            write_amplification_waf: 1.3800,
            raw_bit_error_rber_ppm: 420.0000,
            p99_99_read_latency_us: 68.0000,
            block_erase_wear_std: 42.5000,
            vth_read_shift_mv: 35.0000,
            gc_free_superblocks_pct: 18.4000,
            controller_junction_c: 62.5000,
            ldpc_min_sum_iters: 4.2000,
            innovation_residual: 0.0,
            covariance_trace: 0.0025,
        }
    }

    pub fn to_normalized_vector(&self) -> [f64; 8] {
        [
            (self.write_amplification_waf - 1.3800) / 3.8000,
            (self.raw_bit_error_rber_ppm - 420.0000) / 3200.0000,
            (self.p99_99_read_latency_us - 68.0000) / 280.0000,
            (self.block_erase_wear_std - 42.5000) / 380.0000,
            (self.vth_read_shift_mv - 35.0000) / 290.0000,
            (self.gc_free_superblocks_pct - 18.4000) / 5.0000,
            (self.controller_junction_c - 62.5000) / 84.0000,
            (self.ldpc_min_sum_iters - 4.2000) / 24.0000,
        ]
    }
}

#[derive(Debug, Clone)]
pub struct ArrheniusDataRetentionChargeLeakageDiagnostics {
    pub regime: ArrheniusDataRetentionChargeLeakageRegime,
    pub lyapunov_energy: f64,
    pub mahalanobis_distance: f64,
    pub kalman_gain_norm: f64,
    pub spectral_entropy: f64,
    pub interlock_triggered: bool,
    pub violation_codes: Vec<String>,
    pub subsystem_attribution: BTreeMap<String, f64>,
}

#[derive(Debug, Clone)]
pub struct ArrheniusDataRetentionChargeLeakageTrajectoryPoint {
    pub t_sec: f64,
    pub primary_metric: f64,
    pub secondary_metric: f64,
    pub control_action: f64,
    pub step_energy: f64,
}

type RegimeT = ArrheniusDataRetentionChargeLeakageRegime;
type PtT = ArrheniusDataRetentionChargeLeakageTrajectoryPoint;
type FrameT = ArrheniusDataRetentionChargeLeakageTelemetryFrame;
type DiagT = ArrheniusDataRetentionChargeLeakageDiagnostics;
type TrajPt = ArrheniusDataRetentionChargeLeakageTrajectoryPoint;

#[derive(Debug, Clone)]
pub struct ArrheniusDataRetentionChargeLeakageEngine {
    pub node_id: String,
    pub damping_zeta: f64,
    pub regime: ArrheniusDataRetentionChargeLeakageRegime,
    pub state_vector: [f64; 8],
    pub covariance_diag: [f64; 8],
    pub history_window: Vec<f64>,
    pub processed_frames: u64,
    pub trip_latch_count: u64,
    pub last_timestamp_sec: f64,
}

impl ArrheniusDataRetentionChargeLeakageEngine {
    pub fn new(node_id: &str, damping_zeta: f64) -> Self {
        Self {
            node_id: node_id.to_string(),
            damping_zeta: damping_zeta.clamp(0.05, 2.50),
            regime: ArrheniusDataRetentionChargeLeakageRegime::InitializingCalibration,
            state_vector: [0.0; 8],
            covariance_diag: [0.015; 8],
            history_window: Vec::with_capacity(128),
            processed_frames: 0,
            trip_latch_count: 0,
            last_timestamp_sec: 0.0,
        }
    }

    pub fn reset_estimator_state(&mut self, initial_bias: f64) -> f64 {
        for i in 0..8 {
            self.state_vector[i] = initial_bias * 0.1 * ((i + 1) as f64);
            self.covariance_diag[i] = 0.015 * (1.0 + 0.05 * (i as f64));
        }
        self.history_window.clear();
        self.regime = ArrheniusDataRetentionChargeLeakageRegime::NominalClosedLoop;
        self.covariance_diag.iter().sum()
    }

    pub fn step_kalman_filter(&mut self, frame: &FrameT) -> DiagT {
        let dt = (frame.timestamp_sec - self.last_timestamp_sec).clamp(1e-4, 10.0);
        self.last_timestamp_sec = frame.timestamp_sec;
        let obs = frame.to_normalized_vector();
        let process_q = 0.00045 * dt;
        let meas_r = frame.covariance_trace.max(1e-5);
        let mut gain_sq_sum = 0.0;
        let mut maha_acc = 0.0;
        for idx in 0..8 {
            let decay = (-self.damping_zeta * dt * (1.0 + 0.08 * (idx as f64))).exp();
            let pred_x = self.state_vector[idx] * decay;
            let pred_p = self.covariance_diag[idx] * decay * decay + process_q;
            let innov = obs[idx] - pred_x;
            let s_cov = pred_p + meas_r;
            let k_gain = pred_p / s_cov;
            self.state_vector[idx] = pred_x + k_gain * innov;
            let omk = 1.0 - k_gain;
            let joseph = omk * omk * pred_p + k_gain * k_gain * meas_r;
            self.covariance_diag[idx] = joseph.max(1e-7);
            gain_sq_sum += k_gain * k_gain;
            maha_acc += (innov * innov) / s_cov;
        }
        let maha_dist = maha_acc.max(0.0).sqrt();
        let lyapunov: f64 = self.state_vector.iter().map(|x| 0.5 * x * x).sum();
        self.history_window.push(lyapunov);
        if self.history_window.len() > 128 {
            self.history_window.remove(0);
        }
        self.processed_frames += 1;
        let violations = self.evaluate_safety_bounds(frame, maha_dist, lyapunov);
        let interlock = !violations.is_empty();
        if interlock {
            self.trip_latch_count += 1;
            self.regime = ArrheniusDataRetentionChargeLeakageRegime::FailsafeInterlockLatched;
        } else if maha_dist > 2.65 {
            self.regime = ArrheniusDataRetentionChargeLeakageRegime::HighGradientDamping;
        } else {
            self.regime = ArrheniusDataRetentionChargeLeakageRegime::NominalClosedLoop;
        }
        let mut attribution = BTreeMap::new();
        let denom: f64 = obs.iter().map(|v| v.abs()).sum::<f64>() + 1e-6;
        let m_scale: f64 = (1.0 + 0.05 * maha_dist) / denom;
        attribution.insert("write_amplification_waf".to_string(), obs[0].abs() * m_scale);
        attribution.insert("raw_bit_error_rber_ppm".to_string(), obs[1].abs() * m_scale);
        attribution.insert("p99_99_read_latency_us".to_string(), obs[2].abs() * m_scale);
        attribution.insert("block_erase_wear_std".to_string(), obs[3].abs() * m_scale);
        attribution.insert("vth_read_shift_mv".to_string(), obs[4].abs() * m_scale);
        attribution.insert("gc_free_superblocks_pct".to_string(), obs[5].abs() * m_scale);
        attribution.insert("controller_junction_c".to_string(), obs[6].abs() * m_scale);
        attribution.insert("ldpc_min_sum_iters".to_string(), obs[7].abs() * m_scale);
        DiagT {
            regime: self.regime,
            lyapunov_energy: lyapunov,
            mahalanobis_distance: maha_dist,
            kalman_gain_norm: gain_sq_sum.sqrt(),
            spectral_entropy: self.compute_spectral_entropy(),
            interlock_triggered: interlock,
            violation_codes: violations,
            subsystem_attribution: attribution,
        }
    }

    fn evaluate_safety_bounds(&self, frame: &FrameT, maha: f64, lyap: f64) -> Vec<String> {
        let mut codes = Vec::new();
        if maha > 4.25 {
            codes.push("MAHALANOBIS_INNOVATION_GATE_EXCEEDED".to_string());
        }
        if lyap > 3.80 {
            codes.push("LYAPUNOV_ENERGY_DIVERGENCE_DETECTED".to_string());
        }
        if frame.write_amplification_waf > 4.3700 {
            codes.push("UPPER_CEILING_EXCEEDED_WRITE_AMPLIFICATION_WAF".to_string());
        }
        codes
    }

    fn compute_spectral_entropy(&self) -> f64 {
        if self.history_window.len() < 4 {
            return 0.0;
        }
        let total_e: f64 = self.history_window.iter().map(|v| v.abs() + 1e-9).sum();
        let mut raw_h = 0.0;
        for v in &self.history_window {
            let p = (v.abs() + 1e-9) / total_e;
            raw_h -= p * p.ln();
        }
        raw_h / (self.history_window.len() as f64).ln().max(1e-6)
    }

    pub fn solve_ispp_incremental_step_pulse_pr(&self, frame: &FrameT, h_sec: f64) -> Vec<TrajPt> {
        let steps = ((h_sec * 2.0) as usize).clamp(4, 32);
        let dt_step = h_sec / (steps as f64);
        let mut primary_val = frame.write_amplification_waf;
        let mut secondary_val = frame.raw_bit_error_rber_ppm;
        let mut trajectory = Vec::with_capacity(steps);
        for step_no in 0..steps {
            let t_cur = ((step_no + 1) as f64) * dt_step;
            let err_a = (primary_val - 1.3800) / 3.8000;
            let err_b = (secondary_val - 420.0000) / 3200.0000;
            let harmonic = (0.35 * t_cur).sin() * (-0.08 * t_cur).exp();
            let damping_force = -self.damping_zeta * (0.65 * err_a + 0.35 * err_b) + 0.04 * harmonic;
            primary_val += damping_force * 0.1690 * dt_step;
            secondary_val -= damping_force * 12.6500 * dt_step;
            let step_energy = 0.5 * (err_a * err_a + err_b * err_b) * dt_step;
            trajectory.push(TrajPt {
                t_sec: t_cur,
                primary_metric: primary_val,
                secondary_metric: secondary_val,
                control_action: damping_force,
                step_energy,
            });
        }
        trajectory
    }

    pub fn solve_slc_pseudo_cache_folding_water(&self, frame: &FrameT, h_sec: f64) -> Vec<TrajPt> {
        let steps = ((h_sec * 2.0) as usize).clamp(4, 32);
        let dt_step = h_sec / (steps as f64);
        let mut primary_val = frame.raw_bit_error_rber_ppm;
        let mut secondary_val = frame.p99_99_read_latency_us;
        let mut trajectory = Vec::with_capacity(steps);
        for step_no in 0..steps {
            let t_cur = ((step_no + 1) as f64) * dt_step;
            let err_a = (primary_val - 420.0000) / 3200.0000;
            let err_b = (secondary_val - 68.0000) / 280.0000;
            let harmonic = (0.35 * t_cur).sin() * (-0.08 * t_cur).exp();
            let damping_force = -self.damping_zeta * (0.65 * err_a + 0.35 * err_b) + 0.04 * harmonic;
            primary_val += damping_force * 21.1000 * dt_step;
            secondary_val -= damping_force * 2.0900 * dt_step;
            let step_energy = 0.5 * (err_a * err_a + err_b * err_b) * dt_step;
            trajectory.push(TrajPt {
                t_sec: t_cur,
                primary_metric: primary_val,
                secondary_metric: secondary_val,
                control_action: damping_force,
                step_energy,
            });
        }
        trajectory
    }

    pub fn solve_nvme_sq_cq_doorbell_weighted_a(&self, frame: &FrameT, h_sec: f64) -> Vec<TrajPt> {
        let steps = ((h_sec * 2.0) as usize).clamp(4, 32);
        let dt_step = h_sec / (steps as f64);
        let mut primary_val = frame.p99_99_read_latency_us;
        let mut secondary_val = frame.block_erase_wear_std;
        let mut trajectory = Vec::with_capacity(steps);
        for step_no in 0..steps {
            let t_cur = ((step_no + 1) as f64) * dt_step;
            let err_a = (primary_val - 68.0000) / 280.0000;
            let err_b = (secondary_val - 42.5000) / 380.0000;
            let harmonic = (0.35 * t_cur).sin() * (-0.08 * t_cur).exp();
            let damping_force = -self.damping_zeta * (0.65 * err_a + 0.35 * err_b) + 0.04 * harmonic;
            primary_val += damping_force * 3.5000 * dt_step;
            secondary_val -= damping_force * 1.3250 * dt_step;
            let step_energy = 0.5 * (err_a * err_a + err_b * err_b) * dt_step;
            trajectory.push(TrajPt {
                t_sec: t_cur,
                primary_metric: primary_val,
                secondary_metric: secondary_val,
                control_action: damping_force,
                step_energy,
            });
        }
        trajectory
    }

    pub fn solve_gc_suspend_preemptive_read_qos(&self, frame: &FrameT, h_sec: f64) -> Vec<TrajPt> {
        let steps = ((h_sec * 2.0) as usize).clamp(4, 32);
        let dt_step = h_sec / (steps as f64);
        let mut primary_val = frame.block_erase_wear_std;
        let mut secondary_val = frame.vth_read_shift_mv;
        let mut trajectory = Vec::with_capacity(steps);
        for step_no in 0..steps {
            let t_cur = ((step_no + 1) as f64) * dt_step;
            let err_a = (primary_val - 42.5000) / 380.0000;
            let err_b = (secondary_val - 35.0000) / 290.0000;
            let harmonic = (0.35 * t_cur).sin() * (-0.08 * t_cur).exp();
            let damping_force = -self.damping_zeta * (0.65 * err_a + 0.35 * err_b) + 0.04 * harmonic;
            primary_val += damping_force * 2.2250 * dt_step;
            secondary_val -= damping_force * 1.1000 * dt_step;
            let step_energy = 0.5 * (err_a * err_a + err_b * err_b) * dt_step;
            trajectory.push(TrajPt {
                t_sec: t_cur,
                primary_metric: primary_val,
                secondary_metric: secondary_val,
                control_action: damping_force,
                step_energy,
            });
        }
        trajectory
    }

    pub fn solve_cmb_hmb_dramless_l2p_cache_pre(&self, frame: &FrameT, h_sec: f64) -> Vec<TrajPt> {
        let steps = ((h_sec * 2.0) as usize).clamp(4, 32);
        let dt_step = h_sec / (steps as f64);
        let mut primary_val = frame.vth_read_shift_mv;
        let mut secondary_val = frame.gc_free_superblocks_pct;
        let mut trajectory = Vec::with_capacity(steps);
        for step_no in 0..steps {
            let t_cur = ((step_no + 1) as f64) * dt_step;
            let err_a = (primary_val - 35.0000) / 290.0000;
            let err_b = (secondary_val - 18.4000) / 5.0000;
            let harmonic = (0.35 * t_cur).sin() * (-0.08 * t_cur).exp();
            let damping_force = -self.damping_zeta * (0.65 * err_a + 0.35 * err_b) + 0.04 * harmonic;
            primary_val += damping_force * 1.8500 * dt_step;
            secondary_val -= damping_force * 0.6020 * dt_step;
            let step_energy = 0.5 * (err_a * err_a + err_b * err_b) * dt_step;
            trajectory.push(TrajPt {
                t_sec: t_cur,
                primary_metric: primary_val,
                secondary_metric: secondary_val,
                control_action: damping_force,
                step_energy,
            });
        }
        trajectory
    }

    pub fn solve_open_block_time_to_close_dwell(&self, frame: &FrameT, h_sec: f64) -> Vec<TrajPt> {
        let steps = ((h_sec * 2.0) as usize).clamp(4, 32);
        let dt_step = h_sec / (steps as f64);
        let mut primary_val = frame.gc_free_superblocks_pct;
