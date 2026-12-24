#!/bin/bash
set -euo pipefail
mkdir -p fs/usr/share/icons/CoastLocal/scalable
cp gnome/index.theme fs/usr/share/icons/CoastLocal/
install -Dm755 gnome/target/release/coast-icons fs/usr/local/bin/coast-icons
install -Dm644 gnome/coast-icons.service fs/etc/systemd/system/coast-icons.service
mkdir -p fs/etc/systemd/system/graphical.target.wants
ln -s ../coast-icons.service fs/etc/systemd/system/graphical.target.wants/
cp gnome/icons.list fs/usr/share/crabos/
cp gnome/org.crabos.desktop.gschema.xml fs/usr/share/glib-2.0/schemas/
