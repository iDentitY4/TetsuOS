#!/usr/bin/env bash
# The H700's post-build steps, with this board's extlinux.conf and boot.cmd
set -euo pipefail
BOARD_DIR="$(dirname "$(readlink -f "$0")")"
TETSU_BOARD_DIR="$BOARD_DIR" "$BOARD_DIR/../h700/post-build.sh" "$@"

# Bring-up: the first init script marks the RTC register and keeps a log of the start on
# TETSU-BOOT (bringup/S00bringup)
install -D -m 755 "$BOARD_DIR/bringup/S00bringup" "$1/etc/init.d/S00bringup"
