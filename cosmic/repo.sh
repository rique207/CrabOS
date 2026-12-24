#!/bin/bash
set -euo pipefail
root=${1:-}
url=https://apt.justaguy.dev/cosmic-trixie
key=$root/usr/share/keyrings/cosmic-trixie.asc
curl -fsSL --retry 4 "$url/key.asc" -o "$key"
echo "fd2d78eae010fec64d4b2d12ea48e5577684d01a4ade915a0d4d1bf07c1ef19c  $key" | sha256sum -c -
echo "deb [arch=amd64 signed-by=/usr/share/keyrings/cosmic-trixie.asc] $url trixie main" >"$root/etc/apt/sources.list.d/cosmic-trixie.list"
cat >"$root/etc/apt/preferences.d/crab-cosmic" <<'EOF'
Package: cosmic-*
Pin: origin apt.justaguy.dev
Pin-Priority: 500

Package: *
Pin: origin apt.justaguy.dev
Pin-Priority: -1
EOF
avro=${AVRO_DEST:-$root/tmp/avroshot.deb}
curl -fsSL --retry 4 https://github.com/avrojit-ovi/AvroShot/releases/download/v1.0.2/avroshot_1.0.2_all.deb -o "$avro"
echo "324cc2ec72993bf5469eb0190b176084a8d6a08d6f37e0c66daa5430808c9b27  $avro" | sha256sum -c -
