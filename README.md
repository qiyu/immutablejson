# immutablejson

`immutablejson` is a Python 3.15+ JSON deserialization package implemented in Rust. With `loads`, JSON arrays become tuples recursively, JSON objects become built-in `frozendict` instances, and JSON scalars become their corresponding Python values.

```python
import immutablejson

result = immutablejson.loads(b'{"name":"Ada","scores":[10, 20]}')
assert result == frozendict({"name": "Ada", "scores": (10, 20)})
assert isinstance(result["scores"], tuple)
```

`loads` accepts `str` or UTF-8 `bytes`. Objects at every nesting level are immutable `frozendict` values; arrays are immutable tuples. Invalid UTF-8, malformed JSON, and nesting beyond 128 containers raise
`ValueError`. A Python string containing unpaired surrogate code points raises
`UnicodeEncodeError`. Unsupported input types raise `TypeError`.

Integer tokens, including `-0`, produce exact Python integers subject to Python's
decimal digit limit. Numbers with a decimal point or exponent produce floats.
Negative floating-point zero retains its sign. Overflow to infinity raises
`ValueError`.

`freeze(value, /)` accepts a decoded tree of built-in JSON values, including
`frozendict`. It preserves string keys and scalars by identity, converts lists
and tuples to tuples, and converts dictionaries and `frozendict` values to
`frozendict`, recursively.
Unsupported types and non-string keys raise `TypeError`. Cycles and more than
128 nested containers raise `RecursionError`.

```python
import orjson
import immutablejson

result = immutablejson.freeze(orjson.loads(b'{"scores":[10,20]}'))
assert result == frozendict(scores=(10, 20))
```

`thaw(value, /)` recursively converts built-in tuples to lists and built-in
`frozendict` objects to dictionaries, preserving keys and insertion order.
It returns all other objects unchanged, including subclasses of these types.
Recursion stops at existing lists and dictionaries, so they remain shared
with the input. More than 128 nested containers to convert raises
`RecursionError`.

```python
import immutablejson

frozen = immutablejson.loads('{"scores":[10,20]}')
editable = immutablejson.thaw(frozen)
editable["scores"].append(30)
assert frozen["scores"] == (10, 20)

existing = {"scores": (10, 20)}
assert immutablejson.thaw(existing) is existing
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
