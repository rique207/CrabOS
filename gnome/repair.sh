#!/bin/sh
set -eu
cd "$(dirname "$0")"
echo '957f82d72d413f4577f45bfad03237b1dd6f8693eddc226ac452f9c5d4187012  firmware-mediatek.deb' | sha256sum -c -
dpkg -i ./firmware-mediatek.deb
sh ./network.sh
nmcli device status
getent hosts dl.flathub.org || echo "DNS not ready. Restart and reconnect to Wi-Fi."
