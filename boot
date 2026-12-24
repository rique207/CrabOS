#!/bin/bash
set -eu
cd "$(cat /mnt/data/path)"; . ./env; cd /mnt/data
cp "$W/host/usr/lib/ISOLINUX/isolinux.bin" "$W/host/usr/lib/syslinux/modules/bios/"{ldlinux.c32,libcom32.c32,libutil.c32,menu.c32} iso/isolinux/
cp fs/boot/vmlinuz-* iso/live/vmlinuz
opts="boot=live components username=rust hostname=crabos locales=pt_PT.UTF-8 keyboard-layouts=pt timezone=Europe/Lisbon quiet splash"
cat >iso/isolinux/isolinux.cfg <<CFG
UI menu.c32
PROMPT 0
TIMEOUT 45
DEFAULT rust
MENU TITLE CrabOS  /  0.1  -  x86_64
MENU COLOR title 1;37;40 #ffff9933 #ff201f20 std
MENU COLOR sel 7;37;40 #ff201f20 #ffff9237 all
LABEL rust
 MENU LABEL Experimentar ou instalar o CrabOS
 KERNEL /live/vmlinuz
 APPEND initrd=/live/initrd.img $opts
LABEL safe
 MENU LABEL Modo de compatibilidade grafica
 KERNEL /live/vmlinuz
 APPEND initrd=/live/initrd.img $opts nomodeset
CFG
cat >iso/boot/grub/grub.cfg <<CFG
set timeout=5
set default=0
set menu_color_normal=light-gray/black
set menu_color_highlight=black/yellow
menuentry 'CrabOS  |  Experimentar ou instalar' {
 linux /live/vmlinuz $opts
 initrd /live/initrd.img
}
menuentry 'CrabOS  |  Compatibilidade grafica' {
 linux /live/vmlinuz $opts nomodeset
 initrd /live/initrd.img
}
CFG
echo 'search --file --set=root /live/vmlinuz
configfile /boot/grub/grub.cfg' >early.cfg
grub-mkstandalone -d "$W/host/usr/lib/grub/x86_64-efi" -O x86_64-efi --locales="" --fonts="" --themes="" --modules="part_gpt part_msdos iso9660 search search_fs_file linux normal configfile fat" -o iso/EFI/BOOT/BOOTX64.EFI "boot/grub/grub.cfg=early.cfg"
truncate -s 12M esp.img
mformat -i esp.img ::
mmd -i esp.img ::/EFI ::/EFI/BOOT
mcopy -i esp.img iso/EFI/BOOT/BOOTX64.EFI ::/EFI/BOOT/
