<p align="center"><img src="assets/demo.gif" alt="ARA 1287 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1287 logo" width="120"></p>

# ARA 1287 — Panel de Proyectos Comerciales

**Consumo de presupuesto frente a avance, coste final previsto y ritmo de la meta de ingresos de toda tu cartera comercial — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1287/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1287 visualiza los números y las metas de proyectos comerciales: para cada proyecto compara el presupuesto usado con el avance, prevé el coste final al ritmo actual de gasto, sigue la meta de ingresos, puntúa la salud de 0–100 y ordena la cartera por quién necesita atención primero.

- Panel de cartera con anillos de avance, barras de presupuesto y etiquetas de estado (en rumbo / en riesgo / sobre el presupuesto / terminado)
- Coste final previsto, presupuesto restante, margen y ritmo de la meta por proyecto
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinística sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1287](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutarlo localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, no external crates)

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

## Ejemplo de entrada

Mira [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1287","porta":12870}` |
| GET | `/api/demo` | cartera demo determinística |
| POST | `/api/panel` | analiza `{"projects":[...]}` |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Se ejecuta solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Este es un organizador local de cartera a partir de números que aportas. Las previsiones suponen que el ritmo actual de gasto continúa; **no** es contabilidad, asesoramiento financiero ni garantía de resultados. Valida las decisiones importantes con tu contador o profesional de finanzas.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
