## Arranque 0.1.1

Esta revisão mantém o Debian 13, o kernel e o ambiente gráfico da versão 0.1. Atualiza os menus BIOS e UEFI, acrescenta diagnóstico e deteta CPUs sem x86-64 no arranque BIOS.

- **i686** — configura a VM com CPU x86-64. A ISO não executa nativamente em CPUs de 32 bits ou ARM.
- **VirtualBox e VERR_SVM_DISABLED** — verifica SVM (AMD-V) ou Intel VT-x no firmware do anfitrião. A ISO não controla essas opções.
- **Sem aceleração** — experimenta com QEMU sem disco nem rede. O arranque pode demorar vários minutos.

      qemu-system-x86_64 -accel tcg -cpu max -m 3072 -smp 2 -nic none -cdrom CrabOS-0.1.1-amd64.iso

- **Ecrã preto** — escolhe Compatibilidade gráfica. Para ver os registos, escolhe Diagnóstico de arranque.

Versão experimental para VMs. Secure Boot sem suporte. Instalação completa e hardware físico por validar. Para verificar a transferência, coloca SHA256SUMS junto da imagem e executa `sha256sum -c SHA256SUMS`.

### Validação

A imagem final chegou ao ambiente gráfico em QEMU TCG com BIOS e UEFI, 3 GiB de RAM e duas CPUs virtuais. O teste BIOS com CPU de 32 bits apresentou a ajuda antes de carregar o kernel. Durante um ensaio preliminar houve erros de leitura SquashFS no painel. Não se repetiram nos dois arranques finais. Se aparecerem, evita instalar e guarda uma captura do diagnóstico.
