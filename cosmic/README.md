# Crab OS • Arquitetura COSMIC

**Estado — proposta de implementação e perfil inicial, sem ISO COSMIC publicada.** A versão 1.2 usa labwc e GTK. Arrancou em modo live BIOS e UEFI. O teste de instalação expirou na confirmação do Calamares. Não há validação de instalação completa nem de Wi-Fi físico.

O objetivo desta edição é permitir que um utilizador vindo do Windows abra ficheiros, instale aplicações, crie uma conta local e mantenha o computador atualizado sem precisar do terminal.

## 1. Base Debian e ecossistema COSMIC

Usar Debian 13 amd64, kernel e firmware do Debian, systemd, NetworkManager, PipeWire, WirePlumber, BlueZ, UDisks2 e Mesa. Usar diretamente **cosmic-session → cosmic-comp → cosmic-panel**, com cosmic-bg, cosmic-settings-daemon, cosmic-notifications, cosmic-idle e xdg-desktop-portal-cosmic. Manter XWayland apenas para clientes que precisam dele. Não desenvolver compositor. Usar libcosmic para cada superfície adicional em Rust. Linux, Mesa, PAM, Wine, AvroShot e outras dependências incluem linguagens diferentes.

### Empacotamento

1. O [ficheiro de revisões](sources.lock) regista o [COSMIC Epoch 1.12.0](https://github.com/pop-os/cosmic-epoch/tree/epoch-1.12.0), os commits dos submódulos e três projetos externos. Um commit fixa o código. Também é preciso fixar dependências Cargo, fontes Debian e hashes dos binários que serão distribuídos.
2. O índice trixie/main amd64 consultado não continha cosmic-session. Criar uma fila de builds Debian em sbuild, com snapshot datado e sem pacotes binários do Ubuntu. Resolver dependências de compilação por projeto, usar cargo vendor com os lockfiles de cada revisão e cargo build --release --frozen na fase sem rede. Para componentes que usam just ou Meson, executar as regras oficiais com DESTDIR. Verificar os caminhos de serviço, ficheiros .desktop, traduções, licenças e dependências com dpkg-shlibdeps, lintian e autopkgtest.
3. Publicar pacotes num repositório APT assinado, incluindo fontes, SBOM e metapacotes crab-base, crab-session-cosmic, crab-core, crab-creative e crab-compat. O pacote de perfil instala a árvore [profile](profile) depois de validar conflitos de propriedade com cosmic-panel. O perfil é um protótipo. Não o distribuir enquanto faltar org.crabos.Weather. Validar o RON com os tipos da revisão fixada.
4. Substituir na receita da ISO os passos de Coast, o arranque de labwc, a alteração de gnome.desktop e as extensões GNOME pela sessão original COSMIC e cosmic-greeter com greetd. Não iniciar em paralelo duas barras, dois serviços de wallpapers, dois agentes de autenticação ou dois servidores de notificações. Em upgrades, instalar a segunda sessão sem apagar a anterior. Só oferecer remoção da sessão antiga após login COSMIC bem-sucedido e verificação de dependências. Preservar os perfis de utilizador, os dados Flatpak e as chaves do porta-chaves.
5. Manter os repositórios de segurança, firmware MediaTek MT7921, Intel, Realtek, Broadcom e Atheros. Verificar DNS antes de consultar Flathub. Distinguir ausência de adaptador, bloqueio por rádio, falha DHCP, DNS e TLS. Preservar DNS manual, VPN e redes com portal cativo.

### Sete aplicações essenciais

| Função | Base Rust | Comportamento a validar |
| --- | --- | --- |
| Ficheiros | [cosmic-files](https://github.com/pop-os/cosmic-files) | Discos USB, pesquisa, reciclagem, copiar com progresso e abrir por MIME |
| Definições | [cosmic-settings](https://github.com/pop-os/cosmic-settings) | Integrar Contas, Personalização e Atualizações no próprio painel |
| Terminal | [cosmic-term](https://github.com/pop-os/cosmic-term) | UTF-8, atalhos, perfis, cópia, escala e contraste |
| Editor | [cosmic-edit](https://github.com/pop-os/cosmic-edit) | UTF-8, CRLF, recuperação e aviso de alterações externas |
| Calculadora | [cosmic-ext-calculator](https://github.com/cosmic-utils/calculator) | Operações básicas, modo científico, vírgula e ponto decimal |
| Monitor | [cosmic-monitor](https://github.com/pop-os/cosmic-monitor) | CPU, memória, processos e confirmação ao terminar tarefas |
| Centro de aplicações | [cosmic-store](https://github.com/pop-os/cosmic-store) | Flatpak/Flathub e integração PackageKit disponível na compilação, origem, permissões e progresso |

Conservar Firefox com a sua identidade. Separar as ferramentas criativas e de captura das sete aplicações core. Não manter cópias GTK das aplicações substituídas na nova imagem. Não reescrever ferramentas COSMIC que já cumprem a função.

## 2. Estética Windows 11 em Rust

A referência de interação passa a ser o [design do Windows](https://learn.microsoft.com/en-us/windows/apps/design/design-principles). O [WinUI 3](https://learn.microsoft.com/en-us/windows/apps/winui/winui3/) é uma referência visual para a implementação em libcosmic. O [kit de Figma](https://www.figma.com/community/file/1083153685442292050/windows-11-ui-kit) serve para confrontar proporções.

### Barra inferior

O perfil em [usr/share/cosmic](profile/usr/share/cosmic) declara um único Panel, Bottom, tamanho M, visível, com reserva de espaço, opacidade 0,88 e raio de 14 px. A [configuração do painel](https://github.com/pop-os/cosmic-panel/tree/master/cosmic-panel-config/src) mantém o lançador e CosmicAppList ao centro. À esquerda fica a meteorologia. À direita ficam estado das aplicações, rede, Bluetooth, som, bateria, notificações, hora e energia. Eliminar o painel superior duplicado. Super abre pesquisa compacta. Super+E abre Ficheiros e Super+L bloqueia a sessão.

* **Ímanes visuais.** Agrupar janelas por app_id e desktop ID. Cada botão tem alvo de 44 × 44 px e ícone de 30–32 px, com margem ótica corrigida. O ícone conserva a marca. Extrair a cor dominante uma vez por versão do ícone e aplicar apenas à base translúcida e ao indicador ativo. Usar um ponto para execução, uma linha de 18 × 3 px para foco, contador acessível para múltiplas janelas. Clique alterna foco e minimização, clique direito permite fixar ou fechar, arrastar reordena. Implementar os estados que faltarem no applet de lista existente.
* **Meteorologia.** Criar org.crabos.Weather como applet libcosmic. Escolher cidade manualmente ou pedir consentimento para localização. Até à escolha, mostrar “Escolher cidade”. Mostrar temperatura e condição, com previsão ao clicar. Guardar a última resposta válida, hora, unidades e atribuição. Intervalo de 30 minutos, pausa em rede limitada e estado desatualizado após duas horas. Não bloquear o painel se a API falhar.
* **Ecrãs pequenos.** Abaixo de 1 024 px lógicos, recolher o texto do tempo e os indicadores secundários. Quando os grupos laterais colidirem com o centro, mover itens para um menu de excesso com navegação por teclado. Testar dois monitores com escalas diferentes.
* **Materiais.** Fundo grafite #17181D, superfície #24262D, texto #F6F7FA, laranja #FF7800 com texto escuro. Derivar seleção, foco, interruptores e realce do mesmo tema. Janela com raio de 12 px e cartões de 8 px. Reservar transparência para barra, menus e cabeçalhos. Texto, terminal e editor mantêm fundo legível. Desativar efeitos dispendiosos em renderização por software. Nenhum desfoque contínuo obrigatório.
* **Movimento.** Foco em 100 ms, abertura em 160 ms, transição entre páginas em 180 ms. Escala máxima de 1,04 no ícone, sem mover os vizinhos. Animar transformações e opacidade, interromper ao perder visibilidade, respeitar movimento reduzido e alto contraste.
* **Ícones.** Conservar os ícones oficiais ou os correspondentes de macOSIcons autorizados pelo utilizador, sem gerar ícones de apps ou atribuir ícones de apps exclusivas da Apple. Usar [Tabler](https://github.com/tabler/tabler-icons) para símbolos do sistema, mantendo a licença. Avaliar Icons8, IconLibrary e Lineicons por licença antes de integrar. Em modo offline manter os recursos legítimos das aplicações.

## 3. ArtCraft e AvroShot

Usar o [catálogo ArtCraft](https://github.com/storytold/artcraft) para obter os projetos da suíte. O Studio e o Launcher são produtos separados. A imagem completa deve incluir os programas da suíte instalados, mesmo sem internet. Incluir PhotoCraft, VectorCraft, FilmCraft, LightCraft, PdfCraft, EffectCraft, AniCraft, DesignCraft, FigCraft, TextureCraft, MaterialCraft, SoundCraft, WordCraft, DeckCraft, CADCraft, GridCraft e Craft Anything. Reconciliar a lista com a versão do catálogo escolhida. Bloquear a edição completa se faltar uma aplicação obrigatória.

O build resolve artefactos amd64 por versão e hash, audita licenças e scripts de instalação e instala os pacotes numa raiz descartável. Testar arranque sem rede e proibir downloads no primeiro login como substituto da pré-instalação. Sem serviços criativos residentes. Medir a dimensão real antes de definir os requisitos de armazenamento. Se a ISO exceder o limite de um ativo do GitHub, publicar a ISO integral em armazenamento HTTPS versionado e um manifesto assinado na release. Não remover a suíte silenciosamente.

O [AvroShot](https://github.com/avrojit-ovi/AvroShot) usa Python e PyQt6. Empacotar a partir da fonte, incluir o plugin Qt Wayland e usar org.freedesktop.portal.Screenshot no portal COSMIC. Print Screen inicia a seleção. Desativar o atalho concorrente do COSMIC. Respeitar o consentimento do portal, manter uploads desligados e permitir copiar, anotar ou guardar localmente. Testar cancelamento, vários monitores, escala fracionária e sessão bloqueada.

## 4. Aplicações Windows

Escolher [Bottles](https://docs.usebottles.com/advanced/cli) como caminho padrão. Reservar Proton para jogos Steam quando instalado. A execução é compatível através de Wine, sem garantia para drivers Windows, aplicações da Microsoft Store, DRM ou anti-cheat.

1. Preparar o Flatpak de Bottles, runtime, runner Wine e suporte a programas de 32 e 64 bits. Durante o provisionamento criar um ambiente-base por utilizador. Não expor a pasta pessoal completa ao Flatpak.
2. Registar um handler .desktop com Exec=crab-windows-open %f para os tipos PE identificados pelo shared-mime-info. Atribuir a associação no mimeapps.list inicial. Abrir somente após ação explícita como duplo clique. Nunca executar automaticamente ao descarregar, montar uma unidade ou receber um anexo.
3. O intermediário Rust valida que o alvo é um ficheiro local regular, lê o cabeçalho PE, confere arquitetura e passa argumentos separados a bottles-cli através de std::process::Command. Não usar shell, sudo nem binfmt global. Atribuir um prefixo por instalação e persistir o mapeamento entre instalador, aplicação e atalhos. Usar o portal de documentos para conceder acesso ao ficheiro escolhido. Prefixos Wine separam configurações e não garantem isolamento de segurança.
4. Iniciar sem abrir a interface de Bottles no caminho normal. Se faltarem componentes, apresentar uma mensagem acionável. Pedir autorização para acesso adicional a ficheiros ou dispositivos. Permitir remover o prefixo pelas Definições com confirmação e opção de preservar documentos.
5. Testar executáveis benignos x86 e x64, caminhos com espaços e acentos, instaladores, abertura posterior, ausência de rede, falhas e desinstalação. Distinguir erro de compatibilidade de falha de integridade.

## 5. Manutenção e ciclo de vida

### Atualizações voluntárias

Substituir a verificação de arranque da 1.2 e desativar crab-drivers.timer durante a migração. Não iniciar apt upgrade nem instalar firmware automaticamente. Criar crab-update-check em Rust como serviço systemd de utilizador oneshot com temporizador no login e a cada seis horas, com atraso aleatório de até 15 minutos. Consultar Releases de rique207/CrabOS por HTTPS com ETag, timeout e espera progressiva. Ignorar drafts e prévias no canal estável. Não enviar identificadores do dispositivo.

O manifesto deve conter versão Debian, canal, arquitetura, data, versão mínima, lista de alterações por idioma, avisos de segurança, dimensão, origem e digest dos artefactos. Verificar assinatura com chave pública instalada no sistema, rejeitar versões inferiores e registar a última versão notificada. Um hash no mesmo servidor não substitui a assinatura. A consulta funciona sem privilégios. A notificação via D-Bus apresenta resumo e ações “Ver alterações” e “Mais tarde”. O sino guarda o aviso até a instalação ou dispensa. Em rede limitada, consultar apenas metadados.

Após ação “Instalar”, simular a transação APT, mostrar espaço, remoções e necessidade de reinício. O serviço de sistema aceita apenas versões do repositório assinado com autorização Polkit. Aplicar Flatpaks separadamente. Guardar histórico, preservar kernel anterior e testar recuperação de falha de energia. Publicar ISO, pacotes e notas da mesma revisão. Remover ISOs obsoletas após validar a substituta, mantendo os pacotes necessários para recuperação.

### Instalação e primeira conta

Separar a gravação no disco da criação da conta. Usar uma interface libcosmic com idioma e teclado, destino, resumo e progresso. Pré-selecionar inglês US e oferecer PT/PT-BR. Mostrar modelo, capacidade e consequências. Nunca apagar um disco por omissão. O backend privilegiado valida o plano novamente, recusa a própria unidade live e só escreve após confirmação explícita. Em UEFI usar GPT, ESP e raiz. Em BIOS garantir suporte ao GRUB e à partição BIOS Boot em GPT. Inicialmente preservar o motor de instalação validado e substituir a apresentação por etapas. Não declarar pronto sem testar ambos os caminhos.

No primeiro arranque instalado, iniciar um assistente local restrito com base em cosmic-initial-setup. Idioma → nome e identificador → avatar ou fotografia → palavra-passe → revisão. Oferecer iniciais coloridas e avatares locais. Criar conta com AccountsService e privilégios administrativos apenas para a primeira conta autorizada. Alterar a palavra-passe através de PAM, sem a colocar em argumentos, variáveis de ambiente ou logs. Gravar o estado de conclusão atomicamente apenas depois de testar a conta. Se houver falha, permitir retomar sem criar um segundo administrador. Nunca deixar uma sessão administrativa sem senha. Nas Definições, editar nome visível, fotografia e senha com reautenticação. Preservar UID e diretório pessoal.

### Bloqueio e arranque

Usar a infraestrutura de bloqueio do COSMIC e cosmic-greeter com PAM. Mostrar fotografia circular, nome e campo de palavra-passe. Mensagens de erro e opções de acessibilidade surgem quando necessárias. Bloquear todas as saídas antes da suspensão, incluindo monitores ligados depois. Se a interface falhar, permanecer bloqueado. Proibir capturas e controlos de multimédia sobre o bloqueio. Não usar uma janela comum como bloqueador.

Plymouth no initramfs desenha a marca Crab OS e um arco de progresso com entrada suave. O progresso acompanha o arranque real. Não inserir atrasos. A transição usa o mesmo fundo do login, com imagem estática em modo económico. Preservar Esc para diagnóstico, pedido de senha LUKS e recuperação de erros.

### Três paisagens, quatro fases

| Pacote | 05–11 h | 11–17 h | 17–20 h | 20–05 h |
| --- | --- | --- | --- | --- |
| Lake | Nevoeiro na montanha | Lago azul | Reflexos âmbar | Luar sobre os picos |
| Dunes | Areia rosada | Luz branca | Sombras longas | Céu estrelado |
| Pacific | Costa com névoa | Surf turquesa | Horizonte coral | Praia ao luar |

Incluir doze imagens locais independentes com enquadramento constante, pelo menos 2560 × 1440, mais miniaturas. A 1.2 tinha apenas três fases por paisagem e recortes pequenos. O serviço Rust deve usar o esquema e os tipos da revisão de cosmic-bg. Aguardar a próxima mudança sem consultar o relógio de poucos em poucos segundos. Recalcular ao retomar, mudar o fuso ou ajustar o relógio. Preservar fundo estático escolhido manualmente. Limitar a transição cruzada a duas texturas durante 600 ms e usar corte direto em GPU lenta ou movimento reduzido.

## 6. Critérios de entrega

| Fase | Teste que permite avançar |
| --- | --- |
| Base | Construção limpa em Debian, login COSMIC e sete apps operacionais sem GNOME Shell ou labwc |
| Interface | Capturas a 1 366 × 768 e 1 920 × 1 080, escalas 100%, 125% e 150%, sem sobreposição, foco acessível e movimento reduzido |
| Eficiência | Medir arranque, PSS após 120 s, CPU em repouso, falhas de frames e consumo em portátil de 4 GB. Meta inicial de CPU em repouso abaixo de 2% e p95 até 16,7 ms com GPU a 60 Hz. Publicar valores medidos |
| Integrações | ArtCraft offline, AvroShot no portal, testes de .exe, loja, Wi-Fi físico, Bluetooth, áudio e suspensão |
| Instalação | QEMU BIOS e UEFI com disco descartável, retirar ISO, entrar com a conta criada, bloquear, desbloquear e reiniciar. Repetir em hardware Intel e AMD |
| Atualização | Atualizar instalação existente sem perder documentos. Testar canal errado, assinatura inválida, rede indisponível, pouco espaço, recusa e recuperação |

Só promover a estável após estes testes. Uma compilação bem-sucedida ou uma captura da sessão live não demonstram uma instalação completa.
