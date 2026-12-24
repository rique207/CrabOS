<p align="center"><img src="overlay/usr/share/crabos/crabos.png" width="82" alt=""></p>

# CrabOS 🦀

**Mais tempo de vida para o PC que você já tem.**

O CrabOS é um sistema baseado em Debian para computadores Intel e AMD de 64 bits. Queremos que um PC antigo continue útil para estudar, navegar e trabalhar. O nosso objetivo é tornar o CrabOS uma alternativa fluida ao Windows e ao macOS.

## 🧪 CrabOS 2.0 · COSMIC Preview 1

[Descarregar a ISO e verificar o SHA-256](https://github.com/rique207/CrabOS/releases/tag/v2.0.0-preview1) · [Migração experimental e limitações](docs/cosmic-preview.md) · [Comunicar um problema](https://github.com/rique207/CrabOS/issues)

![Sessão live do CrabOS 2.0 em QEMU com o assistente aberto e a barra inferior](docs/cosmic.jpg)

**Para experimentar**, cria uma máquina virtual x86-64 com pelo menos 4 GB de RAM, arranca pela ISO e escolhe **Try the desktop**. Usa **Super** para procurar aplicações. Para testar o instalador, usa um disco virtual vazio.

A prévia usa o COSMIC em Wayland. Inclui gestor de ficheiros, definições, terminal, editor, calculadora, monitor do sistema e loja. O assistente permite instalar o ArtCraft e o Bottles depois da instalação. Consulta o [roteiro técnico](cosmic/README.md) para acompanhar o trabalho até à versão estável.

---

## 🌊 Coast 1.2 · Arquivo

As instruções abaixo são exclusivas da versão anterior.

[Prévia 1.2](https://github.com/rique207/CrabOS/releases/tag/v1.2.0) · [Atualizar o Coast](docs/coast12.md)

![Personalização e dock na sessão live em QEMU](docs/coast12.jpg)

A barra superior fica visível. Leva o rato até ao centro da borda inferior para mostrar a dock sobre uma janela. No canto superior direito do ambiente de trabalho, usa **×** no calendário ou no monitor de recursos para removê-los. Em **Desktop → Widgets**, podes voltar a ativá-los.

### Atalhos

| Ação | Como fazer |
| --- | --- |
| Procurar apps | Super + Espaço ou Alt + F2 |
| Ficheiros | Super + E |
| Terminal | Super + Enter |
| Bloquear a sessão instalada | Super + L |
| Personalização e widgets | CrabOS → Desktop & widgets |
| Wi-Fi | Ícone de rede → Activate a connection |
| Instalar a partir da ISO | Procurar Install CrabOS |

### O que muda

A barra, a dock, a pesquisa, os widgets, o leitor de pastas, o editor e a aplicação de atualização são escritos em Rust com GTK 4. A sessão usa labwc. O Linux, os drivers, o login, o navegador e a loja continuam a incluir componentes noutras linguagens. O leitor de pastas é básico e ainda não substitui todas as funções de um gestor de ficheiros completo.

Os ícones personalizados são descarregados do [macOSIcons](https://macosicons.com/) no início da sessão e verificados por SHA-256. A lista de autores e páginas de origem está em [icons.list](https://github.com/rique207/CrabOS/blob/main/gnome/icons.list). Se o site estiver inacessível, o sistema usa os ícones disponíveis localmente. Repete o download em **Desktop → App icons**.

Os controlos multimédia dependem de MPRIS. Lake, Dunes e Pacific alternam entre dia, entardecer e noite às 06h, 17h e 20h locais. Nesta prévia as paisagens são de baixa resolução. O temporizador verifica atualizações do kernel, microcódigo e firmware instalados através do APT após o arranque e diariamente, fora da sessão live. Pode consumir dados móveis. Para suspender esta tarefa, usa `sudo systemctl disable --now crab-drivers.timer`.

### 💾 Experimente antes de instalar

1. Use um PC **x86-64** com inicialização BIOS ou UEFI. Reserve pelo menos 25 GB no disco. Recomendamos 4 GB de RAM ou mais e aceleração gráfica. O desempenho varia conforme a GPU e o armazenamento. Esta imagem não oferece suporte a Secure Boot, ARM ou CPUs de 32 bits.
2. Baixe os dois arquivos na mesma pasta e compare a soma da ISO com o valor de `SHA256SUMS`. No PowerShell, execute `Get-FileHash .\CrabOS-1.2-amd64.iso -Algorithm SHA256` para a 1.2. No Linux, use `sha256sum --ignore-missing -c SHA256SUMS`.
3. Faça backup. Grave a ISO como imagem em um pendrive vazio de 4 GB ou mais. **A gravação apaga o pendrive.** Inicie pelo USB e escolha **Try or install CrabOS**. Se a tela ficar preta, tente **Safe graphics**.
4. Teste teclado, vídeo, rede, áudio e suspensão. O padrão é inglês americano (US). Abra **Install CrabOS** pela dock ou pela busca. Escolha idioma, região e teclado. Digite na área de teste antes de criar a senha.
5. Confira o modelo e a capacidade do disco no resumo. **Erase disk apaga todos os arquivos do disco escolhido.** Após concluir, retire o pendrive ao reiniciar e instale as atualizações em **Software Update**.

Para testar em uma VM, use um convidado Linux de 64 bits. Se o VirtualBox indicar `VERR_SVM_DISABLED`, verifique se a virtualização AMD-V/SVM está disponível no computador. A emulação por software pode ficar muito mais lenta.

### 🛠️ Próximas metas

Queremos medir o tempo de inicialização e o consumo de memória em PCs antigos, ampliar os testes em hardware físico e melhorar a experiência em telas pequenas. Para ajudar, envie o modelo do computador, a GPU, a quantidade de RAM e os passos para reproduzir o problema.

### 🛠️ Compilar

Usa as etapas da [compilação da ISO](.github/workflows/gnome.yml) numa VM Ubuntu descartável. A receita usa permissões de administrador e monta sistemas de ficheiros dentro do diretório de trabalho. O [pacote](gnome/deb.sh) e a ISO usam os mesmos binários. Os testes do ambiente gráfico usam [Wayland](.github/workflows/wayland.yml) e [QEMU](qa/installed12.py).
