"""
Module: end_to_end_t10_pi_crc64_guard_verifier (api)
Domain: Enterprise PCIe Gen5 NVMe ZNS Flash Translation Layer & Soft-Decision LDPC E
Responsibility: T10 Protection Information (DIF/DIX) 16/64-bit guard-tag, application-tag,
"""

from __future__ import annotations
import hashlib
import hmac
import json
import logging
import math
import os
import statistics
from dataclasses import dataclass, field
from enum import Enum
from typing import Any, Dict, List

LOGGER = logging.getLogger('end_to_end_t10_pi_crc64_guard_verifier')
SIGNING_KEY_ENV = os.environ.get("TELEMETRY_HMAC_REF", "local-dev-integrity-reference")

PAGE_SIZE_BYTES: float = 16384.000000
PAGES_PER_BLOCK: float = 1536.000000
TLC_BITS_PER_CELL: float = 3.000000
MAX_PE_CYCLES_TLC: float = 3000.000000
UBER_TARGET_CEILING: float = 0.000000
LDPC_CODE_RATE: float = 0.914000
OVERPROVISION_RATIO: float = 0.280000
PCIE_GEN5_GT_S: float = 32.000000

class EndToEndT10PiCrc64GuardVerifierRegime(Enum):
    """Operational state machine regime for deterministic domain solver."""
    INITIALIZING_CALIBRATION = "INITIALIZING_CALIBRATION"
    NOMINAL_CLOSED_LOOP = "NOMINAL_CLOSED_LOOP"
    HIGH_GRADIENT_DAMPING = "HIGH_GRADIENT_DAMPING"
    DEGRADED_COVARIANCE_HOLD = "DEGRADED_COVARIANCE_HOLD"
    FAILSAFE_INTERLOCK_LATCHED = "FAILSAFE_INTERLOCK_LATCHED"


@dataclass(frozen=True)
class EndToEndT10PiCrc64GuardVerifierSampleFrame:
    """Immutable telemetry and solver boundary frame."""
    session_id: str
    node_id: str
    sequence_no: int
    timestamp_sec: float
    write_amplification_waf: float = 1.3800
    raw_bit_error_rber_ppm: float = 420.0000
    p99_99_read_latency_us: float = 68.0000
    block_erase_wear_std: float = 42.5000
    vth_read_shift_mv: float = 35.0000
    gc_free_superblocks_pct: float = 18.4000
    controller_junction_c: float = 62.5000
    ldpc_min_sum_iters: float = 4.2000
    innovation_residual: float = 0.0
    covariance_trace: float = 0.0025

    def compute_frame_digest(self) -> str:
        """Computes a deterministic SHA-256 frame integrity digest."""
        m0 = self.write_amplification_waf
        m1 = self.raw_bit_error_rber_ppm
        payload = (
            f"{self.session_id}:{self.node_id}:{self.sequence_no}:"
            f"{self.timestamp_sec:.6f}:{m0:.6f}:{m1:.6f}"
        )
        return hmac.new(
            SIGNING_KEY_ENV.encode("utf-8"),
            payload.encode("utf-8"),
            hashlib.sha256,
        ).hexdigest()

    def to_normalized_vector(self) -> List[float]:
        """Projects domain metrics into a dimensionless state vector."""
        return [
            (self.write_amplification_waf - 1.3800) / 3.8000,
            (self.raw_bit_error_rber_ppm - 420.0000) / 3200.0000,
            (self.p99_99_read_latency_us - 68.0000) / 280.0000,
            (self.block_erase_wear_std - 42.5000) / 380.0000,
            (self.vth_read_shift_mv - 35.0000) / 290.0000,
            (self.gc_free_superblocks_pct - 18.4000) / 5.0000,
            (self.controller_junction_c - 62.5000) / 84.0000,
            (self.ldpc_min_sum_iters - 4.2000) / 24.0000,
        ]


@dataclass
class EndToEndT10PiCrc64GuardVerifierDiagnostics:
    """Diagnostic envelope returned after state estimation and safety audit."""
    regime: str
    lyapunov_energy: float
    mahalanobis_distance: float
    kalman_gain_norm: float
    spectral_entropy: float
    interlock_triggered: bool
    violation_codes: List[str] = field(default_factory=list)
    subsystem_attribution: Dict[str, float] = field(default_factory=dict)
    frame_digest: str = ""


FrameT = EndToEndT10PiCrc64GuardVerifierSampleFrame
DiagT = EndToEndT10PiCrc64GuardVerifierDiagnostics
RegimeT = EndToEndT10PiCrc64GuardVerifierRegime
OutMap = Dict[str, Any]


class EndToEndT10PiCrc64GuardVerifierEngine:
    """Core analytical solver for T10 Protection Information (DIF/DIX) 16/64-bit guard-t."""

    def __init__(self, node_id: str, damping_zeta: float = 0.70710678) -> None:
        self.node_id: str = node_id
        self.damping_zeta: float = max(0.05, min(damping_zeta, 2.50))
        self.regime: RegimeT = RegimeT.INITIALIZING_CALIBRATION
        self.state_vector: List[float] = [0.0 for _ in range(8)]
        self.covariance_diag: List[float] = [0.015 for _ in range(8)]
        self.history_window: List[float] = []
        self.processed_frames: int = 0
        self.trip_latch_count: int = 0
        self.last_timestamp_sec: float = 0.0

    def reset_estimator_state(self, initial_bias: float = 0.0) -> Dict[str, Any]:
        """Re-initializes the state vector and diagonal covariance matrix."""
        self.state_vector = [initial_bias * (0.1 * (i + 1)) for i in range(8)]
        self.covariance_diag = [0.015 * (1.0 + 0.05 * i) for i in range(8)]
        self.history_window.clear()
        self.regime = RegimeT.NOMINAL_CLOSED_LOOP
        return {
            "node_id": self.node_id,
            "regime": self.regime.value,
            "covariance_trace": sum(self.covariance_diag),
        }

    def step_kalman_filter(self, frame: FrameT) -> DiagT:
        """Executes one predict-update cycle with Joseph covariance stabilization."""
        dt = max(1e-4, min(frame.timestamp_sec - self.last_timestamp_sec, 10.0))
        self.last_timestamp_sec = frame.timestamp_sec
        obs_vec = frame.to_normalized_vector()
        process_q = 0.00045 * dt
        measurement_r = max(1e-5, frame.covariance_trace)
        gains: List[float] = []
        maha_acc = 0.0
        for idx in range(min(len(self.state_vector), len(obs_vec))):
            decay = math.exp(-self.damping_zeta * dt * (1.0 + 0.08 * idx))
            pred_x = self.state_vector[idx] * decay
            pred_p = self.covariance_diag[idx] * decay * decay + process_q
            innov = obs_vec[idx] - pred_x
            s_cov = pred_p + measurement_r
            k_gain = pred_p / s_cov
            self.state_vector[idx] = pred_x + k_gain * innov
            omk = 1.0 - k_gain
            joseph = omk * omk * pred_p + k_gain * k_gain * measurement_r
            self.covariance_diag[idx] = max(1e-7, joseph)
            gains.append(k_gain)
            maha_acc += (innov * innov) / s_cov
        maha_dist = math.sqrt(max(0.0, maha_acc))
        lyapunov = sum(x * x for x in self.state_vector) * 0.5
        self.history_window.append(lyapunov)
        if len(self.history_window) > 128:
            self.history_window.pop(0)
        self.processed_frames += 1
        violations = self._evaluate_safety_bounds(frame, maha_dist, lyapunov)
        interlock = len(violations) > 0
        if interlock:
            self.trip_latch_count += 1
            self.regime = RegimeT.FAILSAFE_INTERLOCK_LATCHED
        elif maha_dist > 2.65:
            self.regime = RegimeT.HIGH_GRADIENT_DAMPING
        else:
            self.regime = RegimeT.NOMINAL_CLOSED_LOOP
        entropy = self._compute_window_spectral_entropy()
        attribution = self._compute_attribution(frame, maha_dist)
        return DiagT(
            regime=self.regime.value,
            lyapunov_energy=round(lyapunov, 6),
            mahalanobis_distance=round(maha_dist, 6),
            kalman_gain_norm=round(math.sqrt(sum(g * g for g in gains)), 6),
            spectral_entropy=round(entropy, 6),
            interlock_triggered=interlock,
            violation_codes=violations,
            subsystem_attribution=attribution,
            frame_digest=frame.compute_frame_digest(),
        )

    def _evaluate_safety_bounds(self, frame: FrameT, maha: float, lyap: float) -> List[str]:
        """Checks physical domain invariants and returns active trip codes."""
        codes: List[str] = []
        if maha > 4.25:
            codes.append("MAHALANOBIS_INNOVATION_GATE_EXCEEDED")
        if lyap > 3.80:
            codes.append("LYAPUNOV_ENERGY_DIVERGENCE_DETECTED")
        if frame.write_amplification_waf > 4.3700:
            codes.append("UPPER_CEILING_EXCEEDED_WRITE_AMPLIFICATION_WAF")
        if frame.raw_bit_error_rber_ppm > 3680.0000:
            codes.append("UPPER_CEILING_EXCEEDED_RAW_BIT_ERROR_RBER_PPM")
        if frame.p99_99_read_latency_us > 322.0000:
            codes.append("UPPER_CEILING_EXCEEDED_P99_99_READ_LATENCY_US")
        if frame.block_erase_wear_std > 437.0000:
            codes.append("UPPER_CEILING_EXCEEDED_BLOCK_ERASE_WEAR_STD")
        return codes

    def _compute_window_spectral_entropy(self) -> float:
        """Calculates normalized Shannon energy entropy across the sliding window."""
        if len(self.history_window) < 4:
            return 0.0
        total_e = sum(abs(v) + 1e-9 for v in self.history_window)
        probs = [(abs(v) + 1e-9) / total_e for v in self.history_window]
        raw_h = -sum(p * math.log(p) for p in probs)
        return raw_h / max(1e-6, math.log(len(probs)))

    def _compute_attribution(self, frame: FrameT, maha: float) -> Dict[str, float]:
        """Decomposes residual energy across coupled domain subsystems."""
        vec = frame.to_normalized_vector()
        denom = sum(abs(v) for v in vec) + 1e-6
        return {
            "write_amplification_waf": round(abs(vec[0]) / denom * (1.0 + 0.05 * maha), 6),
            "raw_bit_error_rber_ppm": round(abs(vec[1]) / denom * (1.0 + 0.05 * maha), 6),
            "p99_99_read_latency_us": round(abs(vec[2]) / denom * (1.0 + 0.05 * maha), 6),
            "block_erase_wear_std": round(abs(vec[3]) / denom * (1.0 + 0.05 * maha), 6),
            "vth_read_shift_mv": round(abs(vec[4]) / denom * (1.0 + 0.05 * maha), 6),
            "gc_free_superblocks_pct": round(abs(vec[5]) / denom * (1.0 + 0.05 * maha), 6),
            "controller_junction_c": round(abs(vec[6]) / denom * (1.0 + 0.05 * maha), 6),
            "ldpc_min_sum_iters": round(abs(vec[7]) / denom * (1.0 + 0.05 * maha), 6),
        }

    def solve_zns_zone_append_l2p_radix_mapper(self, frame: FrameT, h_sec: float = 12.0) -> OutMap:
        """Coupled solver with ZnsZoneAppendL2pRadixMapper."""
        steps = max(4, min(int(h_sec * 2.0), 32))
        dt_step = h_sec / float(steps)
        primary_val = frame.write_amplification_waf
        secondary_val = frame.raw_bit_error_rber_ppm
        ref_const = PAGE_SIZE_BYTES
        trajectory: List[Dict[str, float]] = []
        integral_cost = 0.0
        peak_gradient = 0.0
        phase_state = primary_val / max(1e-6, abs(ref_const))
        for step_no in range(steps):
            t_cur = (step_no + 1) * dt_step
            err_a = (primary_val - 1.3800) / 3.8000
            err_b = (secondary_val - 420.0000) / 3200.0000
            harmonic = math.sin(0.35 * t_cur + phase_state) * math.exp(-0.08 * t_cur)
            damping_force = -self.damping_zeta * (0.65 * err_a + 0.35 * err_b) + 0.04 * harmonic
            grad_mag = abs(damping_force) / dt_step
            if grad_mag > peak_gradient:
                peak_gradient = grad_mag
            primary_val = primary_val + damping_force * 0.1690 * dt_step
            secondary_val = secondary_val - damping_force * 12.6500 * dt_step
            step_energy = 0.5 * (err_a * err_a + err_b * err_b) * dt_step
            integral_cost += step_energy
            trajectory.append({
                "t_sec": round(t_cur, 3),
                "write_amplification_waf": round(primary_val, 5),
                "raw_bit_error_rber_ppm": round(secondary_val, 5),
                "control_action": round(damping_force, 6),
                "step_energy": round(step_energy, 6),
            })
        stability_margin = 1.0 / (1.0 + integral_cost + 0.1 * peak_gradient)
        status_code = "OPTIMAL_CONVERGED" if stability_margin >= 0.45 else "BOUNDARY_SATURATED"
        return {
            "coupled_subsystem": "zns_zone_append_l2p_radix_mapper",
            "node_id": self.node_id,
            "status_code": status_code,
            "integral_quadratic_cost": round(integral_cost, 6),
            "peak_gradient_rate": round(peak_gradient, 6),
            "stability_margin": round(stability_margin, 6),
            "terminal_primary": round(primary_val, 5),
            "terminal_secondary": round(secondary_val, 5),
            "trajectory_preview": trajectory[:6],
        }

    def solve_ldpc_normalized_min_sum_soft_dec(self, frame: FrameT, h_sec: float = 12.0) -> OutMap:
        """Coupled solver with LdpcNormalizedMinSumSoftDecoder."""
        steps = max(4, min(int(h_sec * 2.0), 32))
        dt_step = h_sec / float(steps)
        primary_val = frame.raw_bit_error_rber_ppm
        secondary_val = frame.p99_99_read_latency_us
        ref_const = PAGES_PER_BLOCK
        trajectory: List[Dict[str, float]] = []
        integral_cost = 0.0
        peak_gradient = 0.0
        phase_state = primary_val / max(1e-6, abs(ref_const))
        for step_no in range(steps):
            t_cur = (step_no + 1) * dt_step
            err_a = (primary_val - 420.0000) / 3200.0000
            err_b = (secondary_val - 68.0000) / 280.0000
            harmonic = math.sin(0.35 * t_cur + phase_state) * math.exp(-0.08 * t_cur)
            damping_force = -self.damping_zeta * (0.65 * err_a + 0.35 * err_b) + 0.04 * harmonic
            grad_mag = abs(damping_force) / dt_step
            if grad_mag > peak_gradient:
                peak_gradient = grad_mag
            primary_val = primary_val + damping_force * 21.1000 * dt_step
            secondary_val = secondary_val - damping_force * 2.0900 * dt_step
            step_energy = 0.5 * (err_a * err_a + err_b * err_b) * dt_step
            integral_cost += step_energy
            trajectory.append({
                "t_sec": round(t_cur, 3),
                "raw_bit_error_rber_ppm": round(primary_val, 5),
                "p99_99_read_latency_us": round(secondary_val, 5),
                "control_action": round(damping_force, 6),
                "step_energy": round(step_energy, 6),
            })
        stability_margin = 1.0 / (1.0 + integral_cost + 0.1 * peak_gradient)
        status_code = "OPTIMAL_CONVERGED" if stability_margin >= 0.45 else "BOUNDARY_SATURATED"
        return {
            "coupled_subsystem": "ldpc_normalized_min_sum_soft_decoder",
            "node_id": self.node_id,
            "status_code": status_code,
            "integral_quadratic_cost": round(integral_cost, 6),
            "peak_gradient_rate": round(peak_gradient, 6),
            "stability_margin": round(stability_margin, 6),
            "terminal_primary": round(primary_val, 5),
            "terminal_secondary": round(secondary_val, 5),
            "trajectory_preview": trajectory[:6],
        }

    def solve_vth_gaussian_mixture_read_retry_(self, frame: FrameT, h_sec: float = 12.0) -> OutMap:
        """Coupled solver with VthGaussianMixtureReadRetryTuner."""
        steps = max(4, min(int(h_sec * 2.0), 32))
        dt_step = h_sec / float(steps)
        primary_val = frame.p99_99_read_latency_us
        secondary_val = frame.block_erase_wear_std
        ref_const = TLC_BITS_PER_CELL
        trajectory: List[Dict[str, float]] = []
        integral_cost = 0.0
        peak_gradient = 0.0
        phase_state = primary_val / max(1e-6, abs(ref_const))
        for step_no in range(steps):
            t_cur = (step_no + 1) * dt_step
            err_a = (primary_val - 68.0000) / 280.0000
            err_b = (secondary_val - 42.5000) / 380.0000
            harmonic = math.sin(0.35 * t_cur + phase_state) * math.exp(-0.08 * t_cur)
            damping_force = -self.damping_zeta * (0.65 * err_a + 0.35 * err_b) + 0.04 * harmonic
            grad_mag = abs(damping_force) / dt_step
            if grad_mag > peak_gradient:
                peak_gradient = grad_mag
            primary_val = primary_val + damping_force * 3.5000 * dt_step
            secondary_val = secondary_val - damping_force * 1.3250 * dt_step
            step_energy = 0.5 * (err_a * err_a + err_b * err_b) * dt_step
            integral_cost += step_energy
            trajectory.append({
                "t_sec": round(t_cur, 3),
                "p99_99_read_latency_us": round(primary_val, 5),
                "block_erase_wear_std": round(secondary_val, 5),
                "control_action": round(damping_force, 6),
                "step_energy": round(step_energy, 6),
            })
        stability_margin = 1.0 / (1.0 + integral_cost + 0.1 * peak_gradient)
        status_code = "OPTIMAL_CONVERGED" if stability_margin >= 0.45 else "BOUNDARY_SATURATED"
        return {
            "coupled_subsystem": "vth_gaussian_mixture_read_retry_tuner",
            "node_id": self.node_id,
            "status_code": status_code,
            "integral_quadratic_cost": round(integral_cost, 6),
            "peak_gradient_rate": round(peak_gradient, 6),
            "stability_margin": round(stability_margin, 6),
            "terminal_primary": round(primary_val, 5),
            "terminal_secondary": round(secondary_val, 5),
            "trajectory_preview": trajectory[:6],
        }

    def solve_cost_benefit_hot_cold_gc_victim_(self, frame: FrameT, h_sec: float = 12.0) -> OutMap:
        """Coupled solver with CostBenefitHotColdGcVictimPicker."""
        steps = max(4, min(int(h_sec * 2.0), 32))
