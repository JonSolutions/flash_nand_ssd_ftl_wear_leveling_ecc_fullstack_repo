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
