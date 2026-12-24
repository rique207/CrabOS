## Arranque 0.1.1

Esta revisÃ£o mantÃ©m o Debian 13, o kernel e o ambiente grÃ¡fico da versÃ£o 0.1. Atualiza os menus BIOS e UEFI, acrescenta diagnÃ³stico e deteta CPUs sem x86-64 no arranque BIOS.

- **i686** â€” configura a VM com CPU x86-64. A ISO nÃ£o executa nativamente em CPUs de 32 bits ou ARM.
- **VirtualBox e VERR_SVM_DISABLED** â€” verifica SVM (AMD-V) ou Intel VT-x no firmware do anfitriÃ£o. A ISO nÃ£o controla essas opÃ§Ãµes.
- **Sem aceleraÃ§Ã£o** â€” experimenta com QEMU sem disco nem rede. O arranque pode demorar vÃ¡rios minutos.

      qemu-system-x86_64 -accel tcg -cpu max -m 3072 -smp 2 -nic none -cdrom CrabOS-0.1.1-amd64.iso

- **EcrÃ£ preto** â€” escolhe Compatibilidade grÃ¡fica. Para ver os registos, escolhe DiagnÃ³stico de arranque.

VersÃ£o experimental para VMs. Secure Boot sem suporte. InstalaÃ§Ã£o completa e hardware fÃ­sico por validar. Para verificar a transferÃªncia, coloca SHA256SUMS junto da imagem e executa `sha256sum -c SHA256SUMS`.
