import gc
import json
import random
import sys
import unittest

from immutablejson import freeze, loads


class CorrectnessTests(unittest.TestCase):
    def test_exact_numbers(self):
        for token in ["18446744073709551617", "-9223372036854775809", "9" * 500,
                      "123456789012345602e-18", "-0.0", "-1e-500", "1.7976931348623157e308"]:
            with self.subTest(token=token):
                expected = json.loads(token)
                actual = loads(token)
                self.assertIs(type(actual), type(expected))
                if isinstance(expected, float):
                    self.assertEqual(actual.hex(), expected.hex())
                else:
                    self.assertEqual(actual, expected)

    def test_integer_limit(self):
        previous = sys.get_int_max_str_digits()
        try:
            limit = sys.int_info.str_digits_check_threshold
            sys.set_int_max_str_digits(limit)
            self.assertEqual(loads("9" * limit), 10**limit - 1)
            with self.assertRaises(ValueError):
                loads("[" + "9" * (limit + 1) + "]")
        finally:
            sys.set_int_max_str_digits(previous)

    def test_encoding_and_parse_errors(self):
        with self.assertRaises(UnicodeEncodeError):
            loads('"\ud800"')
        for text in ["", "[1,]", "01", "1e", "NaN", "true false", r'"\ud800"']:
            with self.assertRaisesRegex(ValueError, r"invalid JSON: .+ at byte \d+"):
                loads(text)

    def test_list_snapshot(self):
        # A GC callback may run while the children are being converted.
        source = [[i] for i in range(5000)]
        expected = tuple((i,) for i in range(len(source)))

        def clear_source(phase, info):
            if phase == "start":
                source.clear()

        enabled = gc.isenabled()
        thresholds = gc.get_threshold()
        gc.collect()
        try:
            gc.enable()
            gc.set_threshold(100, *thresholds[1:])
            gc.callbacks.append(clear_source)
            result = freeze(source)
        finally:
            gc.callbacks.remove(clear_source)
            gc.set_threshold(*thresholds)
            if not enabled:
                gc.disable()
        self.assertEqual(source, [])
        self.assertEqual(result, expected)

    def test_random_json(self):
        rng = random.Random(42)

        def generate(depth):
            choice = rng.randrange(6 if depth else 4)
            if choice == 0:
                return rng.choice([None, True, False])
            if choice == 1:
                return rng.randrange(-2**100, 2**100)
            if choice == 2:
                return rng.uniform(-1e100, 1e100)
            if choice == 3:
                return rng.choice(["", "雪", "🍎", "a\x00b", '"\\'])
            if choice == 4:
                return [generate(depth - 1) for _ in range(4)]
            return {str(i): generate(depth - 1) for i in range(4)}

        for i in range(300):
            text = json.dumps(generate(5), ensure_ascii=bool(i % 2))
            self.assertEqual(loads(text.encode()), freeze(json.loads(text)))
