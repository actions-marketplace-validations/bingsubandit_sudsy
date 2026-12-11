#!/usr/bin/env bash
set -euo pipefail

image="${1:?usage: deploy.sh IMAGE [TAG]}"
tag="${2:-latest}"

docker build -t "$image:$tag" .
docker compose -f deploy/compose.yaml up -d
echo "deployed $image:$tag"
