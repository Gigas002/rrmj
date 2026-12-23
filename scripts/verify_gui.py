#!/usr/bin/env python3
"""Exercise rrmj-bevy on an isolated headless Linux display and capture screenshots."""

import argparse
import hashlib
import os
import shutil
import struct
import subprocess
import sys
import tempfile
import time
from contextlib import contextmanager
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def environment(home: Path) -> dict[str, str]:
    """Build an isolated environment that never touches the user's real session or config."""
    return {
        "PATH": os.environ["PATH"],
        "LANG": "C.UTF-8",
        "HOME": str(home),
        "XDG_RUNTIME_DIR": str(home),
        "XDG_DATA_HOME": str(home / "data"),
        "XDG_CONFIG_HOME": str(home / "config"),
        "XDG_CACHE_HOME": str(home / "cache"),
        # Ensure Bevy renders cleanly inside headless software WGPU if needed.
        "WGPU_BACKEND": os.environ.get("WGPU_BACKEND", "vulkan,gl"),
    }


@contextmanager
def running(args, env, log, stdout=None):
    proc = subprocess.Popen(args, env=env, stdout=stdout or log, stderr=log)
    try:
        yield proc
    finally:
        if proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=4)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait()


def wait_for(proc, description, check, timeout=25.0):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if proc.poll() is not None:
            raise RuntimeError(f"{proc.args[0]} exited with {proc.returncode} before {description}")
        result = check()
        if result:
            return result
        time.sleep(0.15)
    raise RuntimeError(f"Timed out waiting for {description}")


@contextmanager
def display(home: Path, log):
    env = environment(home)
    config = home / "sway.conf"
    config.write_text("xwayland disable\nswaybg_command -\noutput HEADLESS-1 mode 1600x1000\n")
    headless = dict(
        env,
        WLR_BACKENDS="headless",
        WLR_RENDERER="pixman",
        WLR_LIBINPUT_NO_DEVICES="1",
    )
    with running(["sway", "-c", config], headless, log) as sway:
        socket = wait_for(
            sway,
            "Wayland socket",
            lambda: next((p for p in home.glob("wayland-*") if p.is_socket()), None),
        )
        number = home / "display"
        args = ["Xwayland", "-displayfd", "1", "-geometry", "1600x1000", "-nolisten", "tcp"]
        with (
            number.open("wb") as out,
            running(args, dict(env, WAYLAND_DISPLAY=socket.name), log, out) as xserver,
        ):
            wait_for(xserver, "X display", lambda: number.read_text().endswith("\n"))
            yield dict(env, DISPLAY=f":{int(number.read_text())}")


def visible(pixels: bytes, previous: bytes | None) -> bool:
    """Require real contrast and a noticeable visual change between screens."""
    if not pixels or max(pixels) - min(pixels) < 30:
        return False
    if previous is None:
        return True
    changed = sum(abs(a - b) > 8 for a, b in zip(pixels, previous, strict=True))
    return changed > len(pixels) // 40


def exercise(game, env, data_dir: Path, output: Path):
    def command(*args, stdin=None):
        return subprocess.check_output(args, input=stdin, env=env, timeout=20)

    def window():
        matches = subprocess.run(
            ["xdotool", "search", "--onlyvisible", "--all", "--pid", str(game.pid), "--name", "rrmj"],
            env=env,
            stdout=subprocess.PIPE,
            text=True,
            timeout=5,
        )
        return next(iter(matches.stdout.splitlines()), None)

    win = wait_for(game, "rrmj window", window, timeout=30.0)
    command("xdotool", "windowmove", win, "0", "0", "windowfocus", win)

    def key(*keys):
        command("xdotool", "key", "--delay", "300", *keys)

    def snap(name: str, width: int, height: int, previous=None):
        command("xdotool", "windowsize", win, str(width), str(height))
        last = None

        def capture():
            nonlocal last
            png = command("magick", "import", "-window", win, "-depth", "8", "png:-")
            if len(png) < 24 or struct.unpack_from(">II", png, 16) != (width, height):
                return None
            sample = command(
                "magick",
                "png:-",
                "-resize",
                "96x54!",
                "-colorspace",
                "Gray",
                "-depth",
                "8",
                "gray:-",
                stdin=png,
            )
            stable = last is not None and (
                sum(abs(a - b) > 12 for a, b in zip(sample, last, strict=True))
                <= len(sample) // 40
            )
            last = sample
            if stable and visible(sample, previous):
                (output / f"{name}.png").write_bytes(png)
                return sample
            return None

        return wait_for(game, f"{width}x{height} {name}", capture, timeout=25.0)

    menu = snap("01_menu", 1280, 720)
    # Enter opens New Game setup (focused on Start match).
    key("Return")
    new_game = snap("02_new_game", 1280, 720, menu)
    # Enter starts a match and opens the Table screen.
    key("Return")
    table = snap("03_table", 1280, 720, new_game)
    # Move tile cursor right, discard a tile, then pause and save.
    key("Right", "Return")
    time.sleep(0.8)
    snap("04_after_discard", 1280, 720)
    key("Escape")
    pause = snap("05_pause", 1280, 720, table)
    # Press S to save the in-progress match to the shared recordings directory.
    key("s")
    recordings = data_dir / "rrmj" / "recordings"
    wait_for(
        game,
        "shared save recording",
        lambda: recordings.is_dir() and any(recordings.glob("*.rrmj.json")),
        timeout=10.0,
    )
    snap("06_pause_saved", 1280, 720)
    # Return to menu (M), then quit cleanly.
    key("m")
    snap("07_back_to_menu", 1280, 720, pause)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=ROOT / "target/debug/rrmj-bevy")
    parser.add_argument("--assets", type=Path, default=ROOT / "assets")
    parser.add_argument("--pack", type=str, default=None, help="Optional user asset pack name or path")
    parser.add_argument("--out", type=Path, default=None, help="Directory to write screenshots into")
    args = parser.parse_args()

    binary = args.binary.absolute()
    assets = args.assets.resolve()
    if not binary.is_file() or not os.access(binary, os.X_OK):
        parser.error(f"Missing executable {binary}. Run cargo build -p rrmj-bevy or pass --binary.")
    if not assets.is_dir():
        parser.error(f"Missing assets directory {assets}")
    for tool in ("sway", "Xwayland", "xdotool", "magick"):
        if not shutil.which(tool):
            parser.error(f"Missing {tool} in PATH.")

    if args.out is not None:
        output = args.out.resolve()
        output.mkdir(parents=True, exist_ok=True)
    else:
        output = Path(tempfile.mkdtemp(prefix="rrmj-gui-review-"))
    print(f"Screenshots in {output}", flush=True)

    with tempfile.TemporaryDirectory(prefix="rrmj-bevy-home-") as folder, (output / "run.log").open("w") as log:
        with binary.open("rb") as f:
            print(binary, "sha256", hashlib.file_digest(f, "sha256").hexdigest(), file=log)
        home = Path(folder)
        cmd = [str(binary), "--no-config", "--assets", str(assets)]
        if args.pack:
            cmd.extend(["--pack", args.pack])
        with display(home, log) as env:
            with running(cmd, env, log) as game:
                exercise(game, env, home / "data", output)
    print("PASS: menu, new game, playable table, discard, pause/save, and return to menu.")


if __name__ == "__main__":
    try:
        main()
    except (OSError, RuntimeError, subprocess.SubprocessError, ValueError) as error:
        sys.exit(f"GUI verification failed: {error}")
