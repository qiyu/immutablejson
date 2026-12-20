from typing import overload

type JSONValue = None | bool | int | float | str | tuple[JSONValue, ...] | frozendict[str, JSONValue]

def loads(data: str | bytes, /) -> JSONValue: ...

type _Decoded = None | bool | int | float | str | list[_Decoded] | tuple[_Decoded, ...] | dict[str, _Decoded] | frozendict[str, _Decoded]

def freeze(value: _Decoded, /) -> JSONValue: ...

type _Mutable = None | bool | int | float | str | list[_Mutable] | dict[str, _Mutable]

@overload
def thaw(value: JSONValue, /) -> _Mutable: ...
@overload
def thaw[T: list | dict](value: T, /) -> T: ...
@overload
def thaw(value: object, /) -> object: ...
