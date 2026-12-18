![demo](assets/demo.gif)

# ara1727 · Volleyball Rotation Lab

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![logo](assets/logo.svg)

> Spin the rotation, see every overlap before the whistle.

Local lab for volleyball rotations, serve-receive formations and blocking matchups in 5-1, 6-2 and 4-2 systems.

## What it does

- All six rotations mapped to court zones with front/back rows
- Setter position and front-row attacker count per system
- Serve-receive and blocking scores with a concrete recommendation

- Trilingual interface (EN / PT / ES) with a visible selector, saved preference and English by default.
- Dark premium dashboard — court rotation wheel — accent `#f87171`.
- Rust, standard library only, zero dependencies, fully offline.

## Real demo example

Example input (`exemplo/rotacao.json`):

```json
{
  "rotation": "4",
  "system": "5-1",
  "formation": "w",
  "attackFocus": "left",
  "libero": "yes"
}
```

Demo output (offline, fixed fictional data):

```text
{
  "receiveScore": 84,
  "rotation": 4,
  "system": "5-1",
  "setterZone": 4,
  "frontAttackers": 2,
  "blockScore": 70,
  "tempoScore": 84,
  "positions": [
    {
      "zone": 1,
      "role": "Opposite",
      "row": "back",
      "x": 82,
      "y": 84
    },
    {
      "zone": 2,
      "role": "Outside 2",
      "row": "front",
      "x": 82,
      "y": 20
    },
    {
      "zone": 3,
      "role": "Middle 2",
      "row": "front",
      "x": 50,
      "y": 16
    },
    {
      "zone": 4,
      "role": "Setter",
      "row": "front",
      "x": 18,
      "y": 20
    },
    {
      "zone": 5,
      "role": "Outside 1",
      "row": "back",
      "x": 18,
      "y": 84
    },
    {
      "zone": 6,
      "role": "Middle 1",
      "row": "back",
      "x": 50,
      "y": 72
    }
  ],
  "recommendation": "Balanced rotation: serve tough and set the quick on a good pass."
}
```

## Screenshot

![print](assets/print.png)

## Chart

![grafico](assets/grafico.svg)

## Run it

```sh
./bin/ara1727 demo
./bin/ara1727 rotate exemplo/rotacao.json
./bin/ara1727 grafico assets/grafico.svg
./bin/ara1727 serve   # http://127.0.0.1:17270
```

## Local API

| Route | Description |
|---|---|
| `GET /` | Trilingual web interface |
| `GET /api/health` | `{"ok":true,"agente":"ara1727","porta":17270}` |
| `GET /api/demo` | Deterministic offline demo result |
| `POST /api/rotate` | Main analysis, JSON in / JSON out |

## Tests

```sh
make check
```

Trilingual checks verify the EN/PT/ES dictionaries share the same keys, the language selector persists in localStorage, and the three READMEs link to each other. `make check` also diffs the deterministic chart.

## Privacy

Everything runs on your machine. The server binds only to `127.0.0.1:17270`, uses only the standard library, has zero dependencies, no account, no cloud and no telemetry. Your inputs never leave the computer.

## Honest limits

This is a planning aid, not medical advice and not a substitute for a qualified coach, referee or official competition rules. Estimates are simple transparent heuristics from the numbers you enter; small samples are flagged instead of dressed up as precision. Stop and seek professional care if you feel pain.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
