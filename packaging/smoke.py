#!/usr/bin/env python3
"""Start the packaged GUI on an isolated X display/HOME and inspect a real window.
No network speed test, user files, saved desktop preferences or live session used.
Also rerun with a fixture preference and verify it survives launch byte-for-byte.
"""
import ctypes as c
import json
import hashlib
import os
from pathlib import Path
import subprocess as sp
import sys
import tempfile
import time

launcher = Path(sys.argv[1]).resolve()
with tempfile.TemporaryDirectory(prefix="lcars-package-smoke-") as temporary:
    base = Path(temporary)
    read, write = os.pipe()
    server = sp.Popen(["Xvfb", "-displayfd", str(write), "-screen", "0", "1920x1080x24", "-nolisten", "tcp"], pass_fds=(write,), stdout=sp.DEVNULL, stderr=sp.DEVNULL)
    os.close(write)
    bus = sp.Popen(["dbus-daemon", "--session", "--nofork", "--print-address=1"], stdout=sp.PIPE, stderr=sp.DEVNULL, text=True)
    address = bus.stdout.readline().strip()
    try:
        with os.fdopen(read) as descriptor:
            display = ":" + descriptor.readline().strip()
        env = dict(os.environ, HOME=str(base), XDG_CONFIG_HOME=str(base / "config"), XDG_CACHE_HOME=str(base / "cache"), XDG_DATA_HOME=str(base / "data"), DISPLAY=display, GDK_BACKEND="x11", GTK_A11Y="none", G_DEBUG="fatal-criticals")
        env["DBUS_SESSION_BUS_ADDRESS"] = address
        env["DBUS_SYSTEM_BUS_ADDRESS"] = address
        env.pop("WAYLAND_DISPLAY", None)
        x = c.CDLL("libX11.so.6")
        x.XOpenDisplay.argtypes = [c.c_char_p]; x.XOpenDisplay.restype = c.c_void_p
        x.XDefaultRootWindow.argtypes = [c.c_void_p]; x.XDefaultRootWindow.restype = c.c_ulong
        x.XQueryTree.argtypes = [c.c_void_p, c.c_ulong, c.POINTER(c.c_ulong), c.POINTER(c.c_ulong), c.POINTER(c.POINTER(c.c_ulong)), c.POINTER(c.c_uint)]
        x.XInternAtom.argtypes = [c.c_void_p, c.c_char_p, c.c_int]; x.XInternAtom.restype = c.c_ulong
        x.XGetWindowProperty.argtypes = [c.c_void_p, c.c_ulong, c.c_ulong, c.c_long, c.c_long, c.c_int, c.c_ulong, c.POINTER(c.c_ulong), c.POINTER(c.c_int), c.POINTER(c.c_ulong), c.POINTER(c.c_ulong), c.POINTER(c.c_void_p)]
        x.XFetchName.argtypes = [c.c_void_p, c.c_ulong, c.POINTER(c.c_char_p)]
        x.XGetGeometry.argtypes = [c.c_void_p, c.c_ulong, c.POINTER(c.c_ulong), c.POINTER(c.c_int), c.POINTER(c.c_int), c.POINTER(c.c_uint), c.POINTER(c.c_uint), c.POINTER(c.c_uint), c.POINTER(c.c_uint)]
        x.XFree.argtypes = [c.c_void_p]
        x.XCloseDisplay.argtypes = [c.c_void_p]
        conn = x.XOpenDisplay(display.encode())
        assert conn, "Xvfb display unavailable"
        class XError(c.Structure):
            _fields_ = [("type", c.c_int), ("display", c.c_void_p),
                        ("resourceid", c.c_ulong), ("serial", c.c_ulong),
                        ("error_code", c.c_ubyte), ("request_code", c.c_ubyte),
                        ("minor_code", c.c_ubyte)]
        probing = False
        unexpected_x_errors = []
        stale_windows = [0]
        @c.CFUNCTYPE(c.c_int, c.c_void_p, c.POINTER(XError))
        def on_x_error(_display, event):
            error = event.contents
            # A window can disappear between QueryTree and title/geometry reads.
            # Only tolerate that expected race while enumerating windows.
            if probing and error.error_code in (3, 9):  # BadWindow, BadDrawable
                stale_windows[0] += 1
            else:
                unexpected_x_errors.append((error.error_code, error.request_code))
            return 0
        x.XSetErrorHandler.argtypes = [c.c_void_p]
        x.XSetErrorHandler(c.cast(on_x_error, c.c_void_p))
        x.XSync.argtypes = [c.c_void_p, c.c_int]
        root = x.XDefaultRootWindow(conn)
        prefs = base / "config/lcars-desktop/preferences.json"
        layout = prefs.with_name("console-layout-v2.json")
        for mode in ("first-run-setup", "installed-menu", "defaults", "retained-preferences", "update-existing", "updated-menu"):
            if mode != "first-run-setup":
                # Each phase gets a new application-registration namespace; a
                # previous GTK process must not receive a new launch over D-Bus.
                bus.terminate()
                bus.wait(timeout=10)
                bus = sp.Popen(["dbus-daemon", "--session", "--nofork", "--print-address=1"], stdout=sp.PIPE, stderr=sp.DEVNULL, text=True)
                address = bus.stdout.readline().strip()
                env["DBUS_SESSION_BUS_ADDRESS"] = address
                env["DBUS_SYSTEM_BUS_ADDRESS"] = address
            if mode in ("first-run-setup", "installed-menu", "update-existing", "updated-menu"):
                env.pop("LCARS_PORTABLE", None)
            else:
                env["LCARS_PORTABLE"] = "1"
            if mode == "retained-preferences":
                prefs.parent.mkdir(parents=True, exist_ok=True)
                prefs.write_text('{"sound":false,"reduced_motion":true,"workspace_mode":true}\n')
                before = prefs.read_bytes()
                layout.write_text(json.dumps({"regions": [{"x": (i % 3) / 3, "y": (i // 3) / 2, "w": .3, "h": .45} for i in range(6)], "hidden": [False, False, False, False, False, True], "automatic": False}))
                layout_before = layout.read_bytes()
            with open(base / "gui.log", "w+") as log:
                command = base / "data/lcars-desktop/application/launch.sh" if mode in ("installed-menu", "updated-menu") else launcher
                proc = sp.Popen([command], env=env, stdout=log, stderr=log, start_new_session=True)
                try:
                    deadline = time.monotonic() + 60
                    found = False
                    while time.monotonic() < deadline:
                        if proc.poll() is not None:
                            log.seek(0)
                            raise RuntimeError(f"{mode}: process exited before mapping ({proc.returncode})\n{log.read()}")
                        rr, parent, count = c.c_ulong(), c.c_ulong(), c.c_uint()
                        children = c.POINTER(c.c_ulong)()
                        probing = True
                        x.XQueryTree(conn, root, c.byref(rr), c.byref(parent), c.byref(children), c.byref(count))
                        for idx in range(count.value):
                            name = c.c_char_p()
                            x.XFetchName(conn, children[idx], c.byref(name))
                            title = name.value or b""
                            if name: x.XFree(name)
                            # GTK uses UTF-8 _NET_WM_NAME for titles containing
                            # the LCARS bullet, not necessarily legacy WM_NAME.
                            atom = x.XInternAtom(conn, b"_NET_WM_NAME", 0)
                            actual, items, remaining = c.c_ulong(), c.c_ulong(), c.c_ulong()
                            fmt, data = c.c_int(), c.c_void_p()
                            x.XGetWindowProperty(conn, children[idx], atom, 0, 4096, 0, 0, c.byref(actual), c.byref(fmt), c.byref(items), c.byref(remaining), c.byref(data))
                            if data:
                                if fmt.value == 8: title = c.string_at(data, items.value)
                                x.XFree(data)
                            if b"LCARS" not in title.upper(): continue
                            if mode in ("first-run-setup", "update-existing") and b"Setup" not in title: continue
                            if mode not in ("first-run-setup", "update-existing") and b"Setup" in title: continue
                            px, py = c.c_int(), c.c_int()
                            width, height, border, depth = c.c_uint(), c.c_uint(), c.c_uint(), c.c_uint()
                            if not x.XGetGeometry(conn, children[idx], c.byref(rr), c.byref(px), c.byref(py), c.byref(width), c.byref(height), c.byref(border), c.byref(depth)):
                                continue
                            # GTK also creates a 1x1 application leader window.
                            if width.value <= 1 or height.value <= 1: continue
                            assert 100 < width.value < 1920 and 100 < height.value < 1080, (width.value, height.value)
                            found = True
                            window = children[idx]
                        if children: x.XFree(children)
                        x.XSync(conn, 0)
                        probing = False
                        assert not unexpected_x_errors, unexpected_x_errors
                        if found: break
                        time.sleep(.25)
                    assert found, "No LCARS application window appeared"
                    time.sleep(2)
                    if proc.poll() is not None:
                        log.seek(0)
                        raise RuntimeError(f"{mode}: application exited after mapping ({proc.returncode})\n{log.read()}")
                    if mode in ("first-run-setup", "update-existing"):
                        # Fresh GTK setup focuses the selectable status label. Tab
                        # moves past an enabled dependency button, if present, to
                        # the application install button. Never activate the package
                        # installer in this isolated client-profile smoke test.
                        missing_host = not all(Path(p).exists() for p in
                            ("/usr/bin/gnome-control-center", "/usr/bin/pactl")) or not any(
                            Path(p).exists() for p in ("/usr/sbin/NetworkManager", "/usr/bin/NetworkManager"))
                        deps_enabled = missing_host and Path("/usr/bin/pkexec").exists() and Path("/usr/bin/dnf").exists() and not Path("/run/ostree-booted").exists()
                        xt = c.CDLL("libXtst.so.6")
                        xt.XTestFakeKeyEvent.argtypes = [c.c_void_p, c.c_uint, c.c_int, c.c_ulong]
                        x.XSetInputFocus.argtypes = [c.c_void_p, c.c_ulong, c.c_int, c.c_ulong]
                        x.XKeysymToKeycode.argtypes = [c.c_void_p, c.c_ulong]
                        x.XKeysymToKeycode.restype = c.c_uint
                        x.XFlush.argtypes = [c.c_void_p]
                        x.XSetInputFocus(conn, window, 1, 0)
                        for keysym in ([0xff09] * (2 if deps_enabled else 1) + [0xff0d]):  # Tab, Return
                            key = x.XKeysymToKeycode(conn, keysym)
                            xt.XTestFakeKeyEvent(conn, key, 1, 0)
                            xt.XTestFakeKeyEvent(conn, key, 0, 0)
                            x.XFlush(conn)
                            time.sleep(.25)
                        installed = base / "data/lcars-desktop/application/LCARS.AppImage"
                        desktop = base / "data/applications/org.lcars.Console.desktop"
                        install_deadline = time.monotonic() + 60
                        while not desktop.exists() and time.monotonic() < install_deadline:
                            if proc.poll() is not None:
                                log.seek(0)
                                raise RuntimeError(f"Install process exited: {log.read()}")
                            time.sleep(.25)
                        assert desktop.exists(), "Install button did not create desktop entry"
                        assert installed.is_file() and os.access(installed, os.X_OK)
                        assert hashlib.sha256(installed.read_bytes()).digest() == hashlib.sha256(launcher.read_bytes()).digest()
                        sp.run(["desktop-file-validate", desktop], check=True)
                        time.sleep(3)
                        if proc.poll() is not None:
                            log.seek(0)
                            raise RuntimeError(f"Application exited after installation: {log.read()}")
                        print(f"PACKAGED_INSTALL_OK {mode}: copied exact image, executable, valid menu entry, app running", flush=True)
                    if mode in ("retained-preferences", "update-existing", "updated-menu"):
                        assert prefs.read_bytes() == before
                        assert layout.read_bytes() == layout_before
                    print(f"PACKAGED_GUI_OK {mode}: windowed, running, settings preserved", flush=True)
                finally:
                    # Only our isolated smoke process group, never the user's app.
                    import signal
                    if proc.poll() is None:
                        # Close GTK normally before the AppImage runtime removes
                        # extracted files/caches. Signalling the entire process
                        # group concurrently can remove resources under GTK.
                        class ClientMessage(c.Structure):
                            _fields_ = [("type", c.c_int), ("serial", c.c_ulong),
                                        ("send_event", c.c_int), ("display", c.c_void_p),
                                        ("window", c.c_ulong), ("message_type", c.c_ulong),
                                        ("format", c.c_int), ("data", c.c_long * 5)]
                        class Event(c.Union):
                            _fields_ = [("client", ClientMessage), ("padding", c.c_long * 24)]
                        x.XSendEvent.argtypes = [c.c_void_p, c.c_ulong, c.c_int, c.c_long, c.POINTER(Event)]
                        rr, parent, count = c.c_ulong(), c.c_ulong(), c.c_uint()
                        children = c.POINTER(c.c_ulong)()
                        probing = True
                        x.XQueryTree(conn, root, c.byref(rr), c.byref(parent), c.byref(children), c.byref(count))
                        for idx in range(count.value):
                            event = Event()
                            event.client.type = 33  # ClientMessage
                            event.client.display = conn
                            event.client.window = children[idx]
                            event.client.message_type = x.XInternAtom(conn, b"WM_PROTOCOLS", 0)
                            event.client.format = 32
                            event.client.data[0] = x.XInternAtom(conn, b"WM_DELETE_WINDOW", 0)
                            x.XSendEvent(conn, children[idx], 0, 0, c.byref(event))
                        if children: x.XFree(children)
                        x.XSync(conn, 0)
                        probing = False
                        try:
                            result = proc.wait(timeout=30)
                        except sp.TimeoutExpired:
                            os.killpg(proc.pid, signal.SIGKILL)
                            proc.wait(timeout=10)
                            raise AssertionError(f"{mode}: application did not close normally")
                        log.seek(0)
                        assert result == 0, f"{mode}: shutdown exited {result}\n{log.read()}"
                        print(f"PACKAGED_SHUTDOWN_OK {mode}: normal exit", flush=True)
                    # AppImage launches descendants. Waiting for its outer runtime
                    # alone is insufficient before another extraction/GTK launch.
                    drain_deadline = time.monotonic() + 5
                    while time.monotonic() < drain_deadline:
                        try:
                            os.killpg(proc.pid, 0)
                        except ProcessLookupError:
                            break
                        time.sleep(.1)
                    else:
                        try:
                            os.killpg(proc.pid, signal.SIGKILL)
                        except ProcessLookupError:
                            pass
        x.XSync(conn, 0)
        assert not unexpected_x_errors, unexpected_x_errors
        print(f"X11_WINDOW_ENUMERATION_OK stale windows safely skipped: {stale_windows[0]}", flush=True)
        x.XCloseDisplay(conn)
    finally:
        bus.terminate()
        bus.wait(timeout=10)
        server.terminate()
        server.wait(timeout=10)
