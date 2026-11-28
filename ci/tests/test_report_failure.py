import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
NO_VERDICT = ('coverage failed without a verdict line; see the last lines below '
              'and the coverage.log artifact')


class ReportFailureTests(unittest.TestCase):
    def report(self, contents, *flags):
        with tempfile.TemporaryDirectory() as directory:
            log = Path(directory) / 'log'
            summary = Path(directory) / 'summary'
            log.write_bytes(contents.encode())
            summary.write_text('existing\n')
            output = subprocess.check_output([ROOT / 'ci/report-failure.sh', *flags, log, summary],
                                             env={'PATH': os.environ['PATH']})
            return output.decode().rstrip('\n').split('\n'), summary.read_bytes().decode()

    def test_large_receipt(self):
        verdict = 'coverage FAIL: no recorded baseline'
        lines, summary = self.report('coverage FAIL: old\n' + 'row\n' * 45 + 'x' * 409600 + '\n' + verdict)
        self.assertEqual(lines[:2], ['::error title=coverage::' + verdict, verdict])
        self.assertEqual(lines[-1], verdict)
        self.assertEqual(len(lines), 43)
        self.assertTrue(lines[-3].endswith(' … [truncated, 409600 chars]'))
        self.assertLessEqual(max(map(len, lines)), 400)
        self.assertEqual(summary, 'existing\n' + verdict + '\n')

    def test_escape_only_annotation(self):
        verdict = 'coverage FAIL: 10%\rremaining'
        lines, _ = self.report(verdict + '\n')
        self.assertEqual(lines, ['::error title=coverage::coverage FAIL: 10%25%0Dremaining',
                                 verdict, verdict, verdict])

    def test_missing_verdict(self):
        lines, summary = self.report('terminated\n')
        self.assertEqual(lines, ['::error title=coverage::' + NO_VERDICT, NO_VERDICT, 'terminated', NO_VERDICT])
        self.assertEqual(summary, 'existing\n' + NO_VERDICT + '\n')

    def test_build_failure(self):
        reason = 'cargo build of formal-coverage failed; see build.log artifact'
        lines, summary = self.report('error\n', '--build')
        self.assertEqual(lines, ['::error title=coverage::' + reason, 'error'])
        self.assertEqual(summary, 'existing\n' + reason + '\n')
        action = (ROOT / '.github/actions/coverage/action.yml').read_text()
        self.assertIn('"$KIT_ROOT/ci/report-failure.sh" --build logs/ci-kit/build.log "$GITHUB_STEP_SUMMARY"', action)
