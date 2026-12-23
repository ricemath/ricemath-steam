"""Regenerate the explicit compatibility baseline from current Rust calls and source signatures."""

import os
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def main() -> None:
    """Run the Rust snapshot writer; normal tests never update their baseline."""
    os.chdir(ROOT)
    output = subprocess.check_output(  # Rust target and arguments are fixed repository code.
        ["nice", "-n", "10", "cargo", "bench", "--offline", "--locked", "-j", "2",
         "--bench", "plain_calls", "--", "--snapshot"],
        text=True,
    )
    (ROOT / "tests/data/plain_api.txt").write_text(output, encoding="utf-8")


if __name__ == "__main__":
    main()
