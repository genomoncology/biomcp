"""Find hosted stored copies past their refresh date, reading the store without writing to it."""
import contextlib
from datetime import datetime, timezone
import os
from pathlib import Path
import sqlite3
import subprocess

SOURCE = Path(__file__).with_suffix('.rs')
DEPENDENCIES = ('biomcp_query',)
# The product's own test: a copy is fresh while fresh_until is later than now. A 304 from
# the publisher advances fresh_until but keeps the acquisition date in retrieved_at.
COPY = ('SELECT b.fresh_until, c.retrieved_at FROM bundle b '
        'LEFT JOIN bundle_content c ON c.name = b.name WHERE b.name = ?')


def hosted_bundles(libraries, folder):
    """Return (source, bundle) pairs from the hosted allow-list in the built crates."""
    missing = set(DEPENDENCIES) - libraries.keys()
    if missing:
        raise ValueError('missing build artifacts: ' + ', '.join(sorted(missing)))
    executable = Path(folder) / ('hosted-bundles.exe' if os.name == 'nt' else 'hosted-bundles')
    command = [os.environ.get('RUSTC', 'rustc'), '--edition=2024', '-D', 'warnings']
    for directory in sorted({str(Path(libraries[name]).parent) for name in DEPENDENCIES}):
        command.extend(('-L', 'dependency=' + directory))
    for name in DEPENDENCIES:
        command.extend(('--extern', f'{name}={libraries[name]}'))
    if subprocess.run([*command, SOURCE, '-o', executable], check=False).returncode:
        raise ValueError('could not build the hosted allow-list reader')
    listed = subprocess.run([executable], capture_output=True, text=True, check=True).stdout
    return [tuple(line.split('\t')) for line in listed.splitlines()]


def stale_copies(store, hosted, now):
    """Return one failure line per stored hosted copy past its refresh date or of unknown date.

    Bundles not yet downloaded are skipped. The store is opened read-only in one read transaction.
    """
    uri = Path(store).resolve().as_uri() + '?mode=ro'
    failures = []
    with contextlib.closing(sqlite3.connect(uri, uri=True, isolation_level=None)) as connection:
        connection.execute('BEGIN')
        for source, name in hosted:
            row = connection.execute(COPY, (name,)).fetchone()
            if row is None:
                continue
            fresh_until, retrieved_at = row
            if retrieved_at is None:
                failures.append(f'FAIL hosted store: {source} ({name}) has an unknown retrieval date')
            elif fresh_until <= now:
                date = datetime.fromtimestamp(retrieved_at, timezone.utc).date().isoformat()
                failures.append(
                    f'FAIL hosted store: {source} ({name}) retrieved {date} is past its refresh date')
    return failures
