# yt-shelf

CLI que busca suas playlists no YouTube e escreve cada uma em um arquivo `.toml`, com nome, duração e link de cada vídeo, entre outras informações. Bom para fazer backup e lembrar quais são as suas músicas favoritas, mesmo caso uma seja retirada do YouTube.

# Como usar

- Crie um projeto no Google Cloud
- Crie um client OAuth com as permissões de leitura do YouTube
- Preencha as variáveis descritas no arquivo `.env.example` e renomeie para `.env`
- Execute `cargo run`

O programa escreve os arquivos em uma pasta `yt_shelf_output` no diretório de trabalho.

## Parâmetros

- `--output-folder`
    
    Caminho relativo do diretório de trabalho até a pasta onde serão escritos os arquivos. `yt_shelf_output` por padrão.

- `--env-path`

    Caminho relativo do diretório de trabalho até o arquivo com as variáveis de ambiente. `.env` por padrão.

## Dicas

Use Git para versionar o seu backup de playlists. Assim, você pode escrever cada backup na mesma pasta, sobrescrevendo o anterior, e tem acesso às versões antigas caso um vídeo seja removido do YouTube.

