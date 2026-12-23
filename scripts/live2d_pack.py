#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = []
# ///
"""Package Live2D Cubism (.model3.json / .moc3) models into rrmj asset packs.

Subcommands:
  package <model_dir> --out <pack_dir> [--name NAME]
      Wrap any Cubism 3/4/5 model folder (e.g. export_moc3/ from shino369/live2d-from-image,
      VTube Studio, or Cubism Editor) into a ready-to-use rrmj pack with pack.toml.

  run-skill --skill-dir <dir> --layout <layout.json> --p2l-dir <psd2live> --out <pack_dir> --name <name>
      Invoke shino369/live2d-from-image's live2d_pipeline.py inside an isolated uv venv
      and automatically package its export_moc3/ into an rrmj asset pack.

  fetch-sample [--model Hiyori] --out <pack_dir>
      Download a standard Live2D Cubism sample model (from Live2D/CubismWebSamples) into
      an external pack directory (e.g. ~/.local/share/rrmj/packs/hiyori) for testing.
      Sample models remain subject to the Live2D Free Material License Agreement and must
      not be committed to this repository.
"""

from __future__ import annotations

import argparse
import json
import shutil
import subprocess
import sys
import tempfile
import urllib.request
from pathlib import Path

DEFAULT_PHRASES = {
    "pon": "Pon!",
    "chi": "Chi!",
    "kan": "Kan!",
    "riichi": "Riichi!",
    "ron": "Ron!",
    "tsumo": "Tsumo!",
}


def find_model3(model_dir: Path) -> Path:
    matches = sorted(model_dir.rglob("*.model3.json"))
    if not matches:
        raise SystemExit(f"error: no *.model3.json found under {model_dir}")
    return matches[0]


def discover_motions_and_expressions(model3_path: Path) -> tuple[list[str], list[str]]:
    data = json.loads(model3_path.read_text(encoding="utf-8"))
    refs = data.get("FileReferences", {})
    motions: list[str] = []
    for entries in (refs.get("Motions") or {}).values():
        if isinstance(entries, list):
            for entry in entries:
                if isinstance(entry, dict) and isinstance(entry.get("File"), str):
                    motions.append(entry["File"])
    expressions: list[str] = []
    for entry in refs.get("Expressions") or []:
        if isinstance(entry, dict) and isinstance(entry.get("File"), str):
            expressions.append(entry["File"])
    return motions, expressions


def toml_escape(value: str) -> str:
    return value.replace("\\", "\\\\").replace('"', '\\"')


def package_model(
    model_dir: Path,
    out_dir: Path,
    pack_name: str | None = None,
    character_id: str = "parlour_host",
    author: str = "User Pack",
) -> Path:
    model3_src = find_model3(model_dir)
    src_root = model3_src.parent
    stem = model3_src.name.removesuffix(".model3.json")
    display_name = pack_name or f"{stem} Live2D Pack"

    dest_model_dir = out_dir / "models" / stem
    if dest_model_dir.exists():
        shutil.rmtree(dest_model_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    shutil.copytree(src_root, dest_model_dir)

    rel_model3 = f"models/{stem}/{model3_src.name}"
    motions, expressions = discover_motions_and_expressions(dest_model_dir / model3_src.name)

    motion_block = ""
    if motions:
        # Spread distinct motion clips across reactions instead of replaying one motion
        # everywhere, and avoid binding an active tap motion to a nonstop idle loop.
        def pick(idx: int) -> str:
            return f"models/{stem}/{motions[idx % len(motions)]}"

        # Prefer later (typically more expressive) clips for big calls when available.
        non_idle = motions[1:] if len(motions) > 1 else motions

        def pick_call(idx: int) -> str:
            return f"models/{stem}/{non_idle[idx % len(non_idle)]}"

        motion_block = (
            f"\n[characters.{character_id}.motions]\n"
            f'idle = "{toml_escape(pick(0))}"\n'
            f'chi = "{toml_escape(pick_call(0))}"\n'
            f'pon = "{toml_escape(pick_call(1))}"\n'
            f'kan = "{toml_escape(pick_call(2))}"\n'
            f'riichi = "{toml_escape(pick_call(3))}"\n'
            f'ron = "{toml_escape(pick_call(4))}"\n'
            f'tsumo = "{toml_escape(pick_call(5))}"\n'
        )

    expr_block = ""
    if expressions:
        first_expr = f"models/{stem}/{expressions[0]}"
        expr_block = (
            f'\n[characters.{character_id}.expressions]\n'
            f'riichi = "{toml_escape(first_expr)}"\n'
            f'win = "{toml_escape(first_expr)}"\n'
        )

    phrases_lines = "\n".join(
        f'{k} = "{toml_escape(v)}"' for k, v in DEFAULT_PHRASES.items()
    )

    pack_toml = f"""name = "{toml_escape(display_name)}"
author = "{toml_escape(author)}"
version = "0.1.0"
description = "Live2D Cubism character pack for rrmj-bevy"

[table]
host_character = "{toml_escape(character_id)}"

[seats]
human_character = "{toml_escape(character_id)}"
east_character = "{toml_escape(character_id)}"
south_character = "{toml_escape(character_id)}"
west_character = "{toml_escape(character_id)}"
north_character = "{toml_escape(character_id)}"

[characters.{character_id}]
kind = "live2d"
model = "{toml_escape(rel_model3)}"
scale = 1.0
offset_y = 0.0
{motion_block}{expr_block}
[characters.{character_id}.phrases]
{phrases_lines}
"""
    (out_dir / "pack.toml").write_text(pack_toml, encoding="utf-8")
    return out_dir / "pack.toml"


def fetch_sample(model_name: str, out_dir: Path) -> Path:
    base = (
        f"https://raw.githubusercontent.com/Live2D/CubismWebSamples/develop/"
        f"Samples/Resources/{model_name}"
    )
    with tempfile.TemporaryDirectory(prefix="rrmj-live2d-fetch-") as tmp:
        stage = Path(tmp) / model_name
        stage.mkdir(parents=True)
        model3_name = f"{model_name}.model3.json"
        model3_path = stage / model3_name
        urllib.request.urlretrieve(f"{base}/{model3_name}", model3_path)

        data = json.loads(model3_path.read_text(encoding="utf-8"))
        refs = data.get("FileReferences", {})
        rel_files: set[str] = set()
        for key in ("Moc", "Physics", "Pose", "DisplayInfo", "UserData"):
            val = refs.get(key)
            if isinstance(val, str):
                rel_files.add(val)
        for tex in refs.get("Textures") or []:
            if isinstance(tex, str):
                rel_files.add(tex)
        for entries in (refs.get("Motions") or {}).values():
            if isinstance(entries, list):
                for entry in entries:
                    if isinstance(entry, dict) and isinstance(entry.get("File"), str):
                        rel_files.add(entry["File"])
        for entry in refs.get("Expressions") or []:
            if isinstance(entry, dict) and isinstance(entry.get("File"), str):
                rel_files.add(entry["File"])

        for rel in sorted(rel_files):
            if Path(rel).is_absolute() or ".." in Path(rel).parts:
                raise SystemExit(f"error: refusing unsafe relative path in model3.json: {rel}")
            dest = stage / rel
            dest.parent.mkdir(parents=True, exist_ok=True)
            urllib.request.urlretrieve(f"{base}/{rel}", dest)

        return package_model(
            stage,
            out_dir,
            pack_name=f"{model_name} (Live2D Sample)",
            character_id=model_name.lower(),
            author="Live2D Inc. (Free Material License - local testing only)",
        )


def run_skill(args: argparse.Namespace) -> Path:
    pipeline = args.skill_dir.resolve() / "scripts" / "live2d_pipeline.py"
    if not pipeline.is_file():
        raise SystemExit(f"error: live2d_pipeline.py not found at {pipeline}")
    with tempfile.TemporaryDirectory(prefix="rrmj-live2d-skill-") as tmp:
        work_out = Path(tmp) / "export"
        cmd = [
            "uv",
            "run",
            "--no-project",
            "--no-config",
            "--no-build",
            "--python",
            "3.12",
            "--with",
            "pillow==13.0.0",
            "--with",
            "numpy==2.5.5",
            "--with",
            "opencv-python-headless==5.1.0.95",
            "--with",
            "scipy==1.18.1",
            "--with",
            "psd-tools==1.27.0",
            "--with",
            "attrs==26.1.0",
            "python",
            "-I",
            str(pipeline),
            "run-p2l",
            "--layout",
            str(args.layout.resolve()),
            "--out",
            str(work_out),
            "--name",
            args.name,
            "--p2l-dir",
            str(args.p2l_dir.resolve()),
            "--app-version",
            args.app_version,
        ]
        subprocess.run(cmd, check=True)
        return package_model(work_out / "export_moc3", args.out, pack_name=args.name)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="cmd", required=True)

    p_pkg = sub.add_parser("package", help="Wrap an existing .model3.json directory into a pack")
    p_pkg.add_argument("model_dir", type=Path)
    p_pkg.add_argument("--out", type=Path, required=True)
    p_pkg.add_argument("--name", type=str, default=None)
    p_pkg.add_argument("--character-id", type=str, default="parlour_host")

    p_fetch = sub.add_parser(
        "fetch-sample", help="Download a standard Live2D Cubism sample model for local testing"
    )
    p_fetch.add_argument("--model", type=str, default="Hiyori")
    p_fetch.add_argument("--out", type=Path, required=True)

    p_skill = sub.add_parser(
        "run-skill", help="Run shino369/live2d-from-image via uv and package its export_moc3"
    )
    p_skill.add_argument("--skill-dir", type=Path, required=True)
    p_skill.add_argument("--layout", type=Path, required=True)
    p_skill.add_argument("--p2l-dir", type=Path, required=True)
    p_skill.add_argument("--out", type=Path, required=True)
    p_skill.add_argument("--name", type=str, required=True)
    p_skill.add_argument("--app-version", type=str, default="3.10.0")

    args = parser.parse_args()
    if args.cmd == "package":
        manifest = package_model(
            args.model_dir, args.out, pack_name=args.name, character_id=args.character_id
        )
    elif args.cmd == "fetch-sample":
        manifest = fetch_sample(args.model, args.out)
    else:
        manifest = run_skill(args)
    print(f"Created Live2D pack manifest: {manifest}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
