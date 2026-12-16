"""Demo Python SDK. The logic is in the Rust core, compiled in as `polycore._core`."""

from polycore import _core

__all__ = ["core_version", "greet", "mask_phone"]


def core_version() -> str:
    """Version of the Rust core compiled into this package."""
    return _core.version()


def mask_phone(value: str | None = None) -> str:
    """Mask a phone number, keeping the first 2 and last 4 characters."""
    return _core.mask_phone(value)


def greet(name: str) -> str:
    """Greet someone. Raises `ValueError` for an empty or blank name."""
    return _core.greet(name)
