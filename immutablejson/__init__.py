"""Convert JSON-compatible Python objects between mutable and immutable forms."""

from ._immutablejson import freeze, thaw

__all__ = ["freeze", "thaw"]
