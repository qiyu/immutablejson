# immutablejson

`immutablejson` is a Python 3.15+ JSON deserialization package implemented in Rust. With `loads`, JSON arrays become tuples recursively, JSON objects become built-in `frozendict` instances, and JSON scalars become their corresponding Python values.

```python
import immutablejson

result = immutablejson.loads(b'{"name":"Ada","scores":[10, 20]}')
assert result == frozendict({"name": "Ada", "scores": (10, 20)})
assert isinstance(result["scores"], tuple)
```

`loads` accepts `str` or UTF-8 `bytes`. Objects at every nesting level are immutable `frozendict` values; arrays are immutable tuples. Invalid UTF-8 and malformed JSON raise `ValueError`; unsupported input types raise `TypeError`.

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
