# snip

Gerenciador de snippets de comandos para o terminal. Salva comandos que você usa com frequência, busca por nome ou conteúdo e executa só depois de confirmar.

## Uso

```sh
cargo install --path .

snip add disco "df -h"
snip add logs journalctl -f -u meu-servico   # os argumentos depois do nome viram o comando
snip find log
snip list
snip run disco        # mostra o comando e pede [s/N]
snip rm disco
```

Por padrão os snippets ficam em `~/.config/snip/snippets.tsv`. Use `-f arquivo` ou a variável `SNIP_FILE` para outro lugar.

## Segurança

`snip run` executa o comando com `sh -c`. Ele mostra o texto antes e só roda com `s`. Não salve comandos que contenham senhas ou tokens.

## Testes

```sh
cargo test
```
