import json
import unittest

from immutablejson import freeze, loads


class FreezeTests(unittest.TestCase):
    def test_identity_and_independence(self):
        keys = [bytes(b"long field name").decode() for _ in range(2)]
        self.assertIsNot(*keys)
        scalars = [None, True, False, 12345678901, 1.25, keys[0]]
        for scalar in scalars:
            self.assertIs(freeze(scalar), scalar)
        data = [{key: scalars, "empty": {}} for key in keys]
        result = freeze(data)
        scalars.clear()
        data[0].clear()
        for obj, key in zip(result, keys):
            self.assertIs(type(obj), frozendict)
            self.assertEqual(tuple(obj), (key, "empty"))
            self.assertIs(next(iter(obj)), key)
            self.assertIs(type(obj["empty"]), frozendict)
            self.assertIs(obj[key][-1], keys[0])
            self.assertEqual(len(obj[key]), 6)
        self.assertEqual(freeze([]), ())

    def test_matches_loads(self):
        text = '{"a":[{},[],{"b":[1,true,null]}]}'
        def compare(a, b):
            self.assertIs(type(a), type(b))
            self.assertEqual(a, b)
            if type(a) is tuple:
                for x, y in zip(a, b):
                    compare(x, y)
            elif type(a) is frozendict:
                for key in a:
                    compare(a[key], b[key])
        compare(freeze(json.loads(text)), loads(text))

    def test_scalar_prefix_and_nested_list(self):
        label = "field".upper()
        child = [label, None]
        source = [label, 3.5, child, True]
        result = freeze(source)
        child.clear()
        self.assertEqual(result, (label, 3.5, (label, None), True))
        self.assertIs(result[0], label)
        self.assertIs(result[2][0], label)
        with self.assertRaises(TypeError):
            freeze([label, 1, object()])

    def test_mixed_list_and_tuple_nesting(self):
        source = ([1, (2, {"items": [3]})], [{"nested": (4,)}])
        result = freeze(source)
        self.assertEqual(
            result,
            ((1, (2, frozendict({"items": (3,)}))), (frozendict({"nested": (4,)}),)),
        )
        self.assertIs(type(result), tuple)
        self.assertIs(type(result[0]), tuple)
        self.assertIs(type(result[0][1]), tuple)
        self.assertIs(type(result[0][1][1]), frozendict)
        source[0][1][1]["items"].clear()
        source[0].clear()
        self.assertEqual(result[0], (1, (2, frozendict({"items": (3,)}))))

    def test_frozendict_with_mixed_nested_values(self):
        mutable = [2]
        source = frozendict(
            {"wrapped": [frozendict({"items": (1, {"deep": mutable})})]}
        )
        result = freeze(source)
        mutable.clear()
        self.assertIsNot(result, source)
        self.assertEqual(
            result,
            frozendict({"wrapped": (frozendict({"items": (1, frozendict({"deep": (2,)}))}),)}),
        )

    def test_reuses_already_frozen_containers(self):
        frozen_tuple = (1, (2, 3), frozendict({"nested": (4,)}))
        frozen_dict = frozendict({"nested": frozen_tuple})
        self.assertIs(freeze(frozen_tuple), frozen_tuple)
        self.assertIs(freeze(frozen_dict), frozen_dict)

    def test_invalid(self):
        for obj in (
            {1: 1},
            frozendict({1: 1}),
            [object()],
            (object(),),
            b'hello',
            set(),
            object(),
        ):
            with self.assertRaises(TypeError):
                freeze(obj)
        cyclic = []
        cyclic.append({"again": cyclic})
        with self.assertRaises(RecursionError):
            freeze(cyclic)
        frozen_cycle = []
        frozen_cycle.append(frozendict({"again": frozen_cycle}))
        with self.assertRaises(RecursionError):
            freeze(frozen_cycle)
        obj = None
        for _ in range(128):
            obj = [obj]
        freeze(obj)
        with self.assertRaises(RecursionError):
            freeze([obj])
