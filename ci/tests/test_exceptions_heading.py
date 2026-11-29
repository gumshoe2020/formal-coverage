# SPDX-License-Identifier: Apache-2.0
"""The exceptions table is read only from a real `## Exceptions` heading line."""
import sys
from pathlib import Path
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from coverage_lib import RatchetFailure, exception
from coverage_section import END, START, measured_span
import test_ratchet
from test_ratchet import COMMIT, EXCEPTION, SECURITY_DIFF, fixture

OTHER = 'b' * 40
FENCE = '```'
# bertie-tls COVERAGE.md at 118b1b9: policy prose mentions the table inline, above the real heading.
BERTIE_SHAPE = ('# Formal coverage\n\n## Ratchet and exceptions\n\n'
                'An approved waiver goes in the\n`## Exceptions` table. Change a tool version and its pin together.\n\n'
                '## Badges\n\nBadge prose.\n\n' + EXCEPTION + '\n## Badges and proof-cost guidance\n\nMore prose.\n')
HEADER = '## Exceptions\n\n| Commit | Approving maintainer | Reason | Restoration obligation |\n| --- | --- | --- | --- |\n'


class ExceptionHeadingTests(unittest.TestCase):
    def failure(self, markdown, commits=(COMMIT,)):
        case = test_ratchet.RatchetTests()
        case.setUp()
        with self.assertRaises(RatchetFailure) as caught:
            case.run_check(diff=SECURITY_DIFF, markdown=markdown, commits=list(commits))
        return str(caught.exception)

    def test_inline_mention_above_real_heading_still_applies(self):
        self.assertTrue(exception(BERTIE_SHAPE, [OTHER, COMMIT]))
        case = test_ratchet.RatchetTests()
        case.setUp()
        self.assertTrue(case.run_check(fixture(19, 30, 51), SECURITY_DIFF, markdown=BERTIE_SHAPE, commits=[COMMIT]))

    def test_crlf_file_is_read(self):
        self.assertTrue(exception(BERTIE_SHAPE.replace('\n', '\r\n'), [COMMIT]))
        self.assertTrue(exception(EXCEPTION.replace('## Exceptions\n', '## Exceptions  \t\n'), [COMMIT]))

    def test_lookalike_headings_do_not_match(self):
        fenced = f'Example:\n\n{FENCE}markdown\n{EXCEPTION}{FENCE}\n'
        for markdown in (fenced, '#' + EXCEPTION, 'see `' + EXCEPTION, ' ' * 4 + EXCEPTION):
            self.assertFalse(exception(markdown, [COMMIT]))
            self.assertIn('no "## Exceptions" heading in COVERAGE.md', self.failure(markdown))

    def test_fenced_heading_does_not_end_section(self):
        markdown = HEADER + f'{FENCE}\n## Not a heading\n{FENCE}\n' + EXCEPTION.split('| --- | --- | --- | --- |\n')[1]
        self.assertTrue(exception(markdown, [COMMIT]))

    def test_section_ends_at_next_level_two_heading(self):
        markdown = HEADER + '\n## Later\n' + EXCEPTION.split('| --- | --- | --- | --- |\n')[1]
        self.assertIn('"## Exceptions" table has no rows', self.failure(markdown))
        markdown = HEADER + '\n### Detail\n' + EXCEPTION.split('| --- | --- | --- | --- |\n')[1]
        self.assertTrue(exception(markdown, [COMMIT]))

    def test_two_heading_lines_are_an_error(self):
        markdown = 'Intro\n\n' + EXCEPTION + '\n' + EXCEPTION
        with self.assertRaisesRegex(ValueError, r'more than one "## Exceptions" heading \(lines 3, 9\)') as caught:
            exception(markdown, [COMMIT])
        self.assertNotIsInstance(caught.exception, RatchetFailure)

    def test_miss_reasons_follow_the_verdict(self):
        prefix = 'security code changed without increasing proven share (exception not applied: '
        self.assertEqual(self.failure(''), prefix + 'no "## Exceptions" heading in COVERAGE.md)')
        self.assertEqual(self.failure(HEADER), prefix + '"## Exceptions" table has no rows)')
        self.assertEqual(self.failure(EXCEPTION, [OTHER, 'c' * 40]),
                         prefix + "no row lists any of this range's commits (bbbbbbb, ccccccc))")
        incomplete = 'row for aaaaaaa is incomplete (needs approver, reason and restoration obligation))'
        self.assertEqual(self.failure(EXCEPTION.replace('Andrew VanLoo', '')), prefix + incomplete)
        self.assertEqual(self.failure(EXCEPTION.replace(' next change restores pre-fix floor |', '')),
                         prefix + incomplete)

    def test_long_ranges_are_shortened(self):
        commits = [digit * 40 for digit in '0123456789bc']
        self.assertIn('(0000000, 1111111, 2222222, 3333333, 4444444, 5555555, 6666666, 7777777, '
                      '8888888, 9999999 and 2 more))', self.failure(EXCEPTION, commits))


class MeasuredMarkerTests(unittest.TestCase):
    def test_inline_and_fenced_markers_are_ignored(self):
        text = (f'Put `{START}` and `{END}` in the page.\n\n{FENCE}\n{START}\n{END}\n{FENCE}\n'
                f'{START}\nold\n{END}\n')
        start, end = measured_span(text)
        self.assertEqual(text[start + len(START):end], '\nold\n')

    def test_duplicate_or_reversed_markers_are_errors(self):
        with self.assertRaisesRegex(ValueError, r'starts more than one line \(1, 3\)'):
            measured_span(f'{START}\n{END}\n{START}\n')
        with self.assertRaisesRegex(ValueError, 'comes before'):
            measured_span(f'{END}\n{START}\n')
        with self.assertRaisesRegex(ValueError, 'no line starts with'):
            measured_span('Prose only\n')


if __name__ == '__main__':
    unittest.main()
