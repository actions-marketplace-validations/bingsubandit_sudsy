"""Command line entry point."""

import argparse

from app.config import load


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(prog="app")
    parser.add_argument("--config", default="config/settings.yaml")
    args = parser.parse_args(argv)
    settings = load(args.config)
    print(f"serving on port {settings['port']} with {settings['workers']} workers")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
