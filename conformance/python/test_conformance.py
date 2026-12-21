"""Runs every conformance feature against the Python SDK, through its public API.

A feature (conformance/features/**/*.json) is an optional `config` (TACConfig
fields), an optional voice `channel`, a list of `steps` and `expect.results`,
the result of each step, compared exactly. Names are Python's; the TypeScript
harness converts them.
"""

from __future__ import annotations

import asyncio
import importlib
import inspect
import json
import os
import socket
from pathlib import Path
from typing import Any

import pytest
from pydantic import BaseModel

FEATURES = Path(__file__).resolve().parents[1] / "features"
FEATURE_FILES = sorted(FEATURES.rglob("*.json"))


class NetworkBlockedError(RuntimeError):
    pass


@pytest.fixture(autouse=True)
def _isolated(monkeypatch: pytest.MonkeyPatch) -> None:
    """No network, and no TAC settings from the environment."""

    def refuse(*args: Any, **kwargs: Any) -> Any:
        raise NetworkBlockedError("network blocked: the SDK sent a request")

    monkeypatch.setattr(socket.socket, "connect", refuse)
    monkeypatch.setattr(socket, "create_connection", refuse)
    for name in list(os.environ):
        if name.startswith(("TWILIO_", "CONVERSATION_INTELLIGENCE_", "OPENAI_")):
            monkeypatch.delenv(name)
    monkeypatch.setenv("TAC_ANALYTICS_DISABLED", "true")


def resolve(path: str) -> Any:
    """`adapters.MemoryPromptBuilder.compose` → that attribute of `tac.adapters`.

    Segments before the first capitalized one (or before the last, for a
    function) name the module under `tac`.
    """
    parts = path.split(".")
    split = next((i for i, p in enumerate(parts) if p[:1].isupper()), len(parts) - 1)
    obj: Any = importlib.import_module(".".join(["tac", *parts[:split]]))
    for part in parts[split:]:
        obj = getattr(obj, part)
    return obj


def build(value: Any) -> Any:
    """Arguments: `{"$new": "<type>", "args": [...]}` constructs an SDK type."""
    if isinstance(value, list):
        return [build(v) for v in value]
    if isinstance(value, dict):
        if "$new" in value:
            cls = resolve(value["$new"])
            args = build(value.get("args", []))
            if isinstance(cls, type) and issubclass(cls, BaseModel) and len(args) == 1:
                return cls.model_validate(args[0])
            return cls(*args)
        return {k: build(v) for k, v in value.items()}
    return value


def plain(result: Any) -> Any:
    if result is None or isinstance(result, (str, int, float, bool)):
        return result
    if isinstance(result, (list, tuple)):
        return [plain(r) for r in result]
    return str(result)


def make_voice_channel(config: dict[str, Any], channel: dict[str, Any] | None) -> Any:
    from tac import TAC
    from tac.channels.voice import VoiceChannel

    tac = TAC(config)
    channel = dict(channel or {})
    if channel.pop("provider", "conversation_relay") == "openai_realtime":
        from tac.channels.voice.media_streams.openai_realtime import OpenAIRealtimeProviderConfig

        return VoiceChannel(tac, config=OpenAIRealtimeProviderConfig(**channel))
    return VoiceChannel(tac)


def twiml_options(channel: dict[str, Any] | None, options: dict[str, Any] | None) -> Any:
    if options is None:
        return None
    from tac.models.voice import VoiceTwiMLOptionsConversationRelay, VoiceTwiMLOptionsMediaStreams

    if (channel or {}).get("provider") == "openai_realtime":
        return VoiceTwiMLOptionsMediaStreams.model_validate(options)
    return VoiceTwiMLOptionsConversationRelay.model_validate(options)


def signed_request(config: dict[str, Any], voice: Any, step: dict[str, Any]) -> int:
    from fastapi.testclient import TestClient
    from twilio.request_validator import RequestValidator

    from tac.server import TACFastAPIServer

    server = TACFastAPIServer(voice.tac, voice_channel=voice)
    form = step.get("form", {})
    headers = dict(step.get("headers", {}))
    headers["X-Twilio-Signature"] = RequestValidator(config["auth_token"]).compute_signature(
        step["signed_url"], form
    )
    with TestClient(server.app) as client:
        response = client.post(step["path"], data=form, headers=headers)
    return response.status_code


async def run_step(feature: dict[str, Any], step: dict[str, Any]) -> Any:
    config, channel = feature.get("config", {}), feature.get("channel")
    if "call" in step:
        result = resolve(step["call"])(*build(step.get("args", [])))
    elif "incoming_call" in step:
        from tac.models.voice import TwiMLRequest

        voice = make_voice_channel(config, channel)
        result = voice.handle_incoming_call(
            TwiMLRequest.model_validate(step["incoming_call"]),
            host_twiml_options=twiml_options(channel, step.get("twiml_options")),
        )
    elif "outbound_call" in step:
        from tac.models.outbound import InitiateVoiceConversationOptions

        voice = make_voice_channel(config, channel)
        options = InitiateVoiceConversationOptions.model_validate(step["outbound_call"])
        result = voice.initiate_outbound_conversation(options)
    elif "signed_request" in step:
        return signed_request(config, make_voice_channel(config, channel), step["signed_request"])
    else:
        raise ValueError(f"unknown step: {step}")
    if inspect.isawaitable(result):
        result = await result
    return plain(result)


async def run_feature(feature: dict[str, Any]) -> list[Any]:
    results = []
    for step in feature["steps"]:
        try:
            results.append(await run_step(feature, step))
        except Exception as e:  # the error is the step's result, a blocked request included
            results.append({"error": str(e)})
    return results


@pytest.mark.parametrize("path", FEATURE_FILES, ids=lambda p: str(p.relative_to(FEATURES)))
def test_feature(path: Path) -> None:
    feature = json.loads(path.read_text())
    actual = asyncio.run(run_feature(feature))
    if os.environ.get("CONFORMANCE_RECORD"):  # write what this SDK does as the expectation
        feature["expect"] = {"results": actual}
        path.write_text(json.dumps(feature, indent=2, ensure_ascii=False) + "\n")
        return
    expected = feature["expect"]["results"]
    for i, (step, want, got) in enumerate(zip(feature["steps"], expected, actual, strict=True)):
        assert got == want, (
            f"step {i} {json.dumps(step)}\n  expected: {want!r}\n  actual:   {got!r}"
        )
