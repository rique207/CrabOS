#!/bin/bash
set -euo pipefail
export PATH=/usr/sbin:/usr/bin:/sbin:/bin
share=fs/usr/share
art=$share/crabos
mkdir -p "$art" fs/etc/calamares
cp overlay/usr/share/crabos/crabos.png gnome/Night.png "$art/"
cp -r cosmic/profile/. fs/
bash cosmic/install.sh fs
ln -sfn /usr/lib/systemd/system/cosmic-greeter.service fs/etc/systemd/system/display-manager.service
rm -f fs/etc/systemd/system/graphical.target.wants/greetd.service
mkdir -p fs/etc/systemd/system/cosmic-greeter.service.d
cp fs/etc/greetd/cosmic-greeter.toml fs/etc/greetd/crab-live.toml
cat >>fs/etc/greetd/crab-live.toml <<'EOF'

[initial_session]
command = "start-cosmic"
user = "crab"
EOF
cat >fs/etc/systemd/system/cosmic-greeter.service.d/live.conf <<'EOF'
[Unit]
After=live-config.service
[Service]
ExecStart=
ExecStart=/usr/local/sbin/crab-login
EOF
mkdir -p fs/usr/local/sbin
cat >fs/usr/local/sbin/crab-login <<'EOF'
#!/bin/sh
conf=cosmic-greeter.toml
if grep -qw 'boot=live' /proc/cmdline && test -f /run/live/medium/live/filesystem.squashfs && id crab >/dev/null 2>&1; then
 conf=crab-live.toml
fi
exec /usr/sbin/greetd --config "/etc/greetd/$conf"
EOF
sed -i "s|/usr/sbin/greetd|$(chroot fs sh -c 'command -v greetd')|" fs/usr/local/sbin/crab-login
chmod 755 fs/usr/local/sbin/crab-login
install -Dm755 desktop/crabos-install fs/usr/local/bin/crabos-install
sed 's/^Icon=.*/Icon=drive-harddisk/' gnome/crab-install.desktop > "$share/applications/crab-install.desktop"
rm -f "$share"/applications/calamares*.desktop fs/etc/xdg/autostart/calamares-desktop-icon.desktop
cp -r calamares/. fs/etc/calamares/
sed -i '/^  - displaymanager$/d' fs/etc/calamares/settings.conf
sed -i '/lpadmin\|scanner\|bluetooth\|floppy/d' fs/etc/calamares/modules/users.conf
sed -i 's@rm -f @rm -f /usr/share/applications/crab-install.desktop /usr/local/bin/crabos-install @' fs/etc/calamares/modules/shellprocess.conf
brand=fs/etc/calamares/branding/debian
sed -i 's/0\.2/2.0/g' "$brand/branding.desc"
convert "$art/Night.png" -thumbnail '460x245^' -gravity center -extent 460x245 "$brand/welcome.png"
cp "$art/crabos.png" "$brand/debian-logo.png"
cp "$art/crabos.png" "$brand/slide1.png"
printf 'LANG=en_US.UTF-8\n' >fs/etc/default/locale
printf 'XKBMODEL="pc105"\nXKBLAYOUT="us"\nXKBVARIANT=""\nXKBOPTIONS=""\n' >fs/etc/default/keyboard
sed -i -E 's/^# *(en_US.UTF-8 UTF-8|pt_PT.UTF-8 UTF-8|pt_BR.UTF-8 UTF-8)$/\1/' fs/etc/locale.gen
chroot fs locale-gen
sed -i 's/^PRETTY_NAME=.*/PRETTY_NAME="CrabOS 2.0 Preview"/;s/^NAME=.*/NAME="CrabOS"/' fs/usr/lib/os-release
theme=$share/plymouth/themes/crab
mkdir -p "$theme"
cp gnome/crab.{plymouth,script} "$theme/"
convert "$art/crabos.png" -resize 96x96 "$theme/logo.png"
chroot fs plymouth-set-default-theme crab
mkdir -p fs/etc/default/grub.d
echo 'GRUB_CMDLINE_LINUX_DEFAULT="quiet splash"' >fs/etc/default/grub.d/99-crab.cfg
for cmd in grub-install calamares-install-debian unsquashfs cosmic-comp cosmic-panel cosmic-store cosmic-files avroshot; do chroot fs sh -c "command -v $cmd"; done
