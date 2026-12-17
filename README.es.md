<p align="center"><img src="assets/demo.gif" alt="ARA 1391 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1391 logo" width="120"></p>

# ARA 1391 — Guía de Futuros Posibles

**Historias y guiones de futuros posibles en un horizonte violeta — escenarios en una línea de tiempo, con tensión y riqueza narrativa, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1391/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1391 cuenta historias de futuros posibles: cada escenario (título, año, tema, motor de cambio, incertidumbre 0–10, impacto 0–10, señales y actores) se convierte en un capítulo de un guion, ordenado por año en una línea de tiempo horizontal. Para cada escenario calcula:

- **Tensión narrativa** = `incertidumbre × impacto / 10` (0–10)
- **Riqueza narrativa** (0–10): señales (hasta 4 puntos) + actores (hasta 3) + motor nombrado (1,5) + tema nombrado (1,5)
- **Banda de horizonte** desde el año de referencia 2026: cercano (≤2031), medio (≤2041) o lejano
- **Resumen**: número de escenarios, tensión media, riqueza media y el horizonte más lejano

La entrada no válida falla con un error claro: lista de escenarios vacía, título ausente, incertidumbre/impacto fuera de 0–10 o año fuera de 2026–2100.

- Línea de tiempo de escenarios clicable como héroe, capítulos del guion debajo
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1391](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externas)

```bash
./bin/ara1391 demo                  # --lang en|pt|es también funciona
./bin/ara1391 guide exemplo/cenarios.json
./bin/ara1391 grafico assets/grafico.svg
./bin/ara1391 serve                 # http://127.0.0.1:13910
make check
```

## Demo determinista

```text
ARA 1391 — Guía de Futuros Posibles (demo, 2026-12-17)
- capítulo 1 · The Quiet Grid           2028 tensión 4.20 · riqueza 7.65 · near · energy
- capítulo 2 · Cities That Breathe      2032 tensión 5.60 · riqueza 9.20 · mid · cities
- capítulo 3 · The Long Classroom       2038 tensión 4.80 · riqueza 6.90 · mid · learning
- capítulo 4 · Ocean Ledgers            2045 tensión 8.10 · riqueza 10.00 · far · oceans
- capítulo 5 · Archive of Tomorrows     2055 tensión 3.00 · riqueza 6.85 · far · memory
5 escenarios · tensión media 5.14 · riqueza media 8.12 · horizonte más lejano 2055 (Archive of Tomorrows)
Los escenarios son historias de futuros posibles, NO predicciones.
```

## Ejemplo de entrada

Mira [`exemplo/cenarios.json`](exemplo/cenarios.json) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión:

```json
{"scenarios": [{"title": "The Quiet Grid", "year": 2028, "theme": "energy",
  "driver": "community solar cooperatives", "uncertainty": 6, "impact": 7,
  "signals": ["rooftop auctions", "battery sharing"],
  "actors": ["neighborhoods", "grid operators"]}]}
```

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1391","porta":13910}` |
| GET | `/api/demo` | guía de la demo determinista |
| POST | `/api/guide` | guía `{"scenarios":[...]}` (incertidumbre/impacto 0–10) |

## Pruebas

```bash
make test
make check   # pruebas + diff byte a byte del gráfico + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1:13910`, sin conexión, sin telemetría, sin CDN y sin nube. Tus escenarios nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Los escenarios aquí son historias y guiones de futuros posibles — **NO son predicciones** y no sustituyen la planificación profesional, el trabajo de prospectiva ni el asesoramiento especializado. La tensión y la riqueza son heurísticas narrativas simples sobre los números y listas que aportas, no probabilidades.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
