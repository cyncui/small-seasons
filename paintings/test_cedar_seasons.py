import unittest

import numpy as np

from cedar_seasons import PIGMENTS, Season
from hollow import hollow
from pond_seasons import KOS


class SeasonalBankTests(unittest.TestCase):
    def test_calendar(self):
        self.assertEqual(tuple(PIGMENTS), KOS)

    def test_bare_branches_and_repeatable_light(self):
        late = Season(59)
        wind = hollow(season=late)
        gold = hollow(season=Season(54))
        np.testing.assert_array_equal(wind, hollow(season=late))
        # The maple changes more than the cedar on the left.
        change = np.abs(wind.astype("f") - gold)
        self.assertGreater(
            change[430:850, 1130:1670].mean(), change[40:510, 20:240].mean() * 1.8
        )
