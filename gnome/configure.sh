#!/bin/bash
set -euo pipefail
export PATH=/usr/sbin:/usr/bin:/sbin:/bin
share=fs/usr/share
art=$share/crabos
ext=$share/gnome-shell/extensions/coast@crabos
mkdir -p "$ext" "$art" fs/etc/calamares fs/etc/skel/.config/gtk-4.0
cp gnome/Night.png overlay/usr/share/crabos/crabos.png "$art/"
convert "$art/Night.png" -thumbnail 70x38! "$art/thumb.png"
mkdir -p "$share/icons/hicolor/128x128/apps"
names=(crab files software settings editor console)
for i in {0..5}; do
  x=$((52+494*(i%3)))
  y=$((48+488*(i/3)))
  convert gnome/Icons.png -crop "446x446+$x+$y" +repage -resize 128x128 \
    \( -size 128x128 xc:none -fill white -draw 'roundrectangle 0,0 127,127 30,30' \) \
    -compose CopyOpacity -composite "$share/icons/hicolor/128x128/apps/coast-${names[$i]}.png"
done
for pair in org.gnome.Nautilus:files org.gnome.Software:software org.gnome.Console:console org.gnome.TextEditor:editor; do
  sed -i "s/^Icon=.*/Icon=coast-${pair#*:}/" "$share/applications/${pair%:*}.desktop"
done
convert "$art/Night.png" -resize '128x128^' -gravity center -extent 128x128 \
  -fill white -draw 'roundrectangle 28,84 100,98 6,6 polygon 57,27 71,27 71,57 87,57 64,79 41,57 57,57' \
  \( -size 128x128 xc:none -fill white -draw 'roundrectangle 0,0 127,127 30,30' \) \
  -compose CopyOpacity -composite "$share/icons/hicolor/128x128/apps/coast-install.png"
chroot fs gtk-update-icon-cache -f /usr/share/icons/hicolor
gnome/target/release/cursors
cp gnome/{extension.js,widgets.js,metadata.json,stylesheet.css} "$ext/"
install -Dm755 desktop/crabos-install fs/usr/local/bin/crabos-install
install -Dm755 gnome/target/release/crab-desktop fs/usr/local/bin/crab-settings
cp gnome/crab*.desktop "$share/applications/"
rm -f "$share"/applications/calamares*.desktop fs/etc/xdg/autostart/calamares-desktop-icon.desktop
cp -r calamares/. fs/etc/calamares/
sed -i '/lpadmin\|scanner\|bluetooth\|floppy/d' fs/etc/calamares/modules/users.conf
sed -i 's@rm -f @rm -f /usr/share/applications/crab-install.desktop /usr/local/bin/crabos-install @' fs/etc/calamares/modules/shellprocess.conf
brand=fs/etc/calamares/branding/debian
sed -i 's/0\.2/1.1/g' "$brand/branding.desc"
convert "$art/Night.png" -thumbnail '460x245^' -gravity center -extent 460x245 "$brand/welcome.png"
cp "$art/crabos.png" "$brand/debian-logo.png"
cp "$art/crabos.png" "$brand/slide1.png"
printf 'LANG=en_US.UTF-8\n' >fs/etc/default/locale
printf 'XKBMODEL="pc105"\nXKBLAYOUT="us"\nXKBVARIANT=""\nXKBOPTIONS=""\n' >fs/etc/default/keyboard
sed -i -E 's/^# *(en_US.UTF-8 UTF-8|pt_PT.UTF-8 UTF-8|pt_BR.UTF-8 UTF-8)$/\1/' fs/etc/locale.gen
chroot fs locale-gen
# Let GNOME pick up the system layout selected by Calamares on first login.
sed -i '/^  - "update-grub"/i\  - "sed -i /\\x5esources=/d /usr/share/glib-2.0/schemas/99_crab.gschema.override"\n  - "glib-compile-schemas /usr/share/glib-2.0/schemas"' fs/etc/calamares/modules/shellprocess.conf
sed -i 's/^PRETTY_NAME=.*/PRETTY_NAME="CrabOS 1.1"/;s/^NAME=.*/NAME="CrabOS"/' "fs/usr/lib/os-release"
cp gnome/99_crab.gschema.override "$share/glib-2.0/schemas/"
chroot fs glib-compile-schemas --strict /usr/share/glib-2.0/schemas
cp gnome/gtk.css fs/etc/skel/.config/gtk-4.0/
theme=$share/plymouth/themes/crab
mkdir -p "$theme"
cp gnome/crab.{plymouth,script} "$theme/"
convert "$art/crabos.png" -resize 96x96 "$theme/logo.png"
chroot fs plymouth-set-default-theme crab
mkdir -p fs/etc/default/grub.d
echo 'GRUB_CMDLINE_LINUX_DEFAULT="quiet splash"' >fs/etc/default/grub.d/99-crab.cfg
for cmd in grub-install calamares-install-debian unsquashfs gnome-shell; do chroot fs sh -c "command -v $cmd"; done

# Construct the whole settings UI before compressing the image.
xvfb-run -a -s '-screen 0 1280x800x24 -ac -nolisten tcp' env GSETTINGS_BACKEND=memory chroot fs /usr/local/bin/crab-settings --check
xvfb-run -a -s '-screen 0 1280x800x24 -ac -nolisten tcp' env GSETTINGS_BACKEND=memory chroot fs /usr/local/bin/crab-settings --search --check
test ! -e fs/usr/bin/xfce4-session
test -e "$share/applications/firefox-esr.desktop"
