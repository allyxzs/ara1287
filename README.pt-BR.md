<p align="center"><img src="assets/demo.gif" alt="ARA 1287 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1287 logo" width="120"></p>

# ARA 1287 — Painel de Projetos Comerciais

**Consumo de orçamento versus progresso, custo final previsto e ritmo da meta de receita de toda a sua carteira comercial — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1287/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1287 visualiza os números e as metas de projetos comerciais: para cada projeto compara o orçamento usado com o progresso, prevê o custo final no ritmo atual de gasto, acompanha a meta de receita, pontua a saúde de 0–100 e ordena a carteira por quem precisa de atenção primeiro.

- Painel de carteira com anéis de progresso, barras de orçamento e selos de estado (no rumo / em risco / acima do orçamento / concluído)
- Custo final previsto, orçamento restante, margem e ritmo da meta por projeto
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1287](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, no external crates)

```bash
./bin/ara1287 demo
./bin/ara1287 panel exemplo/projetos.json
./bin/ara1287 grafico assets/grafico.svg
./bin/ara1287 serve   # http://127.0.0.1:12870
make check
```

## Demo determinística

```text
ARA 1287 — Commercial Projects Dashboard (demo, 2026-12-17)
- Delta Checkout       health  56.5 over_budget progress 88% budget-use 111.1% forecast 80795 goal 88.0%
- Beta Logistics Hub   health  60.4 at_risk     progress 55% budget-use 72.0% forecast 111273 goal 52.9%
- Aurora Storefront    health  98.3 on_track    progress 62% budget-use 57.0% forecast 110323 goal 56.2%
- Cedar Rebrand        health  98.9 on_track    progress 48% budget-use 45.0% forecast 39375 goal 44.3%
- Echo Loyalty App     health 100.0 on_track    progress 45% budget-use 45.0% forecast 98000 goal 46.9%
5 projects · budget 409000 · spent 263700 · weighted progress 59.1% · goal 58.7% · 2 need attention
```

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1287","porta":12870}` |
| GET | `/api/demo` | carteira demo determinística |
| POST | `/api/panel` | analisa `{"projects":[...]}` |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Este é um organizador local de carteira a partir de números que você fornece. As previsões supõem que o ritmo atual de gasto continua; **não** é contabilidade, aconselhamento financeiro nem garantia de resultados. Valide decisões importantes com seu contador ou profissional de finanças.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
