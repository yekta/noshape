"""python3 tools/look/test_ground_lines.py"""
import unittest

import numpy as np

import ground_lines as gl


def picture(theme):
    ground, card = gl.colours(theme)
    px = np.zeros((200, 300, 3), np.int16) + np.array(ground, np.int16)
    px[40:120, 20:200] = card
    return px, ground, card


class GroundLines(unittest.TestCase):
    def found(self, theme, draw):
        px, ground, card = picture(theme)
        draw(px)
        return gl.lines(px, ground, card)

    def test_a_card_and_a_divider_inside_it_pass(self):
        for theme in ('light', 'dark'):
            def draw(px):
                px[80, 30:190] = 0x80
            self.assertEqual(self.found(theme, draw), [])

    def test_a_line_on_the_ground_is_found(self):
        for theme, grey in (('light', 0xe8), ('dark', 0x38)):
            def draw(px):
                px[150, 0:300] = grey
            self.assertEqual(self.found(theme, draw), [('on the ground', 150, 0, 300)])

    def test_a_line_along_a_dark_card_is_found(self):
        def draw(px):
            px[39, 20:200] = 0x38
        self.assertEqual(self.found('dark', draw), [('along a card', 39, 20, 200)])


if __name__ == '__main__':
    unittest.main()
