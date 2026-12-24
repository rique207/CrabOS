# Notas técnicas

Esta pasta contém o código e a configuração próprios do CrabOS 0.1. O sistema de base é Debian 13 amd64, com pacotes binários dos componentes main e non-free-firmware. Os scripts de construção registam os passos usados para este protótipo, com caminhos específicos do ambiente. Não os executes no sistema em uso.

## Aplicação e identidade visual

Compila centro.rs com GTK 3 e rustc, conforme README.md. O binário vai para /usr/local/bin/crabos. O diretório overlay segue a estrutura da raiz da distribuição. Os recursos gráficos da aplicação estão em /usr/share/crabos. As transições entre páginas são do GtkStack. O painel é controlado com xfconf-query. O centro lê o estado das atualizações ao abrir. Depois de o alterar, fecha e abre novamente para verificar o estado.

## Imagem

O arranque usa ISOLINUX em BIOS e GRUB em UEFI, com uma partição FAT adicional. O initramfs é gerado pelo initramfs-tools com live-boot, squashfs e overlayfs. O live-config cria a conta temporária ao arrancar. O Calamares lê diretamente /run/live/medium/live/filesystem.squashfs. Os ficheiros da pasta calamares correspondem à configuração em /etc/calamares. As configurações de utilizador partem de /etc/skel. O código de terceiros mantém a respetiva licença.

A lista pacotes.tsv contém as versões instaladas. Para identificar o código-fonte de um pacote Debian, consulta https://sources.debian.org/ com o nome do pacote-fonte e a versão correspondente. O pacote de personalização não inclui uma cópia de todo o Debian, os pacotes .deb nem uma ferramenta autónoma de reconstrução.

## Limites de teste

Esta versão serve para testes em máquina virtual. Não foi validada em hardware físico, em dual boot, discos cifrados, Secure Boot ou cenários de recuperação. Uma validação de produção exige uma instalação completa, reinício sem a ISO, ensaios de atualização e testes de aplicações e dispositivos por modelo.
