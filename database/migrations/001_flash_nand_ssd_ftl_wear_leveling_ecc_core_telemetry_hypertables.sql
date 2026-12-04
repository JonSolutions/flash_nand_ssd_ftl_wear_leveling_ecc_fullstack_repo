-- Migration 01: 001_nvme_core_telemetry_hypertables.sql
-- Domain: Enterprise PCIe Gen5 NVMe ZNS Flash Translation Layer & Soft-Decision LDPC ECC
-- Engine: PostgreSQL 16 / TimescaleDB 2.14 Enterprise Analytical Telemetry Schema
BEGIN;

CREATE SCHEMA IF NOT EXISTS nand_ftl_core;
SET search_path TO nand_ftl_core, public;

-- Subsystem Table 1: ZnsZoneAppendL2pRadixMapper
-- Purpose: NVMe Zoned Namespaces (ZNS) lock-free logical-to-physical (L2P) hybrid radix t
CREATE TABLE IF NOT EXISTS nand_ftl_core.nvme_zns_zone_append_l2p_radix_ (
    record_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    session_id VARCHAR(64) NOT NULL,
    node_identifier VARCHAR(64) NOT NULL,
    sequence_number BIGINT NOT NULL CHECK (sequence_number >= 0),
    captured_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    write_amplification_waf DOUBLE PRECISION NOT NULL DEFAULT 1.38,
    raw_bit_error_rber_ppm DOUBLE PRECISION NOT NULL DEFAULT 420.0,
    kalman_residual_norm DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    covariance_trace DOUBLE PRECISION NOT NULL DEFAULT 0.001,
    mahalanobis_gate_score DOUBLE PRECISION NOT NULL DEFAULT 1.0,
    harmonic_distortion_ratio DOUBLE PRECISION NOT NULL DEFAULT 0.01,
    operational_regime VARCHAR(32) NOT NULL DEFAULT 'NOMINAL_LOCKED',
    interlock_tripped BOOLEAN NOT NULL DEFAULT FALSE,
    quality_bitmask INTEGER NOT NULL DEFAULT 255,
    payload_digest_sha256 CHAR(64) NOT NULL,
    telemetry_metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_zns_zone_append_l2_bound CHECK (write_amplification_waf <= 9.5000)
);

CREATE INDEX IF NOT EXISTS idx_zns_zone_append_l2_sess_tm
    ON nand_ftl_core.nvme_zns_zone_append_l2p_radix_ (session_id, captured_at DESC);

CREATE INDEX IF NOT EXISTS idx_zns_zone_append_l2_reg_gate
    ON nand_ftl_core.nvme_zns_zone_append_l2p_radix_ (operational_regime, interlock_tripped)
    WHERE interlock_tripped = TRUE;

CREATE OR REPLACE VIEW nand_ftl_core.vw_zns_zone_append_l2p_radix__stats AS
SELECT
    session_id,
    node_identifier,
    COUNT(*) AS sample_count,
    AVG(write_amplification_waf) AS mean_write_amplification_waf,
    STDDEV_POP(write_amplification_waf) AS stddev_write_amplification_waf,
    MIN(write_amplification_waf) AS min_write_amplification_waf,
    MAX(write_amplification_waf) AS max_write_amplification_waf,
    AVG(raw_bit_error_rber_ppm) AS mean_raw_bit_error_rber_ppm,
    AVG(kalman_residual_norm) AS avg_residual_norm,
    MAX(mahalanobis_gate_score) AS peak_mahalanobis_score,
    SUM(CASE WHEN interlock_tripped THEN 1 ELSE 0 END) AS trip_events,
    MAX(captured_at) AS latest_sample_at
FROM nand_ftl_core.nvme_zns_zone_append_l2p_radix_
GROUP BY session_id, node_identifier;

CREATE OR REPLACE FUNCTION nand_ftl_core.fn_zns_zone_append_l2p_radi_gate()
RETURNS TRIGGER AS $$
DECLARE
    v_drift_ratio DOUBLE PRECISION;
    v_energy_norm DOUBLE PRECISION;
BEGIN
    v_drift_ratio := ABS(NEW.write_amplification_waf - 1.38) / NULLIF(3.8, 0.0);
    v_energy_norm := SQRT(GREATEST(0.0, NEW.kalman_residual_norm * NEW.kalman_residual_norm));
    IF v_drift_ratio > 0.92 OR NEW.mahalanobis_gate_score > 4.50 THEN
        NEW.operational_regime := 'CRITICAL_EXCURSION_GUARD';
        NEW.interlock_tripped := TRUE;
    ELSIF v_drift_ratio > 0.65 THEN
        NEW.operational_regime := 'DEGRADED_DAMPING_ACTIVE';
    END IF;
    NEW.updated_at := NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS trg_zns_zone_append_l2_gate ON nand_ftl_core.nvme_zns_zone_append_l2p_radix_;
CREATE TRIGGER trg_zns_zone_append_l2_gate
    BEFORE INSERT OR UPDATE ON nand_ftl_core.nvme_zns_zone_append_l2p_radix_
