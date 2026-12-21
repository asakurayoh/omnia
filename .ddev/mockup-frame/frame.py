#!/usr/bin/env python3
"""Wrap a mockup screenshot in a fake browser window (desktop) or phone (mobile), baked into a new PNG.

See docs/issues.md.
The input is a screenshot taken at device scale --scale (desktop 2 and mobile 3 by default, as the issue mockups are).
Needs Python with Pillow and a headless Chromium: set CHROME, or it looks for Playwright's under ~/.cache/ms-playwright.
"""
import argparse, glob, os, subprocess, sys, tempfile, urllib.parse
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
# The frame's sizes in CSS pixels, as in frame.html: padding, window bars, phone bezel, status bar and home bar.
DESKTOP = dict(pad=32, top=38 + 40 + 1, sides=2, bottom=0)
MOBILE = dict(pad=24, top=10 + 47, sides=20, bottom=24 + 10)


def chrome():
    if os.environ.get('CHROME'):
        return os.environ['CHROME']
    found = sorted(glob.glob(os.path.expanduser('~/.cache/ms-playwright/chromium_headless_shell-*/*/chrome-headless-shell')))
    if not found:
        sys.exit('No headless Chromium: set CHROME.')
    return found[-1]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('device', choices=['desktop', 'mobile'])
    parser.add_argument('input')
    parser.add_argument('output')
    parser.add_argument('--url', default='omnia.test/')
    parser.add_argument('--title', default='Omnia')
    parser.add_argument('--scale', type=float)
    args = parser.parse_args()

    scale = args.scale or (3 if args.device == 'mobile' else 2)
    width, height = Image.open(args.input).size
    frame = MOBILE if args.device == 'mobile' else DESKTOP
    css_width = round(width / scale + 2 * frame['pad'] + frame['sides'])
    css_height = round(height / scale + 2 * frame['pad'] + frame['top'] + frame['bottom'] + (2 if args.device == 'desktop' else 0))

    query = urllib.parse.urlencode({
        'device': args.device, 'img': 'file://' + os.path.abspath(args.input), 'width': width,
        'scale': scale, 'url': args.url, 'title': args.title,
    })
    os.makedirs(os.path.dirname(os.path.abspath(args.output)), exist_ok=True)
    with tempfile.TemporaryDirectory() as profile:
        subprocess.run([
            chrome(), '--headless', '--no-sandbox', '--hide-scrollbars', '--allow-file-access-from-files',
            f'--user-data-dir={profile}', f'--force-device-scale-factor={scale}',
            f'--window-size={css_width},{css_height}', '--virtual-time-budget=5000',
            f'--screenshot={os.path.abspath(args.output)}', f'file://{HERE}/frame.html?{query}',
        ], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


if __name__ == '__main__':
    main()
