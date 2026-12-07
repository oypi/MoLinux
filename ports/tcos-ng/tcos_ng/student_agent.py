"""CLI entrypoint for `tcos-student-agent` classroom daemon."""

import argparse
import signal
import time

from tcos_ng import TCOS_XMLRPC_PORT
from tcos_ng.protocol import TcosStudentAgent


def main() -> int:
    ap = argparse.ArgumentParser(description="Agente de aula TCOS NG (Molinux 2026)")
    ap.add_argument("--port", type=int, default=TCOS_XMLRPC_PORT)
    ap.add_argument("--dry-run", action="store_true")
    args = ap.parse_args()

    agent = TcosStudentAgent(port=args.port, dry_run=args.dry_run)
    agent.start_background()
    print(f"TCOS student agent listening on 0.0.0.0:{agent.port}")

    stop = False

    def handle(_sig, _frm):
        nonlocal stop
        stop = True

    signal.signal(signal.SIGINT, handle)
    signal.signal(signal.SIGTERM, handle)
    while not stop:
        time.sleep(0.5)
    agent.stop()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
