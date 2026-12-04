-- Migration 04: 004_nvme_materialized_rolling_aggregates.sql
-- Domain: Enterprise PCIe Gen5 NVMe ZNS Flash Translation Layer & Soft-Decision LDPC ECC
-- Engine: PostgreSQL 16 / TimescaleDB 2.14 Enterprise Analytical Telemetry Schema
BEGIN;

CREATE SCHEMA IF NOT EXISTS nand_ftl_core;
SET search_path TO nand_ftl_core, public;

-- Subsystem Table 1: ThermalThrottlingNandIoToggleGovernor
-- Purpose: Composite Temperature (CCTEMP) PID credit shaper scaling ONFI 5.0 2400 MT/s bu
