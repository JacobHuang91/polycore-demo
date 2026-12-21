"""TwiML generation for Media Streams (``<Connect><Stream>``) providers.

See https://www.twilio.com/docs/voice/twiml/stream for the ``<Stream>`` verb.
"""

from __future__ import annotations

import json
from typing import Any

from tac import _tac_core as _core  # Rust core, compiled into this package
from tac.channels.voice.media_streams.config import MediaStreamsProviderConfig
from tac.channels.voice.twiml import TwiMLBuilderBase
from tac.models.voice import VoiceTwiMLOptionsMediaStreams


def generate_twiml(
    websocket_url: str | None = None,
    options: VoiceTwiMLOptionsMediaStreams | dict[str, Any] | None = None,
) -> str:
    """Generate TwiML that connects the call to a bidirectional Media Stream.

    The WebSocket URL may be passed positionally or as ``options.websocket_url``
    (positional wins when both are given), so a caller can pass everything in
    one object: ``generate_twiml(options=VoiceTwiMLOptionsMediaStreams(websocket_url=...))``.

    Args:
        websocket_url: Public ``wss://`` URL of the WebSocket endpoint Twilio
            should stream call audio to (the ``<Stream url=...>`` attribute).
            Optional if ``options.websocket_url`` is set.
        options: Optional ``VoiceTwiMLOptionsMediaStreams`` (or dict).

    Returns:
        TwiML XML string ready to return to Twilio.

    Raises:
        ValueError: If no WebSocket URL is provided via either source.
    """
    if options is None:
        options = VoiceTwiMLOptionsMediaStreams()
    elif isinstance(options, dict):
        options = VoiceTwiMLOptionsMediaStreams(**options)

    # The core (tac_core::channels::voice::media_streams::twiml) resolves the
    # URL (positional wins over options.websocket_url) and writes the XML.
    data = options.model_dump(exclude_none=True, exclude={"custom_parameters"})
    if options.custom_parameters is not None:
        data["custom_parameters"] = options.custom_parameters
    return _core.media_streams_twiml(websocket_url, json.dumps(data, default=str))


class TwiMLBuilderMediaStreams(TwiMLBuilderBase):
    """Builds the TwiML for a Media Streams call, owning the layering and
    WebSocket URL resolution so the provider doesn't have to.
    """

    channel_config: MediaStreamsProviderConfig
    # Twilio rejects a <Stream> URL with a query string.
    _websocket_url_takes_query = False

    def build(
        self,
        caller: str,
        *,
        host: VoiceTwiMLOptionsMediaStreams | None = None,
        per_call: VoiceTwiMLOptionsMediaStreams | None = None,
        websocket_url: str | None = None,
    ) -> str:
        """Build the TwiML XML for one call.

        TwiML fields are merged per-field, highest precedence first:
          1. ``per_call`` — the ``on_inbound_call_twiml`` customizer's output
             for inbound, or ``InitiateVoiceConversationOptions.twiml_options``
             for outbound.
          2. ``MediaStreamsProviderConfig.default_twiml_options`` — channel-wide defaults
          3. ``host`` — per-call transport facts supplied by the host (e.g. a
             per-call ``websocket_url`` with an affinity token)
          4. TAC defaults: the WebSocket URL derived from
             ``TACConfig.voice_public_domain`` + ``voice_websocket_path``

        Args:
            caller: Name of the calling method, used in the "no WebSocket URL"
                error so it points at the API the developer actually called.
            host: Per-call overrides from the host owning the route.
            per_call: Per-call overrides — the ``on_inbound_call_twiml``
                customizer's output for inbound, or
                ``InitiateVoiceConversationOptions.twiml_options`` for outbound.
            websocket_url: Dedicated per-call WebSocket override that wins over
                any ``websocket_url`` coming through the option layers. Used by
                outbound, which takes it as its own argument.

        Raises:
            ValueError: If no layer and no ``TACConfig``-derived default
                supplies a WebSocket URL.
        """
        merged = self._build_twiml_options(host, per_call)

        if websocket_url is not None:
            resolved_websocket_url = websocket_url
        elif merged.websocket_url is not None:
            resolved_websocket_url = merged.websocket_url
        elif (default_url := self._default_websocket_url()) is not None:
            resolved_websocket_url = default_url
        else:
            raise self._missing_websocket_url_error(caller)

        return generate_twiml(resolved_websocket_url, merged)

    def _build_twiml_options(
        self,
        host: VoiceTwiMLOptionsMediaStreams | None,
        per_call: VoiceTwiMLOptionsMediaStreams | None,
    ) -> VoiceTwiMLOptionsMediaStreams:
        """Layer TwiML options, lowest precedence first: ``host`` →
        ``default_twiml_options`` → ``per_call`` (the ``on_inbound_call_twiml``
        customizer's output).
        """
        merged = VoiceTwiMLOptionsMediaStreams()
        if host is not None:
            self._overlay_fields(merged, host)
        if self.channel_config.default_twiml_options is not None:
            self._overlay_fields(merged, self.channel_config.default_twiml_options)
        if per_call is not None:
            self._overlay_fields(merged, per_call)
        return merged
