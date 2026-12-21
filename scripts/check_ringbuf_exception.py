"""Keep advisory exceptions confined to their reviewed dependency graphs."""
import argparse
import json
from pathlib import Path


def check_scope(metadata):
    packages = {package["id"]: package for package in metadata["packages"]}
    registry = "registry+https://github.com/rust-lang/crates.io-index"
    reviewed = {
        ("ringbuf", "0.4.8"): [("librqbit-utp", "0.7.0")],
        ("chrono", "0.4.45"): [
            ("i-slint-core", "1.18.1"),
            ("librqbit-dht", "9.0.1"),
            ("serde_with", "3.24.0"),
        ],
        ("pin-utils", "0.1.1"): [("spin_on", "0.1.1")],
    }
    for (name, version), expected in reviewed.items():
        matches = [p for p in packages.values() if p["name"] == name]
        if len(matches) != 1 or matches[0]["version"] != version or matches[0].get("source") != registry:
            raise ValueError(f"{name} version/source changed; remove or reassess the exception")
        consumers = [
            packages[node["id"]] for node in metadata["resolve"]["nodes"]
            if matches[0]["id"] in node["dependencies"]
        ]
        actual = sorted((p["name"], p["version"]) for p in consumers)
        if actual != sorted(expected) or any(p.get("source") != registry for p in consumers):
            raise ValueError(f"{name} consumers changed; reassess the exception")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("metadata", type=Path, help="cargo metadata --locked --format-version1 JSON")
    args = parser.parse_args()
    try:
        check_scope(json.loads(args.metadata.read_text(encoding="utf-8")))
    except (OSError, ValueError, KeyError) as error:
        parser.exit(1, "Reassess advisory exceptions before accepting this dependency graph: {}\n".format(error))
    print("advisory exceptions match their reviewed dependencies")


if __name__ == "__main__":
    main()
