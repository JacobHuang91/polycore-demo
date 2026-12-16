import json
from pathlib import Path

import pytest

import polycore

FIXTURES = Path(__file__).resolve().parents[2] / "core" / "tests" / "fixtures"


@pytest.mark.parametrize("case", json.loads((FIXTURES / "mask_phone.json").read_text()))
def test_mask_phone_fixtures(case: dict) -> None:
    assert polycore.mask_phone(case["input"]) == case["expected"]


def test_greet() -> None:
    assert polycore.greet("Ada").startswith("Hello, Ada!")


def test_greet_error_becomes_value_error() -> None:
    with pytest.raises(ValueError, match="name must not be empty"):
        polycore.greet("   ")


def test_core_version() -> None:
    assert polycore.core_version() == "0.1.0"
