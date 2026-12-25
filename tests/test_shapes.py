import unittest

from immutablejson import freeze


class ObjectShapeTests(unittest.TestCase):
    def test_alternating_shapes_and_nested_values(self):
        source = [{"a-b": 1, "": 2}, {"": 2, "a-b": 3}, {"a-b": [{}], "": 5}]
        result = freeze(source)
        self.assertEqual([tuple(item) for item in result], [tuple(item) for item in source])
        self.assertEqual(result[2]["a-b"], (frozendict(),))
        self.assertIs(type(result[2]["a-b"][0]), frozendict)

    def test_same_keys_different_values(self):
        keys = ["first", "second"]
        source = [dict.fromkeys(keys, i) for i in range(10)]
        for i, frozen in enumerate(freeze(source)):
            self.assertEqual(tuple(frozen.items()), (("first", i), ("second", i)))

    def test_wide_object(self):
        obj = {str(i): i for i in range(500)}
        self.assertEqual(tuple(freeze(obj).items()), tuple(obj.items()))
