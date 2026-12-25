<p align="center">
  <img src="assets/logo-mark.svg" alt="Autoflix" width="96" />
</p>

# Autoflix para TVs LG

Cliente nativo do Jellyfin para TVs LG com webOS, em Rust: a interface é desenhada direto na GPU e o vídeo
vai para o decodificador da própria TV. É a versão de TV do Autoflix; a de computador fica em
[murandido/CrustyFin](https://github.com/murandido/CrustyFin).

> **Em construção.** Nome, ícones e textos em português já são do Autoflix. O visual das telas ainda é o do
> Butaca, e esta versão ainda não foi testada em uma TV.

## O que ele faz

- Reprodução direta de H.264 e HEVC pelo decodificador da TV; o que ela não aceita, o servidor converte.
- Legendas ASS e SSA com estilo, capítulos, pular abertura e créditos, próximo episódio e retomada.
- Mais de um servidor Jellyfin, um por vez.
- Interface em português, inglês, espanhol e bielorrusso, conforme o idioma da TV.
- Sem telemetria: o app só conversa com o servidor configurado. Detalhes em [PRIVACY.md](PRIVACY.md).

Precisa do webOS 4.0 ou mais novo. Em alguns aparelhos de 2019 com chip k5lp ou k3lp, sem root, o vídeo não toca.

## Desenvolvimento

O simulador para Linux roda o mesmo código da TV, sem vídeo:

```sh
make sim-linux
BUTACA_APP_DIR=pkg BUTACA_LOCALE=pt rust-modules/target-sim/release/butaca-sim
```

O pacote para a TV só compila em Mac ou Linux arm64. Veja [docs/building.md](docs/building.md).

O nome interno `butaca` continua no binário, nos arquivos de log e nas variáveis de ambiente, para facilitar
receber as atualizações do projeto original. Pelo mesmo motivo, os documentos em `docs/` ainda falam do Butaca
e do ID `com.butaca`; aqui o ID do app é `com.autoflix`.

## Licença e créditos

[GPL-3.0-or-later](LICENSE). O Autoflix para TVs LG é uma versão modificada do
[Butaca](https://github.com/gnacho/butaca), de gnacho, que por sua vez continua o cliente plx-native, de
Gleb Linnik. As fontes e bibliotecas de terceiros estão em [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

Projeto não oficial, sem vínculo com Jellyfin, Butaca ou LG Electronics.
