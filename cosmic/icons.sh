#!/bin/bash
set -euo pipefail
out=$1
src=$(mktemp -d)
while read -r hash name; do
 file=icons/outline/$name.svg
 if [[ $name == LICENSE ]]; then file=LICENSE; fi
 curl --retry 3 -fsSL "https://raw.githubusercontent.com/tabler/tabler-icons/v3.61.0/$file" -o "$src/$name"
 echo "$hash  $src/$name" | sha256sum -c -
done <cosmic/tabler.lock
install -Dm644 "$src/LICENSE" "$out/usr/share/doc/crabos-cosmic/Tabler-LICENSE"
while read -r icon targets; do
 for target in $targets; do
  file="$out/usr/share/icons/hicolor/scalable/actions/$target.svg"
  install -Dm644 "$src/$icon" "$file"
  sed -i 's/stroke-width="2"/stroke-width="1.75"/' "$file"
  if [[ $target == crab-* ]]; then
    sed -i 's/currentColor/#ff903d/g' "$file"
    rsvg-convert -w 48 -h 48 "$file" -o "${file%.svg}.png"
  else
    while read -r dest; do
      install -Dm644 "$file" "$out/usr/share/crabos/symbols/${dest#fs/usr/share/icons/Cosmic/scalable/}"
    done < <(find fs/usr/share/icons/Cosmic/scalable -name "$target.svg")
    rm "$file"
  fi
 done
done < cosmic/icons.map
install -Dm644 "$src/search" "$out/usr/share/icons/hicolor/scalable/apps/crab-search.svg"
sed -i 's/currentColor/#f5f6fa/g' "$out/usr/share/icons/hicolor/scalable/apps/crab-search.svg"
