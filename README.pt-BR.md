![demo](assets/demo.gif)

# ara1727 · Volleyball Rotation Lab

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![logo](assets/logo.svg)

> Gire a rotação e veja cada sobreposição antes do apito.

Laboratório local de rotações de vôlei, formações de recepção e confrontos de bloqueio nos sistemas 5-1, 6-2 e 4-2.

## O que faz

- As seis rotações mapeadas nas zonas da quadra, frente e fundo
- Posição do levantador e atacantes da rede por sistema
- Notas de recepção e bloqueio com recomendação concreta

- Trilingual interface (EN / PT / ES) with a visible selector, saved preference and English by default.
- Dark premium dashboard — court rotation wheel — accent `#f87171`.
- Rust, standard library only, zero dependencies, fully offline.

## Exemplo real da demo

Entrada de exemplo (`exemplo/rotacao.json`):

```json
{
  "rotation": "4",
  "system": "5-1",
  "formation": "w",
  "attackFocus": "left",
  "libero": "yes"
}
```

Saída da demo (offline, dados fictícios fixos):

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

## Print da interface

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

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

## Testes

```sh
make check
```

Os testes trilíngues verificam que os dicionários EN/PT/ES têm as mesmas chaves, que o seletor de idioma persiste em localStorage e que os três READMEs se linkam. O `make check` também confere o gráfico determinístico com diff.

## Privacidade

Tudo roda na sua máquina. O servidor escuta só em `127.0.0.1:17270`, usa apenas a biblioteca padrão, tem zero dependências, sem conta, sem nuvem e sem telemetria. Seus dados nunca saem do computador.

## Limites honestos

É um apoio de planejamento, não é orientação médica nem substitui treinador qualificado, arbitragem ou regras oficiais de competição. As estimativas são heurísticas simples e transparentes a partir dos números informados; amostras pequenas são sinalizadas em vez de disfarçadas de precisão. Pare e procure cuidado profissional se sentir dor.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
