#!/bin/bash
set -euo pipefail
out=$PWD/profile-build
lib=$out/usr/lib/crabos
share=$out/usr/share
apps=$share/applications
art=$share/crabos
units=$out/usr/lib/systemd/user
mkdir -p "$lib" "$apps" "$art" "$units" "$out/usr/bin" "$out/DEBIAN" "$out/etc/xdg/autostart" "$share/backgrounds/CrabOS"
bash cosmic/icons.sh "$out"
if [ -f weather.tar.gz ]; then tar -xzf weather.tar.gz -C "$out"; fi
tar -xzf calculator.tar.gz -C "$out"
install -m755 crab crab-setup "$out/usr/bin/"
install -m755 cosmic/{windows,artcraft} "$lib/"
cp cosmic/artcraft.lock gnome/Night.png "$art/"
cp -r cosmic/profile/usr/share/cosmic "$art/profile"
sed 's|source: Path(.*),|source: Path("@FILE@"),|' fs/usr/share/cosmic/com.system76.CosmicBackground.Dark/v1/all > "$art/background.ron"
names=(Lake Dunes Pacific)
phases=(day sunset night)
for i in 0 1 2; do
 base=$share/backgrounds/CrabOS/${names[$i]}
 convert cosmic/Dawn.png -crop "1024x496+0+$((i*512+10))" +repage "$base-dawn.png"
 for j in 0 1 2; do
   convert gnome/Land.png -crop "550x305+$((j*557+4))+$((i*313+4))" +repage "$base-${phases[$j]}.png"
 done
done
cat >"$apps/org.crabos.Setup.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=CrabOS Setup
Exec=crab-setup
Icon=crab-settings
Categories=Settings;
EOF
sed 's/^Exec=.*/Exec=crab-setup --first/; $aOnlyShowIn=COSMIC;' "$apps/org.crabos.Setup.desktop" > "$out/etc/xdg/autostart/crab-setup.desktop"
cat >"$apps/org.crabos.Windows.desktop" <<EOF
[Desktop Entry]
Name=Windows applications
Type=Application
Exec=/usr/lib/crabos/windows %f
MimeType=application/vnd.microsoft.portable-executable;application/x-ms-dos-executable;
NoDisplay=true
EOF
cat >"$apps/org.crabos.Update.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=System Updates
Exec=xdg-open https://github.com/rique207/CrabOS/releases
Icon=crab-refresh
Categories=System;
EOF
for mode in wallpaper check; do
 cat >"$units/crab-$mode.service" <<EOF
[Unit]
Description=CrabOS $mode
[Service]
Type=oneshot
ExecStart=/usr/bin/crab $mode
NoNewPrivileges=yes
EOF
 cat >"$units/crab-$mode.timer" <<EOF
[Unit]
Description=CrabOS $mode schedule
PartOf=graphical-session.target
[Timer]
OnActiveSec=45s
[Install]
WantedBy=graphical-session.target
EOF
 if [ "$mode" = check ]; then
   sed -i '/OnActiveSec/aOnUnitActiveSec=6h\nRandomizedDelaySec=180' "$units/crab-$mode.timer"
 else
   sed -i '/OnActiveSec/aOnCalendar=*-*-* 05,11,17,20:00:00\nPersistent=yes\nOnTimezoneChange=yes' "$units/crab-$mode.timer"
 fi
done
cat >"$out/DEBIAN/control" <<EOF
Package: crabos-cosmic
Version: 2.0.0~preview1
Architecture: amd64
Maintainer: CrabOS <crabos@localhost>
Description: CrabOS session defaults and optional application setup
Replaces: crabos-coast (<= 1.2.0)
Depends: cosmic-session, cosmic-files, cosmic-edit, cosmic-store, cosmic-term, cosmic-monitor, libgtk-4-1, libnotify-bin, pkexec, flatpak, curl, xdg-utils, network-manager, avroshot
EOF
cat >"$out/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if [ -e /usr/lib/systemd/system/crab-drivers.timer ]; then systemctl disable --now crab-drivers.timer || true; fi
cp -r /usr/share/crabos/symbols/. /usr/share/icons/Cosmic/scalable/
sed -i 's/^Icon=.*/Icon=crab-search/' /usr/share/applications/com.system76.CosmicLauncher.desktop
systemctl --global enable crab-check.timer crab-wallpaper.timer
EOF
chmod 755 "$out/DEBIAN/postinst"
dpkg-deb --root-owner-group -Zzstd -b "$out" CrabOS-COSMIC.deb
sudo cp CrabOS-COSMIC.deb fs/tmp/
sudo chroot fs dpkg -i /tmp/CrabOS-COSMIC.deb
sudo rm fs/tmp/CrabOS-COSMIC.deb
