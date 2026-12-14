<p align="center">
  <img src="assets/logo.svg" width="110" alt="Logo do ARA 495 Diagramador: régua T sobre papel vegetal com um fluxograma">
</p>

<h1 align="center">ARA 495 · Diagramador</h1>

<p align="center"><em>Texto entra, prancha sai — traçado na sua mesa, sem nuvem.</em></p>

<p align="center">
  <img src="assets/demo.gif" width="820" alt="A mesa de desenho em ação: a DSL é escrita na folha de especificação e o fluxograma é traçado forma a forma no papel vegetal, até o carimbo CONFERIDO">
</p>

O **Diagramador** transforma texto simples numa **prancha SVG** desenhada como
numa mesa de desenho técnico: papel vegetal sobre grade milimetrada, cotas,
carimbo de prancha e régua T. São três tipos de diagrama — **fluxograma**,
**sequência** e **organograma** — descritos numa DSL própria, curta e em
português. Tudo roda **100% local e privado**: só biblioteca padrão do Rust,
sem dependências, sem fontes ou CDN externos, e nenhum dado sai da sua máquina
(o servidor escuta apenas em `127.0.0.1:4950`; não há rede nem nuvem em
nenhum comando).

<p align="center">
  <img src="assets/print.png" width="820" alt="A mesa de desenho técnico: régua T no topo, folha de especificação com a DSL à esquerda e a prancheta verde com o fluxograma Revisão da prancha à direita">
</p>

## A demo, com números conferidos

`cargo run -- demo` traça as três pranchas de exemplo. A saída é determinística
— a mesma em qualquer máquina e dentro de qualquer clone:

```text
ARA 495 · Diagramador — demo
Três pranchas traçadas a partir de texto, sem sair da máquina.

Fluxograma "Revisão da prancha": 5 nós, 5 ligações, 0 notas, prancha 680x742, SVG 11780 bytes, soma b432e840b5384f47
Sequência "Pedido na mesa de desenho": 3 nós, 5 ligações, 1 nota, prancha 708x638, SVG 11609 bytes, soma 080915a7e8a3e5c4
Organograma "Escritório de desenho": 7 nós, 6 ligações, 0 notas, prancha 832x560, SVG 11637 bytes, soma 2dd0ee8a5647cfb6

Total: 3 pranchas, 15 nós, 16 ligações, 35026 bytes de SVG.
```

A prancha do fluxograma da demo, gerada pelo próprio código, é o
[`assets/grafico.svg`](assets/grafico.svg) — conferido **byte a byte** nos
testes e no CI:

<p align="center">
  <img src="assets/grafico.svg" width="520" alt="Prancha SVG do fluxograma Revisão da prancha, com grade milimetrada, cota e carimbo">
</p>

## Como rodar

Pré-requisito: Rust (cargo). Sem nenhuma dependência externa.

```bash
cargo run -- demo                                  # as três pranchas da demo
cargo run -- serve                                 # mesa de desenho em http://127.0.0.1:4950/
cargo run -- desenhar exemplos/fluxograma.dsl prancha.svg
cargo run -- analise exemplos/organograma.dsl      # conta e mede, sem desenhar
cargo run -- grafico                               # regrava assets/grafico.svg
cargo run -- help                                  # ajuda completa da DSL
# ou: ./bin/ara495 demo   ·   make demo / make serve / make test
```

`desenhar` e `analise` também leem de stdin com `-` no lugar do arquivo, e
`desenhar` sem arquivo de saída escreve o SVG no stdout — dá para encadear:

```bash
cat exemplos/sequencia.dsl | cargo run --quiet -- desenhar - > sequencia.svg
```

## A DSL

Uma instrução por linha; linhas vazias e comentários com `#` são ignorados.
Erros apontam a linha (`linha 2: 'Z' não foi declarado`) e saem com código 2.

```text
tipo: fluxograma
titulo: Revisão da prancha
no A inicio "Receber o texto"
no B processo "Traçar o diagrama"
no C decisao "Está legível?"
no D documento "Prancha em SVG"
no E fim "Entregar"
A -> B
B -> C
C -> D : sim
C -> B : não, refazer
D -> E
```

| Instrução | Serve para |
|---|---|
| `tipo: fluxograma` / `sequencia` / `organograma` | escolhe a prancha (padrão: fluxograma; aceita acentos) |
| `titulo: ...` | título escrito no alto da prancha |
| `no ID forma "rótulo"` | nó do fluxograma — formas: `inicio`, `fim`, `processo`, `decisao`, `documento`, `entrada` (também `[decisão]`) |
| `ator ID "rótulo"` | participante da sequência, com linha de vida tracejada |
| `cargo ID "rótulo" pai=Outro` | caixa do organograma (ou `Outro > ID` numa linha própria) |
| `A -> B : rótulo` | seta / mensagem (rótulo opcional) |
| `A --> B : resposta` | resposta tracejada na sequência |
| `nota Ator : texto` | anotação amarela ao lado da linha de vida |

Regras conferidas antes de traçar: ids únicos (letras, dígitos, `_`, `-`, sem
começar por dígito), pontas de seta declaradas, organograma sem ciclos nem
pai de si mesmo, teto de 200 nós e 400 ligações por prancha. Exemplos prontos
em [`exemplos/`](exemplos/) — os mesmos três da demo.

O traçado é feito à mão, sem biblioteca gráfica: no fluxograma os nós descem
pela ordem de declaração, saltos roteiam pela direita e retornos pela
esquerda; na sequência as mensagens descem na ordem escrita (auto-mensagem
vira laço); no organograma a largura de cada subárvore é calculada e os
conectores fazem o cotovelo clássico. Toda prancha sai com grade milimetrada,
cota superior, margem e carimbo “PRANCHA 01 · ESC 1:1”.

## Web e API

`cargo run -- serve` abre a **mesa de desenho técnico** em
<http://127.0.0.1:4950/>: régua T atravessada no topo, folha de especificação
pautada com a DSL à esquerda (três pranchas de exemplo para trocar), prancheta
verde com régua lateral, cota e papel vegetal à direita, carimbo **CONFERIDO**
quando traça e **REVISAR** em lápis vermelho quando a sintaxe tropeça. Dá para
baixar o SVG traçado. Fontes do sistema, CSS e SVG desenhados à mão, offline.

| Rota | Método | O que faz |
|---|---|---|
| `/` | GET | a mesa de desenho |
| `/api/saude` | GET | `{"ok":true,"servico":"ara495-diagramador","porta":4950}` |
| `/api/demo` | GET | resumo das três pranchas da demo (nós, medidas, soma) |
| `/api/desenhar` | POST | `{"texto": "...DSL..."}` → resumo + campo `svg` |
| `/api/analise` | POST | idem, sem o SVG |

Status honestos: **200** ok, **400** texto vazio ou erro de sintaxe (com a
linha), **404** rota desconhecida, **405** método errado numa rota conhecida.
O corpo pode ser JSON com campo `texto` ou a DSL crua em texto puro.

```bash
curl -s http://127.0.0.1:4950/api/saude
curl -s -X POST http://127.0.0.1:4950/api/desenhar \
  -H 'Content-Type: application/json' \
  -d '{"texto": "tipo: organograma\ncargo Dir \"Direção\"\ncargo Prod \"Produto\" pai=Dir\n"}'
```

## Testes

```bash
cargo test
```

**20 testes**, todos passando: sintaxe dos três tipos e erros com linha,
ciclo no organograma recusado, escape de XML e quebra de rótulos, SVG
determinístico com carimbo, JSON da API (escape, `\uXXXX`, status
200/400/404/405), página offline sem URL externa, CLI (`demo` idêntica em
duas rodadas, `analise`, `desenhar`, erro com código 2) e o
`assets/grafico.svg` conferido byte a byte. O CI (`.github/workflows/ci.yml`,
ubuntu-24.04) roda os testes, a demo duas vezes com `diff` e o `cmp` do
gráfico. `assets/print.png` e `assets/demo.gif` (820×460) são gerados por
[`tools/gerar_assets.py`](tools/gerar_assets.py) (Pillow) a partir da cena da
demo.

## Estrutura

```text
src/main.rs       CLI: demo, serve, grafico, desenhar, analise, help
src/dsl.rs        a DSL: análise, validações e erros com linha
src/desenho.rs    o traçado SVG das três pranchas (grade, cotas, carimbo)
src/demo.rs       as três pranchas determinísticas da demo
src/servidor.rs   HTTP mínimo em 127.0.0.1 + API JSON (só stdlib)
src/ui.rs         a mesa de desenho técnico (HTML/CSS/JS à mão, offline)
exemplos/         fluxograma.dsl, sequencia.dsl, organograma.dsl
assets/           logo.svg, demo.gif, print.png, grafico.svg
tools/            gerar_assets.py (Pillow)
tests/            integração da CLI e do grafico.svg byte a byte
bin/ara495        lançador local
```

## Limitações honestas

- O layout do fluxograma segue a ordem de declaração (coluna única): ótimo
  para processos lineares com decisão e retorno, mas grafos muito ramificados
  ficam compridos — não há layout automático tipo Graphviz.
- Rótulos longos quebram em até 3 linhas e depois ganham reticências; notas da
  sequência são desenhadas ao final das mensagens, não intercaladas na ordem
  em que foram escritas.
- A DSL é propositalmente pequena: sem subgrafos, sem cores por nó, sem
  exportar PNG/PDF (o SVG abre em qualquer navegador e editor vetorial).
- O servidor é mínimo e local: sem TLS, sem autenticação — por isso escuta só
  em `127.0.0.1` e não deve ser exposto à rede.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
