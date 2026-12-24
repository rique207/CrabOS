<p align="center"><img src="overlay/usr/share/crabos/crabos.png" width="82" alt=""></p>

# CrabOS 🦀

**Mais tempo de vida para o PC que você já tem.**

O CrabOS é um sistema para PCs Intel e AMD de 64 bits, baseado no Debian com GNOME. Queremos que um computador antigo continue útil para estudar, navegar e trabalhar. A prioridade é a fluidez no uso diário. Nossa ambição é chegar ao ponto em que você possa trocar o Windows ou o macOS sem abrir mão dos aplicativos e recursos de que depende.

[⬇️ Baixar a ISO e o SHA256SUMS](https://github.com/rique207/CrabOS/releases/tag/v1.0.0) · [Como compilar](BUILD.md) · [Relatar um problema](https://github.com/rique207/CrabOS/issues)

![Personalização do CrabOS em uma máquina virtual](docs/settings.jpg)

| Dock na borda inferior | Busca pela tecla Windows |
| --- | --- |
| ![Dock](docs/dock.jpg) | ![Busca pelo Firefox ESR](docs/search.jpg) |

## 🧭 Primeiros passos

| Para… | Faça isto |
| --- | --- |
| Abrir um aplicativo | Pressione **Windows ⊞**, digite o nome e pressione Enter. |
| Ver Wi-Fi, volume e energia | Encoste o ponteiro no topo da tela principal e clique no canto direito. |
| Mostrar os favoritos | Encoste o ponteiro na borda inferior. Fixe aplicativos pela visão geral do GNOME. |
| Instalar aplicativos | Abra **Software**, pesquise pelo nome e confira a origem, as permissões e o espaço necessário. O catálogo do Flathub requer internet e pode levar alguns minutos para aparecer. |
| Trocar o visual | Abra **Crab Settings**. Escolha tema, cor, papel de parede e ponteiro. Em PCs lentos, experimente desligar as animações. |
| Encontrar o ponteiro | Sacuda o mouse de um lado para o outro. Em **Pointer**, escolha seta, ponto ou estilo clássico. |

## 🌗 Acompanhe a luz do dia

| Manhã | Tarde | Entardecer |
| --- | --- | --- |
| ![Cove](desktop/art/Cove.jpg) | ![Ember](desktop/art/Ember.jpg) | ![Halo](desktop/art/Halo.jpg) |

![Fundo noturno do CrabOS](gnome/Night.png)

Selecione **Auto** para alternar os fundos com o relógio local. Clique numa miniatura para manter um fundo fixo.

## 💾 Experimente antes de instalar

1. Use um PC **x86-64** com inicialização BIOS ou UEFI. Reserve pelo menos 25 GB no disco. Recomendamos 4 GB de RAM ou mais e aceleração gráfica. O desempenho varia conforme a GPU e o armazenamento. Esta imagem não oferece suporte a Secure Boot, ARM ou CPUs de 32 bits.
2. Baixe os dois arquivos na mesma pasta e compare a soma da ISO com o valor de `SHA256SUMS`. No PowerShell, execute `Get-FileHash .\CrabOS-1.0-amd64.iso -Algorithm SHA256`. No Linux, use `sha256sum -c SHA256SUMS`.
3. Faça backup. Grave a ISO como imagem em um pendrive vazio de 4 GB ou mais. **A gravação apaga o pendrive.** Inicie pelo USB e escolha **Try or install CrabOS**. Se a tela ficar preta, tente **Safe graphics**.
4. Teste teclado, vídeo, rede, áudio e suspensão. O padrão é inglês americano (US). Abra **Install CrabOS** pela dock ou pela busca. Escolha idioma, região e teclado. Digite na área de teste antes de criar a senha.
5. Confira o modelo e a capacidade do disco no resumo. **Erase disk apaga todos os arquivos do disco escolhido.** Após concluir, retire o pendrive ao reiniciar e instale as atualizações em **Software**.

Para testar em uma VM, use um convidado Linux de 64 bits. Se o VirtualBox indicar `VERR_SVM_DISABLED`, verifique se a virtualização AMD-V/SVM está disponível no computador. A emulação por software pode ficar muito mais lenta.

## 🛠️ Próximas metas

Queremos medir o tempo de inicialização e o consumo de memória em PCs antigos, ampliar os testes em hardware físico e melhorar a experiência em telas pequenas. Para ajudar, envie o modelo do computador, a GPU, a quantidade de RAM e os passos para reproduzir o problema.
