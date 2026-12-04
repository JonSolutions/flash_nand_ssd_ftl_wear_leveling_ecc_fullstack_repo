-- Migration 04: 004_nvme_materialized_rolling_aggregates.sql
-- Domain: Enterprise PCIe Gen5 NVMe ZNS Flash Translation Layer & Soft-Decision LDPC ECC
-- Engine: PostgreSQL 16 / TimescaleDB 2.14 Enterprise Analytical Telemetry Schema
BEGIN;

CREATE SCHEMA IF NOT EXISTS nand_ftl_core;
SET search_path TO nand_ftl_core, public;

-- Subsystem Table 1: ThermalThrottlingNandIoToggleGovernor
-- Purpose: Composite Temperature (CCTEMP) PID credit shaper scaling ONFI 5.0 2400 MT/s bu
CREATE TABLE IF NOT EXISTS nand_ftl_core.nvme_thermal_throttling_nand_io (
    record_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    session_id VARCHAR(64) NOT NULL,
    node_identifier VARCHAR(64) NOT NULL,
    sequence_number BIGINT NOT NULL CHECK (sequence_number >= 0),
    captured_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    write_amplification_waf DOUBLE PRECISION NOT NULL DEFAULT 1.38,
    raw_bit_error_rber_ppm DOUBLE PRECISION NOT NULL DEFAULT 420.0,
