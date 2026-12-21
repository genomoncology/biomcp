"""Report public PMC OA object checks without printing publisher content or credentials."""
import json
import sys
import urllib.parse
import urllib.request
import xml.etree.ElementTree as ET

BASE = "https://pmc-oa-opendata.s3.amazonaws.com"


def read(path):
    with urllib.request.urlopen(BASE + path, timeout=15) as response:
        print(f"{response.status} {response.headers.get_content_type()} {path.split('?')[0]}")
        data = response.read(8 * 1024 * 1024 + 1)
        if len(data) > 8 * 1024 * 1024:
            raise ValueError("probe byte limit exceeded")
        return data


def main(pmcid):
    listing = ET.fromstring(read("/?" + urllib.parse.urlencode({"list-type": 2, "prefix": pmcid + "."})))
    keys = [node.text for node in listing.findall(".//{*}Key") if node.text]
    versions = sorted({int(key.split("/")[0].rsplit(".", 1)[1]) for key in keys})
    print("Processing versions", versions, "objects", len(keys))
    if not versions:
        return
    stem = f"{pmcid}.{versions[-1]}"
    metadata = json.loads(read(f"/{stem}/{stem}.json"))
    license_code = metadata.get("license_code")
    print("Metadata PMCID", metadata.get("pmcid"), "PMID", metadata.get("pmid"),
          "license code", "missing" if "license_code" not in metadata else type(license_code).__name__,
          "nonempty", isinstance(license_code, str) and bool(license_code.strip()))
    url = urllib.parse.urlsplit(metadata["xml_url"])
    if url.scheme == "https" and url.hostname == urllib.parse.urlsplit(BASE).hostname:
        root = ET.fromstring(read(urllib.parse.urlunsplit(("", "", url.path, url.query, ""))))
        print("XML root", root.tag, "article IDs",
              [item.text for item in root.findall(".//article-meta/article-id")
               if item.attrib.get("pub-id-type") in {"pmc", "pmid"}])


if __name__ == "__main__":
    main(sys.argv[1])
