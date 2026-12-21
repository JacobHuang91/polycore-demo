"""Installed-package smoke test for the Phase 2 Rust core.

Run with an interpreter that has polycore-demo installed from PyPI, from a folder
outside the repo, so `tac` can only come from the installed package.
"""

import tac
import tac._tac_core as core
from tac import TAC, TACConfig, mask_address, mask_email, mask_phone

assert "site-packages" in tac.__file__, f"not the installed package: {tac.__file__}"
assert "site-packages" in core.__file__, f"core not compiled into the package: {core.__file__}"
assert callable(TAC) and callable(TACConfig)
assert mask_phone("+14155551234") == "+1***1234"
assert mask_email("alice@example.com") == "a***@example.com"
assert mask_address("123 Main St, Springfield") == "12***ield"
print(f"OK python: tac {tac.__version__}, core from {core.__file__}")
