"""Run the SDK and CLI/Python CI gates in parallel with separate logs."""

import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from contextlib import ExitStack, suppress


def stop(processes: list[subprocess.Popen[bytes]]) -> None:
    active = [process for process in processes if process.poll() is None]
    for process in active:
        with suppress(ProcessLookupError):
            os.killpg(process.pid, signal.SIGTERM)
    for process in active:
        try:
            process.wait(timeout=2)
        except subprocess.TimeoutExpired:
            with suppress(ProcessLookupError):
                os.killpg(process.pid, signal.SIGKILL)
            process.wait()


def run(make: str, sdk: str, cli_python: str) -> int:
    pipelines = {"SDK": sdk, "CLI and Python": cli_python}
    processes: list[subprocess.Popen[bytes]] = []
    with ExitStack() as stack:
        logs = {label: stack.enter_context(tempfile.TemporaryFile()) for label in pipelines}
        try:
            for label, targets in pipelines.items():
                processes.append(
                    subprocess.Popen(
                        [make, "-j1", *targets.split()],
                        start_new_session=True,
                        stdout=logs[label],
                        stderr=subprocess.STDOUT,
                    )
                )
            while True:
                statuses = [process.poll() for process in processes]
                for status in statuses:
                    if status:
                        return status if status > 0 else 128 - status
                if all(status == 0 for status in statuses):
                    return 0
                time.sleep(0.05)
        finally:
            stop(processes)
            for label, log in logs.items():
                print(f"\n--- {label} ---", flush=True)
                log.seek(0)
                shutil.copyfileobj(log, sys.stdout.buffer)
                sys.stdout.buffer.flush()


def interrupt(signum: int, _frame: object) -> None:
    raise SystemExit(128 + signum)


if __name__ == "__main__":
    signal.signal(signal.SIGINT, interrupt)
    signal.signal(signal.SIGTERM, interrupt)
    raise SystemExit(run(*sys.argv[1:]))
