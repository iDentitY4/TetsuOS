#!/usr/bin/env bash
# The H700's post-build steps, with this board's extlinux.conf and boot.cmd
set -euo pipefail
BOARD_DIR="$(dirname "$(readlink -f "$0")")"
TETSU_BOARD_DIR="$BOARD_DIR" "$BOARD_DIR/../h700/post-build.sh" "$@"

# Bring-up: the first init script ORs 0x80 into the RTC register the SPL, U-Boot and the
# boot script mark (patches/README.md), so a start that never shows a USB device still
# says whether Linux got as far as userspace.
cat > "$1/etc/init.d/S00bringup" <<'SCRIPT'
#!/bin/sh
# Bring-up only (board/a133/post-build.sh): marks that userspace started
[ "$1" = start ] || exit 0
mark=$(devmem 0x0700011c 32) && devmem 0x0700011c 32 $((mark | 0x80))
SCRIPT
chmod 755 "$1/etc/init.d/S00bringup"
