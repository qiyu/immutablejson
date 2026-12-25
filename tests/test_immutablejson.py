import unittest

import immutablejson


class PublicAPITests(unittest.TestCase):
    def test_exports(self):
        self.assertCountEqual(immutablejson.__all__, ["freeze", "thaw"])
        self.assertFalse(hasattr(immutablejson, "loads"))
        self.assertFalse(hasattr(immutablejson._immutablejson, "loads"))

    def test_immutable_and_hashable(self):
        frozen = immutablejson.freeze({"a": 1, "b": {"c": [2]}})
        with self.assertRaises(TypeError):
            frozen["a"] = 3
        with self.assertRaises(TypeError):
            frozen["b"]["c"] = 4
        self.assertIsInstance(hash(frozen), int)
        self.assertEqual(list(frozen), ["a", "b"])
