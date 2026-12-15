"""Read the release tool pins and bootstrap the pinned Rust installer."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
import tarfile
import tempfile
import urllib.request

ROOT = Path(__file__).resolve().parents[1]


def manifest():
    return json.loads(Path(__file__).with_name('toolchain.json').read_text())


def check():
    pins = manifest()
    site = ROOT / 'site' / 'package.json'
    if site.exists():
        packages = json.loads(site.read_text())['dependencies']
        locked = json.loads(site.with_name('package-lock.json').read_text())['packages']['']['dependencies']
        if packages != pins['site-packages'] or locked != packages:
            raise ValueError('site package versions differ from release/toolchain.json')
    for name, image in pins['images'].items():
        if not re.fullmatch(r'[^\s@]+@sha256:[0-9a-f]{64}', image):
            raise ValueError('toolchain.json image requires a sha256 digest: ' + name)
    for package in pins['runtime-packages']:
        if not re.fullmatch(r'[a-z0-9+.-]+=[a-zA-Z0-9+:.~_-]+', package):
            raise ValueError('toolchain.json runtime package requires a version')
    if not re.fullmatch(r'\d{8}T\d{6}Z', pins['debian-snapshot']):
        raise ValueError('toolchain.json debian-snapshot requires a dated snapshot')
    zlib = pins['runtime-zlib']
    if (not re.fullmatch(r'\d{8}T\d{6}Z', zlib['snapshot'])
            or zlib['suite'] != 'trixie-security'
            or not re.fullmatch(r'zlib1g=[a-zA-Z0-9+:.~_-]+', zlib['package'])
            or set(zlib['sha256']) != {'amd64', 'arm64'}
            or any(not re.fullmatch(r'[0-9a-f]{64}', digest) for digest in zlib['sha256'].values())):
        raise ValueError('toolchain.json runtime-zlib requires a signed dated source, exact package and architecture digests')
    for digest in pins['rustup-sha256'].values():
        if not re.fullmatch(r'[0-9a-f]{64}', digest):
            raise ValueError('toolchain.json rustup requires a sha256 digest')
    source = (ROOT / 'rust-toolchain.toml').read_text()
    if not re.search(r'^channel\s*=\s*"' + re.escape(pins['rust']) + r'"\s*$', source, re.M):
        raise ValueError('rust-toolchain.toml differs from release/toolchain.json')
    # Literal CLI pins belong only in the manifest. Accept shell quoting and =.
    literal = re.compile(r'''--(?:default-toolchain|version)(?:\s+|=)\s*["']?\d''')
    # Recipes consume these pins rather than maintaining independent versions.
    for name in ('linux.sh', 'matrix.sh'):
        text = (ROOT / 'release' / name).read_text()
        if ('toolchain.py' not in text or literal.search(text)
                or re.search(r'(?:/cp\d|rustup/archive/\d)', text)):
            raise ValueError(name + ' must consume the release tool manifest')
    # Reject recipe copies so the reviewed manifest remains the only pin source.
    for name in ('workflow.py', 'rehearse.py', 'matrix.sh', 'linux.sh'):
        text = (ROOT / 'release' / name).read_text()
        if re.search(r'(?:quay\.io/pypa/manylinux|debian:bookworm|@sha256:)', text):
            raise ValueError(name + ' duplicates an image pin')
        if name.endswith('.sh') and ('toolchain.py image runtime' not in text
                or 'toolchain.py get runtime-packages' not in text
                or 'toolchain.py get debian-snapshot' not in text
                or 'toolchain.py get runtime-zlib.sha256.' not in text):
            raise ValueError(name + ' must consume runtime pins')
    dockerfile = (ROOT / 'release/Dockerfile').read_text()
    if ('FROM ${runtime_image}' not in dockerfile
            or '--no-install-recommends ${runtime_packages}' not in dockerfile
            or 'snapshot.debian.org/archive/debian/${debian_snapshot}/ bookworm main' not in dockerfile
            or re.search(r'^ARG (?:runtime_image|runtime_packages|debian_snapshot|runtime_zlib_[a-z0-9_]+)=', dockerfile, re.M)
            or 'apt-get download "${runtime_zlib_package}"' not in dockerfile
            or 'sha256sum -c -' not in dockerfile
            or 'dpkg -i "$1"' not in dockerfile):
        raise ValueError('Dockerfile must consume runtime pins without defaults')
    if re.findall(r'[a-z+]+://[^\s"]+', dockerfile) != [
            'http://snapshot.debian.org/archive/debian/${debian_snapshot}/',
            'http://snapshot.debian.org/archive/debian-security/${runtime_zlib_snapshot}/']:
        raise ValueError('Dockerfile must install only from the dated snapshots')
    if re.search(r'trusted|insecure|unauthenticated', dockerfile, re.I):
        raise ValueError('Dockerfile must keep apt signature checks')
    scanner = (ROOT / 'release/secrets.py').read_text()
    if re.search(r'^VERSION\s*=\s*[\"\']', scanner, re.M):
        raise ValueError('secrets.py duplicates the scanner pin')
    workflow = ROOT / '.github/workflows/release.yml'
    if workflow.exists():
        text = workflow.read_text()
        for field in ('python-version', 'toolchain'):
            if re.search(r'^\s+' + field + r':\s*[\'\"]?\d', text, re.M):
                raise ValueError('release.yml duplicates a ' + field + ' pin')
        if literal.search(text):
            raise ValueError('release.yml duplicates a release tool pin')
        for job in ('candidate', 'qualify', 'source-checks'):
            body = re.search(r'(?ms)^  ' + job + r':\n(.*?)(?=^  [a-z-]+:\n|\Z)', text)
            if not body or 'release/toolchain.py outputs' not in body[1] or 'id: tools' not in body[1]:
                raise ValueError('release.yml ' + job + ' must read the release tool manifest')
    print('Release tool pins agree')


def install_rust():
    pins = manifest()
    system, machine = platform.system(), platform.machine().lower()
    arch = {'arm64': 'aarch64', 'amd64': 'x86_64'}.get(machine, machine)
    target = arch + {'Linux': '-unknown-linux-gnu', 'Darwin': '-apple-darwin',
                     'Windows': '-pc-windows-msvc'}[system]
    suffix = '.exe' if system == 'Windows' else ''
    base = 'https://static.rust-lang.org/rustup/archive/' + pins['rustup'] + '/' + target + '/rustup-init' + suffix
    with tempfile.TemporaryDirectory() as directory:
        installer = Path(directory) / ('rustup-init' + suffix)
        with urllib.request.urlopen(base, timeout=120) as response:
            payload = response.read()
        expected = pins['rustup-sha256'][target]
        if hashlib.sha256(payload).hexdigest() != expected:
            raise ValueError('rustup installer checksum differs')
        installer.write_bytes(payload)
        installer.chmod(0o700)
        subprocess.run([str(installer), '-y', '--no-modify-path', '--profile', 'minimal',
                        '--default-toolchain', pins['rust']], check=True)


def install_mcp_publisher():
    pins = manifest()['mcp-publisher']
    arch = {'x86_64': 'amd64', 'aarch64': 'arm64'}.get(platform.machine().lower(), platform.machine().lower())
    target = platform.system().lower() + '_' + arch
    expected = pins['archives'][target]
    name = 'mcp-publisher_' + target + '.tar.gz'
    base = 'https://github.com/modelcontextprotocol/registry/releases/download/' + pins['version'] + '/'
    with tempfile.TemporaryDirectory() as temporary:
        root = Path(temporary)
        archive = root / name
        bundle = root / (name + '.sigstore.json')
        for path in (archive, bundle):
            with urllib.request.urlopen(base + path.name, timeout=120) as response:
                path.write_bytes(response.read())
        if hashlib.sha256(archive.read_bytes()).hexdigest() != expected:
            raise ValueError('MCP publisher archive checksum differs')
        subprocess.run(['cosign', 'verify-blob', '--bundle', str(bundle),
                        '--certificate-identity', 'https://github.com/modelcontextprotocol/registry/.github/workflows/release.yml@refs/tags/' + pins['version'],
                        '--certificate-oidc-issuer', 'https://token.actions.githubusercontent.com', str(archive)], check=True)
        with tarfile.open(archive, 'r:gz') as package:
            entries = [entry for entry in package.getmembers() if entry.name == 'mcp-publisher']
            if len(entries) != 1 or not entries[0].isfile():
                raise ValueError('MCP publisher archive must contain one regular executable')
            payload = package.extractfile(entries[0]).read()
        destination = Path.home() / '.local/bin'
        destination.mkdir(parents=True, exist_ok=True)
        executable = destination / 'mcp-publisher'
        executable.write_bytes(payload)
        executable.chmod(0o700)
        if os.environ.get('GITHUB_PATH'):
            with open(os.environ['GITHUB_PATH'], 'a') as output:
                output.write(str(destination) + '\n')
        print('Installed the verified MCP Registry publisher')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('command', choices=['get', 'image', 'outputs', 'check', 'install-rust', 'install-machete', 'install-mcp-publisher', 'python-check'])
    parser.add_argument('key', nargs='?')
    args = parser.parse_args()
    pins = manifest()
    if args.command == 'get':
        value = pins
        for key in args.key.split('.'):
            value = value[key]
        print(' '.join(value) if isinstance(value, list) else value)
    elif args.command == 'image':
        print(pins['images'][args.key])
    elif args.command == 'outputs':
        for key in ('rust', 'rustup', 'python', 'cargo-deny', 'cosign', 'twine', 'uv'):
            print(key.replace('-', '_') + '=' + pins[key])
    elif args.command == 'check':
        check()
    elif args.command == 'install-rust':
        install_rust()
    elif args.command == 'install-mcp-publisher':
        install_mcp_publisher()
    elif args.command == 'install-machete':
        expected = pins['cargo-machete']
        try:
            installed = subprocess.check_output(['cargo', 'machete', '--version'], text=True).strip()
        except (OSError, subprocess.CalledProcessError):
            installed = ''
        if installed != expected:
            subprocess.run(['cargo', 'install', 'cargo-machete', '--locked',
                            '--version', pins['cargo-machete']], check=True)
    else:
        expected = tuple(map(int, pins['python'].split('.')))
        if sys.version_info[:len(expected)] != expected:
            raise ValueError('Python differs from release tool pin: ' + pins['python'])
        print('Release Python: ' + platform.python_version())


if __name__ == '__main__':
    try:
        main()
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
