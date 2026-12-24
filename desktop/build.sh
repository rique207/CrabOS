#!/bin/bash
set -euo pipefail
export LC_ALL=C.UTF-8
curl -fLsS --retry 4 https://github.com/rique207/CrabOS/releases/download/v0.1.1-alpha/CrabOS-0.1.1-amd64.iso -o base.iso
echo 'a80cb45b36e5aadcd06bb96c7cf23f0898c63632b21d69c61a2c34be128cfef1  base.iso' | sha256sum -c -
xorriso -osirrox on -indev base.iso -extract / iso
chmod -R u+w iso
sudo unsquashfs -no-progress -d fs iso/live/filesystem.squashfs
curl -fLsS --retry 4 https://deb.debian.org/debian/pool/main/s/squashfs-tools/squashfs-tools_4.6.1-1_amd64.deb -o sq.deb
echo '0e185122f5858132bbc709e26228ba28cf7f0c41f6ed26e3f55f518f2a53b59d  sq.deb' | sha256sum -c -
sudo cp sq.deb fs/tmp/squashfs-tools.deb
sudo chroot fs dpkg --install /tmp/squashfs-tools.deb
sudo unlink fs/tmp/squashfs-tools.deb
sudo chroot fs sh -c 'unsquashfs -version; test -x /usr/bin/unsquashfs'
curl -fLsS --retry 4 'https://deb.debian.org/debian/pool/main/c/cracklib2/cracklib-runtime_2.9.6-5.2+b1_amd64.deb' -o dictionary.deb
echo 'cfafd7c436357dc8fc0b6c6701c8764cf36b8e2b239cd56b2f16a3d1207a53d6  dictionary.deb' | sha256sum -c -
sudo cp dictionary.deb fs/tmp/dictionary.deb
sudo chroot fs dpkg --install /tmp/dictionary.deb
sudo unlink fs/tmp/dictionary.deb
sudo chroot fs /usr/sbin/update-cracklib
sudo test -s fs/var/cache/cracklib/cracklib_dict.pwd
sudo chroot fs dpkg-query -W >iso/live/filesystem.packages
sudo bash desktop/install.sh
sudo mksquashfs fs new.squashfs -noappend -no-progress -comp zstd -Xcompression-level 5 -b 128K -processors 3
mv new.squashfs iso/live/filesystem.squashfs
cp start.cfg help.cfg isolinux.cfg iso/isolinux/
cp grub.cfg iso/boot/grub/
dd if=base.iso of=esp.img bs=2048 skip=694952 count=6144 status=none
xorriso -as mkisofs -r -J -joliet-long -V CRABOS_02 -isohybrid-mbr /usr/lib/ISOLINUX/isohdpfx.bin -partition_offset 16 -c isolinux/boot.cat -b isolinux/isolinux.bin -no-emul-boot -boot-load-size 4 -boot-info-table -append_partition 2 0xef esp.img -appended_part_as_gpt -eltorito-alt-boot -e '--interval:appended_partition_2:all::' -no-emul-boot -o CrabOS-0.2-amd64.iso iso
sha256sum CrabOS-0.2-amd64.iso > SHA256SUMS
xorriso -indev CrabOS-0.2-amd64.iso -report_el_torito plain -report_system_area plain
