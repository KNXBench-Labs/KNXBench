#!/usr/bin/env python3
"""Verify naming (default), Functions, the naming recipe or the missing-names wizard (`--spec …`)
with the built app and the real server in a Linux loopback-only namespace."""
# SPDX-License-Identifier: AGPL-3.0-or-later
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time
import urllib.request
import zipfile

# Specs this runner may start; each copies the fictional demo into the isolated data directory.
SPECS = ("rename.native.ts", "functions.native.ts", "name-recipe.native.ts", "missing-names.native.ts")
# The fictional import of missing-names.native.ts; it is written fresh into the data directory.
MISSING_NAMES_SOURCE = "missing-names.knxproj"
PROJECT_NS = "http://knx.org/xml/project/23"


def space(number, kind, inner=""):
    """One unnamed schema-23 Space; Functions import only from this schema (WP-46)."""
    return f'<Space Id="P-0001-0_BP-{number}" Name="" Type="{kind}" Puid="{number}">{inner}</Space>'


def write_missing_names_source(path):
    """Writes a fictional .knxproj whose every nameable object has an empty or blank name."""
    device = ('<DeviceInstance Id="P-0001-0_DI-1" Name=" " Address="7" ProductRefId="M-0001_H-1_P-1" '
              'Hardware2ProgramRefId="M-0001_H-1_HP-1"><ComObjectInstanceRefs>'
              '<ComObjectInstanceRef RefId="O-1_R-1" Links="GA-1"/></ComObjectInstanceRefs>'
              '<GroupObjectTree GroupObjectInstances="O-1_R-1"/></DeviceInstance>')
    function = ('<Function Id="P-0001-0_F-1" Name="" Type="FT-1" Puid="40">'
                '<GroupAddressRef Id="P-0001-0_GF-1" Name="" RefId="P-0001-0_GA-1" Puid="41"/></Function>')
    room = space(3, "Room", '<DeviceInstanceRef RefId="P-0001-0_DI-1"/>' + function + space(4, "RoomPart"))
    building = space(1, "Building", space(2, "Floor", room) + space(5, "Corridor") + space(6, "Stairway")
                     + space(7, "DistributionBoard") + space(8, "BuildingPart") + space(9, "Area")
                     + space(10, "Ground") + space(11, "Segment"))
    topology = (f'<KNX xmlns="{PROJECT_NS}"><Project Id="P-0001"><Installations><Installation InstallationId="0" Name="">'
                '<Topology><Area Id="P-0001-0_A-1" Name="" Address="1"><Line Id="P-0001-0_L-1" Name="" Address="1">'
                f'<Segment Id="P-0001-0_L-1_S-1" Number="0" MediumTypeRefId="MT-0">{device}</Segment></Line></Area></Topology>'
                f'<Locations>{building}</Locations>'
                '<GroupAddresses><GroupRanges><GroupRange Id="P-0001-0_GR-1" Name="" RangeStart="1" RangeEnd="2047" Puid="50">'
                '<GroupAddress Id="P-0001-0_GA-1" Name="" Address="1" Puid="51"/></GroupRange></GroupRanges></GroupAddresses>'
                '</Installation></Installations></Project></KNX>')
    info = (f'<KNX xmlns="{PROJECT_NS}"><Project Id="P-0001">'
            '<ProjectInformation Name="" GroupAddressStyle="ThreeLevel"/></Project></KNX>')
    with zipfile.ZipFile(path, "w") as archive:
        archive.writestr("P-0001.signature", b"fictional signature")
        archive.writestr("P-0001/0.xml", topology)
        archive.writestr("P-0001/Project.xml", info)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--server", type=Path, required=True)
    parser.add_argument("--scratch", type=Path, required=True)
    parser.add_argument("--spec", choices=SPECS, default=SPECS[0],
                        help="isolated browser spec to run (default: name editing)")
    parser.add_argument("--inside", action="store_true", help=argparse.SUPPRESS)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    args.server = args.server.resolve()
    args.scratch = args.scratch.resolve()
    if not args.inside:
        return subprocess.call(["unshare", "--user", "--map-root-user", "--net", sys.executable,
                                str(Path(__file__).resolve()), "--server", str(args.server),
                                "--scratch", str(args.scratch), "--spec", args.spec, "--inside"])
    subprocess.run(["ip", "link", "set", "lo", "up"], check=True)
    links = json.loads(subprocess.check_output(["ip", "-j", "link", "show"]))
    if [link["ifname"] for link in links] != ["lo"]:
        raise RuntimeError("Refusing native verification outside a loopback-only namespace")
    if not args.server.is_file():
        raise RuntimeError("Build the actual knx-server binary before verification")
    args.scratch.mkdir(parents=True, exist_ok=True)
    web = root / "apps/knx-web"
    if not (web / "dist/index.html").is_file():
        raise RuntimeError("Build the production frontend before verification")
    demo = root / "demos/1.0.0/single-family-home.knxdb"
    original_hash = hashlib.sha256(demo.read_bytes()).hexdigest()
    env = os.environ.copy()
    for key in ["KNX_AUTH_PASSWORD", "KNX_AUTH_PASSWORD_HASH", "KNX_TLS_CERT", "KNX_TLS_KEY"]:
        env.pop(key, None)
    data = args.scratch / "data"
    capture = args.scratch / "screenshots"
    for directory in [data, capture, args.scratch / "home", args.scratch / "config", args.scratch / "xdg-data"]:
        directory.mkdir(exist_ok=True)
    source = data / MISSING_NAMES_SOURCE
    if args.spec == "missing-names.native.ts":
        write_missing_names_source(source)
        source_hash = hashlib.sha256(source.read_bytes()).hexdigest()
    env.update({"HOME": str(args.scratch / "home"), "XDG_CONFIG_HOME": str(args.scratch / "config"),
                "XDG_DATA_HOME": str(args.scratch / "xdg-data"), "KNX_TLS": "off", "KNX_PORT": "4779",
                "KNX_DATA_DIR": str(data), "KNX_STATIC_DIR": str(web / "dist"),
                "KNX_RENAME_NATIVE_URL": "http://127.0.0.1:4779", "KNX_RENAME_NATIVE_DATA": str(data),
                "KNX_RENAME_NATIVE_DEMO": str(demo), "KNX_RENAME_ISOLATED": "1",
                "KNX_RENAME_CAPTURE": str(capture), "KNX_RENAME_TEST_OUTPUT": str(args.scratch / "test-output"),
                "KNX_NATIVE_SPEC": args.spec})
    with (args.scratch / "server.log").open("w") as log:
        server = subprocess.Popen([str(args.server)], env=env, stdout=log, stderr=subprocess.STDOUT)
        try:
            deadline = time.monotonic() + 20
            while True:
                if server.poll() is not None:
                    raise RuntimeError("Isolated server exited before readiness; inspect server.log")
                try:
                    with urllib.request.urlopen(env["KNX_RENAME_NATIVE_URL"] + "/healthz", timeout=1) as response:
                        if response.status == 200:
                            break
                except OSError:
                    pass
                if time.monotonic() >= deadline:
                    raise RuntimeError("Isolated server did not become ready")
                time.sleep(0.1)
            print("Verified network namespace: lo only; actual built frontend and server", flush=True)
            result = subprocess.call([str(web / "node_modules/.bin/playwright"), "test", "--config",
                                      "playwright.rename-native.config.ts"], cwd=web, env=env)
            if hashlib.sha256(demo.read_bytes()).hexdigest() != original_hash:
                raise RuntimeError("Original fictional demo changed during verification")
            print("Original demo SHA-256 unchanged: " + original_hash, flush=True)
            if args.spec == "missing-names.native.ts":
                if hashlib.sha256(source.read_bytes()).hexdigest() != source_hash:
                    raise RuntimeError("Fictional missing-names source changed during verification")
                print("Fictional .knxproj source SHA-256 unchanged: " + source_hash, flush=True)
            return result
        finally:
            server.terminate()
            try:
                server.wait(timeout=10)
            except subprocess.TimeoutExpired:
                server.kill()
                server.wait()
            print("Task-owned native server stopped", flush=True)


if __name__ == "__main__":
    sys.exit(main())
