#!/usr/bin/env bash
# clic en (x,y) solo si Bambu está en el escritorio visible de la laptop
W=wlrctl   # lo instala ~/nixconf/system/brazo.nix
hyprctl monitors -j | python3 -c "import json,sys;sys.exit(0 if any(m['name']=='eDP-1' and m['activeWorkspace']['name']=='6' for m in json.load(sys.stdin)) else 1)" || { echo "cambió el escritorio"; exit 1; }
hyprctl dispatch movecursor $1 $2 >/dev/null; sleep .2; for i in 1 2 3; do $W pointer move 1 0; sleep .05; done; $W pointer click left
