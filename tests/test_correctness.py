import gc
import random
import unittest

from immutablejson import freeze, thaw


class CorrectnessTests(unittest.TestCase):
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

    def test_random_round_trips(self):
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

        for _ in range(300):
            source = generate(5)
            self.assertEqual(thaw(freeze(source)), source)
