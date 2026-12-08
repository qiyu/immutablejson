import unittest

import immutablejson


class LoadsTests(unittest.TestCase):
    def test_nested_arrays_and_objects(self):
        result = immutablejson.loads('{"items":[1,{"nested":[true,null]}]}')
        self.assertEqual(result, frozendict({"items": (1, frozendict({"nested": (True, None)}))}))
        self.assertIs(type(result), frozendict)
        self.assertIsInstance(result["items"], tuple)
        self.assertIs(type(result["items"][1]), frozendict)

    def test_objects_are_immutable_and_hashable(self):
        result = immutablejson.loads('{"a":1,"b":{"c":2}}')
        with self.assertRaises(TypeError):
            result["a"] = 3
        with self.assertRaises(TypeError):
            result["b"]["c"] = 4
        self.assertIsInstance(hash(result), int)
        self.assertEqual(list(result), ["a", "b"])

    def test_top_level_array(self):
        self.assertEqual(immutablejson.loads("[1, 2]"), (1, 2))

    def test_scalar_values(self):
        self.assertEqual(immutablejson.loads("42"), 42)
        self.assertEqual(immutablejson.loads('"hello"'), "hello")
        self.assertIsNone(immutablejson.loads("null"))

    def test_bytes_input(self):
        self.assertEqual(immutablejson.loads(b"[true, false]"), (True, False))

    def test_invalid_json_raises_value_error(self):
        with self.assertRaisesRegex(ValueError, "invalid JSON"):
            immutablejson.loads("{")

    def test_invalid_utf8_raises_value_error(self):
        with self.assertRaisesRegex(ValueError, "UTF-8"):
            immutablejson.loads(b"\xff")

    def test_unsupported_type_raises_type_error(self):
        with self.assertRaisesRegex(TypeError, "str or bytes"):
            immutablejson.loads(123)


if __name__ == "__main__":
    unittest.main()
