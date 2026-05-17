#!/bin/bash
trap 'kill $(jobs -p) 2>/dev/null' EXIT

cd backends/blue && python3 -m http.server 8001 >/dev/null 2>&1 &
cd backends/red && python3 -m http.server 8002 >/dev/null 2>&1 &

wait