//! Module: `slc_pseudo_cache_folding_watermarker`
//! Domain: Enterprise PCIe Gen5 NVMe ZNS Flash Translation Layer & Soft-Decision LD
//! Purpose: Dynamic pSLC burst-buffer allocation and background TLC 3-page on-die co

use std::collections::BTreeMap;

pub const PAGE_SIZE_BYTES: f64 = 16384.000000;
pub const PAGES_PER_BLOCK: f64 = 1536.000000;
