#!/bin/bash
set -euo pipefail
test -f fs/usr/bin/calamares
ls fs/usr/bin/*calamares* fs/usr/sbin/*calamares* || true
ls -l fs/etc/calamares fs/etc/skel/.config fs/boot
test -x fs/usr/bin/calamares-install-debian && head -c 800 fs/usr/bin/calamares-install-debian || true
art=fs/usr/share/crabos
cp desktop/art/*.jpg "$art/"
convert desktop/art/atlas.png -crop 128x128 +repage /tmp/icon-%d.png
i=0
for name in grid files web settings store install screen power photo terminal notes calculator update off search trash; do
  convert /tmp/icon-$i.png -channel A -level 18%,92% +channel -trim +repage -resize 104x104 -gravity center -background none -extent 128x128 "$art/$name.png"
  i=$((i+1))
done
for name in Halo Ember Cove; do
  convert "$art/$name.jpg" -resize 180x110^ -gravity center -extent 165x110 -blur 0x13 -fill "#131420" -colorize 64% -resize 560x480! "$art/$name-soft.jpg"
  convert "$art/$name.jpg" -thumbnail '122x72^' -gravity center -extent 122x72 "$art/$name-small.jpg"
done
convert "$art/Halo.jpg" -thumbnail '420x132^' -gravity center -extent 420x132 "$art/banner.jpg"
cc -O2 -Wall desktop/glass.c -lX11 -o fs/usr/local/bin/crabos-glass
install -m755 desktop/effects fs/usr/local/bin/crabos-effects
install -m644 desktop/effects.desktop fs/etc/xdg/autostart/crabos-effects.desktop
install -m755 desktop/shell.py fs/usr/local/bin/crabos
install -m755 desktop/crabos-install fs/usr/local/bin/
install -m755 desktop/crabos-start fs/usr/local/bin/
install -m644 desktop/shell.css "$art/"
install -Dm644 desktop/gtk.css fs/etc/skel/.config/gtk-3.0/gtk.css
python3 desktop/panel.py fs
python3 desktop/cursors.py fs
cc -O2 -Wall desktop/pointer.c -lX11 -lXcursor -lXfixes -lXi -o fs/usr/local/bin/crabos-pointer
sed 's/CrabOS transparency/CrabOS pointer/;s/crabos-effects/crabos-pointer/' desktop/effects.desktop >fs/etc/xdg/autostart/crabos-pointer.desktop
mkdir -p fs/etc/skel/.icons/default
printf '[Icon Theme]\nInherits=CrabArrow\n' >fs/etc/skel/.icons/default/index.theme
XCURSOR_PATH="$PWD/fs/usr/share/icons" xvfb-run -a bash desktop/test-pointer.sh
cp "$art/Halo.jpg" "$art/ember.jpg"
# New monitor fallback for Xfdesktop, including its stock symlinks.
for file in fs/usr/share/backgrounds/xfce/xfce-x*.{png,jpg,svg} fs/usr/share/backgrounds/xfce/xfce*.svg fs/usr/share/xfce4/backdrops/xfce*.{png,jpg,svg}; do
  if [ -e "$file" ] || [ -L "$file" ]; then
    ln -sfn /usr/share/crabos/Halo.jpg "$file"
  fi
done
ls -la fs/usr/share/backgrounds/xfce/ || true
sed -i '/default-user-image/d;s/ember.jpg/Halo.jpg/' fs/etc/lightdm/lightdm-gtk-greeter.conf
sed -i 's/0\.1/0.2/g' fs/usr/lib/os-release
sed -i 's/^Name=.*/Name=CrabOS Settings/;s/^Comment=.*/Comment=Personalization, power and updates/;s@^Icon=.*@Icon=/usr/share/crabos/settings.png@' fs/usr/share/applications/crabos.desktop fs/etc/xdg/autostart/crabos.desktop
sed -i 's@^Exec=.*@Exec=/usr/local/bin/crabos-install@;s@^Icon=.*@Icon=/usr/share/crabos/install.png@;s/^Name=.*/Name=Install CrabOS/' fs/usr/share/applications/calamares*.desktop
cp -r calamares/. fs/etc/calamares/
brand=fs/etc/calamares/branding/debian
convert "$art/Cove.jpg" -thumbnail '460x245^' -gravity center -extent 460x245 "$brand/welcome.png"
cp "$art/install.png" "$brand/slide1.png"
cp "$art/install.png" "$brand/debian-logo.png"
printf 'LANG=en_US.UTF-8\n' >fs/etc/default/locale
sed -i 's/^XKBLAYOUT=.*/XKBLAYOUT="us"/' fs/etc/default/keyboard
sed -i -E 's/^# *(en_US.UTF-8 UTF-8|pt_PT.UTF-8 UTF-8|pt_BR.UTF-8 UTF-8)$/\1/' fs/etc/locale.gen
chroot fs locale-gen
chroot fs /usr/bin/python3 -c 'import gi; gi.require_version("Gtk","3.0");from gi.repository import Gtk,Gio,GdkPixbuf'
for prog in /usr/sbin/grub-install /usr/bin/unsquashfs calamares-install-debian thunar xfce4-appfinder; do chroot fs /bin/sh -c "command -v $prog"; done
truncate -s0 fs/etc/machine-id
