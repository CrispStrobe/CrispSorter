#!/usr/bin/env python3
"""Decide whether a release run may upload to an existing release.

A draft accepts every build. A published release accepts only a retried
single platform whose package is still missing, so a partial release can be
completed later without ever replacing a package people may have downloaded.
"""
import argparse
import json
import subprocess

# Package names a platform contributes; receipts and checksums follow them.
PLATFORM_PACKAGES = {
    'windows': lambda n: 'windows-portable' in n and n.endswith('.zip'),
    'linux': lambda n: n.endswith('.deb'),
    'macos': lambda n: n.endswith('.dmg') or (n.endswith('.app.tar.gz') and 'ios' not in n.lower()),
    'android': lambda n: n.endswith('.apk'),
}


def decide(release, selector):
    if release.get('draft') is True:
        return 'draft'
    if selector not in PLATFORM_PACKAGES:
        raise ValueError(f"Release is public; only a single-platform retry ({', '.join(PLATFORM_PACKAGES)}) may add a missing package")
    names = [asset['name'] for asset in release.get('assets', [])]
    if any(PLATFORM_PACKAGES[selector](name) for name in names):
        raise ValueError(f'Release is public and already contains the {selector} package; refusing to replace it')
    return 'fill-in'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo', required=True)
    parser.add_argument('--tag', required=True)
    parser.add_argument('--selector', required=True)
    args = parser.parse_args()
    release = json.loads(subprocess.check_output(['gh', 'api', f'repos/{args.repo}/releases/tags/{args.tag}'], text=True))
    print(decide(release, args.selector))


if __name__ == '__main__':
    main()
