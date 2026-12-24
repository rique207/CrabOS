#!/bin/bash
set -euo pipefail
out=$PWD/stage
bin=$out/usr/bin
lib=$out/usr/lib/crabos
share=$out/usr/share
art=$share/crabos
apps=$share/applications
sys=$out/usr/lib/systemd/system
mkdir -p "$out/DEBIAN" "$lib" "$bin" "$art/labwc" "$apps" "$share/wayland-sessions" "$sys" "$share/glib-2.0/schemas"
mkdir -p cursor-staging
(cd cursor-staging; ln -s "$out" fs; ../gnome/target/release/cursors)
cp gnome/target/release/{coast,crab-desktop} "$bin/"
install -Dm755 gnome/target/release/coast-icons "$out/usr/local/bin/coast-icons"
cp gnome/{Night.png,Day.png,*.wav,icons.list} "$art/"
for row in 0 1 2; do
 names=(Lake Dunes Pacific)
 for phase in 0 1 2; do
   convert gnome/Land.png -crop "550x305+$((phase*557+4))+$((row*313+4))" +repage "$art/${names[$row]}-$phase.png"
 done
done
install -m755 gnome/{update,wallpaper,network.sh,session} "$lib/"
install -m755 gnome/coast-lock "$bin/"
install -m755 gnome/autostart "$art/labwc/"
cp gnome/rc.xml "$art/labwc/"
cp gnome/org.crabos.desktop.gschema.xml "$share/glib-2.0/schemas/"
cp gnome/mako.conf gnome/gtk.css "$art/"
mkdir -p "$share/icons/CoastLocal/scalable"
cp gnome/index.theme "$share/icons/CoastLocal/"
cat >"$share/wayland-sessions/coast.desktop" <<EOF
[Desktop Entry]
Name=CrabOS Coast
Exec=/usr/lib/crabos/session
Type=Application
DesktopNames=labwc;
EOF
while read -r name title flag icon; do
 cat >"$apps/org.crabos.$name.desktop" <<EOF
[Desktop Entry]
Name=${title//_/ }
Type=Application
Exec=crab-desktop $flag
Icon=$icon
Categories=Utility;
EOF
done <<EOF
Files Files --files system-file-manager
Editor Editor --editor accessories-text-editor
Widgets Desktop --widgets preferences-system-symbolic
Updates Software_Update --updates software-update-available
EOF
cat >"$sys/crab-drivers.service" <<EOF
[Unit]
Description=Update installed kernel and firmware from configured APT repositories
After=network-online.target
Wants=network-online.target
ConditionPathExists=!/run/live/medium
[Service]
Type=oneshot
ExecStart=/usr/lib/crabos/update drivers
TimeoutStartSec=30min
EOF
cat >"$sys/crab-drivers.timer" <<EOF
[Unit]
Description=Check drivers after startup
[Timer]
OnBootSec=3min
OnUnitInactiveSec=1d
[Install]
WantedBy=timers.target
EOF
cat >"$out/DEBIAN/control" <<EOF
Package: crabos-coast
Version: 1.2.0
Architecture: amd64
Maintainer: CrabOS <crabos@localhost>
Description: Rust desktop session, software updater and network fixes
Depends: ca-certificates, libglib2.0-bin, libnotify-bin, labwc, libgtk4-layer-shell0, libgtk-4-1, swaybg, swaylock, swayidle, mako-notifier, lxpolkit, network-manager, network-manager-gnome, wpasupplicant, blueman, pavucontrol, pulseaudio-utils, playerctl, alacritty, curl, firmware-mediatek, iw, rfkill, wireless-regdb, xwayland, pkexec, gsettings-desktop-schemas, xdg-desktop-portal-gtk, xdg-desktop-portal-wlr
EOF
cat >"$out/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
glib-compile-schemas /usr/share/glib-2.0/schemas
if [ -d /run/systemd/system ]; then
 /usr/lib/crabos/network.sh
 systemctl daemon-reload
 systemctl enable --now crab-drivers.timer
else
 systemctl enable crab-drivers.timer
fi
if [ -e /usr/share/applications/org.crabos.Settings.desktop ]; then
 mv /usr/share/applications/org.crabos.Settings.desktop /usr/share/crabos/legacy-settings.desktop.disabled
fi
EOF
chmod 755 "$out/DEBIAN/postinst"
dpkg-deb --root-owner-group -b "$out" Coast.deb
echo "1.2.0 $(sha256sum Coast.deb | cut -d' ' -f1)" >Coast.version
