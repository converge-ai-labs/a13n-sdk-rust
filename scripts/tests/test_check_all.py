"""Exercise the two CI lanes with a fake Make executable."""

import os
import subprocess
import sys
from pathlib import Path

import pytest

pytestmark = pytest.mark.skipif(os.name != "posix", reason="CI uses POSIX process groups")


@pytest.mark.parametrize("failure", ["", "sdk", "cli"])
def test_parallel_checks_preserve_logs_and_stop_the_peer_on_failure(tmp_path, failure):
    make = tmp_path / "fake-make"
    make.write_text(
        f"#!{sys.executable}\n"
        + """
import os
import sys
import time
from pathlib import Path

assert sys.argv[1] == "-j1"
lane = sys.argv[2]
peer = "cli" if lane == "sdk" else "sdk"
assert sys.argv[3:] == [f"{lane}-next"]
print(f"{lane}: started", flush=True)
Path(f"{lane}.ready").touch()
while not Path(f"{peer}.ready").is_file():
    time.sleep(0.01)
if os.environ["FAILING_LANE"]:
    if os.environ["FAILING_LANE"] == lane:
        print(f"{lane}: failed", file=sys.stderr, flush=True)
        sys.exit(17)
    # The runner must stop this lane before it finishes or the fixture times out.
    time.sleep(30)
    raise AssertionError("the peer was not stopped")
print(f"{lane}: passed", flush=True)
"""
    )
    make.chmod(0o755)

    runner = Path(__file__).resolve().parents[1] / "check-all.py"
    result = subprocess.run(
        [sys.executable, str(runner), str(make), "sdk sdk-next", "cli cli-next"],
        cwd=tmp_path,
        env={**os.environ, "FAILING_LANE": failure},
        capture_output=True,
        text=True,
        timeout=6,
        check=False,
    )

    assert result.returncode == (17 if failure else 0), result.stderr
    sdk, cli = result.stdout.split("--- CLI and Python ---")
    assert "--- SDK ---\nsdk: started" in sdk and "cli:" not in sdk
    assert "cli: started" in cli and "sdk:" not in cli
    if failure:
        assert f"{failure}: failed" in result.stdout
    else:
        assert "sdk: passed" in sdk and "cli: passed" in cli
