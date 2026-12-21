"""Render repository documentation links for published artifacts."""
import re
from pathlib import Path
from urllib.parse import urljoin, urlsplit

ROOT = Path(__file__).resolve().parents[1]
REPOSITORY = "https://github.com/genomoncology/biomcp"


def release_links(text, version, source):
    """Resolve local links relative to their Markdown file at the release tag."""
    tag = f"v{version}"
    base = f"{REPOSITORY}/blob/{tag}/"

    def replace(match):
        url = urljoin(base + source, match[2])
        if url.startswith(base) and urlsplit(url).path.endswith("/"):
            url = f"{REPOSITORY}/tree/{tag}/" + url[len(base):]
        return match[1] + url + match[3]

    return re.sub(r"(!?\[[^\]]*\]\()([^ )]+)(\))", replace, text)


def description(package, version):
    source = "release/" + package + ".md"
    return release_links((ROOT / source).read_text(encoding="utf-8"), version, source).strip()
