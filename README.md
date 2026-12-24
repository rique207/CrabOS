# CrabOS 0.1.1 · edição experimental x86_64

O CrabOS é uma personalização Debian 13 com Xfce. O Centro e o gerador do fundo são escritos em Rust. O sistema usa o kernel Linux, GTK 3, Xorg, LightDM e o instalador Calamares. O ficheiro logo.webp é o original fornecido pelo autor da marca.

[Ajuda com i686, VirtualBox e QEMU](RELEASE.md)

## Experimentar

Usa uma máquina virtual isolada, sem acesso a discos físicos, com 4 GB de memória, 2 processadores virtuais e um disco virtual novo de 30 GB. Monta a ISO como unidade ótica e escolhe **Experimentar ou instalar o CrabOS**. A sessão de teste não é persistente. O nome da conta temporária é rust e a palavra-passe de sessão é live. Esta conta tem privilégios de administração na sessão de teste. Não a uses para dados pessoais.

O instalador modifica o disco escolhido. Faz os primeiros testes exclusivamente com um disco virtual descartável. Não há assinatura para Secure Boot. Não se recomenda instalar em equipamento de produção.

## Centro CrabOS

O menu abre o Centro. A página Ambiente muda o comprimento da barra inferior do Xfce e dá acesso aos temas. Energia utiliza power-profiles-daemon. Nem todos os equipamentos têm modo de desempenho. Atualizações altera o ficheiro /etc/apt/apt.conf.d/99crabos. O modo automático destina-se a correções de segurança Debian, sem reinícios automáticos. O modo manual usa o Synaptic. Na primeira utilização com rede, escolhe Recarregar para obter o índice dos repositórios.

A compatibilidade Windows utiliza Wine de 64 bits. Não está incluído Wine de 32 bits, nem há suporte Android nesta edição. O catálogo é o Synaptic. Não há loja unificada, tradução universal de executáveis nem garantia de funcionamento de jogos, anticheat, periféricos ou drivers proprietários.

## Componentes próprios

- centro.rs e style.css formam a aplicação GTK. Para compilar em Debian com rustc e libgtk-3-dev instalados, usa `rustc -O centro.rs -o crabos -l gtk-3 -l gdk-3 -l gobject-2.0`.
- wall.rs escreve um fundo PPM em stdout. O JPEG final está em overlay/usr/share/crabos.
- overlay contém os ficheiros adicionados à raiz do sistema. brand.py aplica alterações específicas aos pacotes da imagem de teste. Executa-o apenas dentro de uma árvore de construção isolada, nunca na raiz do sistema em uso.
- boot, squash e mkiso são os passos de empacotamento usados neste ambiente. Dependem da árvore Debian preparada e das ferramentas auxiliares. Não constituem um construtor autónomo.
- A lista de pacotes indica as versões integradas. Os direitos e licenças de terceiros constam de /usr/share/doc de cada pacote dentro da imagem. O firmware incluído pode estar sujeito a condições próprias de redistribuição.

## Instalação de teste

1. Confirma a integridade com `sha256sum -c SHA256SUMS` na pasta da ISO.
2. Arranca pela ISO e espera que o ambiente gráfico apareça. Abre **Instalar o CrabOS** no Centro.
3. Confirma o idioma, o fuso horário e o teclado. Seleciona o disco virtual vazio. A opção de apagar o disco elimina todos os dados desse disco.
4. Cria o utilizador e revê as alterações antes de confirmar. Quando terminar, desliga a máquina virtual, desmonta a ISO e arranca pelo disco virtual.

O instalador é experimental. A instalação completa e o arranque pelo disco instalado ainda precisam de validação.
