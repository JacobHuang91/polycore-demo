"""Run the shared fixtures through the Python binding."""

import json
from pathlib import Path

import pytest

import tac_core

FIXTURES = json.loads(
    (Path(__file__).parents[2] / "fixtures" / "redaction.json").read_text(encoding="utf-8")
)


@pytest.mark.parametrize(
    "case", FIXTURES["redact_twiml_parameters"], ids=lambda c: c["name"]
)
def test_redact_twiml_parameters(case: dict[str, str]) -> None:
    assert tac_core.redact_twiml_parameters(case["input"]) == case["expected"]


def test_mask() -> None:
    assert tac_core.MASK == "***"


def test_rejects_non_str() -> None:
    with pytest.raises(TypeError):
        tac_core.redact_twiml_parameters(None)  # type: ignore[arg-type]
