"""Runs core/tests/fixtures/utils/redaction.json against the Python binding.

Run from python/ (uv run pytest ../core/tests/python), which builds the binding
into the SDK as tac._tac_core.
"""

import json
from pathlib import Path
from typing import Any

import pytest

from tac import _tac_core as core

_CASES: list[dict[str, Any]] = json.loads(
    (Path(__file__).parents[1] / "fixtures" / "utils" / "redaction.json").read_text("utf-8")
)


@pytest.mark.parametrize("case", _CASES, ids=[f"{c['fn']}({c['input']!r})" for c in _CASES])
def test_fixture(case: dict[str, Any]) -> None:
    assert getattr(core, case["fn"])(case["input"]) == case["expected"]


# What only the binding can get wrong: missing arguments and wrong types.


@pytest.mark.parametrize("fn", ["mask_phone", "mask_email", "mask_address"])
def test_missing_argument_is_none(fn: str) -> None:
    assert getattr(core, fn)() == "***"


@pytest.mark.parametrize("fn", ["mask_phone", "mask_email", "mask_address"])
def test_rejects_non_str(fn: str) -> None:
    with pytest.raises(TypeError):
        getattr(core, fn)(14155551234)
