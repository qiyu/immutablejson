# immutablejson

`immutablejson` converts JSON-compatible Python objects between mutable and
immutable forms. It uses Rust and PyO3 and requires Python 3.15 or later for
the built-in `frozendict` type.

```python
import json
from immutablejson import freeze, thaw

data = freeze(json.loads('{"name":"Ada","scores":[10,20]}'))
assert data == frozendict(name="Ada", scores=(10, 20))

editable = thaw(data)
editable["scores"].append(30)
assert data["scores"] == (10, 20)
assert freeze(editable)["scores"] == (10, 20, 30)
```

## Migrating from 0.2.x

Version 0.3.0 removes `immutablejson.loads()`. Replace
`immutablejson.loads(text)` with `freeze(json.loads(text))`.
Your decoder handles text encoding, JSON syntax, numeric precision and
parse errors. Passing a string directly to `freeze()` returns that string.

You can also use `freeze(orjson.loads(text))` with orjson, or
`freeze(response.json())` with an HTTP response.

## API

`freeze(value, /)` accepts a decoded tree of built-in JSON values, including
`frozendict`. It preserves string keys and scalars by identity, converts lists
and tuples to tuples, and converts dictionaries and `frozendict` values to
`frozendict`, recursively.
Unsupported types and non-string keys raise `TypeError`. Cycles and more than
128 nested containers raise `RecursionError`.

`thaw(value, /)` recursively converts built-in tuples to lists and built-in
`frozendict` objects to dictionaries, preserving keys and insertion order.
It returns all other objects unchanged, including subclasses of these types.
Recursion stops at existing lists and dictionaries, so they remain shared
with the input. More than 128 nested containers to convert raises
`RecursionError`.

```python
from immutablejson import thaw

existing = {"scores": (10, 20)}
assert thaw(existing) is existing
assert existing["scores"] == (10, 20)
```

## Build from source

Install Python 3.15, Rust, and maturin, then run:

```sh
python -m pip install maturin
maturin develop --release
```

## Development checks

```sh
maturin develop
python -m unittest discover -s tests
```
