# 🦀 CrabOS Coast 1.2 · Preview

Sessão Wayland experimental para PCs Intel e AMD de 64 bits. Faz uma cópia dos teus dados antes de testar. A recomendação é começar pela sessão live ou por uma VM com 4 GB de memória e vídeo VirtIO. Secure Boot não foi validado.

## Atualizar sem formatar

Para uma instalação do CrabOS 1.0 ou 1.1 baseada no Debian 13, descarrega **Coast.deb** e **Coast.version** para a mesma pasta. Abre o terminal nessa pasta e confere o hash antes da instalação.

```sh
awk '{print $2 "  Coast.deb"}' Coast.version | sha256sum -c - &&
sudo apt update && sudo apt install ./Coast.deb
```

Termina a sessão. Seleciona o teu utilizador e escolhe **CrabOS Coast** na engrenagem do login. A sessão anterior fica disponível para recuperação. Depois desta primeira instalação, usa **CrabOS → Software Update**. É necessária uma ligação à internet para resolver dependências. O pacote instala a sessão e o atualizador, preservando o instalador, o arranque e o gestor de login da versão anterior.

## Sem Wi-Fi?

Se a placa for MediaTek MT7921, transfere **CrabOS-WiFi.zip** por USB, extrai e executa `sudo sh repair.sh` dentro da pasta no CrabOS. Reinicia e tenta ligar de novo. O pacote inclui firmware Debian para MediaTek. A reparação verifica a integração do DNS com NetworkManager. Não resolve todos os erros de rede. Para diagnosticar, usa `nmcli device status`, `rfkill list` e `getent hosts dl.flathub.org`.

## Atalhos

| Ação | Como fazer |
| --- | --- |
| Procurar apps | Super + Espaço ou Alt + F2 |
| Ficheiros | Super + E |
| Terminal | Super + Enter |
| Bloquear a sessão instalada | Super + L |
| Personalização e widgets | CrabOS → Desktop & widgets |
| Wi-Fi | Ícone de rede → Activate a connection |
| Instalar a partir da ISO | Procurar Install CrabOS |

## O que muda

A barra, a dock, a pesquisa, os widgets, o leitor de pastas, o editor e a aplicação de atualização são escritos em Rust com GTK 4. A sessão usa labwc. O Linux, os drivers, o login, o navegador e a loja continuam a incluir componentes noutras linguagens. O leitor de pastas é básico e ainda não substitui todas as funções de um gestor de ficheiros completo.

Os ícones personalizados são descarregados do [macOSIcons](https://macosicons.com/) no início da sessão e verificados por SHA-256. A lista de autores e páginas de origem está em [icons.list](https://github.com/rique207/CrabOS/blob/main/gnome/icons.list). Se o site estiver inacessível, o sistema usa os ícones disponíveis localmente. Repete o download em **Desktop → App icons**.

Os controlos multimédia dependem de MPRIS. Lake, Dunes e Pacific alternam entre dia, entardecer e noite às 06h, 17h e 20h locais. Nesta prévia as paisagens são de baixa resolução. O temporizador verifica atualizações do kernel, microcódigo e firmware instalados através do APT após o arranque e diariamente, fora da sessão live. Pode consumir dados móveis. Para suspender esta tarefa, usa `sudo systemctl disable --now crab-drivers.timer`.
