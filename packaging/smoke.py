#!/usr/bin/env python3
"""Start the packaged GUI on an isolated X display/HOME and inspect a real window.
No network speed test, user files, saved desktop preferences or live session used.
Also rerun with a fixture preference and verify it survives launch byte-for-byte.
"""
import ctypes as c
import json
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
        root = x.XDefaultRootWindow(conn)
        prefs = base / "config/lcars-desktop/preferences.json"
        layout = prefs.with_name("console-layout-v2.json")
        for mode in ("first-run-setup", "defaults", "retained-preferences"):
            if mode == "first-run-setup":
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
                proc = sp.Popen([launcher], env=env, stdout=log, stderr=log, start_new_session=True)
                try:
                    deadline = time.monotonic() + 60
                    found = False
                    while time.monotonic() < deadline:
                        if proc.poll() is not None:
                            log.seek(0)
                            raise RuntimeError(log.read())
                        rr, parent, count = c.c_ulong(), c.c_ulong(), c.c_uint()
                        children = c.POINTER(c.c_ulong)()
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
                            if mode == "first-run-setup" and b"Setup" not in title: continue
                            if mode != "first-run-setup" and b"Setup" in title: continue
                            px, py = c.c_int(), c.c_int()
                            width, height, border, depth = c.c_uint(), c.c_uint(), c.c_uint(), c.c_uint()
                            x.XGetGeometry(conn, children[idx], c.byref(rr), c.byref(px), c.byref(py), c.byref(width), c.byref(height), c.byref(border), c.byref(depth))
                            # GTK also creates a 1x1 application leader window.
                            if width.value <= 1 or height.value <= 1: continue
                            assert 100 < width.value < 1920 and 100 < height.value < 1080, (width.value, height.value)
                            found = True
                        if children: x.XFree(children)
                        if found: break
                        time.sleep(.25)
                    assert found, "No LCARS application window appeared"
                    time.sleep(2)
                    assert proc.poll() is None, "Application exited after mapping"
                    if mode == "retained-preferences":
                        assert prefs.read_bytes() == before
                        assert layout.read_bytes() == layout_before
                    print(f"PACKAGED_GUI_OK {mode}: windowed, running, settings preserved", flush=True)
                finally:
                    # Only our isolated smoke process group, never the user's app.
                    import signal
                    if proc.poll() is None:
                        os.killpg(proc.pid, signal.SIGTERM)
                        proc.wait(timeout=10)
        x.XCloseDisplay(conn)
    finally:
        bus.terminate()
        bus.wait(timeout=10)
        server.terminate()
        server.wait(timeout=10)
