import unittest

import numpy as np

from pool import paint


class PoolTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.scene = paint()

    def test_preserves_noon_and_repeats(self):
        first = self.scene.light(-1, 0.4)
        self.assertTrue(np.array_equal(self.scene.light(0, 0), self.scene.noon))
        for moment in [(-0.5, 0), (0, 0), (1, 0), (1, 1), (1, 0)]:
            self.assertEqual(first.shape, self.scene.light(*moment).shape)
        np.testing.assert_array_equal(first, self.scene.light(-1, 0.4))

    def test_boundaries(self):
        for moment in [(-1.2, 0.5), (1, 0.1e2), (0.5, -0.1)]:
            with self.assertRaises(ValueError):
                self.scene.light(*moment)

    def test_monotone(self):
        means = [self.scene.light(t, 0).mean() for t in [-1, -0.5, 0, 0.5, 1]]
        self.assertTrue(means[0] < means[1] < means[2] > means[3] > means[4])
