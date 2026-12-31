#!/bin/bash
set -e
S=/tmp/claude-0/s/042782374113/scratchpad; A=/home/user/mesocyclone/rust; O=$S/site
rm -rf $O/pkg $O/assets; mkdir -p $O/pkg $O/img
/opt/web/wasm-bindgen*/wasm-bindgen --target web --no-typescript --out-name game --out-dir $O/pkg $A/target/webdir/wasm32-unknown-unknown/web/mesocyclone.wasm
/opt/web/binaryen*/bin/wasm-opt ${OPT:--O1} --all-features --strip-debug --strip-producers -o $O/pkg/game.wasm $O/pkg/game_bg.wasm && rm $O/pkg/game_bg.wasm
cp $A/assets/town/models.bin $O/
for d in build ground shaders sounds world cars; do mkdir -p $O/assets/$d; cp $A/assets/$d/* $O/assets/$d/; done
cp $S/lite/{elantra,nissanz,xt6,silverado}.glb $O/assets/world/; cp $S/lite/{d1,d2,d3,tiv2}.glb $O/assets/cars/
for f in $O/assets/world/*.glb; do grep -q "\"$(basename $f .glb | sed s/_far//)\"" $A/src/town.rs || rm $f; done
rm -f $O/assets/sounds/*.mp3 $O/assets/world/{bronco,cybertruck}.glb
cp /home/user/mesocyclone/img/{d1,d2,d3,tiv2}.webp $O/img/
python3 -I - <<'P'
from PIL import Image; import glob
for f in glob.glob('/tmp/claude-0/s/042782374113/scratchpad/site/assets/ground/*.jpg'): Image.open(f).save(f,quality=78)
P
split -n 2 -d -a 1 --numeric-suffixes=1 --additional-suffix=.bin $O/pkg/game.wasm $O/pkg/game && rm $O/pkg/game.wasm
cp $S/index.src.html $O/index.html
for p in "WASM_A pkg/game1.bin" "WASM_B pkg/game2.bin" "MODELS_SIZE models.bin" "SHEETS_SIZE sheets.bin"; do set -- $p; sed -i "s/$1/$(stat -c %s $O/$2)/" $O/index.html; done
du -sm $O $O/*; find $O -type f | wc -l; find $O -size +31M; ls -la $O/pkg
