<p align="center"><img src="assets/demo.gif" alt="ARA 1391 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1391 logo" width="120"></p>

# ARA 1391 — Guia de Futuros Possíveis

**Histórias e roteiros de futuros possíveis num horizonte violeta — cenários numa linha do tempo, com tensão e riqueza narrativa, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1391/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1391 conta histórias de futuros possíveis: cada cenário (título, ano, tema, motor de mudança, incerteza 0–10, impacto 0–10, sinais e atores) vira um capítulo de um roteiro, ordenado por ano numa linha do tempo horizontal. Para cada cenário ele calcula:

- **Tensão narrativa** = `incerteza × impacto / 10` (0–10)
- **Riqueza narrativa** (0–10): sinais (até 4 pontos) + atores (até 3) + motor nomeado (1,5) + tema nomeado (1,5)
- **Banda de horizonte** a partir do ano de referência 2026: próximo (≤2031), médio (≤2041) ou distante
- **Resumo**: número de cenários, tensão média, riqueza média e o horizonte mais distante

Entrada inválida falha com erro claro: lista de cenários vazia, título ausente, incerteza/impacto fora de 0–10 ou ano fora de 2026–2100.

- Linha do tempo de cenários clicável como herói, capítulos do roteiro abaixo
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1391](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1391 demo                  # --lang en|pt|es também funciona
./bin/ara1391 guide exemplo/cenarios.json
./bin/ara1391 grafico assets/grafico.svg
./bin/ara1391 serve                 # http://127.0.0.1:13910
make check
```

## Demo determinística

```text
ARA 1391 — Guia de Futuros Possíveis (demo, 2026-12-17)
- capítulo 1 · The Quiet Grid           2028 tensão 4.20 · riqueza 7.65 · near · energy
- capítulo 2 · Cities That Breathe      2032 tensão 5.60 · riqueza 9.20 · mid · cities
- capítulo 3 · The Long Classroom       2038 tensão 4.80 · riqueza 6.90 · mid · learning
- capítulo 4 · Ocean Ledgers            2045 tensão 8.10 · riqueza 10.00 · far · oceans
- capítulo 5 · Archive of Tomorrows     2055 tensão 3.00 · riqueza 6.85 · far · memory
5 cenários · tensão média 5.14 · riqueza média 8.12 · horizonte mais distante 2055 (Archive of Tomorrows)
Cenários são histórias de futuros possíveis, NÃO previsões.
```

## Exemplo de entrada

Veja [`exemplo/cenarios.json`](exemplo/cenarios.json) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline:

```json
{"scenarios": [{"title": "The Quiet Grid", "year": 2028, "theme": "energy",
  "driver": "community solar cooperatives", "uncertainty": 6, "impact": 7,
  "signals": ["rooftop auctions", "battery sharing"],
  "actors": ["neighborhoods", "grid operators"]}]}
```

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1391","porta":13910}` |
| GET | `/api/demo` | guia da demo determinística |
| POST | `/api/guide` | guia `{"scenarios":[...]}` (incerteza/impacto 0–10) |

## Testes

```bash
make test
make check   # testes + diff byte a byte do gráfico + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1:13910`, offline, sem telemetria, sem CDN e sem nuvem. Seus cenários nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Os cenários aqui são histórias e roteiros de futuros possíveis — **NÃO são previsões** e não substituem planejamento profissional, trabalho de prospectiva nem aconselhamento especializado. Tensão e riqueza são heurísticas narrativas simples sobre os números e listas que você fornece, não probabilidades.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
