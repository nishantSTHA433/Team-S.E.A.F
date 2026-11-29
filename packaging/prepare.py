#!/usr/bin/env python3
"""Build a clean AppDir from an explicit allowlist, close ELF dependencies and
atomically replace one version/architecture artifact. Never read user settings.
Run on Linux with release build prerequisites; build-matrix.sh supplies Fedora.
"""
import errno
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess as sp
import tempfile
import tomllib
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
if platform.system() != "Linux":
    raise SystemExit("Build inside Linux (for this project, use the Fedora VM)")
ARCH = platform.machine()
if ARCH not in ("aarch64", "x86_64"):
    raise SystemExit("Supported build architectures: aarch64, x86_64")
OUT = ROOT / "dist"
OUT.mkdir(exist_ok=True)
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
if not re.fullmatch(r"[A-Za-z0-9.+_-]+", VERSION):
    raise SystemExit("Unsafe package version")
LABEL = os.environ.get("LCARS_APPIMAGE_LABEL", "")
if LABEL and not re.fullmatch(r"[a-z0-9]+", LABEL):
    raise SystemExit("Unsafe baseline label")
NAME = f"LCARS-Console-{VERSION}-{LABEL + '-' if LABEL else ''}{ARCH}.AppImage"
# glibc/loader stay host-owned; mixing a bundled loader/libc with host NSS is unsafe.
HOST_LIBS = re.compile(r"^(ld-linux.*|lib(c|m|pthread|dl|rt|resolv|util|anl)\.so\..*)$")

def run(args, **kw):
    return sp.run([str(a) for a in args], check=True, **kw)

def digest(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()

def tool(kind, folder):
    """Pinned hashes fail closed if upstream replaces continuous-release assets."""
    lock = json.loads((ROOT / "packaging/tools.json").read_text())[ARCH][kind]
    repo = "appimagetool" if kind == "appimagetool" else "type2-runtime"
    filename = f"appimagetool-{ARCH}.AppImage" if kind == "appimagetool" else f"runtime-{ARCH}"
    cache = ROOT / "target/appimage-tools" / lock / filename
    cache.parent.mkdir(parents=True, exist_ok=True)
    if not cache.exists():
        url = f"https://github.com/AppImage/{repo}/releases/download/continuous/{filename}"
        temporary = folder / filename
        urllib.request.urlretrieve(url, temporary)
        if digest(temporary) != lock:
            raise RuntimeError(f"Upstream {kind} changed; review and update packaging/tools.json")
        shutil.copy2(temporary, cache)
    if digest(cache) != lock:
        raise RuntimeError(f"Corrupt cached tool: {cache}")
    cache.chmod(0o755)
    return cache

def launchable(image, folder):
    """Return a path that can execute this AppImage on the current builder.

    AppImages store their type marker (AI\x02) in ELF padding bytes 8-10. QEMU
    user-mode binfmt registrations require those bytes to be zero, so under
    emulation the kernel refuses a foreign-architecture AppImage with ENOEXEC even
    though plain foreign ELF helpers run fine. Natively the real file is returned
    unchanged. Only on ENOEXEC is a private copy made with the marker cleared; the
    runtime does not read it, and the published file is never modified.
    """
    image = Path(image)

    def probe(path):
        # cwd forces Python's fork/exec path, which reports ENOEXEC precisely;
        # posix_spawn under emulation reports the same refusal as exit 127.
        try:
            return sp.run([str(path), "--appimage-version"], cwd=folder, capture_output=True).returncode
        except OSError as error:
            if error.errno != errno.ENOEXEC:
                raise
            return 127

    if probe(image) == 0:
        return image
    copy_path = Path(folder) / f"emulation-{image.name}"
    shutil.copy2(image, copy_path)
    with open(copy_path, "r+b") as stream:
        stream.seek(8)
        if stream.read(3) != b"AI\x02":
            raise RuntimeError(f"{image} refused to execute and is not a type-2 AppImage")
        stream.seek(8)
        stream.write(b"\0\0\0")
    copy_path.chmod(0o755)
    if probe(copy_path) != 0:
        raise RuntimeError(f"{image} does not run natively or with its marker cleared")
    print(f"NOTE: {image.name} executed via marker-cleared copy (binfmt emulation)", flush=True)
    return copy_path

# Concurrent same-architecture builds must not race Cargo, cache, or final output.
import fcntl
lockfile = open(OUT / f".build-{LABEL + '-' if LABEL else ''}{ARCH}.lock", "w")
fcntl.lockf(lockfile, fcntl.LOCK_EX | fcntl.LOCK_NB)
env = dict(os.environ)
env["PATH"] = str(Path.home() / ".cargo/bin") + ":" + env["PATH"]
run(["cargo", "build", "--release", "--locked", "--manifest-path", ROOT / "Cargo.toml"], env=env)
with tempfile.TemporaryDirectory(prefix=f".appimage-{ARCH}-", dir=OUT) as temp:
    stage = Path(temp)
    app = stage / "AppDir"
    elf_files = []
    packages = set()
    seen = {}
    bundled_sources = set()

    def copy(source, relative):
        """Copy only explicit runtime files; dereference library links for relocation."""
        source = Path(source)
        dest = app / relative
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, dest)
        with source.open("rb") as stream:
            is_elf = stream.read(4) == b"\x7fELF"
        if is_elf:
            elf_files.append(dest)
        bundled_sources.add(str(source.resolve()))
        return dest

    def tree(source, relative):
        source = Path(source)
        if not source.exists():
            raise RuntimeError(f"Missing runtime resource: {source}")
        files = [path for path in source.rglob("*") if path.is_file()]
        if not files:
            raise RuntimeError(f"Empty runtime resource directory: {source}")
        for path in files:
            copy(path, Path(relative) / path.relative_to(source))

    copy(ROOT / "target/release/lcars-desktop", "usr/bin/lcars-desktop")
    for name in ["curl", "timeout", "nmcli", "ip", "df", "ps", "lsblk", "canberra-gtk-play", "gst-inspect-1.0"]:
        path = shutil.which(name)
        if not path:
            raise RuntimeError(f"Missing build-host runtime command: {name}")
        copy(path, f"usr/bin/{name}")
    lib = Path("/usr/lib64")
    query = Path(shutil.which("gdk-pixbuf-query-loaders-64") or shutil.which("gdk-pixbuf-query-loaders") or "/missing-pixbuf-query")
    copy(query, "usr/bin/gdk-pixbuf-query-loaders")
    tree(lib / "gdk-pixbuf-2.0/2.10.0/loaders", "usr/lib/gdk-pixbuf-2.0/2.10.0/loaders")
    tree(lib / "gtk-4.0/4.0.0/media", "usr/lib/gtk-4.0/4.0.0/media")
    tree(lib / "gstreamer-1.0", "usr/lib/gstreamer-1.0")
    copy("/usr/libexec/gstreamer-1.0/gst-plugin-scanner", "usr/libexec/gstreamer-1.0/gst-plugin-scanner")
    # TLS/proxy/settings modules are dlopened and invisible to the main executable's ldd.
    for name in ["libgiognutls.so", "libgiognomeproxy.so", "libgiolibproxy.so", "libdconfsettings.so"]:
        copy(lib / "gio/modules" / name, f"usr/lib/gio/modules/{name}")
    tree(lib / "libcanberra-0.30", "usr/lib/libcanberra-0.30")
    tree("/usr/share/sounds/freedesktop", "usr/share/sounds/freedesktop")
    tree("/usr/share/icons/Adwaita", "usr/share/icons/Adwaita")
    tree("/usr/share/glib-2.0/schemas", "usr/share/glib-2.0/schemas")
    tree("/usr/share/fonts/vernnobile-oswald-fonts", "usr/share/fonts/oswald")

    # ldd includes transitive dependencies. Repeat for all dynamically loaded modules
    # and helpers as well; missing dependencies abort before replacing any artifact.
    index = 0
    while index < len(elf_files):
        binary = elf_files[index]
        index += 1
        result = run(["ldd", binary], capture_output=True, text=True).stdout
        if "not found" in result:
            raise RuntimeError(f"Unresolved dependencies for {binary}:\n{result}")
        for line in result.splitlines():
            match = re.search(r"(?:=>\s+)?(/[^\s]+)\s+\(", line)
            if not match:
                continue
            path = Path(match[1])
            soname = line.split("=>")[0].strip() if "=>" in line else path.name
            if HOST_LIBS.fullmatch(soname):
                continue
            real = path.resolve()
            if soname in seen:
                if seen[soname] != real:
                    raise RuntimeError(f"Conflicting library {soname}")
                continue
            seen[soname] = real
            copy(path, f"usr/lib/{soname}")
    # Include RPM license texts for every bundled package, plus a machine-readable
    # inventory. This is an inventory, not a blanket relicensing of dependencies.
    sources = sorted(bundled_sources)
    for offset in range(0, len(sources), 200):
        owners = sp.run(["rpm", "-qf", "--qf", "LCARS_PACKAGE:%{NAME}\n", *sources[offset:offset + 200]], capture_output=True, text=True)
        packages.update(line.removeprefix("LCARS_PACKAGE:") for line in owners.stdout.splitlines() if line.startswith("LCARS_PACKAGE:"))
    inventory = []
    for pkg in sorted(packages):
        metadata = run(["rpm", "-q", "--qf", "%{NAME} %{VERSION}-%{RELEASE} %{ARCH} | %{LICENSE}\n", pkg], capture_output=True, text=True).stdout.strip()
        inventory.append(metadata)
        for filename in run(["rpm", "-ql", pkg], capture_output=True, text=True).stdout.splitlines():
            if filename.startswith("/usr/share/licenses/") and Path(filename).is_file():
                copy(filename, filename.lstrip("/"))
    # Static Rust code also carries redistribution notices. Copy licenses from
    # the exact registry versions in Cargo.lock, not a user's unrelated files.
    rust_inventory = []
    cargo_home = Path(env.get("CARGO_HOME", str(Path.home() / ".cargo")))
    for package in tomllib.loads((ROOT / "Cargo.lock").read_text())["package"]:
        if not package.get("source", "").startswith("registry+"):
            continue
        name = f'{package["name"]}-{package["version"]}'
        matches = list((cargo_home / "registry/src").glob("*/" + name))
        if not matches:
            # Lockfiles also contain dependencies for other, unbuilt targets.
            continue
        if len(matches) != 1:
            raise RuntimeError(f"Cannot locate exact Rust license source for {name}")
        crate = matches[0]
        metadata = tomllib.loads((crate / "Cargo.toml").read_text())["package"]
        rust_inventory.append({"crate": name, "license": metadata.get("license"), "checksum": package.get("checksum")})
        notices = [p for p in crate.iterdir() if p.is_file() and p.name.upper().startswith(("LICENSE", "COPYING", "COPYRIGHT", "NOTICE"))]
        if metadata.get("license-file"):
            notices.append(crate / metadata["license-file"])
        for notice in set(notices):
            copy(notice, f"usr/share/licenses/rust/{name}/{notice.name}")
    sysroot = Path(run(["rustc", "--print", "sysroot"], env=env, capture_output=True, text=True).stdout.strip())
    rust_docs = sysroot / "share/doc/rust"
    if rust_docs.exists():
        for notice in rust_docs.rglob("*"):
            if notice.is_file() and ("licenses" in notice.parts or notice.name.upper().startswith(("LICENSE", "COPYRIGHT"))):
                copy(notice, Path("usr/share/licenses/rust-toolchain") / notice.relative_to(rust_docs))
    (app / "usr/share/lcars").mkdir(parents=True)
    (app / "usr/share/lcars/runtime-packages.txt").write_text("\n".join(inventory) + "\n")
    copy(ROOT / "packaging/AppRun", "AppRun").chmod(0o755)
    # AppImage requires icon metadata; use Fedora's generic system icon, no custom
    # branding. First-run setup creates the user-local desktop shortcut.
    icon = Path("/usr/share/icons/Adwaita/symbolic/legacy/utilities-system-monitor-symbolic.svg")
    if not icon.exists():
        icon = Path("/usr/share/icons/Adwaita/symbolic/legacy/utilities-terminal-symbolic.svg")
    copy(icon, "lcars-console.svg")
    (app / ".DirIcon").symlink_to("lcars-console.svg")
    (app / "lcars-console.desktop").write_text("[Desktop Entry]\nType=Application\nName=LCARS Console\nExec=lcars-desktop\nIcon=lcars-console\nTerminal=false\nCategories=System;\n")
    # Validate the copied closure using only the packaged non-system library path.
    check_env = dict(env, LD_LIBRARY_PATH=str(app / "usr/lib"))
    for binary in elf_files:
        result = run(["ldd", binary], env=check_env, capture_output=True, text=True).stdout
        if "not found" in result:
            raise RuntimeError(result)
        for line in result.splitlines():
            if "=> /" in line:
                name, location = line.split("=>", 1)
                if not HOST_LIBS.fullmatch(name.strip()) and str(app) not in location:
                    raise RuntimeError(f"Unbundled runtime dependency: {line}")
    run([app / "AppRun", "--lcars-runtime-check"], env=env)
    builder = tool("appimagetool", stage)
    runtime = tool("runtime", stage)
    run([launchable(builder, stage), "--appimage-extract"], cwd=stage, stdout=sp.DEVNULL)
    pending = stage / NAME
    run([stage / "squashfs-root/AppRun", "--runtime-file", runtime, "--comp", "zstd", app, pending], env=dict(env, ARCH=ARCH))
    pending.chmod(0o755)
    # Inspect the actual final image using FUSE-free extraction and run its helpers.
    extracted = stage / "validation"
    extracted.mkdir()
    probe = stage / "probe"
    probe.mkdir()
    runnable = launchable(pending, probe)
    run([runnable, "--appimage-extract"], cwd=extracted, stdout=sp.DEVNULL)
    run([extracted / "squashfs-root/AppRun", "--lcars-runtime-check"], env=env)
    run(["python3", ROOT / "packaging/smoke.py", runnable], env=dict(env, APPIMAGE_EXTRACT_AND_RUN="1"))
    manifest = {
        "version": VERSION, "architecture": ARCH, "baseline_label": LABEL or "default",
        "sha256": digest(pending), "binary_sha256": digest(app / "usr/bin/lcars-desktop"),
        "glibc_baseline": platform.libc_ver(),
        "build_os": Path("/etc/os-release").read_text(),
        "source_commit": run(["git", "-C", ROOT, "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip(),
        "working_tree": run(["git", "-C", ROOT, "status", "--porcelain"], capture_output=True, text=True).stdout,
        "packages": inventory, "rust_crates": rust_inventory, "tools": json.loads((ROOT / "packaging/tools.json").read_text())[ARCH],
        "files": {str(p.relative_to(app)): digest(p) for p in sorted(app.rglob("*")) if p.is_file()},
    }
    receipt = stage / (NAME + ".json")
    receipt.write_text(json.dumps(manifest, indent=2) + "\n")
    # Same filesystem rename: failure before here leaves the previous release intact.
    os.replace(pending, OUT / NAME)
    os.replace(receipt, OUT / receipt.name)
    print(f"READY {OUT / NAME}", flush=True)
