#!/usr/bin/env bash
# 起一个干净库 + 临时端口，跑完整冒烟，结束后清理。
set -euo pipefail
cd "$(dirname "$0")/.."

PORT="${PORT:-$(python3 -c 'import socket;s=socket.socket();s.bind(("127.0.0.1",0));print(s.getsockname()[1]);s.close()')}"
DB="smoke-$$.db"
BIN=target/debug/rsboot-demo

# rsboot 对 SIGTERM 不一定立刻退出，先给 2 秒，仍在就强杀，避免脚本挂在 wait 上。
cleanup() {
  if [[ -n "${SERVER_PID:-}" ]]; then
    kill "$SERVER_PID" 2>/dev/null || true
    for _ in $(seq 1 20); do
      kill -0 "$SERVER_PID" 2>/dev/null || break
      sleep 0.1
    done
    kill -9 "$SERVER_PID" 2>/dev/null || true
    wait "$SERVER_PID" 2>/dev/null || true
  fi
  rm -f "$DB"
}
trap cleanup EXIT

cargo build --bins
DB_URL="sqlite:///./$DB" cargo run --quiet --bin seed

DB_URL="sqlite:///./$DB" PORT="$PORT" "$BIN" >/tmp/rsboot-demo-smoke.log 2>&1 &
SERVER_PID=$!

for _ in $(seq 1 60); do
  if curl -sf "http://127.0.0.1:$PORT/health" >/dev/null; then break; fi
  sleep 0.5
done
curl -sf "http://127.0.0.1:$PORT/health" >/dev/null || {
  echo "服务未能启动，日志：/tmp/rsboot-demo-smoke.log" >&2
  exit 1
}

BASE_URL="http://127.0.0.1:$PORT" python3 scripts/smoke.py
