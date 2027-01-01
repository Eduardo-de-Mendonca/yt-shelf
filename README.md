# yt-shelf

CLI que busca suas playlists no YouTube e escreve cada uma em um arquivo `.toml`, com nome, duração e link de cada vídeo, entre outras informações. Bom para fazer backup e lembrar quais são as suas músicas favoritas, mesmo caso uma seja retirada do YouTube.

Na pasta `example`, temos um exemplo de output do programa para um usuário com 2 playlists.

# Instalação

Clone o repositório e compile com `cargo build --release`. Ou então, no Windows, descompacte o zip disponível na aba Releases do GitHub. Adicione o binário compilado ao PATH.

Naturalmente, também é possível executar com `cargo run` e fazer alterações no código-fonte livremente.

# Credenciais necessárias

- Crie um projeto no Google Cloud
- Crie um client OAuth com as permissões de leitura do YouTube
- Preencha as variáveis descritas no arquivo `.env.template`

# Como usar

## Sem parâmetros

Renomeie `.env.template` para `.env` e execute `yt-shelf` na mesma pasta.

## Com parâmetros

```
yt-shelf --output-folder my_output_path --env-path my_env_path
```

- `--output-folder`
    
    Caminho relativo do diretório de trabalho até a pasta onde serão escritos os arquivos. `yt_shelf_output` por padrão.

- `--env-path`

    Caminho relativo do diretório de trabalho até o arquivo com as variáveis de ambiente. `.env` por padrão.

# Dicas

Use Git para versionar o seu backup de playlists. Assim, você pode escrever cada backup na mesma pasta, sobrescrevendo o anterior, e tem acesso às versões antigas caso um vídeo seja removido do YouTube.

