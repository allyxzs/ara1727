![demo](assets/demo.gif)

# ara1727 · Volleyball Rotation Lab

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![logo](assets/logo.svg)

> Gira la rotación y ve cada solape antes del silbato.

Laboratorio local de rotaciones de voleibol, formaciones de recepción y duelos de bloqueo en sistemas 5-1, 6-2 y 4-2.

## Qué hace

- Las seis rotaciones en las zonas de la cancha, frente y fondo
- Posición del colocador y atacantes de red por sistema
- Notas de recepción y bloqueo con recomendación concreta

- Trilingual interface (EN / PT / ES) with a visible selector, saved preference and English by default.
- Dark premium dashboard — court rotation wheel — accent `#f87171`.
- Rust, standard library only, zero dependencies, fully offline.

## Ejemplo real de la demo

Entrada de ejemplo (`exemplo/rotacao.json`):

```json
{
  "rotation": "4",
  "system": "5-1",
  "formation": "w",
  "attackFocus": "left",
  "libero": "yes"
}
```

Salida de la demo (sin conexión, datos ficticios fijos):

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

## Captura de la interfaz

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```sh
./bin/ara1727 demo
./bin/ara1727 rotate exemplo/rotacao.json
./bin/ara1727 grafico assets/grafico.svg
./bin/ara1727 serve   # http://127.0.0.1:17270
```

## API local

| Route | Description |
|---|---|
| `GET /` | Trilingual web interface |
| `GET /api/health` | `{"ok":true,"agente":"ara1727","porta":17270}` |
| `GET /api/demo` | Deterministic offline demo result |
| `POST /api/rotate` | Main analysis, JSON in / JSON out |

## Pruebas

```sh
make check
```

Las pruebas trilingües verifican que los diccionarios EN/PT/ES comparten las mismas claves, que el selector de idioma persiste en localStorage y que los tres README se enlazan. `make check` también compara el gráfico determinista con diff.

## Privacidad

Todo se ejecuta en tu máquina. El servidor escucha solo en `127.0.0.1:17270`, usa solo la biblioteca estándar, tiene cero dependencias, sin cuenta, sin nube y sin telemetría. Tus datos nunca salen de la computadora.

## Límites honestos

Es un apoyo de planificación, no es consejo médico ni sustituye a un entrenador cualificado, al arbitraje o a las reglas oficiales de competición. Las estimaciones son heurísticas simples y transparentes desde los números ingresados; las muestras pequeñas se señalan en vez de disfrazarse de precisión. Detente y busca atención profesional si sientes dolor.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
