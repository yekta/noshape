#!/usr/bin/env python3
"""fillet_reach on made-up meshes: a plate with a 3.25 mm rib, 3 mm at the rib's foot. python3 tools/parity/test_fillet_reach.py"""
import unittest
import numpy as np
from fillet_reach import changed, edges_judged, rib_judged, verdict


def prism(outline, y0, y1):
    """an outline (x, z), counter-clockwise and star-shaped from its first corner, along y"""
    n, at = len(outline), lambda i, y: [outline[i % n][0], y, outline[i % n][1]]
    ends = [t for i in range(1, n - 1) for t in ([at(0, y0), at(i, y0), at(i + 1, y0)], [at(0, y1), at(i + 1, y1), at(i, y1)])]
    walls = [t for i in range(n) for t in ([at(i, y0), at(i, y1), at(i + 1, y1)], [at(i, y0), at(i + 1, y1), at(i + 1, y0)])]
    return np.array(ends + walls, float)


def round_at(x, z, a0, a1):
    return [(x + 3 * np.cos(a), z + 3 * np.sin(a)) for a in np.linspace(a0, a1, 25)]


BLOCK = [(0, 0), (40, 0), (40, 10), (0, 10)]
FOOT = [(0, 0), (40, 0), (40, 10), (3.25, 10), (3.25, 30), (0, 30)]


def slab(x, y, z):
    """a box between two corners"""
    return prism([(x[0], z[0]), (x[1], z[0]), (x[1], z[1]), (x[0], z[1])], *y)


TOP = {'surface': 'plane', 'normal': [0, 0, 1], 'centroid': [20, 12, 10], 'area': 960}
EDGE = {'curve': 'line', 'start': [40, 0, 10], 'end': [40, 24, 10], 'midpoint': [40, 12, 10], 'length': 24}


class Reach(unittest.TestCase):
    def test_a_round_at_the_foot_is_in_reach(self):
        turn = round_at(6.25, 13, 1.5 * np.pi, np.pi)
        self.assertTrue(verdict(prism(FOOT, 0, 24), prism(FOOT[:3] + turn + FOOT[4:], 0, 24), 3.0).startswith('ok'))

    def test_a_round_along_an_edge_is_in_reach(self):
        turn = round_at(37, 7, 0, np.pi / 2)
        self.assertTrue(verdict(prism(BLOCK, 0, 24), prism(BLOCK[:2] + turn + BLOCK[3:], 0, 24), 3.0).startswith('ok'))

    def test_a_fin_on_the_plate_is_not(self):
        fin = prism([(20, 10), (22, 10), (22, 11.5), (20, 11.5)], 8, 14)
        text = verdict(prism(FOOT, 0, 24), np.concatenate([prism(FOOT, 0, 24), fin]), 3.0)
        self.assertRegex(text, '^SUSPECT added')

    def test_of_two_equal_parts_only_the_rounded_one_counts(self):
        start, now = {'a': (6, 12, 5.0), 'b': (6, 12, 5.0), 'c': (6, 12, 7.0)}, {'a': (6, 12, 5.0), 'b': (7, 15, 4.0), 'c': (6, 12, 7.0)}
        self.assertEqual((changed(now, start), changed(start, now)), (['b'], ['b']))

    def test_a_known_notch_passes_until_its_volume_changes(self):
        judged = lambda text, grown, known=-82.76: rib_judged(text, grown, -60.49, known)[:10]
        self.assertEqual(judged('SUSPECT taken 9 points', -82.76), 'ok but for')
        for text, grown in (('ok, 9 points', -60.49), ('SUSPECT taken 9 points', -75), ('SUSPECT added 9 points', -82.76), ('ok, refused', 0)):
            self.assertEqual(judged(text, grown)[:7], 'SUSPECT', (text, grown))
        self.assertEqual(judged('ok, 9 points', -60.49, None), 'ok, 9 poin')
        self.assertEqual(judged('SUSPECT taken 9 points', -82.76, None)[:7], 'SUSPECT')

    def test_a_deeper_cut_than_the_ball_leaves_is_not(self):
        cut = [(0, 0), (40, 0), (40, 4), (34, 10), (0, 10)]
        self.assertRegex(verdict(prism(BLOCK, 0, 24), prism(cut, 0, 24), 3.0), '^SUSPECT taken')

    def test_a_picked_edge_rounded_all_along_is_right(self):
        after = prism(BLOCK[:2] + round_at(37, 7, 0, np.pi / 2) + BLOCK[3:], 0, 24)
        self.assertEqual(edges_judged('ok', prism(BLOCK, 0, 24), after, 3.0, EDGE), 'ok')

    def test_a_picked_edge_left_sharp_for_a_stretch_is_not(self):
        rounded = prism(BLOCK[:2] + round_at(37, 7, 0, np.pi / 2) + BLOCK[3:], 0, 16)
        after = np.concatenate([rounded, slab((0, 40), (16, 24), (0, 10))])
        self.assertRegex(edges_judged('ok', prism(BLOCK, 0, 24), after, 3.0, EDGE), r'^SUSPECT 8\.\d+ mm of the picked edges still sharp, \[40\.0, 16')
        self.assertEqual(edges_judged('ok', prism(BLOCK, 0, 24), after, 3.0, EDGE, [(40, 24, 10)]), 'ok')
        self.assertRegex(edges_judged('ok', prism(BLOCK, 0, 24), after, 3.0, EDGE, [(40, 0, 10)]), '^SUSPECT 8')

    def test_a_picked_faces_other_edges_count_too(self):
        after = prism(BLOCK[:2] + round_at(37, 7, 0, np.pi / 2) + BLOCK[3:], 0, 24)
        self.assertRegex(edges_judged('ok', prism(BLOCK, 0, 24), after, 3.0, TOP), r'^SUSPECT 9\d\.\d+ mm')

    def test_an_edge_the_mesh_lacks_is_not_measured(self):
        block = prism(BLOCK, 0, 24)
        self.assertRegex(edges_judged('ok', block, block, 3.0, EDGE | {'start': [39, 0, 10], 'end': [39, 24, 10], 'midpoint': [39, 12, 10]}), '^NOT MEASURED')


if __name__ == '__main__':
    unittest.main()
