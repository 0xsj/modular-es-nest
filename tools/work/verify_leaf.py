"""Local test gate for std-only Rust leaves before coordinator module registration."""
import argparse
from pathlib import Path
import re
import subprocess
import tempfile


def run_leaf(source):
    if not source.is_file():
        print(f"Not implemented: {source}")
        return 1
    commands = [["rustfmt", "--check", "--edition", "2021", str(source)]]
    with tempfile.TemporaryDirectory(prefix="atelier-leaf-") as tmp:
        binary = str(Path(tmp) / "tests")
        commands.append(["rustc", "--edition=2021", "--test", str(source), "-o", binary])
        for command in commands:
            result = subprocess.run(command, check=False)
            if result.returncode:
                return result.returncode
        result = subprocess.run([binary], capture_output=True, text=True, check=False)
        print(result.stdout, end="")
        print(result.stderr, end="")
        if result.returncode:
            return result.returncode
        count = re.search(r"running (\d+) tests?", result.stdout)
        if not count or int(count.group(1)) == 0:
            print("Rejected: no executed tests. A compile-only leaf is incomplete.")
            return 1
    return 0

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("leaf", choices=["errors", "clock", "secret"])
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2]
    raise SystemExit(run_leaf(root / "src-tauri/src/shared" / args.leaf / "mod.rs"))
