"""Choose the checks a change needs from the paths it changed, by scripts/check-paths.json (1453).

After the common quick checks, handoff and landing (scripts/landing_gate.py) run the stages
these checks name, and only the case folders they name: an adapter's (cases-using) or a family's
(cases-for, 1481), each with the cases of the code that uses it. The change is HEAD against its merge base
with origin/main (CHECK_PATHS_BASE overrides the ref), as changed-library-tests reads it. With
no base, when HEAD is the base itself, as main is at release, or when no path differs from the
base, everything runs; so does a change to a path no rule matches. The full suite ignores this file.

python3 scripts/check_paths.py [PATH...] prints what the branch, or the paths given, select.
"""
import functools
import json
import os
from pathlib import Path
import re
import subprocess
import sys

MAP = 'scripts/check-paths.json'
EVERYTHING = 'all'
CASES = Path('tests/cases')
REPLIES = Path('tests/replies')
ADAPTERS = Path('crates/biomcp-adapters/src')
QUERY = Path('crates/biomcp-query/src')
TYPES = Path('crates/biomcp-types/src')
# A public item at the top of a module file, and a crate root's re-export of a module's items.
TOP_ITEM = re.compile(r'^pub(?:\([^)]*\))?\s+(?:(?:async|const|unsafe)\s+)*(?:struct|enum|fn|const|static|type|trait)\s+(\w+)',
                      re.M)
ROOT_USE = re.compile(r'^pub use (\w+)::(\{[^}]*\}|\*|\w+)', re.M)
# Selector for every Rust protocol trial in the case runner (no YAML case name lacks .yaml).
PROTOCOL = 'protocol'
REPLAY = re.compile(r'(?:^|[{,\s])"?replay"?\s*:\s*"?([^"\s,}]+)', re.M)


@functools.lru_cache(maxsize=None)
def pattern(glob, families=()):
    """A rule path as a regular expression: ** any characters, * and ? within a folder, {name} one folder.

    {family} matches only a module the map names in families, so a module no family owns matches no rule.
    """
    parts = []
    for token in re.split(r'(\*\*|\*|\?|\{\w+\})', glob):
        if token == '**':
            parts.append('.*')
        elif token == '*':
            parts.append('[^/]*')
        elif token == '?':
            parts.append('[^/]')
        elif token == '{family}':
            parts.append('(?P<family>' + '|'.join(map(re.escape, families)) + ')')
        elif re.fullmatch(r'\{\w+\}', token):
            parts.append(f'(?P<{token[1:-1]}>[^/]+)')
        else:
            parts.append(re.escape(token))
    return re.compile(''.join(parts))


def checks(paths, rules):
    """The checks the paths select, or None when one path matches no rule or a rule names all."""
    chosen = set()
    families = tuple(sorted(rules.get('families', {})))
    for path in paths:
        matched = False
        for rule in rules['rules']:
            for glob in rule['paths']:
                found = pattern(glob, families).fullmatch(path)
                if found:
                    matched = True
                    for check in rule['checks']:
                        check = check.format(**found.groupdict())
                        chosen.update(rules.get('groups', {}).get(check, [check]))
        if not matched:
            return None
    return None if EVERYTHING in chosen else chosen


@functools.lru_cache(maxsize=None)
def replay_folders(replay):
    """Every folder name under one replay folder; each source's recorded replies sit in a folder named for it."""
    return '\n'.join(name for _, folders, _ in os.walk(REPLIES / replay) for name in folders)


def case_folders(matches):
    """Top case folders holding a file whose text matches."""
    found = set()
    for case in sorted(CASES.rglob('*')):
        parts = case.relative_to(CASES).parts
        if len(parts) < 2 or not case.is_file() or parts[0] in found:
            continue
        if matches(case.read_text(errors='replace')):
            found.add(parts[0])
    return found


def folders_using(names):
    """Top case folders holding a case that names one of the source names, in its text or its replay folders."""
    word = re.compile('(?<![A-Za-z0-9_])(?:' + '|'.join(map(re.escape, names)) + ')(?![A-Za-z0-9_])')
    return case_folders(lambda text: word.search(
        text + '\n' + '\n'.join(replay_folders(name) for name in REPLAY.findall(text))))


def folders_naming(commands):
    """Top case folders holding a case that names one of the commands as a list item or a value.

    As in run: [search, adverse-event, x], "name": "adverse_event" or a block list item, but not
    a word in prose ("therapeutic, diagnostic and prognostic"), a path (replay: diagnostic/x) or
    part of a longer word (fda-adverse-event-monitoring).
    """
    word = re.compile(r'(?:^|[\[,"\'\s])(?:' + '|'.join(map(re.escape, commands)) + r')(?=["\']?[ \t]*(?:[,\]}]|$))',
                      re.M)
    return case_folders(word.search)


@functools.lru_cache(maxsize=None)
def adapter_text(folder):
    return '\n'.join(path.read_text(errors='replace') for path in sorted((ADAPTERS / folder).rglob('*.rs')))


def adapter_folders(rules):
    """The adapter folders of one source each; shared modules, whose change runs everything, are left out."""
    folders = sorted(path.name for path in ADAPTERS.iterdir() if path.is_dir()) if ADAPTERS.is_dir() else []
    return [name for name in folders if checks([f'{ADAPTERS.as_posix()}/{name}/mod.rs'], rules) is not None]


def users(adapter, rules):
    """The adapter and every adapter folder whose code calls into it, directly or through another.

    A change to one adapter can break the cases of another that calls its code, as myvariant
    calls clinvar's. Shared modules, whose change runs everything, are left out: the cases they
    serve fetch from, and so name, the sources they call.
    """
    folders = adapter_folders(rules)
    found, pending = {adapter}, [adapter]
    while pending:
        calls = re.compile(rf'\b(?:crate|super)::{re.escape(pending.pop())}\b')
        for name in folders:
            if name not in found and calls.search(adapter_text(name)):
                found.add(name)
                pending.append(name)
    return found


def adapter_cases(adapter, rules):
    """The case folders that name the adapter's source or the source of an adapter that calls its code."""
    names = [name for user in sorted(users(adapter, rules))
             for name in rules.get('sourceNames', {}).get(user, []) + [user, user.replace('_', '-')]]
    return folders_using(names)


def module_files(module, roots=(QUERY, TYPES)):
    for root in roots:
        if (root / f'{module}.rs').is_file():
            yield root / f'{module}.rs'
        yield from sorted((root / module).rglob('*.rs'))


@functools.lru_cache(maxsize=None)
def family_text(family):
    return '\n'.join(path.read_text(errors='replace') for path in module_files(family))


@functools.lru_cache(maxsize=None)
def family_reference(family):
    """Code that names the family's module, or an item a crate root re-exports from it.

    The types crate keeps family modules private and re-exports their items at its root, so other
    code names biomcp_types::AdverseEventSearch, not the module. An exported name with a capital
    letter matches alone; a lower-case one, such as a function, only after a crate path, so a
    function of the same name elsewhere is not a use.
    """
    exported = set()
    for root in (QUERY, TYPES):
        lib = root / 'lib.rs'
        for module, items in ROOT_USE.findall(lib.read_text(errors='replace') if lib.is_file() else ''):
            if module != family:
                continue
            if items == '*':
                exported.update(TOP_ITEM.findall('\n'.join(path.read_text(errors='replace')
                                                           for path in module_files(family, (root,)))))
            else:
                exported.update(item.split(' as ')[-1].split('::')[-1].strip()
                                for item in items.strip('{}').split(',') if item.strip())
    exported.discard('self')
    names = '|'.join(map(re.escape, [family, *sorted(exported)]))
    reference = rf'\b(?:crate|super|biomcp_query|biomcp_types)::(?:\{{(?:[^;]*?[{{,\s])?)?(?:{names})\b'
    bare = [name for name in sorted(exported) if name != name.lower()]
    if bare:
        reference += r'|\b(?:' + '|'.join(map(re.escape, bare)) + r')\b'
    return re.compile(reference)


def family_users(family, rules):
    """(families, adapters): the family and every family or adapter whose code uses its code, directly or not.

    A family's query module and its types are one family, as adverse_event is in both crates.
    Diagnostic builds an adverse-event search, so a change to adverse-event types can break
    diagnostic's cases. Shared modules, whose change runs everything, are not followed.
    """
    found, adapters, pending = {family}, set(), [family]
    sources = adapter_folders(rules)
    while pending:
        reference = family_reference(pending.pop())
        for name in rules['families']:
            if name not in found and reference.search(family_text(name)):
                found.add(name)
                pending.append(name)
        adapters.update(name for name in sources if reference.search(adapter_text(name)))
    return found, adapters


def family_cases(family, rules):
    """The case folders of the family's commands, and of the families and adapters that use its code.

    A command's cases are its own folder and every folder with a case that names it, as the CLI
    word adverse-event or the MCP tool adverse_event. Empty when one adapter's source no case names.
    """
    families, adapters = family_users(family, rules)
    commands = sorted({rules['families'][name] for name in families})
    folders = {command for command in commands if (CASES / command).is_dir()}
    folders |= folders_naming([form for command in commands for form in (command, command.replace('-', '_'))])
    for adapter in sorted(adapters):
        found = adapter_cases(adapter, rules)
        if not found:
            return set()
        folders |= found
    return folders


def split(chosen, rules):
    """(stages, case filters): filters is None when every case runs, else case runner selectors.

    A narrowed run has one trial-name filter per case folder. Protocol trials run only when
    cases-protocol is selected (runner code) or when every case runs (mcp/fetch/shared).
    """
    stages, filters, protocol, every = set(), set(), False, False
    for check in chosen:
        kind, _, value = check.partition(':')
        if kind == 'cases-in':
            filters.add(value)
        elif kind in ('cases-using', 'cases-for'):
            folders = (adapter_cases if kind == 'cases-using' else family_cases)(value, rules)
            filters |= folders
            every = every or not folders
        elif check == 'cases-protocol':
            protocol = True
        elif check == 'cases':
            every = True
        else:
            stages.add(check)
            continue
        stages.add('cases')
    # A case's trial name is its feature, then its path under tests/cases/.
    if every:
        return stages, None
    return stages, [*sorted(f'/{folder}/' for folder in filters), *([PROTOCOL] if protocol else [])]


def git(*args):
    return subprocess.run(['git', *args], check=True, capture_output=True).stdout


def changed():
    """(base, paths): the branch's changed paths, or None when no base narrows them."""
    ref = os.environ.get('CHECK_PATHS_BASE', 'origin/main')
    try:
        base = git('merge-base', 'HEAD', ref).decode().strip()
        if base == git('rev-parse', 'HEAD').decode().strip():
            print(f'check-paths: HEAD is {ref} itself, so no branch narrows the checks', flush=True)
            return base, None
        # NUL-separated names keep non-ASCII paths unquoted; no rename detection, so a
        # rename names both paths and a partial clone fetches no file contents.
        listed = git('diff', '-z', '--name-only', '--no-renames', base, 'HEAD')
    except subprocess.CalledProcessError as error:
        print(f'check-paths: no base from {ref} ({os.fsdecode(error.stderr or b"").strip()})', flush=True)
        return 'none', None
    paths = [os.fsdecode(path) for path in listed.split(b'\0') if path]
    if not paths:
        # A branch that changes nothing against its base is more likely a wrong base than a no-op.
        print(f'check-paths: no path differs from {ref}, so no branch narrows the checks', flush=True)
        return base, None
    return base, paths


def select_with_base(paths=None):
    """(stages, case filters, secret_base): secret_base is the merge-base commit when on a branch."""
    base = 'given'
    if paths is None:
        base, paths = changed()
    rules = json.loads(Path(MAP).read_text())
    chosen = None if paths is None else checks(paths, rules)
    stages, filters = (None, None) if chosen is None else split(chosen, rules)
    shown = 'all' if stages is None else ','.join(sorted(stages)) or 'none'
    cases = 'all' if filters is None else ','.join(filters) or 'none'
    print(f'check-paths base={base} paths={"none" if paths is None else len(paths)} '
          f'checks={shown} cases={cases}', flush=True)
    secret_base = base if paths is not None and re.fullmatch(r'[0-9a-f]{40}', base) else None
    return stages, filters, secret_base


def select(paths=None):
    """(stages, case filters) for the branch, or for the paths given; stages is None for everything."""
    stages, filters, _ = select_with_base(paths)
    return stages, filters


if __name__ == '__main__':
    select(sys.argv[1:] or None)
