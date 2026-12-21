#!/usr/bin/env python3
"""Upload the images an issue body references by a relative path to GitHub, and print the body with their addresses.

See docs/issues.md#add-mockups.

A reference is `./name.png` in a Markdown image or in an <img> tag's src, relative to the body file. The images go to
GitHub's attachment storage, like the ones dropped in GitHub's editor, so nothing is committed. `gh issue edit --attach`
does the same but leaves <img> tags alone, and the phone mockups need one for their width. Images at an address are
kept as they are, so a body whose images are already uploaded can be run again to upload only a new one.
Runs on the host, in a checkout, with gh signed in (`gh auth login`).
Usage: .ddev/upload-mockups.py <body.md> > <uploaded.md>
"""
import re, subprocess, sys, urllib.parse
from pathlib import Path

CONTENT_TYPES = {'.png': 'image/png', '.jpg': 'image/jpeg', '.jpeg': 'image/jpeg', '.gif': 'image/gif', '.webp': 'image/webp'}
REFERENCE = re.compile(r'(!\[[^\]]*\]\(|<img\b[^>]*\bsrc=")(\./[^)\s"]+)')


def gh(*args):
    result = subprocess.run(['gh', *args], capture_output=True, text=True)
    if result.returncode != 0:
        sys.exit(f'gh {args[0]} failed: {result.stderr.strip()}')
    return result.stdout.strip()


def upload(image, repository_id):
    query = urllib.parse.urlencode({
        'name': image.name, 'content_type': CONTENT_TYPES[image.suffix.lower()], 'repository_id': repository_id,
    })
    url = gh('api', '-X', 'POST', f'https://uploads.github.com/user-attachments/assets?{query}',
             '--input', str(image), '-H', 'Content-Type: application/octet-stream', '--jq', '.url')
    print(f'Uploaded {image.name}: {url}', file=sys.stderr)
    return url


def main():
    if len(sys.argv) != 2:
        sys.exit('Usage: .ddev/upload-mockups.py <body.md> > <uploaded.md>')
    body_file = Path(sys.argv[1])
    body = body_file.read_text(encoding='utf-8')

    # Every image is checked before the first upload: GitHub can't delete one, so a typo must not leave strays.
    references = dict.fromkeys(match.group(2) for match in REFERENCE.finditer(body))
    for reference in references:
        image = body_file.parent / reference
        if not image.is_file() or image.suffix.lower() not in CONTENT_TYPES:
            sys.exit(f'{reference}: not an image next to {body_file}')

    repository_id = gh('api', 'repos/{owner}/{repo}', '--jq', '.id')
    uploaded = {reference: upload(body_file.parent / reference, repository_id) for reference in references}
    sys.stdout.buffer.write(REFERENCE.sub(lambda match: match.group(1) + uploaded[match.group(2)], body).encode('utf-8'))


if __name__ == '__main__':
    main()
