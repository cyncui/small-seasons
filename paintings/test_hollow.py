import unittest

import cv2 as cv
import numpy as np

from hollow import hollow


class CedarBrushTests(unittest.TestCase):
    def test_bark_keeps_a_stronger_vertical_grain_than_foliage(self):
        painted = hollow(39)
        self.assertEqual(painted.shape, (1552, 2400, 3))
        self.assertEqual(painted.dtype, np.uint8)

        def verticality(region):
            # Smooth past individual paper fibres before comparing stroke directions.
            tone = cv.GaussianBlur(cv.cvtColor(region, cv.COLOR_RGB2GRAY), (0, 0), 2)
            across = np.abs(cv.Sobel(tone, cv.CV_32F, 1, 0)).mean()
            along = np.abs(cv.Sobel(tone, cv.CV_32F, 0, 1)).mean()
            self.assertGreater(along, 0)
            return across / along

        bark = verticality(painted[42:521, 20:274])
        leaves = verticality(painted[548:890, 1160:1690])
        self.assertGreater(bark, 1.5)
        self.assertGreater(bark, 1.6 * leaves)
