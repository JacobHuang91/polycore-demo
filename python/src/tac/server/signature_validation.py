"""Webhook signature validation for Twilio webhooks.

This module provides utilities for validating Twilio webhook signatures
in FastAPI applications. It handles proxy headers (X-Forwarded-Proto,
X-Forwarded-Host) for environments like ngrok.

Requires: pip install "twilio-agent-connect[server]"
"""

import logging
from collections.abc import Awaitable, Callable, Mapping
from typing import Any
from urllib.parse import parse_qs, urlsplit

from fastapi import HTTPException, Request, WebSocket
from fastapi.responses import JSONResponse
from starlette.exceptions import WebSocketException
from twilio.request_validator import RequestValidator

from tac import _tac_core as _core  # Rust core, compiled into this package

logger = logging.getLogger(__name__)

_FORBIDDEN_BODY = {"error": "Invalid webhook signature"}


async def _refuse_websocket(websocket: WebSocket, status_code: int, body: dict[str, Any]) -> None:
    """Refuse a WebSocket handshake with an HTTP response, before it is accepted.

    An ASGI server without the denial-response extension can only close the
    handshake, which it answers with 403 and no body.
    """
    if "websocket.http.response" in websocket.scope.get("extensions", {}):
        await websocket.send_denial_response(JSONResponse(content=body, status_code=status_code))
    else:
        await websocket.close(code=1008)


class _WebSocketRefused(WebSocketException):
    """Raised by a WebSocket dependency to refuse the handshake with `status_code`
    and `body`. `TACFastAPIServer` registers `_on_websocket_refused` for it; on an
    app without that handler, Starlette closes the handshake (403, no body)."""

    def __init__(self, status_code: int, body: dict[str, Any]) -> None:
        super().__init__(code=1008)
        self.status_code = status_code
        self.body = body


async def _on_websocket_refused(websocket: WebSocket, exc: Exception) -> None:
    assert isinstance(exc, _WebSocketRefused)
    await _refuse_websocket(websocket, exc.status_code, exc.body)


def validate_twilio_webhook(
    request: Request,
    auth_token: str,
    body: str | Mapping[str, str],
) -> bool:
    """Validate a Twilio webhook signature.

    Verifies the X-Twilio-Signature header matches the expected signature for the
    request URL and body. Handles proxy headers (X-Forwarded-Proto, X-Forwarded-Host)
    for environments like ngrok.

    Args:
        request: FastAPI Request object containing headers and URL info.
        auth_token: Twilio Auth Token used for signature validation.
        body: Request body - pass str for JSON bodies (SMS webhooks from Conversation Orchestrator,
              where Twilio signs a ``bodySHA256`` query param and the raw body is hashed and
              compared), or pass a mapping for form-encoded bodies (Voice webhooks, where params
              are folded into the signature). Accepts dict, FormData, or any Mapping[str, str].

    Returns:
        True if signature is valid, False otherwise.
    """
    signature = request.headers.get("X-Twilio-Signature")
    if not signature:
        return False

    url = _build_url(request)

    # For JSON bodies (string), the raw body is passed so RequestValidator can verify
    # it against the bodySHA256 query param Twilio signs. For form-encoded bodies
    # (mapping), params are folded directly into the signature.
    if isinstance(body, Mapping):
        params: str | dict[str, str] = dict(body)
    else:
        # A genuine Twilio JSON webhook always carries a bodySHA256 query param; without
        # it RequestValidator can't hash the body, so fail closed rather than skip the
        # body check. (RequestValidator also raises TypeError on a str body in this case.)
        if "bodySHA256" not in parse_qs(urlsplit(url).query):
            return False
        params = body

    return signature_matches(RequestValidator(auth_token), url, params, signature)


def signature_matches(
    validator: RequestValidator,
    url: str,
    params: str | Mapping[str, str],
    signature: str,
) -> bool:
    """Whether ``signature`` is valid for ``url`` and ``params``.

    The URL's host comes from request headers, and RequestValidator raises
    ValueError on one it can't parse (an out-of-range port, say); that is a
    bad signature, not a server error.
    """
    try:
        result: bool = validator.validate(url, params, signature)
    except ValueError:
        return False
    return result


def build_http_signature_dependency(
    auth_token: str,
) -> Callable[..., Awaitable[None]]:
    """Build a FastAPI dependency that validates Twilio webhook signatures on HTTP POST routes.

    Usage:
        sig_dep = build_http_signature_dependency(auth_token)

        @app.post("/webhook", dependencies=[Depends(sig_dep)])
        async def webhook(request: Request) -> JSONResponse:
            ...
    """

    async def _validate_http_signature(request: Request) -> None:
        content_type = request.headers.get("content-type", "")
        if "application/x-www-form-urlencoded" in content_type:
            form_data = await request.form()
            body: str | Mapping[str, str] = {k: str(v) for k, v in form_data.items()}
        else:
            raw = await request.body()
            try:
                body = raw.decode("utf-8")
            except UnicodeDecodeError:
                raise HTTPException(status_code=403, detail="Invalid Twilio signature") from None

        if not validate_twilio_webhook(request, auth_token, body):
            raise HTTPException(status_code=403, detail="Invalid Twilio signature")

    return _validate_http_signature


def build_websocket_signature_dependency(
    auth_token: str,
) -> Callable[..., Awaitable[None]]:
    """Build a FastAPI dependency that validates Twilio signatures on WebSocket upgrade requests.

    Refuses the handshake with HTTP 403 before the WebSocket is accepted when
    the signature is missing or invalid.

    Usage:
        ws_dep = build_websocket_signature_dependency(auth_token)

        @app.websocket("/ws")
        async def ws_endpoint(websocket: WebSocket, _: None = Depends(ws_dep)) -> None:
            ...
    """

    async def _validate_ws_signature(websocket: WebSocket) -> None:
        if not _websocket_host(websocket):
            logger.warning("WebSocket connection rejected: missing host header")
            raise _WebSocketRefused(403, _FORBIDDEN_BODY)

        signature = websocket.headers.get("x-twilio-signature")
        if not signature:
            logger.warning(
                "WebSocket missing x-twilio-signature header. Available headers: %s",
                list(websocket.headers.keys()),
            )
            raise _WebSocketRefused(403, _FORBIDDEN_BODY)

        url, params = _build_websocket_url_and_params(websocket)
        if not signature_matches(RequestValidator(auth_token), url, params, signature):
            logger.warning(
                "WebSocket signature validation failed. URL used: %s",
                url,
            )
            raise _WebSocketRefused(403, _FORBIDDEN_BODY)

    return _validate_ws_signature


def _build_url(request: Request) -> str:
    """Build the full URL from request, handling proxy headers.

    When behind a proxy (like ngrok), the request URL may have incorrect scheme
    or host. X-Forwarded-Proto and X-Forwarded-Host (first value when several
    proxies append theirs, e.g. CloudFlare -> ALB -> k8s ingress) give the
    original URL that Twilio signed. Rebuilt by the core
    (tac_core::server::signature_validation).
    """
    url: str = _core.webhook_url(**_request_parts(request, request.url.path))
    return url


def _request_parts(request: Request | WebSocket, path: str) -> dict[str, Any]:
    """The pieces of a request the core rebuilds the signed URL from."""
    return {
        "forwarded_proto": request.headers.get("X-Forwarded-Proto"),
        "forwarded_host": request.headers.get("X-Forwarded-Host"),
        "host": request.headers.get("Host"),
        "scheme": request.url.scheme,
        "netloc": request.url.netloc,
        "path": path,
        "query": request.url.query,
    }


def _build_websocket_url_and_params(websocket: WebSocket) -> tuple[str, dict[str, str]]:
    """Build the validation URL and params from a WebSocket request.

    Twilio signs the wss:// URL it connects to. Query parameters are passed
    separately in the params dict for signature computation (not appended to the URL).
    When behind a proxy (like ngrok), X-Forwarded-Proto reports 'https' but Twilio
    signed 'wss://', so https becomes wss and http ws. Rebuilt by the core.
    """
    url, params = _core.websocket_url_and_params(**_request_parts(websocket, websocket.url.path))
    return url, dict(params)


def _websocket_host(websocket: WebSocket) -> str:
    """The host Twilio connected to, from X-Forwarded-Host or Host; empty if neither is set."""
    host: str = _core.websocket_host(
        websocket.headers.get("X-Forwarded-Host"), websocket.headers.get("Host")
    )
    return host


def _raw_websocket_url(websocket: WebSocket) -> str:
    """The full WebSocket URL with its path and query exactly as sent, as Twilio
    signs it; `websocket.url.path` is percent-decoded."""
    raw_path = websocket.scope.get("raw_path")
    path = raw_path.decode("latin-1") if raw_path else websocket.url.path
    parts = _request_parts(websocket, path)
    parts["query"] = websocket.scope.get("query_string", b"").decode("latin-1")
    url: str = _core.raw_websocket_url(**parts)
    return url
