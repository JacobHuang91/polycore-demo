"""TwiML generation for voice channel."""

from __future__ import annotations

import json
from typing import TYPE_CHECKING, Any

from pydantic import BaseModel

from tac import _tac_core as _core  # Rust core, compiled into this package
from tac.channels.voice.twiml import TwiMLBuilderBase
from tac.models.voice import VoiceTwiMLOptionsConversationRelay
from tac.tools.handoff import studio_voice_handoff_url

if TYPE_CHECKING:
    from tac.channels.voice.conversation_relay.config import ConversationRelayProviderConfig

# Fields on VoiceTwiMLOptionsConversationRelay that the core emits as
# <ConversationRelay> attributes (snake_case → camelCase). Must stay in sync
# with VoiceTwiMLOptionsConversationRelay's field declarations — see
# _verify_attrs_in_sync.
_OPTIONAL_RELAY_ATTRS: tuple[str, ...] = tuple(_core.CONVERSATION_RELAY_ATTRS)

# Fields on VoiceTwiMLOptionsConversationRelay that this module handles specially (not via the
# generic _OPTIONAL_RELAY_ATTRS loop) — the websocket_url (emitted as the
# ``<ConversationRelay url=...>`` attribute, resolved from the positional
# ``websocket_url`` arg or ``options.websocket_url``), the action_url, the
# <Language> children list, the <Parameter> children dict, and the extra
# escape hatch.
_HANDLED_OUTSIDE_LOOP = {
    "websocket_url",
    "action_url",
    "languages",
    "custom_parameters",
    "extra",
}


def _verify_attrs_in_sync() -> None:
    """Fail fast at import time if VoiceTwiMLOptionsConversationRelay grows a field that isn't
    accounted for here — either it's a new ConversationRelay attribute that
    needs to go in _OPTIONAL_RELAY_ATTRS, or it's special-cased and should
    be added to _HANDLED_OUTSIDE_LOOP.
    """
    declared = set(VoiceTwiMLOptionsConversationRelay.model_fields)
    accounted = set(_OPTIONAL_RELAY_ATTRS) | _HANDLED_OUTSIDE_LOOP
    missing = declared - accounted
    extra = accounted - declared
    if missing:
        raise RuntimeError(
            f"VoiceTwiMLOptionsConversationRelay field(s) {sorted(missing)} not handled by "
            "twiml.py — add to _OPTIONAL_RELAY_ATTRS or _HANDLED_OUTSIDE_LOOP."
        )
    if extra:
        raise RuntimeError(
            f"twiml.py references VoiceTwiMLOptionsConversationRelay field(s) {sorted(extra)} that "
            "no longer exist on the model."
        )


_verify_attrs_in_sync()


def generate_twiml(
    websocket_url: str | None = None,
    options: VoiceTwiMLOptionsConversationRelay | dict[str, Any] | None = None,
) -> str:
    """
    Generate TwiML XML for ConversationRelay.

    This is a low-level function. Most users should call
    ``VoiceChannel.handle_incoming_call`` instead — it layers in TAC defaults,
    static ``twiml_options`` from ``ConversationRelayProviderConfig``, and any per-call
    customizer output.

    The WebSocket URL may be passed positionally or as ``options.websocket_url``
    (positional wins when both are given), so a caller can pass everything in one
    object: ``generate_twiml(options=VoiceTwiMLOptionsConversationRelay(websocket_url=...))``.

    When ``options.conversation_id`` is set, ``conversation_configuration`` is
    omitted: ConversationRelay applies the configuration's grouping rules and
    ignores the ID when both are present. An empty ``conversation_id`` counts
    as unset and is not emitted.

    Args:
        websocket_url: Public WebSocket URL for ConversationRelay
            (e.g. ``'wss://example.ngrok.app/ws'``). Optional if
            ``options.websocket_url`` is set.
        options: Optional ``VoiceTwiMLOptionsConversationRelay`` (or dict). See that model
            for supported fields. Newly-added ConversationRelay attributes
            not yet typed on the model can be passed via ``extra``.

    Returns:
        TwiML XML string ready to return to Twilio.

    Raises:
        ValueError: If no WebSocket URL is provided via either source.

    Example:
        >>> twiml = generate_twiml(
        ...     "wss://example.com/voice",
        ...     VoiceTwiMLOptionsConversationRelay(
        ...         welcome_greeting="Hello!",
        ...         conversation_configuration="conv_configuration_xxxx",
        ...     ),
        ... )
    """
    if options is None:
        options = VoiceTwiMLOptionsConversationRelay()
    elif isinstance(options, dict):
        options = VoiceTwiMLOptionsConversationRelay(**options)

    # The core (tac_core::channels::voice::conversation_relay::twiml) resolves
    # the URL (positional wins over options.websocket_url) and writes the XML.
    return _core.conversation_relay_twiml(websocket_url, _options_json(options))


def _options_json(options: VoiceTwiMLOptionsConversationRelay) -> str:
    """The options as the core reads them: JSON with this model's field names.
    ``custom_parameters`` keeps its aliases and its None values (skipped by the
    core), as the TwiML did before."""
    data = options.model_dump(exclude_none=True, exclude={"custom_parameters"})
    params = options.custom_parameters
    if isinstance(params, BaseModel):
        data["custom_parameters"] = params.model_dump(by_alias=True, exclude_none=True)
    elif params is not None:
        data["custom_parameters"] = params
    # default=str: a value JSON can't hold is written the way str() writes it.
    return json.dumps(data, default=str)


DEFAULT_WELCOME_GREETING = "Hello! How can I assist you today?"


class TwiMLBuilderConversationRelay(TwiMLBuilderBase):
    """Builds the TwiML for a ConversationRelay call, owning every layering
    and resolution decision so ``VoiceChannel`` doesn't have to.

    Takes ``TACConfig`` and ``ConversationRelayProviderConfig`` wholesale (not individual
    derived values) so a later change to either — a new field, a new default
    — is a change to this class alone, not a change to what ``VoiceChannel``
    has to compute and hand over.
    """

    channel_config: ConversationRelayProviderConfig

    def build(
        self,
        caller: str,
        *,
        host: VoiceTwiMLOptionsConversationRelay | None = None,
        per_call: VoiceTwiMLOptionsConversationRelay | None = None,
        websocket_url: str | None = None,
    ) -> str:
        """Build the TwiML XML for one call.

        Args:
            caller: Name of the calling method, used in the "no WebSocket URL"
                error so it points at the API the developer actually called.
            host: Per-call overrides from the host owning the route (e.g. a
                per-call ``websocket_url`` with an affinity token). Lowest of
                the three option layers.
            per_call: Per-call overrides — the ``on_inbound_call_twiml``
                customizer's output for inbound, or
                ``InitiateVoiceConversationOptions.twiml_options`` for outbound.
                Highest layer.
            websocket_url: Dedicated per-call WebSocket override that wins over
                any ``websocket_url`` coming through the option layers. Used by
                outbound, which takes it as its own argument.

        Raises:
            ValueError: If no layer and no ``TACConfig``-derived default
                supplies a WebSocket URL.
        """
        return self.build_resolved(
            caller, self.resolve_options(host, per_call), websocket_url=websocket_url
        )

    def build_resolved(
        self,
        caller: str,
        merged: VoiceTwiMLOptionsConversationRelay,
        *,
        websocket_url: str | None = None,
    ) -> str:
        """Build the TwiML XML from options already merged by
        :meth:`resolve_options`. ``websocket_url`` is the dedicated per-call
        override described on :meth:`build`."""
        if websocket_url is not None:
            resolved_websocket_url = websocket_url
        elif merged.websocket_url is not None:
            resolved_websocket_url = merged.websocket_url
        elif (default_url := self._default_websocket_url()) is not None:
            resolved_websocket_url = default_url
        else:
            raise self._missing_websocket_url_error(caller)

        return generate_twiml(resolved_websocket_url, merged)

    def resolve_options(
        self,
        host: VoiceTwiMLOptionsConversationRelay | None,
        per_call: VoiceTwiMLOptionsConversationRelay | None,
    ) -> VoiceTwiMLOptionsConversationRelay:
        """Layer TwiML options, lowest precedence first: TAC defaults →
        ``host`` (calling host's per-call values) → ``default_twiml_options`` →
        ``per_call`` (application customizer output for inbound, or
        ``InitiateVoiceConversationOptions.twiml_options`` for outbound).
        """
        merged = VoiceTwiMLOptionsConversationRelay(
            welcome_greeting=DEFAULT_WELCOME_GREETING,
            conversation_configuration=self.tac_config.conversation_configuration_id,
            action_url=self._resolve_action_url(host, per_call),
        )
        # action_url is resolved above via _resolve_action_url, so skip it here.
        if host is not None:
            self._overlay_fields(merged, host, skip={"action_url"})
        if self.channel_config.default_twiml_options is not None:
            self._overlay_fields(
                merged, self.channel_config.default_twiml_options, skip={"action_url"}
            )
        if per_call is not None:
            self._overlay_fields(merged, per_call, skip={"action_url"})
        return merged

    def _resolve_action_url(
        self,
        host: VoiceTwiMLOptionsConversationRelay | None,
        customized: VoiceTwiMLOptionsConversationRelay | None,
    ) -> str | None:
        """Resolve the TwiML ``<Connect action=...>`` URL.

        Precedence (highest to lowest):
          1. application customizer
          2. channel ``default_twiml_options``
          3. ``host`` (calling host's per-call options)
          4. Studio handoff (when ``studio_handoff_flow_sid`` is configured)
          5. Channel default — derived from ``TACConfig.voice_public_domain``
             + ``TACConfig.voice_action_path``.

        User-expressed intent (Studio handoff is configured explicitly on
        ``TACConfig``) beats the SDK's generated cleanup default. If a user
        sets both Studio handoff and runs in relay-only mode, Studio wins
        for that call — the session-cleanup URL is skipped, same as if they
        had set any other action_url via customizer or static options.

        Explicit ``action_url=None`` on a layer suppresses
        ``<Connect action=...>`` entirely — all lower layers are skipped.
        Use this to disable the cleanup callback for a specific call (e.g.
        from a customizer) or channel-wide. ``action_url`` left unset (not
        in ``model_fields_set``) falls through to the next layer.
        """
        if customized is not None and "action_url" in customized.model_fields_set:
            return customized.action_url
        if (
            self.channel_config.default_twiml_options is not None
            and "action_url" in self.channel_config.default_twiml_options.model_fields_set
        ):
            return self.channel_config.default_twiml_options.action_url
        if host is not None and "action_url" in host.model_fields_set:
            return host.action_url
        if self.tac_config.studio_handoff_flow_sid:
            return studio_voice_handoff_url(
                self.tac_config.account_sid,
                self.tac_config.studio_handoff_flow_sid,
            )
        # Channel default. None if no public domain is set; that's fine
        # because every layer above this one is already exhausted.
        domain = self.tac_config.voice_callback_domain
        if domain:
            return self.tac_config._tag_callback_url(
                f"https://{domain}{self.tac_config.voice_action_path}"
            )
        return None
