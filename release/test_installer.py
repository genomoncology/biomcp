"""Feature install-script: exercise the actual installer with isolated downloads."""
from release.artifacts import binary_archive
from release.local_server import QuietHandler, https_server, server
import hashlib
import json
import io
import os
from pathlib import Path
import subprocess
import shutil
import shlex
import sys
import tarfile
import tempfile
import unittest
import zipfile

from release.test_licenses import write_payloads
from unittest.mock import patch

from release.test_wait import machine_wait

SCRIPT = Path(__file__).with_name("install.sh").resolve()
VERSION_STUB = b'#!/bin/sh\n[ "$1" = version ] && echo "biomcp 1.0.0"\n'


def candidate(directory, name, content=VERSION_STUB, member=None):
    path = directory / name
    if name.endswith(".zip"):
        with zipfile.ZipFile(path, "w") as archive:
            archive.writestr(member or "biomcp.exe", content)
    else:
        with tarfile.open(path, "w:gz") as archive:
            entry = tarfile.TarInfo(member or "biomcp")
            entry.size, entry.mode = len(content), 0o755
            archive.addfile(entry, io.BytesIO(content))
    checksum = hashlib.sha256(path.read_bytes()).hexdigest()
    path.with_name(name + ".sha256").write_text(checksum + "  " + name + "\n")
    return path, checksum


class Installer(unittest.TestCase):
    def test_download_gate_keeps_shell_tools_and_isolates_parent_configuration(self):
        with patch.object(sys, "path", [str(SCRIPT.parent), *sys.path]):
            from gate import installer_environment
        bash = shutil.which("bash") or "/bin/bash"
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            marker = "synthetic-parent-marker"
            with patch.dict(os.environ, {key: marker for key in ["HOME", "XDG_CONFIG_HOME", "XDG_CACHE_HOME", "HTTPS_PROXY", "HTTP_PROXY", "S2_API_KEY", "BASH_ENV"]}):
                env = installer_environment(root, bash)
            for name, leaf in [("HOME", "home"), ("XDG_CONFIG_HOME", "config"), ("XDG_CACHE_HOME", "cache")]:
                self.assertEqual(env[name], str(root / leaf))
            self.assertNotIn(marker, env.values())
            if os.name == "nt":
                self.assertEqual(env["SystemRoot"], os.environ["SystemRoot"])
                self.assertNotIn(".", env["PATH"].split(os.pathsep))
            else:
                self.assertEqual(env["PATH"], os.defpath)
            commands = (
                "for tool in mktemp uname cp chmod mv rm tr; do command -v $tool || exit 1; done; "
                "win_root=${SystemRoot:-${SYSTEMROOT:-${WINDIR:-}}}; "
                "if [ -n \"$win_root\" ] && command -v cygpath >/dev/null 2>&1; then win_root=$(cygpath -u \"$win_root\" 2>/dev/null) || win_root=''; fi; "
                "command -v unzip || command -v bsdtar || "
                "{ [ -n \"$win_root\" ] && test -x \"${win_root%/}/System32/tar.exe\"; } || "
                "test -x /c/Windows/System32/tar.exe || test -x /cygdrive/c/Windows/System32/tar.exe; "
                "command -v curl || command -v wget; "
                "command -v sha256sum || command -v shasum || command -v openssl"
            )
            result = subprocess.run([bash, "-ec", commands], cwd=root, env=env, capture_output=True, text=True, timeout=machine_wait(20))
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.bin = self.root / "bin"
        self.bin.mkdir()
        self.destination = self.root / "installed"
        self.home = self.root / "home"
        self.home.mkdir()
        self.environment = {"PATH": str(self.bin) + os.pathsep + os.defpath, "HOME": str(self.home), "BIOMCP_INSTALL_DIR": str(self.destination)}

    def platform(self, system="Linux", machine="x86_64"):
        uname = self.bin / "uname"
        uname.write_text("#!/bin/sh\ncase \"$1\" in -s) echo '" + system + "';; -m) echo '" + machine + "';; esac\n")
        uname.chmod(0o755)

    def install(self, *args):
        return subprocess.run(["/bin/bash", str(SCRIPT), *args], env=self.environment, cwd=self.home, capture_output=True, text=True, timeout=machine_wait(20))

    def test_help_explains_provenance_and_checksum_before_installation(self):
        result = self.install("--help")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("gh attestation verify ARTIFACT --repo genomoncology/biomcp", result.stdout)
        self.assertIn("--signer-workflow genomoncology/biomcp/.github/workflows/release.yml", result.stdout)
        self.assertIn("--source-digest COMMIT", result.stdout)
        self.assertIn("--source-ref refs/tags/vX.Y.Z", result.stdout)
        self.assertIn("SHA-256 checksum", result.stdout)
        self.assertFalse(self.destination.exists())

    def test_empty_or_unset_home_needs_an_explicit_install_directory(self):
        archive, checksum = candidate(self.root, 'local.tar.gz')
        for home in (None, ''):
            with self.subTest(home=home):
                self.environment.pop('HOME', None)
                self.environment.pop('BIOMCP_INSTALL_DIR', None)
                if home is not None:
                    self.environment['HOME'] = home
                self.assertEqual(self.install('--help').returncode, 0)
                result = self.install()
                self.assertNotEqual(result.returncode, 0)
                self.assertIn('HOME is unset or empty', result.stderr)
                result = self.install(str(archive), checksum, str(self.destination))
                self.assertEqual(result.returncode, 0, result.stderr)
                self.destination.joinpath('biomcp').unlink()

    def test_public_platform_archives_and_version_interface(self):
        platforms = [("Linux", "x86_64", "linux-x86_64", ".tar.gz"), ("Linux", "aarch64", "linux-arm64", ".tar.gz"), ("Darwin", "arm64", "darwin-arm64", ".tar.gz"), ("Darwin", "x86_64", "darwin-x86_64", ".tar.gz"), ("MSYS_NT-10.0", "x86_64", "windows-x86_64", ".zip"), ("MINGW64_NT-10.0", "amd64", "windows-x86_64", ".zip"), ("CYGWIN_NT-10.0", "x86_64", "windows-x86_64", ".zip")]
        for system, machine, platform, suffix in platforms:
            with self.subTest(system=system, machine=machine):
                self.platform(system, machine)
                release = self.root / "releases/download/v1.0.0"
                release.mkdir(parents=True, exist_ok=True)
                payload = self.root / "candidate"
                payload.write_bytes(VERSION_STUB)
                payload.chmod(0o755)
                if platform.startswith("windows"):
                    tag = "win_amd64"
                elif platform.startswith("darwin"):
                    tag = "macosx_11_0_" + platform.removeprefix("darwin-")
                else:
                    tag = "manylinux_2_28_" + ("aarch64" if platform.endswith("arm64") else "x86_64")
                write_payloads(release)
                archive = binary_archive(release, payload, tag)
                self.assertEqual(archive.name, "biomcp-" + platform + suffix)
                with https_server(self.root) as (base, ca):
                    self.environment["CURL_CA_BUNDLE"] = str(ca)
                    self.environment["BIOMCP_RELEASE_BASE_URL"] = base + "/releases"
                    result = self.install("--version", "1.0.0")
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertIn("biomcp 1.0.0", result.stdout.splitlines())
                binary = self.destination / ("biomcp.exe" if suffix == ".zip" else "biomcp")
                self.assertEqual(binary.read_bytes(), VERSION_STUB)
                self.assertTrue(os.access(binary, os.X_OK))
                binary.unlink()

    def test_fixture_ca_reaches_curl_when_backend_ignores_bundle_environment(self):
        curl = shutil.which("curl", path=os.defpath)
        if not curl:
            self.skipTest("curl is required for the fixture CA forwarding proof")
        # Schannel ignores CURL_CA_BUNDLE; remove it before the real downloader
        # so this outside-in proof requires an explicit certificate argument.
        wrapper = self.bin / "curl"
        wrapper.write_text("#!/bin/sh\nunset CURL_CA_BUNDLE\nexec " + shlex.quote(curl) + " \"$@\"\n")
        wrapper.chmod(0o755)
        self.platform()
        release = self.root / "download/v1.0.0"
        release.mkdir(parents=True)
        candidate(release, "biomcp-linux-x86_64.tar.gz")
        with https_server(self.root) as (base, ca), https_server(self.root) as (_, other_ca):
            named_ca = self.root / "fixture CA.pem"
            shutil.copyfile(ca, named_ca)
            self.environment.update(BIOMCP_RELEASE_BASE_URL=base, BIOMCP_VERSION="1.0.0")
            for selected, passes in [(None, False), (other_ca, False), (named_ca, True)]:
                with self.subTest(ca=selected):
                    self.environment.pop("CURL_CA_BUNDLE", None)
                    if selected:
                        self.environment["CURL_CA_BUNDLE"] = str(selected)
                    result = self.install()
                    self.assertEqual(result.returncode == 0, passes, result.stderr)
                    self.assertEqual((self.destination / "biomcp").exists(), passes)
                    if passes:
                        self.assertEqual((self.destination / "biomcp").read_bytes(), VERSION_STUB)

    def test_latest_environment_and_local_tar_share_checksum_boundary(self):
        self.platform()
        release = self.root / "releases/latest/download"
        release.mkdir(parents=True)
        archive, checksum = candidate(release, "biomcp-linux-x86_64.tar.gz")
        with https_server(self.root) as (base, ca):
            self.environment["CURL_CA_BUNDLE"] = str(ca)
            self.environment["BIOMCP_RELEASE_BASE_URL"] = base + "/releases"
            result = self.install()
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertIn("biomcp 1.0.0", result.stdout.splitlines())
        self.assertEqual(self.install(str(archive), checksum, str(self.root / "offline")).returncode, 0)
        unnamed = self.root / "local-archive"
        unnamed.write_bytes(archive.read_bytes())
        self.assertEqual(self.install(str(unnamed), checksum, str(self.root / "unnamed")).returncode, 0)
        self.environment["BIOMCP_VERSION"] = "v1.0.0"
        archive.with_name(archive.name + ".sha256").write_text("0" * 64 + "\n")
        self.destination.joinpath("biomcp").unlink()
        self.assertNotEqual(self.install(str(archive), "0" * 64, str(self.destination)).returncode, 0)
        self.assertFalse(self.destination.joinpath("biomcp").exists())

    def test_download_with_missing_loader_preserves_working_executable(self):
        self.platform()
        self.destination.mkdir()
        installed = self.destination / "biomcp"
        previous = b'#!/bin/sh\necho "biomcp 0.9.3"\n'
        installed.write_bytes(previous)
        installed.chmod(0o755)
        release = self.root / "latest/download"
        release.mkdir(parents=True)
        archive, digest = candidate(release, "biomcp-linux-x86_64.tar.gz",
                                    b"#!/nonexistent-platform-loader\n")

        supplied = self.install(str(archive), digest, str(self.destination))
        self.assertEqual(supplied.returncode, 0, supplied.stderr)
        with self.assertRaises(FileNotFoundError):
            subprocess.run([str(installed), "version"], check=True, timeout=machine_wait(20))
        installed.write_bytes(previous)

        with https_server(self.root) as (base, ca):
            self.environment.update(BIOMCP_RELEASE_BASE_URL=base, CURL_CA_BUNDLE=str(ca))
            result = self.install()
        try:
            launch = subprocess.run([str(installed), "version"], check=True,
                                    capture_output=True, text=True, timeout=machine_wait(20)).stdout.strip()
        except FileNotFoundError:
            launch = "cannot start: runtime loader is absent"
        observed = (f"installer exit {result.returncode}; reported installed "
                    f"{'Installed biomcp' in result.stdout}; old executable preserved "
                    f"{installed.read_bytes() == previous}; {launch}; {result.stderr.strip()}")
        print(observed)
        self.assertNotEqual(result.returncode, 0, observed)
        self.assertIn("Could not start downloaded biomcp", result.stderr)
        self.assertEqual(installed.read_bytes(), previous)
        self.assertEqual(launch, "biomcp 0.9.3")

    def test_download_rejects_wrong_version_or_invalid_banner(self):
        self.platform()
        with https_server(self.root) as (base, ca):
            self.environment.update(BIOMCP_RELEASE_BASE_URL=base, CURL_CA_BUNDLE=str(ca))
            for route, args, payload, message in [
                ("download/v1.1.0", ("--version", "v1.1.0"), VERSION_STUB, "requested version 1.1.0"),
                ("latest/download", (), b"#!/bin/sh\necho biomcp\n", "invalid version banner"),
            ]:
                with self.subTest(route=route):
                    release = self.root / route
                    release.mkdir(parents=True)
                    candidate(release, "biomcp-linux-x86_64.tar.gz", payload)
                    result = self.install(*args)
                    self.assertNotEqual(result.returncode, 0)
                    self.assertIn(message, result.stderr)
                    self.assertFalse((self.destination / "biomcp").exists())

    def test_requested_legacy_version_accepts_its_build_suffix(self):
        # 0.9 executables print "biomcp 0.9.3 (git REV, build DATE)".
        self.platform()
        release = self.root / "download/v0.9.3"
        release.mkdir(parents=True)
        legacy = b'#!/bin/sh\n[ "$1" = version ] && echo "biomcp 0.9.3 (git abc1234, build 2026-05-01)"\n'
        candidate(release, "biomcp-linux-x86_64.tar.gz", legacy)
        with https_server(self.root) as (base, ca):
            self.environment.update(BIOMCP_RELEASE_BASE_URL=base, CURL_CA_BUNDLE=str(ca))
            result = self.install("--version", "0.9.3")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual((self.destination / "biomcp").read_bytes(), legacy)

    def test_unverified_or_unsafe_download_never_installs(self):
        self.platform()
        release = self.root / "releases/download/v1.0.0"
        release.mkdir(parents=True)
        archive, checksum = candidate(release, "biomcp-linux-x86_64.tar.gz")
        with https_server(self.root) as (base, ca):
            self.environment["CURL_CA_BUNDLE"] = str(ca)
            self.environment.update(BIOMCP_RELEASE_BASE_URL=base + "/releases", BIOMCP_VERSION="v1.0.0")
            for bad in ["0" * 64, checksum + "  other.tar.gz", checksum + "\n" + checksum]:
                archive.with_name(archive.name + ".sha256").write_text(bad + "\n")
                result = self.install()
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("checksum", result.stderr.lower())
                self.assertFalse(self.destination.exists())
            archive.with_name(archive.name + ".sha256").unlink()
            self.assertNotEqual(self.install().returncode, 0)
            for member in ["../escape", "bin/biomcp"]:
                candidate(release, archive.name, member=member)
                self.assertNotEqual(self.install().returncode, 0)
                self.assertFalse(self.destination.exists())
                self.assertFalse(self.root.joinpath("escape").exists())

    def test_zip_rejects_extra_paths_and_preserves_existing_install(self):
        self.platform("MSYS_NT-10.0")
        release = self.root / "releases/download/v1.0.0"
        release.mkdir(parents=True)
        self.destination.mkdir()
        installed = self.destination / "biomcp.exe"
        installed.write_bytes(b"previous executable")
        with https_server(self.root) as (base, ca):
            self.environment["CURL_CA_BUNDLE"] = str(ca)
            self.environment.update(BIOMCP_RELEASE_BASE_URL=base + "/releases", BIOMCP_VERSION="v1.0.0")
            archive, _ = candidate(release, "biomcp-windows-x86_64.zip", member="../escape.exe")
            result = self.install()
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("archive contents", result.stderr)
            self.assertEqual(installed.read_bytes(), b"previous executable")
            self.assertFalse(self.root.joinpath("escape.exe").exists())
            archive.write_bytes(b"truncated archive")
            archive.with_name(archive.name + ".sha256").write_text(hashlib.sha256(archive.read_bytes()).hexdigest())
            self.assertNotEqual(self.install().returncode, 0)
            self.assertEqual(installed.read_bytes(), b"previous executable")

    def _isolated_no_unzip_path(self):
        """Populate self.bin with standard shell tools, excluding unzip and bsdtar."""
        for name in ["mktemp", "mkdir", "rm", "tr", "tar", "gzip", "cp", "chmod", "mv", "sed", "curl", "wget", "shasum", "sha256sum", "openssl"]:
            source = shutil.which(name, path=os.defpath)
            if source and not (self.bin / name).exists():
                (self.bin / name).symlink_to(source)
        self.environment["PATH"] = str(self.bin)

    def _write_bsdtar_stub(self, path, require_win_prefix=False, crlf=False):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(
            f"#!{sys.executable}\n"
            "import stat, sys, zipfile\n"
            f"require_win = {require_win_prefix!r}\n"
            f"eol = '\\r\\n' if {crlf!r} else '\\n'\n"
            "if len(sys.argv) < 3:\n"
            "    sys.exit(2)\n"
            "mode, archive = sys.argv[1], sys.argv[2]\n"
            "members = sys.argv[3:]\n"
            "if require_win:\n"
            "    if not archive.startswith('WIN:'):\n"
            "        sys.stderr.write('expected Windows path from cygpath -w\\n')\n"
            "        sys.exit(2)\n"
            "    archive = archive[4:]\n"
            "try:\n"
            "    zf = zipfile.ZipFile(archive)\n"
            "except Exception as exc:\n"
            "    sys.stderr.write(f'tar: Error opening archive: {exc}\\n')\n"
            "    sys.exit(1)\n"
            "with zf:\n"
            "    if mode == '-tf':\n"
            "        for info in zf.infolist():\n"
            "            sys.stdout.write(info.filename + eol)\n"
            "    elif mode == '-tvf':\n"
            "        targets = set(members)\n"
            "        matched = False\n"
            "        for info in zf.infolist():\n"
            "            if targets and info.filename not in targets:\n"
            "                continue\n"
            "            matched = True\n"
            "            perm = info.external_attr >> 16\n"
            "            mode_str = stat.filemode(perm) if perm else '-rw-rw-r--'\n"
            "            sys.stdout.write(f'{mode_str}  0 0      0  {info.file_size} Jan  1  1980 {info.filename}{eol}')\n"
            "        if targets and not matched:\n"
            "            sys.exit(1)\n"
            "    elif mode == '-xOf':\n"
            "        for name in members:\n"
            "            sys.stdout.buffer.write(zf.read(name))\n"
            "    else:\n"
            "        sys.exit(2)\n"
        )
        path.chmod(0o755)

    def _find_real_bsdtar(self):
        bsdtar = shutil.which("bsdtar")
        if bsdtar:
            return bsdtar
        tar = shutil.which("tar", path=os.defpath)
        if tar:
            probe = subprocess.run([tar, "--version"], capture_output=True, text=True, timeout=machine_wait(20))
            if probe.returncode == 0 and "bsdtar" in probe.stdout:
                return tar
        return None

    def _assert_zip_bsdtar_rejections(self, release, installed):
        def write_sha(path):
            path.with_name(path.name + ".sha256").write_text(hashlib.sha256(path.read_bytes()).hexdigest() + "  " + path.name + "\n")

        installed.parent.mkdir(parents=True, exist_ok=True)
        installed.write_bytes(b"previous executable")
        archive = release / "biomcp-windows-x86_64.zip"

        # 1. Path traversal member
        candidate(release, archive.name, member="../escape.exe")
        result = self.install()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("archive contents", result.stderr)
        self.assertEqual(installed.read_bytes(), b"previous executable")
        self.assertFalse(self.root.joinpath("escape.exe").exists())

        # 2. Unexpected extra member alongside biomcp.exe
        with zipfile.ZipFile(archive, "w") as zf:
            zf.writestr("biomcp.exe", VERSION_STUB)
            zf.writestr("unexpected.dll", b"extra")
        write_sha(archive)
        result = self.install()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("archive contents", result.stderr)
        self.assertEqual(installed.read_bytes(), b"previous executable")

        # 3. Symlink biomcp.exe member
        with zipfile.ZipFile(archive, "w") as zf:
            entry = zipfile.ZipInfo("biomcp.exe")
            entry.create_system = 3
            entry.external_attr = 0o120777 << 16
            zf.writestr(entry, b"/etc/passwd")
        write_sha(archive)
        result = self.install()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("regular file", result.stderr)
        self.assertEqual(installed.read_bytes(), b"previous executable")

        # 4. Truncated archive
        archive.write_bytes(b"truncated archive")
        write_sha(archive)
        result = self.install()
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(installed.read_bytes(), b"previous executable")

    def test_zip_falls_back_to_windows_bsdtar_when_unzip_is_absent(self):
        self.platform("MSYS_NT-10.0", "x86_64")
        self._isolated_no_unzip_path()
        release = self.root / "releases/download/v1.0.0"
        release.mkdir(parents=True)
        payload = self.root / "candidate"
        payload.write_bytes(VERSION_STUB)
        payload.chmod(0o755)
        write_payloads(release)
        archive = binary_archive(release, payload, "win_amd64")
        checksum = hashlib.sha256(archive.read_bytes()).hexdigest()

        # Fail closed when neither unzip nor Windows bsdtar is available, even with tar on PATH.
        missing = self.install(str(archive), checksum, str(self.destination))
        self.assertNotEqual(missing.returncode, 0)
        self.assertIn("unzip or Windows bsdtar is required", missing.stderr)
        self.assertFalse((self.destination / "biomcp.exe").exists())

        # Windows SystemRoot/System32/tar.exe with cygpath -u / -w and CRLF output.
        fake_win = self.root / "fake-windows"
        self._write_bsdtar_stub(fake_win / "System32/tar.exe", require_win_prefix=True, crlf=True)
        cygpath = self.bin / "cygpath"
        cygpath.write_text(
            "#!/bin/sh\n"
            "case \"$1\" in\n"
            "  -u)\n"
            "    if [ \"$2\" = 'C:\\FakeWin' ]; then printf '%s\\n' " + shlex.quote(str(fake_win)) + "; else printf '%s\\n' \"$2\"; fi ;;\n"
            "  -w) printf 'WIN:%s\\n' \"$2\" ;;\n"
            "  *) exit 2 ;;\n"
            "esac\n"
        )
        cygpath.chmod(0o755)

        with https_server(self.root) as (base, ca):
            self.environment["CURL_CA_BUNDLE"] = str(ca)
            self.environment["BIOMCP_RELEASE_BASE_URL"] = base + "/releases"
            for env_var in ("SystemRoot", "SYSTEMROOT", "WINDIR"):
                with self.subTest(windows_root_var=env_var):
                    for key in ("SystemRoot", "SYSTEMROOT", "WINDIR"):
                        self.environment.pop(key, None)
                    self.environment[env_var] = r"C:\FakeWin"
                    result = self.install("--version", "1.0.0")
                    self.assertEqual(result.returncode, 0, result.stderr)
                    self.assertIn("biomcp 1.0.0", result.stdout.splitlines())
                    installed = self.destination / "biomcp.exe"
                    self.assertEqual(installed.read_bytes(), VERSION_STUB)
                    self.assertTrue(os.access(installed, os.X_OK))
                    installed.unlink()

            # Local 3-argument install also works through System32/tar.exe + cygpath -w.
            local_dir = self.root / "local-win-bsdtar"
            local_result = self.install(str(archive), checksum, str(local_dir))
            self.assertEqual(local_result.returncode, 0, local_result.stderr)
            self.assertEqual((local_dir / "biomcp.exe").read_bytes(), VERSION_STUB)

            # Reject traversal, unexpected members, symlinks, and truncated archives cleanly.
            self.environment["BIOMCP_VERSION"] = "v1.0.0"
            self._assert_zip_bsdtar_rejections(release, self.destination / "biomcp.exe")

        # Also verify bsdtar on PATH (real bsdtar when available, otherwise Python bsdtar shim)
        # without SystemRoot or cygpath.
        cygpath.unlink()
        for key in ("SystemRoot", "SYSTEMROOT", "WINDIR"):
            self.environment.pop(key, None)
        real_bsdtar = self._find_real_bsdtar()
        if real_bsdtar:
            (self.bin / "bsdtar").symlink_to(real_bsdtar)
        else:
            self._write_bsdtar_stub(self.bin / "bsdtar", require_win_prefix=False, crlf=False)
        archive = binary_archive(release, payload, "win_amd64")
        with https_server(self.root) as (base, ca):
            self.environment["CURL_CA_BUNDLE"] = str(ca)
            self.environment["BIOMCP_RELEASE_BASE_URL"] = base + "/releases"
            self.environment.pop("BIOMCP_VERSION", None)
            result = self.install("--version", "1.0.0")
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertIn("biomcp 1.0.0", result.stdout.splitlines())
            installed = self.destination / "biomcp.exe"
            self.assertEqual(installed.read_bytes(), VERSION_STUB)
            self.environment["BIOMCP_VERSION"] = "v1.0.0"
            self._assert_zip_bsdtar_rejections(release, installed)

    def test_folder_off_the_path_ends_with_the_line_that_fixes_it(self):
        archive, checksum = candidate(self.root, "local.tar.gz")
        folder = self.destination
        export = f"export PATH='{folder}':\"$PATH\""
        older = self.bin / "biomcp"
        warning = f"A different biomcp on your PATH will run instead: {older}\n"
        for system, shell, line, settings, first in [
            ("Linux", "/bin/bash", export, "~/.bashrc", ""),
            ("Darwin", "/bin/bash", export, "~/.bash_profile", ""),
            ("Darwin", "/bin/zsh", export, "~/.zshrc", ""),
            ("Linux", "/usr/bin/fish", f"set -gx PATH '{folder}' $PATH", "~/.config/fish/config.fish", ""),
            ("Linux", "/bin/sh", export, "your shell's settings file", ""),
            ("Linux", "/bin/bash", export, "~/.bashrc", warning),
        ]:
            with self.subTest(system=system, shell=shell, older=bool(first)):
                self.platform(system)
                self.environment["SHELL"] = shell
                if first:
                    older.write_bytes(VERSION_STUB)
                    older.chmod(0o755)
                result = self.install(str(archive), checksum, str(self.destination))
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(result.stdout, f"Installed biomcp to {self.destination}/biomcp\n{first}" f"""
{folder} is not on your PATH, so your shell can't find this biomcp yet. Run this line:

  {line}

To keep it, add the line to {settings} and open a new terminal.
""")
                self.assertEqual(list(self.home.iterdir()), [])

    def test_folder_on_the_path_adds_only_a_warning_about_an_older_copy(self):
        archive, checksum = candidate(self.root, "local.tar.gz")
        installed = f"Installed biomcp to {self.destination}/biomcp\n"
        older = self.bin / "biomcp"
        older.write_bytes(b"#!/bin/sh\necho biomcp 0.9.3\n")
        older.chmod(0o755)
        for path, expected in [
            ([self.destination, self.bin], installed),
            ([str(self.destination) + "/", self.bin], installed),
            ([self.bin, self.destination], installed + f"A different biomcp on your PATH will run instead: {older}\n"),
        ]:
            with self.subTest(path=path):
                self.environment["PATH"] = os.pathsep.join([*map(str, path), os.defpath])
                result = self.install(str(archive), checksum, str(self.destination))
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(result.stdout, expected)

    def test_printed_line_makes_biomcp_run_in_each_shell(self):
        archive, checksum = candidate(self.root, "local.tar.gz")
        for shell in ["bash", "zsh", "fish"]:
            program = shutil.which(shell)
            if not program:
                print("Installer PATH line proof unavailable: " + shell)
                continue
            print("Installer PATH line proof uses real " + program)
            for name in ["plain", "it's a $HOME café"]:
                with self.subTest(shell=shell, folder=name):
                    self.environment["SHELL"] = program
                    result = self.install(str(archive), checksum, str(self.root / name))
                    line = next((line for line in result.stdout.splitlines() if line.startswith("  ")), ":")
                    ran = subprocess.run([program, "-c", line + "\nbiomcp version"], env=self.environment, cwd=self.home,
                                         capture_output=True, text=True, timeout=machine_wait(20))
                    self.assertEqual((ran.returncode, ran.stdout), (0, "biomcp 1.0.0\n"), line + ran.stderr)

    def test_local_install_refuses_directory_and_symbolic_link_targets(self):
        archive, checksum = candidate(self.root, "local.tar.gz")
        self.destination.mkdir()
        target = self.destination / "biomcp"
        target.mkdir()
        result = self.install(str(archive), checksum, str(self.destination))
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(list(target.iterdir()), [])
        target.rmdir()
        other = self.root / "existing"
        other.write_bytes(b"keep")
        target.symlink_to(other)
        self.assertNotEqual(self.install(str(archive), checksum, str(self.destination)).returncode, 0)
        self.assertEqual(other.read_bytes(), b"keep")
        target.unlink()
        directory_link = self.root / "directory-link"
        directory_link.symlink_to(self.destination, target_is_directory=True)
        for suffix in ["", "/", "/.", "/./"]:
            result = self.install(str(archive), checksum, str(directory_link) + suffix)
            self.assertNotEqual(result.returncode, 0, suffix)
            self.assertIn("symbolic-link install directory", result.stderr)
            self.assertFalse(target.exists())

    def test_downloaders_follow_https_redirects_and_never_contact_http_targets(self):
        class Counter(QuietHandler):
            requests = 0
            def do_GET(self):
                Counter.requests += 1
                super().do_GET()
        class Redirect(QuietHandler):
            destination = ""
            def do_GET(self):
                if self.path.startswith("/safe/"):
                    self.path = self.path.removeprefix("/safe")
                    return super().do_GET()
                self.send_response(302)
                self.send_header("Location", Redirect.destination + self.path)
                self.end_headers()
        self.platform()
        release = self.root / "download/v1.0.0"
        release.mkdir(parents=True)
        candidate(release, "biomcp-linux-x86_64.tar.gz")
        for tool in ["curl", "wget"]:
            executable = shutil.which(tool)
            if not executable:
                print("Installer redirect proof unavailable: " + tool)
                continue
            print("Installer redirect proof uses real " + tool)
            with self.subTest(downloader=tool), server(self.root, handler=Counter) as insecure, https_server(self.root, handler=Redirect) as (base, ca):
                for name in ["curl", "wget"]:
                    (self.bin / name).unlink(missing_ok=True)
                (self.bin / tool).symlink_to(executable)
                for name in ["mktemp", "mkdir", "rm", "tr", "tar", "gzip", "cp", "chmod", "mv", "shasum", "sha256sum", "openssl"]:
                    source = shutil.which(name, path=os.defpath)
                    if source and not (self.bin / name).exists():
                        (self.bin / name).symlink_to(source)
                self.environment.update(PATH=str(self.bin), BIOMCP_RELEASE_BASE_URL=base,
                                        BIOMCP_VERSION="1.0.0", CURL_CA_BUNDLE=str(ca))
                config = self.root / "wgetrc"
                config.write_text("ca_certificate=" + str(ca) + "\n")
                self.environment["WGETRC"] = str(config)
                for destination in [base + "/safe", "/safe", "//" + base.removeprefix("https://") + "/safe", "../../../safe"]:
                    Redirect.destination = destination
                    result = self.install()
                    self.assertEqual(result.returncode, 0, result.stderr)
                    self.destination.joinpath("biomcp").unlink()
                Redirect.destination = insecure
                result = self.install()
                self.assertNotEqual(result.returncode, 0)
                self.assertEqual(Counter.requests, 0)
                self.assertFalse(self.destination.joinpath("biomcp").exists())

    def test_plain_http_base_is_refused_before_download(self):
        self.platform()
        self.environment["BIOMCP_RELEASE_BASE_URL"] = "http://127.0.0.1:1/releases"
        result = self.install()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("HTTPS", result.stderr)
        self.assertFalse(self.destination.exists())

    def test_unknown_platform_names_failure_and_help_needs_no_download(self):
        for system, machine, message in [("Plan9", "x86_64", "Plan9"), ("Linux", "mips", "mips"), ("MSYS_NT", "arm64", "windows/arm64")]:
            self.platform(system, machine)
            result = self.install()
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(message, result.stderr)
            self.assertFalse(self.destination.exists())
        self.assertEqual(self.install("--help").returncode, 0)


class LegacyInstaller(unittest.TestCase):
    @unittest.skipUnless(os.environ.get('BIOMCP_TEST_PINNED_INSTALLER'), 'requires pinned public installer download')
    def test_pinned_public_installer_uses_only_local_candidate_archive(self):
        from release.published import legacy_installer, check_version, run
        import platform
        suffix = 'darwin-' if sys.platform == 'darwin' else 'linux-'
        suffix += 'arm64' if platform.machine() in ('arm64', 'aarch64') else 'x86_64'
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            artifacts = root / 'candidate'
            artifacts.mkdir()
            content = b'#!/bin/sh\necho "biomcp 1.0.0"\n'
            archive, _ = candidate(artifacts, 'biomcp-' + suffix + '.tar.gz', content)
            from release.artifacts import wheel
            record = {'revision': 'a' * 40, 'version': '1.0.0',
                      'distribution': 'biomcp-cli', 'platform': 'manylinux_2_28_x86_64',
                      'profile': 'release', 'cargo_profile': {'debug_assertions': False, 'opt_level': '3'},
                      'binary_sha256': hashlib.sha256(content).hexdigest()}
            binary = root / 'fake-binary'
            binary.write_bytes(content)
            write_payloads(artifacts)
            wheel(artifacts, binary, record)
            (artifacts / 'release.json').write_text(json.dumps(record))
            command = legacy_installer(root, '1.0.0', artifacts, 'a' * 40)
            check_version(run(command + ['version']), '1.0.0')
            requested = [json.loads(line) for line in (root / 'downloads.jsonl').read_text().splitlines()]
            self.assertEqual(requested, [archive.name, archive.name + '.sha256'])

    def test_changed_pinned_script_is_refused_before_execution(self):
        from release.published import legacy_installer
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            script = root / 'modified.sh'
            script.write_text('exit 0')
            with self.assertRaisesRegex(ValueError, 'checksum differs'):
                legacy_installer(root, '1.0.0', root, 'a' * 40, script)
            self.assertFalse((root / 'bin').exists())


if __name__ == "__main__":
    unittest.main()
