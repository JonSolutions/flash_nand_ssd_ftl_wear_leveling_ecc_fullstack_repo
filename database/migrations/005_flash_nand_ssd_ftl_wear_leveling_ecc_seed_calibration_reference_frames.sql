-- Migration 05: 005_nvme_seed_calibration_reference_frames.sql
-- Domain: Enterprise PCIe Gen5 NVMe ZNS Flash Translation Layer & Soft-Decision LDPC ECC
-- Engine: PostgreSQL 16 / TimescaleDB 2.14 Enterprise Analytical Telemetry Schema
BEGIN;

CREATE SCHEMA IF NOT EXISTS nand_ftl_core;
SET search_path TO nand_ftl_core, public;

-- Subsystem Table 1: MultiTenantSrIovVirtualFunctionQos
-- Purpose: PCIe SR-IOV 64 Virtual Function IOPS and bandwidth token-bucket isolation enfo
CREATE TABLE IF NOT EXISTS nand_ftl_core.nvme_multi_tenant_sr_iov_virtua (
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
    CONSTRAINT chk_multi_tenant_sr_io_bound CHECK (write_amplification_waf <= 9.5000)
);

CREATE INDEX IF NOT EXISTS idx_multi_tenant_sr_io_sess_tm
    ON nand_ftl_core.nvme_multi_tenant_sr_iov_virtua (session_id, captured_at DESC);

CREATE INDEX IF NOT EXISTS idx_multi_tenant_sr_io_reg_gate
    ON nand_ftl_core.nvme_multi_tenant_sr_iov_virtua (operational_regime, interlock_tripped)
    WHERE interlock_tripped = TRUE;

CREATE OR REPLACE VIEW nand_ftl_core.vw_multi_tenant_sr_iov_virtua_stats AS
SELECT
    session_id,
