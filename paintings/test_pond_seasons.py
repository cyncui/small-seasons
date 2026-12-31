import unittest
from hashlib import sha256

import numpy as np

import pond_seasons
import pool


class PondSeasonTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.study = pond_seasons.Study()

    def test_growth_keeps_woody_core(self):
        self.assertGreater(np.count_nonzero(self.study.wood), 1000)
        self.assertGreater(
            np.count_nonzero(self.study.blossoms), np.count_nonzero(self.study.wood)
        )

    def test_unknown_season(self):
        with self.assertRaises(ValueError):
            self.study.paint(0)

    def test_winter_round_trip(self):
        prior = sha256(self.study.wood).digest()
        winter = self.study.paint(66)
        spring = self.study.paint(11)
        self.assertEqual(winter.shape, (pool.H, pool.W, 3))
        self.assertEqual(winter.dtype, np.uint8)
        self.assertGreater(np.abs(spring.astype("f") - winter).mean(), 15)
        np.testing.assert_array_equal(winter, self.study.paint(66))
        self.assertEqual(prior, sha256(self.study.wood).digest())
