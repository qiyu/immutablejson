import math
import unittest

import immutablejson


class VisitorTests(unittest.TestCase):
    def test_empty_containers_and_duplicate_escaped_key(self):
        result = immutablejson.loads(r'{"a":0,"z":{},"\u0061":[{},[]]}')
        self.assertIs(type(result), frozendict)
        self.assertEqual(tuple(result), ("a", "z"))
        self.assertIs(type(result["z"]), frozendict)
        self.assertIs(type(result["a"]), tuple)
        self.assertIs(type(result["a"][0]), frozendict)
        self.assertIs(type(result["a"][1]), tuple)
        self.assertEqual(result["a"], (frozendict(), ()))

    def test_numeric_boundaries(self):
        values = immutablejson.loads("[-9223372036854775808,18446744073709551615,-0.0,5e-324]")
        self.assertEqual(values, (-(2**63), 2**64 - 1, 0.0, 5e-324))
        self.assertIs(type(values[1]), int)
        self.assertEqual(math.copysign(1, values[2]), -1)
        with self.assertRaises(ValueError):
            immutablejson.loads("1e400")

    def test_trailing_input(self):
        with self.assertRaisesRegex(ValueError, "invalid JSON"):
            immutablejson.loads(b'{"ok":true} null')
