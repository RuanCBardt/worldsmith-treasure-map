# Treasure Map for World Smith Trainer

Addon comunitário para **worldsmith by worldsmithh**. Adiciona marcadores de colecionáveis ao mapa do modo História e uma lista por categoria em **F8 › Mundo › Colecionáveis**. Selecione um local na lista para definir o destino no GPS.

Testado no CNF Larp com a versão Xbox Series 1.0.2.1 do jogo. O addon é compilado como uma versão integrada do `worldsmith.dll` e substitui a DLL do trainer durante a instalação. O instalador guarda a versão anterior.

## Compilar e instalar

Quem baixou o pacote da seção **Releases** pode extrair o ZIP, fechar o jogo e executar `powershell -NoProfile -File .\Install.ps1` na pasta extraída. Para compilar a partir do código, use os comandos abaixo.

Use o **x64 Native Tools Command Prompt** do Visual Studio Build Tools com as ferramentas C++ e o Windows SDK instalados. Tenha o Rust estável para `x86_64-pc-windows-msvc` e o Node.js 22 ou posterior no PATH.

```powershell
powershell -NoProfile -File .\Build.ps1
powershell -NoProfile -File .\dist\worldsmith-treasure-map\Install.ps1
```

O build gera os catálogos do mapa a partir das fontes em [treasure-map-data](treasure-map-data/README.md). Para preservar as listas completas de carros, roupas e objetos do World Smith, compile com `-CatalogDirectory` apontando para um diretório que já contenha os catálogos originais do trainer. O build padrão usa os arquivos de dados disponíveis na instalação local do trainer.

Passe `-LarpRoot` se o CNF Larp estiver em outro diretório. O backup da DLL e dos catálogos anteriores fica na pasta `worldsmith` em `%LOCALAPPDATA%`. Abra o jogo normalmente após instalar.

## Progresso e marcadores

- **Cartas colecionáveis** tem 482 locais para 480 cartas e um controle próprio em **Mostrar cartas no mapa**.
- Os 12 livros, as 11 revistas e RX-Men somem quando o jogo registra a inspeção. Todas as cópias da mesma edição compartilham o progresso.
- WAiNK, descobertas subaquáticas, arte do Ahol e 23 pontos de relógios usam os registros do save.
- O trainer associa novos flamingos quebrados quando consegue identificar um único local compatível perto do jogador. A associação do flamingo #27 já vem no catálogo.
- Os demais quadrinhos, trocas de livros, garrafas e pontos sem uma associação confirmada continuam marcados.

## English

Treasure Map adds collectible filters and GPS destinations to **F8 › World › Collectibles**. It uses story-save progress to hide collected cards, scanned locations and mapped reading titles. Build and install with the PowerShell commands above. The addon installs as a modified `worldsmith.dll` and backs up the prior files.

## Créditos

**worldsmith by worldsmithh** e colaboradores. Banner, logo e tema do menu por **Cavs**. O código-base corresponde ao commit `9d2215b69690f6adf0c2258f7752c56ca63ae3c3` do World Smith Trainer. O código é GPL-3.0-ou-posterior com o termo de atribuição do [NOTICE.md](NOTICE.md). Os dados e suas fontes estão descritos no [README dos catálogos](treasure-map-data/README.md).
