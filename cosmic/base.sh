#!/bin/bash
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
mirror=https://deb.debian.org/debian
debootstrap --variant=minbase --include=ca-certificates trixie fs "$mirror"
trap 'umount -R fs/dev || true; umount fs/proc fs/sys || true' EXIT
mount -t proc proc fs/proc
mount -t sysfs sysfs fs/sys
mount --rbind /dev fs/dev
mount --make-rslave fs/dev
printf '#!/bin/sh\nexit 101\n' >fs/usr/sbin/policy-rc.d
chmod +x fs/usr/sbin/policy-rc.d
cat >fs/etc/apt/sources.list <<EOF
deb $mirror trixie main non-free-firmware
deb $mirror trixie-updates main non-free-firmware
deb https://security.debian.org/debian-security trixie-security main non-free-firmware
EOF
bash cosmic/repo.sh fs
chroot fs bash -e <<'EOF'
export PATH=/usr/sbin:/usr/bin:/sbin:/bin
echo 'Acquire::Retries "4";' >/etc/apt/apt.conf.d/80retries
apt-get update -o APT::Update::Error-Mode=any
apt-get install -y --no-install-recommends linux-image-amd64 live-boot live-config live-config-systemd systemd-sysv systemd-timesyncd dbus-user-session initramfs-tools locales keyboard-configuration console-setup user-setup dbus-x11 sudo cosmic-session=1.12.0-2 cosmic-greeter cosmic-files cosmic-term cosmic-edit cosmic-monitor cosmic-store cosmic-icons cosmic-sound-theme cosmic-theme-bundles /tmp/avroshot.deb python3-pyqt6.sip qt6-wayland wl-clipboard accountsservice packagekit upower power-profiles-daemon xdg-desktop-portal-gtk flatpak firefox-esr fonts-noto-core libvulkan1 mesa-utils libglib2.0-bin curl libnotify-bin gnome-keyring libpam-gnome-keyring file-roller gvfs-backends xserver-xorg xwayland xdg-user-dirs polkitd libgl1-mesa-dri mesa-vulkan-drivers firmware-mediatek firmware-brcm80211 firmware-libertas firmware-intel-graphics firmware-sof-signed wireless-regdb iw rfkill firmware-iwlwifi firmware-realtek firmware-atheros firmware-amd-graphics firmware-misc-nonfree amd64-microcode intel-microcode network-manager wpasupplicant bluez pipewire-audio wireplumber rtkit alsa-ucm-conf plymouth plymouth-themes calamares calamares-settings-debian grub-pc-bin grub-efi-amd64-bin grub2-common efibootmgr rsync squashfs-tools cracklib-runtime wamerican libpam-pwquality file x11-xserver-utils x11-utils pkexec dosfstools e2fsprogs btrfs-progs ntfs-3g cryptsetup-initramfs lvm2 fonts-cantarell fonts-noto-color-emoji fonts-liberation adwaita-icon-theme dconf-cli
update-cracklib
test -s /var/cache/cracklib/cracklib_dict.pwd
flatpak remote-add --system --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo
flatpak remotes --system | grep flathub
rm /tmp/avroshot.deb
apt-get clean
rm -f /etc/resolv.conf
ln -s /run/NetworkManager/resolv.conf /etc/resolv.conf
rm -rf /var/lib/apt/lists/* /usr/sbin/policy-rc.d
EOF
du -shx fs
