import unittest

import immutablejson


class ObjectShapeTests(unittest.TestCase):
    def test_repeated_alternating_shapes_and_nested_values(self):
        value = immutablejson.loads('[{"a-b":1,"":2},{"":2,"a-b":3},{"a-b":[{}],"":5}]')
        self.assertEqual([tuple(item) for item in value], [("a-b", ""), ("", "a-b"), ("a-b", "")])
        self.assertEqual(value[2]["a-b"], (frozendict(),))
        self.assertIs(type(value[2]["a-b"][0]), frozendict)

    def test_duplicate_key_after_shape_cache_hit(self):
        value = immutablejson.loads(r'[{"a":1,"b":2},{"a":3,"\u0061":4}]')
        self.assertEqual(tuple(value[1].items()), (("a", 4),))

    def test_wide_object(self):
        import json
        obj = {str(i): i for i in range(500)}
        self.assertEqual(tuple(immutablejson.loads(json.dumps(obj)).items()), tuple(obj.items()))

    def test_numeric_compatibility(self):
        values = immutablejson.loads("[-0, 6221549419122761772e244, 18446744073709551616]")
        self.assertIs(type(values[0]), int)
        self.assertEqual(values[0], 0)
        self.assertEqual(values[1].hex(), float("6221549419122761772e244").hex())
        self.assertIs(type(values[2]), int)
        self.assertEqual(values[2], 2**64)
        with self.assertRaises(ValueError):
            immutablejson.loads("[1e400]")

    def test_depth_limit(self):
        for start, end in [("[", "]"), ('{"a":', "}")]:
            text = start * 128 + "0" + end * 128
            immutablejson.loads(text)
            with self.assertRaises(ValueError):
                immutablejson.loads(start + text + end)
