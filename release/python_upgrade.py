"""Exercise the 0.7.3 transition outside the checkout. Never run old package code."""
import argparse
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tomllib
import urllib.request

from release.artifacts import IMPORT_MESSAGE, platform_tag, python_wheel, wheel
from release.smoke import environment, mcp_probe
from release.test_licenses import write_payloads

OLD = 'https://files.pythonhosted.org/packages/3f/c2/343153340c0a33b9827d958b0bf3340f7423c6dd108d1c00d3702c799b25/biomcp_python-0.7.3-py3-none-any.whl'
SHA256 = '80dfae9eb9c47cee35801cd334df57b05225bb023343183f6035f3303c7a960b'


def check(root, binary, version, old):
    env = {**environment(root), 'PATH': os.defpath, 'PIP_CONFIG_FILE': os.devnull,
           'PIP_DISABLE_PIP_VERSION_CHECK': '1', 'UV_CACHE_DIR': str(root / 'uv-cache')}
    uv = shutil.which('uv')
    if not uv:
        raise ValueError('uv is required')
    # Use the producer with a local test binary and fixture notices. Nothing leaves scratch.
    write_payloads(root)
    wheel(root, binary, dict(platform=platform_tag(False), distribution='biomcp-cli', version=version))
    package = python_wheel(root, version)
    links = ['--no-index', '--find-links', str(root)]
    for installer in ('pip', 'uv'):
        venv = root / installer
        subprocess.run([sys.executable, '-m', 'venv', str(venv)], check=True, env=env)
        python = str(venv / 'bin/python')
        cli = venv / 'bin/biomcp'

        def install(action, *args):
            cmd = ([python, '-m', 'pip', action] if installer == 'pip' else
                   [uv, '--offline', 'pip', action, '--python', python])
            if action == 'install':
                cmd.extend(links)
            elif installer == 'pip':
                cmd.append('-y')
            subprocess.run([*cmd, *args], cwd=root, env=env, check=True)

        install('install', '--no-deps', str(old))
        if not cli.is_file():
            raise ValueError('old launcher missing')
        install('install', '--upgrade', 'biomcp-python')
        print(installer, 'upgrade launcher present:', cli.exists(), flush=True)
        mcp_probe([str(cli), 'run'], env, root, version)
        mcp_probe([str(cli), 'run', '--mode', 'stdio'], env, root, version)
        if installer == 'pip':
            # Reproduce uv's isolated script directory even on hosts that link
            # both commands into the same directory.
            isolated = root / 'scripts'
            isolated.mkdir()
            launcher = shutil.copy2(cli, isolated / 'biomcp')
            mcp_probe([str(launcher), 'run'], env, root, version)
        for mode in ('worker', 'streamable_http'):
            reply = subprocess.run([cli, 'run', '--mode', mode, '--host', '127.0.0.1', '--port', '8080'],
                                   env=env, cwd=root, capture_output=True, text=True, timeout=10)
            if (reply.returncode != 2 or reply.stdout or len(reply.stderr.splitlines()) != 1
                    or 'biomcp serve --http 127.0.0.1:8080' not in reply.stderr):
                raise ValueError(mode + ' migration differs')
        result = subprocess.run([python, '-I', '-c', 'import biomcp'], cwd=root, env=env, capture_output=True, text=True)
        if not result.returncode or result.stdout or not result.stderr.endswith('ImportError: ' + IMPORT_MESSAGE + '\n'):
            raise ValueError('import migration differs')
        install('uninstall', 'biomcp-python')
        mcp_probe([str(venv / 'bin/biomcp-cli'), 'serve'], env, root, version)
        install('uninstall', 'biomcp-cli')
        if cli.exists():
            raise ValueError('orphaned command')
        install('install', str(package))
        mcp_probe([str(cli), 'run'], env, root, version)
        install('uninstall', 'biomcp-cli')
        if cli.exists():
            missing = subprocess.run([cli, 'version'], cwd=root, env=env, capture_output=True, text=True)
            if not missing.returncode or 'biomcp-cli is missing' not in missing.stderr:
                raise ValueError('launcher did not report the missing dependency')
        install('uninstall', 'biomcp-python')
        if cli.exists():
            raise ValueError('orphaned command')
        print(installer, 'upgrade, fresh install and both removal orders passed')
    mcp_probe([uv, 'run', '--offline', '--no-project', '--quiet', '--python', sys.executable,
               *links, '--with', str(package), 'biomcp', 'run'], env, root, version)
    print('uv run --with biomcp-python biomcp run passed')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary', type=Path)
    parser.add_argument('--old', type=Path)
    args = parser.parse_args()
    version = tomllib.loads(Path('Cargo.toml').read_text())['workspace']['package']['version']
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp).resolve()
        old = args.old or root / 'old' / OLD.split('/')[-1]
        if not args.old:
            old.parent.mkdir()
            urllib.request.urlretrieve(OLD, old)
        if hashlib.sha256(old.read_bytes()).hexdigest() != SHA256:
            raise ValueError('0.7.3 wheel digest differs from PyPI')
        check(root, args.binary, version, old.resolve())
