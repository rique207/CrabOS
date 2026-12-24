#!/bin/bash
set -eu
SRC=$(cd "$(dirname "$0")" && pwd)
cd "$(cat /mnt/data/path)"; . ./env; cd /mnt/data
cp "$W/host/usr/lib/ISOLINUX/isolinux.bin" "$W/host/usr/lib/syslinux/modules/bios/"{ldlinux.c32,libcom32.c32,libutil.c32,ifcpu64.c32,menu.c32} iso/isolinux/
cp fs/boot/vmlinuz-* iso/live/vmlinuz
cp "$SRC"/{isolinux,start,help}.cfg iso/isolinux/
cp "$SRC/grub.cfg" iso/boot/grub/grub.cfg
echo 'search --file --set=root /live/vmlinuz
configfile /boot/grub/grub.cfg' >early.cfg
grub-mkstandalone -d "$W/host/usr/lib/grub/x86_64-efi" -O x86_64-efi --locales="" --fonts="" --themes="" --modules="part_gpt part_msdos iso9660 search search_fs_file linux normal configfile fat" -o iso/EFI/BOOT/BOOTX64.EFI "boot/grub/grub.cfg=early.cfg"
truncate -s 12M esp.img
mformat -i esp.img ::
mmd -i esp.img ::/EFI ::/EFI/BOOT
mcopy -i esp.img iso/EFI/BOOT/BOOTX64.EFI ::/EFI/BOOT/
