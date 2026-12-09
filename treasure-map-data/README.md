# Catálogo do Treasure Map

Dados do Treasure Map para **worldsmith by worldsmithh**. Veja os créditos e a licença do treinador em [NOTICE.md](../NOTICE.md).

`collectible-cards.tsv` tem 482 locais para 480 cartinhas de 18 coleções. Uma cartinha pode aparecer em mais de um lugar. Os dois pares de locais no catálogo compartilham o identificador da cartinha e têm coordenadas próprias.

O arquivo usa UTF-8 e registra o identificador da cartinha, os nomes em inglês, as coordenadas nos três eixos do mundo do jogo, as chaves dos textos do jogo e os nomes usados como reserva em português brasileiro. Para atualizar o catálogo a partir das fontes públicas, execute `node treasure-map-data/import-collectible-cards.mjs` com Node.js 22 ou posterior. O importador confere as cartinhas com os 480 identificadores registrados pelo NotHGM e usa `collectible-text-keys.tsv` para associar as chaves dos textos do jogo.

`collectible-cards-locales.tsv` contém os 480 nomes e 18 coleções em cada um dos 13 idiomas aceitos pelo catálogo. O importador gera uma linha por cartinha em cada idioma. Os dois locais de cada cartinha duplicada compartilham o mesmo nome.

`collectibles-literature.tsv` e `collectibles-waink.tsv` adicionam 522 pontos. Execute `node treasure-map-data/import-extra-collectibles.mjs` para refazer as tabelas. O importador valida a contagem das coleções, conserva as coordenadas XYZ quando a fonte as fornece e aplica os identificadores verificados de `collectible-progress.tsv`. Os identificadores vêm das definições locais de colecionáveis e descobertas e foram conferidos com o catálogo de chaves do NotHGM. [Base de identificadores do NotHGM](https://github.com/NotHGM/gta6-hash-database/blob/main/data/save/collectibles.tsv)

- Localizações e nomes de revistas, livros, quadrinhos, trocas de livros, relógios, mergulhos, flamingos, pontos WAiNK e arte urbana. Os dados vêm dos catálogos do GTAVIMap; os números do mod contam pontos no mapa. [GTAVIMap](https://jeanropke.github.io/GTAVIMap/) · [Lista de coleções do PowerPyx](https://www.powerpyx.com/gta-6-collectible-guide-progress-database/)
- As seis garrafas vêm do **Open GTA 6 Map**, de **fbritoferreira e colaboradores**. As coordenadas foram convertidas da grade desse mapa para metros do jogo e receberam nomes numerados em português e inglês. A fonte fornece XY. A numeração distingue os marcadores. [Open GTA 6 Map](https://github.com/fbritoferreira/gta6) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) · [Conferência da contagem](https://mappulse.gg/gta-6/messages-in-bottles)

## Fontes e atribuição

- Coordenadas, associação entre os locais e seus identificadores de coleção, nomes do mapa em inglês e em português brasileiro. Dados de localização do **GTAVIMap by jeanropke**. O GTAVIMap permite reaproveitar os dados que coletou, sujeito aos direitos sobre o jogo. O catálogo adapta esses dados para uma tabela e inclui os dois locais adicionais que o GTAVIMap vincula a cartinhas já contabilizadas. [GTAVIMap](https://jeanropke.github.io/GTAVIMap/) · [Coordenadas](https://jeanropke.github.io/GTAVIMap/data/gtavi/native-collectible-cards.json)
- Nomes de reserva em 13 idiomas. A tabela usa os rótulos publicados pelo GTAVIMap. Eles combinam nomes do jogo com a formatação e os rótulos de variante do mapa. A comparação individual desses rótulos com as traduções da Rockstar continua pendente. O arquivo usa o espanhol de `es-ES` para `es`, o espanhol latino-americano de `es-419` para `es-MX`, o chinês tradicional de `zh-Hant` para `zh-TW` e o chinês simplificado de `zh-Hans` para `zh-CN`. [GTAVIMap](https://jeanropke.github.io/GTAVIMap/) · [Rótulos em português brasileiro](https://jeanropke.github.io/GTAVIMap/locales/pt.json)
- Validação da lista de identificadores de cartinhas. **gta6-hash-database by NotHGM**, licença MIT. [Repositório](https://github.com/NotHGM/gta6-hash-database) · [Licença](https://github.com/NotHGM/gta6-hash-database/blob/main/LICENSE)
- Chaves dos nomes e coleções. As chaves foram associadas aos identificadores do mapa de acordo com os títulos da versão Xbox 1.0.2.1. A chave identifica o nome completo para 464 cartinhas e o nome base para 16. Os nomes do mapa incluem o rótulo de variante em inglês e em português brasileiro para essas 16 cartinhas. [Referência do menu de coleções](https://six.mics.dev/extras/collectibles)

Os nomes do jogo pertencem à Rockstar Games. O catálogo distribui nomes, identificadores e coordenadas, preserva as atribuições e omite os textos descritivos, imagens e código do GTAVIMap.
