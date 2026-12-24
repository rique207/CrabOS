#!/bin/bash
set -eu
export HOME=$(mktemp -d)
mkdir -p "$HOME/.config"
p=fs/usr/local/bin/crabos-pointer
$p &
pid=$!
trap 'kill "$pid"' EXIT
sleep .3
for style in 0 1; do
 echo "$style 1" >"$HOME/.config/crabos-pointer"
 $p refresh
 sleep .2
 $p show
 for x in 100 380 100 380 100 380; do xdotool mousemove "$x" 300; sleep .045; done
 $p show
 sleep 1
 $p show
done
