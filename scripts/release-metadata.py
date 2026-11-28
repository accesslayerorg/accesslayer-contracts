#!/usr/bin/env python3
"""Validate and update releases.json, the reproducible-build release ledger.

The build pins live in one place each and are cross-checked here:

  releases.json  build.rust            <-> rust-toolchain.toml  channel
  releases.json  build.rustTarget      <-> Dockerfile.release   WASM_TARGET
  releases.json  build.stellarCli      <-> Dockerfile.release   STELLAR_CLI_VERSION
  releases.json  build.stellarCliSha256<-> Dockerfile.release   STELLAR_CLI_SHA256
  releases.json  build.sorobanSdk      <-> Cargo.toml           workspace soroban-sdk

Commands:
  release-metadata.py validate [--repo-root DIR]
  release-metadata.py add --tag TAG --commit SHA --wasm FILE
                           [--contract-id C... --network NAME]
                           [--package creator-keys] [--repo-root DIR]

`add` never rewrites history: an existing tag is rejected, and the file is
written with stable key order and no timestamps so repeated runs on the same
inputs produce identical bytes.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

CONTRACT_ID_RE = re.compile(r"^C[A-Z2-7]{55}$")
COMMIT_RE = re.compile(r"^[0-9a-f]{40}$")
SHA256_RE = re.compile(r"^[0-9a-f]{64}$")

REQUIRED_BUILD_KEYS = (
    "rust",
    "rustTarget",
    "stellarCli",
    "stellarCliSha256",
    "sorobanSdk",
    "dockerfile",
    "buildScript",
)
REQUIRED_RELEASE_KEYS = (
    "tag",
    "commit",
    "package",
    "wasmFile",
    "wasmSha256",
    "wasmSize",
)
PIN_SNAPSHOT_KEYS = ("rust", "rustTarget", "stellarCli", "stellarCliSha256", "sorobanSdk")


def fail(errors: list[str], message: str) -> None:
    errors.append(message)


def read_text(path: Path, errors: list[str]) -> str:
    try:
        return path.read_text(encoding="utf-8")
    except OSError as exc:
        fail(errors, f"cannot read {path}: {exc}")
        return ""


def parse_toolchain_channel(text: str) -> str | None:
    match = re.search(r'^\s*channel\s*=\s*"([^"]+)"', text, re.MULTILINE)
    return match.group(1) if match else None


def parse_cargo_soroban(text: str) -> str | None:
    match = re.search(r'^\s*soroban-sdk\s*=\s*"([^"]+)"', text, re.MULTILINE)
    return match.group(1) if match else None


def parse_docker_arg(text: str, name: str) -> str | None:
    match = re.search(rf"^\s*ARG\s+{re.escape(name)}=(\S+)", text, re.MULTILINE)
    return match.group(1).strip('"') if match else None


def parse_docker_target(text: str) -> str | None:
    return parse_docker_arg(text, "WASM_TARGET")


def load_releases(path: Path, errors: list[str]) -> dict | None:
    text = read_text(path, errors)
    if not text:
        return None
    try:
        data = json.loads(text)
    except ValueError as exc:
        fail(errors, f"{path}: invalid JSON: {exc}")
        return None
    if not isinstance(data, dict):
        fail(errors, f"{path}: top-level value must be an object")
        return None
    return data


def validate_contracts(release: dict, label: str, errors: list[str]) -> None:
    contracts = release.get("contracts", [])
    if not isinstance(contracts, list):
        fail(errors, f"{label}: contracts must be a list")
        return
    for index, contract in enumerate(contracts):
        if not isinstance(contract, dict):
            fail(errors, f"{label}: contracts[{index}] must be an object")
            continue
        contract_id = contract.get("id", "")
        if not isinstance(contract_id, str) or not CONTRACT_ID_RE.match(contract_id):
            fail(errors, f"{label}: contracts[{index}].id is not a contract id")
        network = contract.get("network", "")
        if not isinstance(network, str) or not network:
            fail(errors, f"{label}: contracts[{index}].network is required")


def validate_release(release: object, index: int, errors: list[str]) -> None:
    label = f"releases[{index}]"
    if not isinstance(release, dict):
        fail(errors, f"{label} must be an object")
        return
    for key in REQUIRED_RELEASE_KEYS:
        if key not in release:
            fail(errors, f"{label}.{key} is required")
    tag = release.get("tag")
    if not isinstance(tag, str) or not tag:
        fail(errors, f"{label}.tag must be a non-empty string")
    commit = release.get("commit")
    if not isinstance(commit, str) or not COMMIT_RE.match(commit):
        fail(errors, f"{label}.commit must be a full 40-character lowercase sha")
    wasm_sha = release.get("wasmSha256")
    if not isinstance(wasm_sha, str) or not SHA256_RE.match(wasm_sha):
        fail(errors, f"{label}.wasmSha256 must be a lowercase 64-character hex digest")
    wasm_size = release.get("wasmSize")
    if not isinstance(wasm_size, int) or isinstance(wasm_size, bool) or wasm_size <= 0:
        fail(errors, f"{label}.wasmSize must be a positive integer")
    package = release.get("package")
    if not isinstance(package, str) or not package:
        fail(errors, f"{label}.package must be a non-empty string")
    wasm_file = release.get("wasmFile")
    if not isinstance(wasm_file, str) or not wasm_file.endswith(".wasm"):
        fail(errors, f"{label}.wasmFile must name a .wasm file")
    for key in PIN_SNAPSHOT_KEYS:
        if key in release and not isinstance(release[key], str):
            fail(errors, f"{label}.{key} must be a string when present")
    validate_contracts(release, label, errors)


def validate(root: Path) -> list[str]:
    errors: list[str] = []
    data = load_releases(root / "releases.json", errors)
    if data is None:
        return errors or ["releases.json could not be loaded"]

    if data.get("schemaVersion") != 1:
        fail(errors, "schemaVersion must be 1")

    build = data.get("build")
    if not isinstance(build, dict):
        fail(errors, "build must be an object")
        return errors

    for key in REQUIRED_BUILD_KEYS:
        if key not in build:
            fail(errors, f"build.{key} is required")

    channel = parse_toolchain_channel(read_text(root / "rust-toolchain.toml", errors))
    if channel is None:
        fail(errors, "rust-toolchain.toml must pin an exact channel")
    elif build.get("rust") != channel:
        fail(errors, f"build.rust is {build.get('rust')!r} but rust-toolchain.toml pins {channel!r}")

    sdk = parse_cargo_soroban(read_text(root / "Cargo.toml", errors))
    if sdk is None:
        fail(errors, "Cargo.toml must pin a workspace soroban-sdk version")
    elif build.get("sorobanSdk") != sdk:
        fail(errors, f"build.sorobanSdk is {build.get('sorobanSdk')!r} but Cargo.toml pins {sdk!r}")

    dockerfile_text = read_text(root / "Dockerfile.release", errors)
    cli = parse_docker_arg(dockerfile_text, "STELLAR_CLI_VERSION")
    cli_sha = parse_docker_arg(dockerfile_text, "STELLAR_CLI_SHA256")
    docker_target = parse_docker_target(dockerfile_text)
    if cli is None:
        fail(errors, "Dockerfile.release must set ARG STELLAR_CLI_VERSION")
    elif build.get("stellarCli") != cli:
        fail(errors, f"build.stellarCli is {build.get('stellarCli')!r} but Dockerfile.release pins {cli!r}")
    if cli_sha is None:
        fail(errors, "Dockerfile.release must set ARG STELLAR_CLI_SHA256")
    elif build.get("stellarCliSha256") != cli_sha:
        fail(errors, "build.stellarCliSha256 does not match Dockerfile.release")
    if docker_target is None:
        fail(errors, "Dockerfile.release must set ARG WASM_TARGET")
    elif build.get("rustTarget") != docker_target:
        fail(errors, f"build.rustTarget is {build.get('rustTarget')!r} but Dockerfile.release uses {docker_target!r}")

    releases = data.get("releases")
    if not isinstance(releases, list):
        fail(errors, "releases must be a list")
        return errors
    seen: set[str] = set()
    for index, release in enumerate(releases):
        validate_release(release, index, errors)
        if isinstance(release, dict):
            tag = release.get("tag")
            if isinstance(tag, str):
                if tag in seen:
                    fail(errors, f"duplicate release tag: {tag}")
                seen.add(tag)
    return errors


def sha256_file(path: Path) -> tuple[str, int]:
    digest = hashlib.sha256()
    size = 0
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
            size += len(chunk)
    return digest.hexdigest(), size


def atomic_write_json(path: Path, data: dict) -> None:
    tmp = path.with_suffix(path.suffix + ".tmp")
    with tmp.open("w", encoding="utf-8") as handle:
        json.dump(data, handle, indent=2)
        handle.write("\n")
    tmp.replace(path)


def cmd_add(args: argparse.Namespace, root: Path) -> int:
    errors: list[str] = []
    data = load_releases(args.release_file or root / "releases.json", errors)
    if data is None:
        print("\n".join(errors), file=sys.stderr)
        return 1

    if not args.tag or not args.tag.strip():
        errors.append("--tag must be non-empty")
    if not COMMIT_RE.match(args.commit):
        errors.append("--commit must be a full 40-character lowercase sha")
    wasm_path = Path(args.wasm)
    try:
        wasm_sha, wasm_size = sha256_file(wasm_path)
    except OSError as exc:
        errors.append(f"cannot read wasm: {exc}")
        wasm_sha, wasm_size = "", 0
    if wasm_sha and not wasm_path.read_bytes()[:4] == b"\0asm":
        errors.append(f"{wasm_path} is not a wasm module")
    if args.contract_id and not CONTRACT_ID_RE.match(args.contract_id):
        errors.append("--contract-id is not a contract id")
    if args.contract_id and not args.network:
        errors.append("--network is required with --contract-id")

    releases = data.get("releases", [])
    if not isinstance(releases, list):
        errors.append("releases must be a list")
        releases = []
    if any(isinstance(r, dict) and r.get("tag") == args.tag for r in releases):
        errors.append(f"release tag already recorded: {args.tag}")

    build = data.get("build", {})
    if not isinstance(build, dict):
        errors.append("build must be an object")
        build = {}

    if errors:
        for error in errors:
            print(f"release-metadata: error: {error}", file=sys.stderr)
        return 1

    entry = {
        "tag": args.tag,
        "commit": args.commit,
        "package": args.package,
        "wasmFile": wasm_path.name,
        "wasmSha256": wasm_sha,
        "wasmSize": wasm_size,
    }
    for key in PIN_SNAPSHOT_KEYS:
        if key in build:
            entry[key] = build[key]
    entry["contracts"] = []
    if args.contract_id:
        entry["contracts"].append({"id": args.contract_id, "network": args.network})

    releases.append(entry)
    data["releases"] = releases
    validate_release(entry, len(releases) - 1, errors)
    if errors:
        for error in errors:
            print(f"release-metadata: error: {error}", file=sys.stderr)
        return 1

    target = Path(args.release_file) if args.release_file else root / "releases.json"
    atomic_write_json(target, data)
    print(f"recorded {args.tag} ({args.commit}) sha256={wasm_sha} in {target}")
    return 0


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--repo-root", default=str(Path(__file__).resolve().parent.parent))
    sub = parser.add_subparsers(dest="command", required=True)

    validate_parser = sub.add_parser("validate", help="check pins and release entries")
    validate_parser.set_defaults(command="validate")

    add_parser = sub.add_parser("add", help="record a release")
    add_parser.add_argument("--tag", required=True)
    add_parser.add_argument("--commit", required=True)
    add_parser.add_argument("--wasm", required=True)
    add_parser.add_argument("--package", default="creator-keys")
    add_parser.add_argument("--contract-id")
    add_parser.add_argument("--network", default="testnet")
    add_parser.add_argument("--release-file")

    args = parser.parse_args(argv)
    root = Path(args.repo_root).resolve()

    if args.command == "validate":
        errors = validate(root)
        if errors:
            print("release metadata validation failed:", file=sys.stderr)
            for error in errors:
                print(f"  - {error}", file=sys.stderr)
            return 1
        data = json.loads((root / "releases.json").read_text(encoding="utf-8"))
        print(
            "release metadata valid: "
            f"rust={data['build']['rust']} "
            f"stellar-cli={data['build']['stellarCli']} "
            f"soroban-sdk={data['build']['sorobanSdk']} "
            f"releases={len(data['releases'])}"
        )
        return 0

    return cmd_add(args, root)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
