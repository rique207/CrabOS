# CrabOS 0.1 Â· ediÃ§Ã£o experimental x86_64

O CrabOS Ã© uma personalizaÃ§Ã£o Debian 13 com Xfce. O Centro e o gerador do fundo sÃ£o escritos em Rust. O sistema usa o kernel Linux, GTK 3, Xorg, LightDM e o instalador Calamares. O ficheiro logo.webp Ã© o original fornecido pelo autor da marca.

[Ajuda com i686, VirtualBox e QEMU](RELEASE.md)

## Experimentar

Usa uma mÃ¡quina virtual isolada, sem acesso a discos fÃ­sicos, com 4 GB de memÃ³ria, 2 processadores virtuais e um disco virtual novo de 30 GB. Monta a ISO como unidade Ã³tica e escolhe **Experimentar ou instalar o CrabOS**. A sessÃ£o de teste nÃ£o Ã© persistente. O nome da conta temporÃ¡ria Ã© rust e a palavra-passe de sessÃ£o Ã© live. Esta conta tem privilÃ©gios de administraÃ§Ã£o na sessÃ£o de teste. NÃ£o a uses para dados pessoais.

O instalador modifica o disco escolhido. Faz os primeiros testes exclusivamente com um disco virtual descartÃ¡vel. NÃ£o hÃ¡ assinatura para Secure Boot. NÃ£o se recomenda instalar em equipamento de produÃ§Ã£o.

## Centro CrabOS

O menu abre o Centro. A pÃ¡gina Ambiente muda o comprimento da barra inferior do Xfce e dÃ¡ acesso aos temas. Energia utiliza power-profiles-daemon. Nem todos os equipamentos tÃªm modo de desempenho. AtualizaÃ§Ãµes altera o ficheiro /etc/apt/apt.conf.d/99crabos. O modo automÃ¡tico destina-se a correÃ§Ãµes de seguranÃ§a Debian, sem reinÃ­cios automÃ¡ticos. O modo manual usa o Synaptic. Na primeira utilizaÃ§Ã£o com rede, escolhe Recarregar para obter o Ã­ndice dos repositÃ³rios.

A compatibilidade Windows utiliza Wine de 64 bits. NÃ£o estÃ¡ incluÃ­do Wine de 32 bits, nem hÃ¡ suporte Android nesta ediÃ§Ã£o. O catÃ¡logo Ã© o Synaptic. NÃ£o hÃ¡ loja unificada, traduÃ§Ã£o universal de executÃ¡veis nem garantia de funcionamento de jogos, anticheat, perifÃ©ricos ou drivers proprietÃ¡rios.

## Componentes prÃ³prios

- centro.rs e style.css formam a aplicaÃ§Ã£o GTK. Para compilar em Debian com rustc e libgtk-3-dev instalados, usa `rustc -O centro.rs -o crabos -l gtk-3 -l gdk-3 -l gobject-2.0`.
- wall.rs escreve um fundo PPM em stdout. O JPEG final estÃ¡ em overlay/usr/share/crabos.
- overlay contÃ©m os ficheiros adicionados Ã  raiz do sistema. brand.py aplica alteraÃ§Ãµes especÃ­ficas aos pacotes da imagem de teste. Executa-o apenas dentro de uma Ã¡rvore de construÃ§Ã£o isolada, nunca na raiz do sistema em uso.
- boot, squash e mkiso sÃ£o os passos de empacotamento usados neste ambiente. Dependem da Ã¡rvore Debian preparada e das ferramentas auxiliares. NÃ£o constituem um construtor autÃ³nomo.
- A lista de pacotes indica as versÃµes integradas. Os direitos e licenÃ§as de terceiros constam de /usr/share/doc de cada pacote dentro da imagem. O firmware incluÃ­do pode estar sujeito a condiÃ§Ãµes prÃ³prias de redistribuiÃ§Ã£o.

## InstalaÃ§Ã£o de teste

1. Confirma a integridade com `sha256sum -c SHA256SUMS` na pasta da ISO.
2. Arranca pela ISO e espera que o ambiente grÃ¡fico apareÃ§a. Abre **Instalar o CrabOS** no Centro.
3. Confirma o idioma, o fuso horÃ¡rio e o teclado. Seleciona o disco virtual vazio. A opÃ§Ã£o de apagar o disco elimina todos os dados desse disco.
4. Cria o utilizador e revÃª as alteraÃ§Ãµes antes de confirmar. Quando terminar, desliga a mÃ¡quina virtual, desmonta a ISO e arranca pelo disco virtual.

O instalador Ã© experimental. A instalaÃ§Ã£o completa e o arranque pelo disco instalado ainda precisam de validaÃ§Ã£o.
