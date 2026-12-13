"""Regenerate docs/COMMANDS.md. Kept for old habits: the one implementation is tools/gen_docs.py
(it escapes table cells, builds into ../AudioCraft-build/alt and keeps the file's header)."""

import pathlib
import runpy

runpy.run_path(str(pathlib.Path(__file__).with_name("gen_docs.py")), run_name="__main__")
