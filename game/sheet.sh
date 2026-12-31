#!/bin/bash
# game/sheet.sh OUTDIR : render every type and tile them
cd "$(dirname "$0")"; timeout 60 node shots.cjs $1; cd $1 && ffmpeg -v error -y -i supercell.png -i cone.png -i rope.png -i wedge.png -i stove.png -i vee.png -filter_complex "[0]scale=960:-1[a];[1]scale=960:-1[b];[2]scale=960:-1[c];[3]scale=960:-1[d];[4]scale=960:-1[e];[5]scale=960:-1[f];[a][b][c][d][e][f]xstack=inputs=6:layout=0_0|960_0|0_540|960_540|0_1080|960_1080" -frames:v 1 sheet.png
