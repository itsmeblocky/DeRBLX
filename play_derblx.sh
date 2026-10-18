#!/usr/bin/env bash
set -e
cd "$(dirname "$0")"

echo "============================================================================"
echo "  DeRBLX One-Click Player (.rbxl / .rbxlx)"
echo "  - Click any place in the in-window Launcher, drag & drop a .rbxl/.rbxlx"
echo "    into the window, or click 'OPEN .RBXL/.RBXLX' in the top playbar!"
echo "============================================================================"

if [ -n "$1" ]; then
    if [ -x "./target/release/derblx" ]; then
        exec ./target/release/derblx "$1"
    elif [ -x "./target/debug/derblx" ]; then
        exec ./target/debug/derblx "$1"
    else
        exec cargo run -- "$1"
    fi
else
    if [ -x "./target/release/derblx" ]; then
        exec ./target/release/derblx --launcher
    elif [ -x "./target/debug/derblx" ]; then
        exec ./target/debug/derblx --launcher
    else
        exec cargo run -- --launcher
    fi
fi
