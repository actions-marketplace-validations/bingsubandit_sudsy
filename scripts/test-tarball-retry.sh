#!/usr/bin/env bash
# Test of curl_retry (tests/conformance/tarball-corpus.sh): a local server answers 429 twice, then the file.
set -euo pipefail
cd "$(dirname "$0")/.."
. tests/conformance/tarball-corpus.sh
d=$(mktemp -d)
trap 'kill "${srv:-0}" 2>/dev/null || true; rm -rf "$d"' EXIT
echo payload >"$d/ok"
cat >"$d/srv.py" <<'PY'
import http.server, sys
n = [0]
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        n[0] += 1
        if n[0] <= 2:
            self.send_response(429); self.end_headers(); return
        body = open(sys.argv[1] + "/ok", "rb").read()
        self.send_response(200); self.send_header("Content-Length", str(len(body))); self.end_headers(); self.wfile.write(body)
    def log_message(self, *a): pass
s = http.server.HTTPServer(("127.0.0.1", 0), H)
print(s.server_address[1], flush=True)
s.serve_forever()
PY
python3 -I "$d/srv.py" "$d" >"$d/port" &
srv=$!
for _ in 1 2 3 4 5 6 7 8 9 10; do
  [ -s "$d/port" ] && break
  sleep 0.3
done
CURL_RETRY_DELAY=1 curl_retry "http://127.0.0.1:$(cat "$d/port")/x" "$d/out"
[ "$(cat "$d/out")" = payload ] || {
  echo "FAIL: curl_retry did not retry after 429" >&2
  exit 1
}
echo "tarball retry test passed"
