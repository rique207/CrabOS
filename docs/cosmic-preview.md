# CrabOS 2.0 • COSMIC Preview

Esta imagem experimental destina-se a testes numa máquina virtual x86-64 com 4 GB de RAM ou mais. Para começar, escolhe **Try the desktop**. A ISO inclui o ambiente COSMIC, as sete aplicações base, o Firefox e o AvroShot. Uma instalação num disco pode apagar todos os dados. Usa um disco virtual vazio.

### Limitações desta prévia

[Os testes em QEMU](https://github.com/rique207/CrabOS/actions/runs/51627840378) passaram em BIOS e UEFI, incluindo instalação em disco virtual vazio, arranque sem a ISO e primeiro login. A migração do 1.x e a instalação em hardware físico ainda não foram validadas. A conta é criada durante a instalação no Calamares. A escolha de avatar no primeiro arranque e o novo desenho do bloqueio estão por concluir. O bloqueio usa o COSMIC. O Wi-Fi físico, a captura no Wayland, a instalação completa do ArtCraft e a execução de programas Windows ainda precisam de testes.

### Ambiente

* Super abre a pesquisa. O lançador e as aplicações ficam ao centro da barra inferior. Os controlos ficam à direita. A meteorologia está configurada à esquerda, mas não apareceu no teste em VM. A barra pode agrupar atalhos no menu de expansão.
* **Print Screen** chama o AvroShot através da ação de captura do COSMIC. O portal pode solicitar autorização.
* **CrabOS Setup** permite escolher Lake, Dunes ou Pacific após a instalação. As fases mudam às 05h, 11h, 17h e 20h locais. As imagens desta prévia têm resolução reduzida.
* O monitor de versões consulta o manifesto público do GitHub e apresenta um resumo via notificações. **System Updates** abre as notas e os downloads. Nenhuma atualização do CrabOS é forçada.

### Instalações opcionais

No primeiro login instalado, **Install ArtCraft** descarrega 19 aplicações (2,36 GB). O sistema confirma os hashes e pede autorização para instalar. É possível adiar, voltar a abrir **CrabOS Setup** e repetir o download. Os programas são versões independentes dos seus autores.

**Set up Windows apps** instala Bottles do Flathub para a conta atual. A associação de executáveis é criada depois da configuração. Abre apenas programas de confiança. Wine não isola plenamente o programa dos teus ficheiros. A compatibilidade varia por aplicação.

### Limitações da prévia

A conta é criada durante a instalação com Calamares. A autenticação e o bloqueio usam COSMIC. O assistente em Rust utiliza GTK 4. A base ainda inclui outras linguagens. A migração de 1.x é experimental. Faz uma cópia de segurança antes de testar. Não se recomenda instalar esta prévia no computador principal. Autenticação em hardware físico, alterações de conta, Wi-Fi físico, aplicações Windows e o conjunto criativo completo requerem validação adicional.

### Origens

* Debian 13 e [COSMIC Epoch](https://github.com/pop-os/cosmic-epoch) com [empacotamento comunitário para trixie](https://justaguy.dev/cosmic-trixie).
* [Calculadora](https://github.com/cosmic-utils/calculator), [meteorologia](https://github.com/cosmic-ext-orbit/cosmic-ext-applet-weather), [AvroShot](https://github.com/avrojit-ovi/AvroShot), [ArtCraft](https://github.com/storytold/artcraft) e [Bottles](https://usebottles.com/).
* Os símbolos de sistema vêm do [Tabler Icons v3.61.0](https://github.com/tabler/tabler-icons/tree/v3.61.0), licença MIT. Os ícones das aplicações pertencem aos respetivos projetos. A interface inspira-se nos [princípios de design do Windows](https://learn.microsoft.com/en-us/windows/apps/design/design-principles) e no [WinUI 3](https://learn.microsoft.com/en-us/windows/apps/winui/winui3/).

### Atualizar um CrabOS 1.x já instalado

A migração é opcional e experimental. Exige Debian 13 amd64, internet, espaço para duas sessões e uma cópia de segurança. Guarda **CrabOS-Upgrade.zip** e **SHA256SUMS** na mesma pasta. Verifica o arquivo com `sha256sum --ignore-missing -c SHA256SUMS`. Confirma a linha do ZIP. Extrai para uma pasta vazia, revê os scripts e executa `sudo bash upgrade.sh` nessa pasta. O assistente APT mostra as alterações antes da instalação. O processo adiciona a fonte comunitária COSMIC limitada a pacotes cosmic-*, instala o AvroShot e desativa o temporizador de drivers do Coast. Termina a sessão e escolhe **COSMIC** no gestor de login. A sessão anterior continua disponível. Não uses esta atualização numa instalação de trabalho sem um teste prévio numa cópia.
