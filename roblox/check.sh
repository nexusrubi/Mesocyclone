#!/bin/bash
# builds the file and runs its scripts in the stand-in, four storms side by side: check.sh out.rbxm
cd "$(dirname "$0")"; cargo build --release 2>&1 | grep -E "^error" -A9
target/release/roblox "$1" || exit 1
d=$(mktemp -d); for m in grow rope cone wedge; do timeout 85 target/release/check "$1" $m > $d/$m 2>&1 || echo "$m FAILED ($?)" >> $d/$m & done; wait
for m in grow rope cone wedge; do echo "-- $m"; cut -c1-260 $d/$m; done; rm -r $d
