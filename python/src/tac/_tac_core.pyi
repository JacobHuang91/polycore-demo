# The Rust core (core/crates/tac-core-py), compiled into this package.

# utils.redaction
def mask_phone(value: str | None = None) -> str: ...
def mask_email(value: str | None = None) -> str: ...
def mask_address(value: str | None = None) -> str: ...

# channels.voice.{conversation_relay,media_streams}.twiml. options_json is the
# merged options as JSON with the Python field names. Raises ValueError.
CONVERSATION_RELAY_ATTRS: list[str]

def conversation_relay_twiml(
    websocket_url: str | None = None, options_json: str | None = None
) -> str: ...
def media_streams_twiml(
    websocket_url: str | None = None, options_json: str | None = None
) -> str: ...

# channels.base. Raises ValueError (not in allowlist) or RuntimeError (no default).
def resolve_outbound_from(
    requested: str | None, allowlist: list[str], default: str | None, channel: str
) -> str: ...

# channels.voice.provider
def is_unconfigured_dialed_number(dialed: str | None, phone_numbers: list[str]) -> bool: ...

# adapters.prompt_builder. input_json: {"profile_traits", "trait_groups", "memory"}.
def build_memory_prompt(input_json: str) -> str | None: ...
def compose_memory_prompt(system_prompt: str | None, input_json: str) -> str: ...
def profile_prompt(input_json: str) -> str | None: ...
def memory_prompts(input_json: str) -> list[str]: ...

# server.signature_validation
def webhook_url(
    *,
    forwarded_proto: str | None,
    forwarded_host: str | None,
    host: str | None,
    scheme: str,
    netloc: str,
    path: str,
    query: str,
) -> str: ...
def websocket_url_and_params(
    *,
    forwarded_proto: str | None,
    forwarded_host: str | None,
    host: str | None,
    scheme: str,
    netloc: str,
    path: str,
    query: str,
) -> tuple[str, list[tuple[str, str]]]: ...
def raw_websocket_url(
    *,
    forwarded_proto: str | None,
    forwarded_host: str | None,
    host: str | None,
    scheme: str,
    netloc: str,
    path: str,
    query: str,
) -> str: ...
def websocket_host(forwarded_host: str | None, host: str | None) -> str: ...
