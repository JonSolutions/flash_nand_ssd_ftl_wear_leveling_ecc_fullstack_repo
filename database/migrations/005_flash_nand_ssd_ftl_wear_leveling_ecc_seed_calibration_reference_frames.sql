-- Migration 05: 005_nvme_seed_calibration_reference_frames.sql
-- Domain: Enterprise PCIe Gen5 NVMe ZNS Flash Translation Layer & Soft-Decision LDPC ECC
-- Engine: PostgreSQL 16 / TimescaleDB 2.14 Enterprise Analytical Telemetry Schema
BEGIN;

CREATE SCHEMA IF NOT EXISTS nand_ftl_core;
SET search_path TO nand_ftl_core, public;

-- Subsystem Table 1: MultiTenantSrIovVirtualFunctionQos
-- Purpose: PCIe SR-IOV 64 Virtual Function IOPS and bandwidth token-bucket isolation enfo
