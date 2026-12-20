"""Publish the staged candidate from an approved production tag job."""
import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

REPOSITORY = 'genomoncology/biomcp'
IMAGE = 'ghcr.io/' + REPOSITORY


def run(command, **kwargs):
    return subprocess.check_output(command, text=True, **kwargs)


def identity(staged):
    record = json.loads((staged / 'candidate.json').read_text())
    version, revision = record['version'], record['revision']
    if (not re.fullmatch(r'\d+\.\d+\.\d+', version)
            or not re.fullmatch(r'[0-9a-f]{40}', revision)
            or os.environ.get('GITHUB_REPOSITORY') != REPOSITORY
            or os.environ.get('GITHUB_EVENT_NAME') != 'push'
            or os.environ.get('GITHUB_REF') != 'refs/tags/v' + version
            or os.environ.get('GITHUB_SHA') != revision):
        raise ValueError('publication identity must match the production tag and staged source')
    return version


def github(staged, version):
    # Upload only the staged public assets; the saved container images go to GHCR.
    assets = [str(path) for path in sorted(staged.iterdir())
              if path.name != 'RELEASE-NOTES.md' and not path.name.startswith('biomcp-container-')]
    run(['gh', 'release', 'create', 'v' + version, '--repo', REPOSITORY,
         '--verify-tag', '--title', 'BioMCP ' + version, '--notes-file', str(staged / 'RELEASE-NOTES.md'),
         '--latest=false', *assets])


def registry(reference, *options):
    """Read a reference from the registry, or None when the registry holds no such tag."""
    result = subprocess.run(['docker', 'buildx', 'imagetools', 'inspect', reference, *options],
                            capture_output=True, text=True)
    if result.returncode:
        if 'not found' in result.stderr.lower():
            return None
        raise ValueError('cannot read ' + reference + ' from the registry: ' + result.stderr.strip())
    return json.loads(result.stdout)


def same_image(reference, local):
    """Whether the registry's image at reference is the loaded image whose ID is local; None when absent.

    Docker's classic store names an image by its config digest and the containerd store by its
    manifest digest, so either one identifies the same bytes."""
    described = registry(reference, '--format', '{{json .Manifest}}')
    if described is None:
        return None
    return local in (described['digest'], registry(reference, '--raw')['config']['digest'])


def ghcr(staged, version):
    loaded = {}
    for arch in ('amd64', 'arm64'):
        subprocess.run(['docker', 'load', '--input', str(staged / ('biomcp-container-' + arch + '.tar'))],
                       check=True, stdout=sys.stderr)
        loaded[arch] = run(['docker', 'image', 'inspect', '--format', '{{.Id}}', 'biomcp-candidate:' + arch]).strip()
    tag = IMAGE + ':' + version
    # A published version tag is never re-pointed. A rerun after a push reuses the same images.
    existing = registry(tag, '--format', '{{json .Manifest}}')
    if existing is not None:
        index = registry(tag, '--raw')
        published = {entry.get('platform', {}).get('architecture'): IMAGE + '@' + entry['digest']
                     for entry in index.get('manifests', [])}
        if (len(published) != len(index.get('manifests', [])) or set(published) != set(loaded)
                or not all(same_image(published[arch], loaded[arch]) for arch in loaded)):
            raise ValueError(tag + ' is already published with different images; a release never re-points a version tag')
        digest = existing['digest']
    else:
        # Read every architecture tag before pushing any, so a refusal leaves the registry unchanged.
        references = {arch: IMAGE + ':' + version + '-' + arch for arch in ('amd64', 'arm64')}
        found = {arch: same_image(reference, loaded[arch]) for arch, reference in references.items()}
        for arch, same in found.items():
            if same is False:
                raise ValueError(references[arch] + ' is already published with a different image; '
                                 'a release never re-points a version tag')
        for arch, reference in references.items():
            if found[arch] is None:
                subprocess.run(['docker', 'tag', 'biomcp-candidate:' + arch, reference], check=True)
                subprocess.run(['docker', 'push', reference], check=True, stdout=sys.stderr)
        subprocess.run(['docker', 'manifest', 'create', tag, *references.values()], check=True, stdout=sys.stderr)
        output = run(['docker', 'manifest', 'push', tag])
        digest = output.strip().splitlines()[-1]
    if not re.fullmatch(r'sha256:[0-9a-f]{64}', digest):
        raise ValueError('registry did not return the pushed manifest digest')
    # The action attests this returned registry digest, never a saved image tar.
    print('digest=' + digest)


def wheels(staged, version):
    if __package__:
        from .workflow import PLATFORMS
    else:
        from workflow import PLATFORMS
    native = {f"biomcp_cli-{version}-py3-none-{row['platform']}.whl" for row in PLATFORMS}
    compatibility = f'biomcp_python-{version}-py3-none-any.whl'
    if {path.name for path in staged.glob('*.whl')} != native | {compatibility}:
        raise ValueError('publication requires all five CLI wheels and matching biomcp-python')
    for output, names in [(Path('pypi'), native), (Path('pypi-python'), [compatibility])]:
        output.mkdir(exist_ok=False)
        for name in names:
            shutil.copy2(staged / name, output / name)


def commit_payload(checkout, source, target, version, branch):
    target = checkout / target
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(source, target)
    run(['git', '-C', str(checkout), 'add', '--', str(target.relative_to(checkout))])
    if not run(['git', '-C', str(checkout), 'diff', '--cached', '--name-only']).strip():
        return
    run(['git', '-C', str(checkout), '-c', 'user.name=github-actions[bot]',
         '-c', 'user.email=41898282+github-actions[bot]@users.noreply.github.com',
         'commit', '-m', 'Publish BioMCP ' + version])
    run(['git', '-C', str(checkout), 'push', 'origin', 'HEAD:' + branch])


def promote(staged, version, digest):
    if digest is None or not re.fullmatch(r'sha256:[0-9a-f]{64}', digest):
        raise ValueError('promotion requires the attested container manifest digest')
    # Paginate rather than trusting publication time order or GitHub's current latest.
    pages = json.loads(run(['gh', 'api', '--paginate', '--slurp',
                            'repos/' + REPOSITORY + '/releases?per_page=100']))
    stable = re.compile(r'v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)')
    candidate = stable.fullmatch('v' + version)
    if candidate is None:
        raise ValueError('latest promotion requires a stable version without a suffix')
    releases = [release for page in pages for release in page
                if release['draft'] is False and release['prerelease'] is False]
    if not any(release['tag_name'] == 'v' + version for release in releases):
        raise ValueError('latest promotion requires the candidate to be a published stable release')
    candidate_version = tuple(map(int, candidate.groups()))
    for release in releases:
        match = stable.fullmatch(release['tag_name'])
        if match and release['tag_name'] != 'v' + version and tuple(map(int, match.groups())) >= candidate_version:
            print('A newer stable release exists; latest pointers stay unchanged')
            return
    # One source index is copied without rebuilding, so its digest keeps its attestation.
    # https://docs.docker.com/reference/cli/docker/buildx/imagetools/create/
    run(['docker', 'buildx', 'imagetools', 'create', '--tag', IMAGE + ':latest', IMAGE + '@' + digest])
    run(['gh', 'release', 'edit', 'v' + version, '--repo', REPOSITORY, '--latest'])
    print('Promoted the checked stable release to latest')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('channel', choices=['github', 'ghcr', 'wheels', 'homebrew', 'registry', 'promote'])
    parser.add_argument('--staged', type=Path, required=True)
    parser.add_argument('--checkout', type=Path)
    parser.add_argument('--digest')
    args = parser.parse_args()
    version = identity(args.staged)
    if args.channel in ('github', 'ghcr', 'wheels'):
        globals()[args.channel](args.staged, version)
    elif args.channel == 'promote':
        promote(args.staged, version, args.digest)
    elif args.channel == 'registry':
        subprocess.run(['mcp-publisher', 'login', 'github-oidc'], cwd=args.staged, check=True)
        subprocess.run(['mcp-publisher', 'publish'], cwd=args.staged, check=True)
    else:
        if args.checkout is None:
            raise ValueError('publication requires the destination checkout')
        commit_payload(args.checkout, args.staged / 'biomcp.rb', Path('Formula/biomcp.rb'), version, 'main')


if __name__ == '__main__':
    try:
        main()
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
