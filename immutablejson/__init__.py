"""JSON deserialization that recursively converts containers to immutable values."""

from ._immutablejson import freeze, loads

__all__ = ["freeze", "loads"]
