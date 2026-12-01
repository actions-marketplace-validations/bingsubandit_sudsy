"""Settings loaded from config/settings.yaml."""

from pathlib import Path

import yaml

DEFAULTS = {"port": 8080, "workers": 2, "log_level": "info"}


def load(path: str | Path = "config/settings.yaml") -> dict:
    data = yaml.safe_load(Path(path).read_text()) or {}
    return {**DEFAULTS, **data.get("app", {})}
