"""Installed-package smoke test: run with an interpreter that has polycore-demo installed (not the repo)."""

import polycore

assert "site-packages" in polycore.__file__, f"not the installed package: {polycore.__file__}"
assert polycore.mask_phone("+15551112222") == "+1***2222"
assert polycore.greet("Ada").startswith("Hello, Ada!")
try:
    polycore.greet(" ")
except ValueError as e:
    assert "name must not be empty" in str(e)
else:
    raise AssertionError("greet(' ') did not raise")
print(f"OK python: core {polycore.core_version()} from {polycore._core.__file__}")
