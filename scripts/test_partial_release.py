"""Partial releases: late fill-ins and the generated status section."""
import unittest
import check_release_fill_in as fill
import release_notes_status as status

V = '0.15.3'


class FillIn(unittest.TestCase):
    def release(self, draft, names):
        return {'draft': draft, 'assets': [{'name': n} for n in names]}

    def test_draft_accepts_every_build(self):
        self.assertEqual(fill.decide(self.release(True, [f'CrispSorter_{V}_amd64.deb']), 'all'), 'draft')

    def test_public_release_accepts_only_a_missing_single_platform(self):
        public = self.release(False, [f'CrispSorter_{V}_amd64.deb', f'CrispSorter_{V}_aarch64.dmg'])
        self.assertEqual(fill.decide(public, 'windows'), 'fill-in')
        self.assertEqual(fill.decide(public, 'android'), 'fill-in')
        for selector in ['linux', 'macos', 'all', 'ios_ocr_draft']:
            with self.subTest(selector=selector), self.assertRaises(ValueError):
                fill.decide(public, selector)


class Notes(unittest.TestCase):
    def test_missing_list_and_unsigned_note_are_replaced_not_appended(self):
        report = [f'present CrispSorter_{V}_x64-windows-portable-unsigned.zip', f'missing CrispSorter_{V}_amd64.deb',
                  f'missing CrispSorter_{V}_ios-arm64.ipa']
        first = status.update('# Notes\n\nBody.\n', report, True)
        self.assertIn('Not included yet:** Linux, iOS', first)
        self.assertIn('Windows packages are unsigned', first)
        complete = [line.replace('missing', 'present') for line in report]
        second = status.update(first, complete, True)
        self.assertNotIn('Not included yet', second)
        self.assertEqual(second.count('Windows packages are unsigned'), 1)
        self.assertTrue(second.startswith('# Notes\n\nBody.'))

    def test_legacy_unsigned_note_is_absorbed(self):
        legacy = '# Notes\n\n> **Windows packages are unsigned.** Old wording.\n'
        out = status.update(legacy, [f'present CrispSorter_{V}_x64-windows-portable-unsigned.zip'], True)
        self.assertEqual(out.count('Windows packages are unsigned'), 1)
        self.assertNotIn('Old wording', out)

    def test_complete_signed_release_has_no_section(self):
        self.assertEqual(status.update('Body\n', [f'present CrispSorter_{V}_amd64.deb'], False), 'Body\n')


if __name__ == '__main__':
    unittest.main()
