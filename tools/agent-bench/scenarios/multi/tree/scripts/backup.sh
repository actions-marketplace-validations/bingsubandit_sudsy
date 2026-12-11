#!/usr/bin/env bash
set -euo pipefail

dest="${1:-backups}"
mkdir -p "$dest"
tar -czf "$dest/config-$(date +%F).tar.gz" config
echo "backed up to $dest"
