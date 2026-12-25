import json
import unittest

from immutablejson import freeze, thaw


class ThawTests(unittest.TestCase):
    def test_round_trip(self):
        text = '{"items":[{},[],{"scores":[1,true,null]}]}'
        frozen = freeze(json.loads(text))
        result = thaw(frozen)
        self.assertEqual(result, json.loads(text))
        self.assertIs(type(result), dict)
        self.assertIs(type(result["items"]), list)
        self.assertIs(type(result["items"][0]), dict)
        self.assertIs(type(result["items"][1]), list)
        self.assertEqual(freeze(result), frozen)
        result["items"][2]["scores"].append(4)
        self.assertEqual(frozen["items"][2]["scores"], (1, True, None))
        self.assertIs(thaw(result), result)

    def test_keys_and_scalars(self):
        key = "field name".upper()
        values = (None, True, False, 12345678901, 1.25, key, object())
        result = thaw(frozendict({key: values, (1,): ()}))
        self.assertEqual(list(result), [key, (1,)])
        self.assertIs(next(iter(result)), key)
        self.assertEqual(result[(1,)], [])
        for original, converted in zip(values, result[key], strict=True):
            self.assertIs(converted, original)

    def test_mutable_containers_stop_recursion(self):
        mapping = {"a": (1, 2)}
        sequence = [frozendict(b=3)]
        self.assertIs(thaw(mapping), mapping)
        self.assertIs(thaw(sequence), sequence)
        result = thaw((mapping, frozendict(items=sequence)))
        self.assertIs(result[0], mapping)
        self.assertIs(result[1]["items"], sequence)
        self.assertIs(type(mapping["a"]), tuple)
        self.assertIs(type(sequence[0]), frozendict)

    def test_tuple_subclass_is_unchanged(self):
        class Pair(tuple):
            pass

        pair = Pair((1, 2))
        self.assertIs(thaw(pair), pair)

    def test_depth_limit(self):
        leaf = {}
        value = leaf
        for _ in range(128):
            value = (value,)
        result = thaw(value)
        for _ in range(128):
            result = result[0]
        self.assertIs(result, leaf)
        with self.assertRaises(RecursionError):
            thaw((value,))
        with self.assertRaises(RecursionError):
            thaw(frozendict(child=value))
