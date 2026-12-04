# Flash_Nand_Ssd_Ftl_Wear_Leveling_Ecc_Fullstack_Repo

Production service architecture and telemetry verification suite.

## Modules
- `backend/api/arrhenius_data_retention_charge_leakage.rs` (605 lines)
- `backend/api/cmb_hmb_dramless_l2p_cache_prefetcher.rs` (605 lines)
- `backend/api/cost_benefit_hot_cold_gc_victim_picker.rs` (605 lines)
- `backend/api/end_to_end_t10_pi_crc64_guard_verifier.py` (885 lines)
- `backend/api/telemetry_smart_log_page_wear_forecaster.py` (885 lines)
- `backend/core/multi_tenant_sr_iov_virtual_function_qos.py` (885 lines)
- `backend/core/program_disturb_read_disturb_scrubber.rs` (605 lines)
- `backend/core/slc_pseudo_cache_folding_watermarker.rs` (605 lines)
- `backend/core/thermal_throttling_nand_io_toggle_governor.py` (885 lines)
- `backend/core/zns_zone_append_l2p_radix_mapper.rs` (605 lines)
- `backend/domain/bad_block_factory_grown_retirement_map.py` (885 lines)
- `backend/domain/ldpc_normalized_min_sum_soft_decoder.rs` (605 lines)

## Running Tests
```bash
pytest -v
python -m unittest discover -s tests
```
