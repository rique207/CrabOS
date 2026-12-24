#!/bin/bash
set -euo pipefail
mkdir -p iso/{isolinux,live,boot/grub,EFI/BOOT}
bash cosmic/configure.sh
chroot fs update-initramfs -u -k all
rm -f fs/etc/machine-id fs/var/lib/dbus/machine-id fs/var/lib/systemd/random-seed
touch fs/etc/machine-id
ln -s /etc/machine-id fs/var/lib/dbus/machine-id
cp fs/boot/initrd.img-* iso/live/initrd.img
cp "/usr/lib/ISOLINUX/isolinux.bin" "/usr/lib/syslinux/modules/bios/"{ldlinux.c32,libcom32.c32,libutil.c32,ifcpu64.c32,menu.c32} iso/isolinux/
cp fs/boot/vmlinuz-* iso/live/vmlinuz
cp "."/{isolinux,start,help}.cfg iso/isolinux/
cp "./grub.cfg" iso/boot/grub/grub.cfg
echo 'search --file --set=root /live/vmlinuz
configfile /boot/grub/grub.cfg' >early.cfg
grub-mkstandalone -d "/usr/lib/grub/x86_64-efi" -O x86_64-efi --locales="" --fonts="" --themes="" --modules="part_gpt part_msdos iso9660 search search_fs_file linux normal configfile fat" -o iso/EFI/BOOT/BOOTX64.EFI "boot/grub/grub.cfg=early.cfg"
truncate -s 12M esp.img
mformat -i esp.img ::
mmd -i esp.img ::/EFI ::/EFI/BOOT
mcopy -i esp.img iso/EFI/BOOT/BOOTX64.EFI ::/EFI/BOOT/
sed -i 's/username=rust/username=crab/g;s/0\.2  /2.0  /;s/Start > Install/Install CrabOS in the app library/' iso/isolinux/start.cfg iso/boot/grub/grub.cfg
mksquashfs fs iso/live/filesystem.squashfs -noappend -no-progress -comp zstd -Xcompression-level 10 -b 512K
xorriso -as mkisofs -r -J -joliet-long -V CRABOS_20 -isohybrid-mbr "/usr/lib/ISOLINUX/isohdpfx.bin" -partition_offset 16 -c isolinux/boot.cat -b isolinux/isolinux.bin -no-emul-boot -boot-load-size 4 -boot-info-table -append_partition 2 0xef esp.img -appended_part_as_gpt -eltorito-alt-boot -e '--interval:appended_partition_2:all::' -no-emul-boot -o "CrabOS-2.0-amd64.iso" "iso"
sha256sum CrabOS-2.0-amd64.iso | tee SHA256SUMS
test "$(stat -c %s CrabOS-2.0-amd64.iso)" -lt 2147483648
