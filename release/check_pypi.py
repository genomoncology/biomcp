"""Render the staged PyPI descriptions, open their links and run their examples."""
import argparse
from email.parser import BytesParser
from html.parser import HTMLParser
import json
import os
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile
import urllib.request
import zipfile

from readme_renderer.markdown import render

if __package__:
    from .smoke import environment, mcp_probe
else:
    from smoke import environment, mcp_probe


class Page(HTMLParser):
    def __init__(self):
        super().__init__()
        self.links = set()
        self.anchors = set()
        self.commands = []
        self.block = None

    def handle_starttag(self, tag, attrs):
        if 'id' in dict(attrs):
            self.anchors.add('#' + dict(attrs)['id'])
        if tag == 'a':
            self.links.add(dict(attrs)['href'])
        if tag == 'pre':
            self.block = ''

    def handle_data(self, data):
        if self.block is not None:
            self.block += data

    def handle_endtag(self, tag):
        if tag == 'pre':
            self.commands.extend(self.block.strip().splitlines())
            self.block = None


def rendered(staged, package):
    descriptions = set()
    for path in staged.glob(package.replace('-', '_') + '-*.whl'):
        with zipfile.ZipFile(path) as wheel:
            name, = [n for n in wheel.namelist() if n.endswith('.dist-info/METADATA')]
            meta = BytesParser().parsebytes(wheel.read(name))
        if meta['Name'] != package or meta['Description-Content-Type'] != 'text/markdown':
            raise ValueError('wrong PyPI page identity or format')
        descriptions.add((meta['Version'], meta.get_payload()))
    (version, markdown), = descriptions
    html = render(markdown)
    if not html:
        raise ValueError('PyPI could not render ' + package)
    if 'mcp-name' in html:
        raise ValueError('the PyPI page shows the registry line')
    return version, markdown, html


def check(staged, package, root):
    version, markdown, html = rendered(staged, package)
    page = Page()
    page.feed(html)
    if not page.links or not page.commands:
        raise ValueError('PyPI description missing links or examples')
    tagged = 'https://github.com/genomoncology/biomcp/blob/v' + version + '/'
    for link in page.links - page.anchors:
        if not link.startswith('https://'):
            raise ValueError('PyPI needs absolute HTTPS links')
        if link.startswith(tagged):
            # The tag does not exist before publication, so check the file it will hold.
            if not (Path(__file__).resolve().parents[1] / link.removeprefix(tagged).split('#')[0]).is_file():
                raise ValueError('no such file at the release tag: ' + link)
            continue
        with urllib.request.urlopen(link, timeout=30) as response:
            if not response.read(1):
                raise ValueError('empty page at ' + link)
    env = {**environment(root), 'PATH': os.defpath, 'PIP_CONFIG_FILE': os.devnull,
           'PIP_DISABLE_PIP_VERSION_CHECK': '1'}
    venv = root / 'venv'
    subprocess.run([sys.executable, '-m', 'venv', venv], env=env, check=True)
    python = venv / 'bin/python'
    cli = str(venv / 'bin/biomcp')
    install = 'pip install ' + ('--upgrade ' if package == 'biomcp-python' else '') + package
    server = 'biomcp run' if package == 'biomcp-python' else 'biomcp serve'
    if page.commands[:2] != [install, 'biomcp version'] or server not in markdown:
        raise ValueError('PyPI page must start with install and version and show the server command')
    for command in page.commands:
        print(package, command, flush=True)
        if command == install:
            subprocess.run([python, '-m', *command.split(), '--no-index', '--find-links', staged],
                           cwd=root, env=env, check=True)
        elif command == server:
            continue  # Started below for both pages.
        elif command == 'pip install "biomcp-python==0.7.3"':
            # The old library gets its own environment, away from the 1.0 command under test.
            subprocess.run([sys.executable, '-m', 'venv', root / 'old'], env=env, check=True)
            old = root / 'old/bin/python'
            subprocess.run([old, '-m', 'pip', 'install', '--quiet', shlex.split(command)[-1]],
                           cwd=root, env=env, check=True)
            subprocess.run([old, '-c', 'import biomcp'], cwd=root, env=env, check=True)
        elif command == 'biomcp get gene BRAF':
            output = subprocess.check_output([cli, *command.split()[1:]], cwd=root, env=env, text=True, timeout=120)
            if json.loads(output)['status'] != 'complete':
                raise ValueError('the example on the PyPI page did not complete')
        elif command in ('biomcp version', 'biomcp help', 'biomcp help search article'):
            output = subprocess.check_output([cli, *command.split()[1:]], cwd=root, env=env, text=True, timeout=30)
            if command == 'biomcp version':
                if output != 'biomcp ' + version + '\n':
                    raise ValueError('wrong PyPI version')
            elif not json.loads(output)['result']['commands']:
                raise ValueError('empty help')
        else:
            raise ValueError('unchecked PyPI command: ' + command)
    mcp_probe([cli, server.split()[1]], env, root, version)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('staged', type=Path)
    args = parser.parse_args()
    for package in ('biomcp-cli', 'biomcp-python'):
        with tempfile.TemporaryDirectory() as temp:
            check(args.staged.resolve(), package, Path(temp))
