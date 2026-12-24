#!/bin/bash
# Add the COSMIC session to an installed CrabOS 1.x without replacing its login manager.
set -euo pipefail
export PATH=/usr/sbin:/usr/bin:/sbin:/bin
[[ $EUID -eq 0 ]] || { echo 'Run with sudo bash upgrade.sh'; exit 1; }
[[ ! -e /run/live/medium/live/filesystem.squashfs && $(dpkg --print-architecture) == amd64 ]]
grep -q '^VERSION_CODENAME=trixie$' /etc/os-release
grep -qi crabos /etc/os-release
cd "$(dirname "$0")"
sha256sum --check upgrade.sha256
work=$(mktemp -d)
trap 'rm -f "$work/avroshot.deb" "$work/CrabOS-COSMIC.deb"; rmdir "$work"' EXIT
chmod 755 "$work"
install -m644 CrabOS-COSMIC.deb "$work/"
AVRO_DEST="$work/avroshot.deb" bash repo.sh
apt-get update -o APT::Update::Error-Mode=any
apt-get --no-remove install "$work/CrabOS-COSMIC.deb" "$work/avroshot.deb" cosmic-icons cosmic-theme-bundles cosmic-sound-theme firmware-mediatek
cp -r /usr/share/crabos/profile/. /usr/share/cosmic/
bash install.sh /
echo 'Sign out and select COSMIC at the login screen. Your previous session is still available.'
