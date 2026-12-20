"""JSON deserialization that recursively converts containers to immutable values."""

from ._immutablejson import freeze, loads, thaw

__all__ = ["freeze", "loads", "thaw"]
