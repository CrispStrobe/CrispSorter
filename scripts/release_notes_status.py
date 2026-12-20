#!/usr/bin/env python3
"""Keep the generated status section of the release notes current.

Usage: release_notes_status.py NOTES REPORT ALLOW_UNSIGNED_WINDOWS

The section between the markers is replaced on every publish or refresh, so
a package added later disappears from the missing list. Text outside the
markers is left untouched.
"""
import re
import sys

START, END = '<!-- release-status -->', '<!-- /release-status -->'
PLATFORMS = [('windows-portable', 'Windows'), ('.deb', 'Linux'), ('.dmg', 'macOS (disk image)'),
             ('.app.tar.gz', 'macOS (updater archive)'), ('.apk', 'Android'), ('.ipa', 'iOS')]


def label(name):
    return next((platform for marker, platform in PLATFORMS if marker in name), name)


def status_section(report_lines, unsigned_windows):
    present = [line.split(' ', 1)[1] for line in report_lines if line.startswith('present ')]
    missing = [line.split(' ', 1)[1] for line in report_lines if line.startswith('missing ')]
    lines = []
    if missing:
        lines.append('> **Not included yet:** ' + ', '.join(sorted({label(n) for n in missing}))
                     + '. These builds did not finish for this release; they are added here when a retried build succeeds.')
    if unsigned_windows and any('windows-portable' in n for n in present):
        lines.append('> **Windows packages are unsigned.** No Windows code-signing identity exists yet; '
                     'SmartScreen will warn on first launch. Verify downloads against `SHA256SUMS.txt`.')
    if not lines:
        return ''
    return START + '\n' + '\n>\n'.join(lines) + '\n' + END


def update(notes, report_lines, unsigned_windows):
    # Drop an earlier generated section and the legacy unsigned note it replaces.
    notes = re.sub(re.escape(START) + r'.*?' + re.escape(END), '', notes, flags=re.S)
    notes = re.sub(r'\n*> \*\*Windows packages are unsigned\.\*\*[^\n]*\n?', '\n', notes)
    notes = notes.rstrip()
    section = status_section(report_lines, unsigned_windows)
    return (notes + '\n\n' + section + '\n') if section else (notes + '\n')


def main():
    notes_path, report_path, unsigned = sys.argv[1:4]
    with open(notes_path, encoding='utf-8') as handle:
        notes = handle.read()
    with open(report_path, encoding='utf-8') as handle:
        report = [line.strip() for line in handle if line.strip()]
    with open(notes_path, 'w', encoding='utf-8') as handle:
        handle.write(update(notes, report, unsigned == 'true'))


if __name__ == '__main__':
    main()
