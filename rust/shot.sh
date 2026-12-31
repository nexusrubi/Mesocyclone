#!/bin/sh
# ./shot.sh out.png  - draws one picture of the game without a screen or graphics card
cd "$(dirname "$0")"
BEVY_ASSET_ROOT="$PWD" NO_COLOR=1 MESO_SHOT="$1" WGPU_BACKEND=vulkan timeout "${LIMIT:-100}" xvfb-run -a -s "-screen 0 3840x3840x24" ${BIN:-target/debug/mesocyclone} 2>&1 | grep -vE "ALSA|alsa|XDG|gamepad|gilrs" | grep -E "ERROR|panic|wheels" -A7 | cut -c1-400 | head -${LINES_MAX:-40}
