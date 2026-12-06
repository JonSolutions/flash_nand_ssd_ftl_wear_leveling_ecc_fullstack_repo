//! Module: `program_disturb_read_disturb_scrubber`
//! Domain: Enterprise PCIe Gen5 NVMe ZNS Flash Translation Layer & Soft-Decision LD
//! Purpose: Wordline pass-voltage V_pass read-disturb counter and background patrol-

use std::collections::BTreeMap;

pub const PAGE_SIZE_BYTES: f64 = 16384.000000;
pub const PAGES_PER_BLOCK: f64 = 1536.000000;
pub const TLC_BITS_PER_CELL: f64 = 3.000000;
