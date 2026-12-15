# ARA 596 · Filosofia & Reflexão

![demo](assets/demo.gif)

![logo](assets/logo.svg)

**Leituras, debates e diário de ideias (família ARA 5xx)** — sua
biblioteca antiga, local e privada: estantes de madeira com lombadas
douradas, poltrona de couro sob a luminária verde e o caderno de
anotações aberto sobre a mesinha. Nada sai da sua máquina: sem nuvem,
sem CDN, sem telemetria, sem crates externas — só a biblioteca padrão
do Rust.

## O que ele faz

- **Leituras e progresso** — páginas lidas/total de cada obra, status
  (não iniciada · em andamento · concluída), ritmo declarado em
  páginas/dia e **previsão de término** calculada a partir de uma data
  de referência (restantes ÷ ritmo, arredondado para cima). Sem ritmo
  declarado, nenhuma previsão é inventada.
- **Diário de ideias** — ideias registradas por **tema** e **estado**
  (`semente` → `germinando` → `madura`, ou `arquivada`), com contagem
  por estado e por tema.
- **Debates agendados** — os próximos debates a partir da data de
  referência, ordenados por proximidade, com participantes e quantos
  dias faltam; os já realizados ficam contados à parte.
- **Citações anotadas por você** — trechos ou anotações que você mesmo
  registrou, com autor e obra informados por você, e **busca por tema**
  tolerante a acento e caixa (`etica` encontra `ética`). O agente não
  busca citações na rede nem inventa texto de ninguém.
- **Gráfico SVG determinístico** gerado pelo próprio código: cada
  leitura é uma lombada preenchida até onde o marcador chegou.

![print da biblioteca antiga](assets/print.png)

![gráfico de progresso das leituras](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust (cargo) instalado. Nenhuma dependência é baixada.

```sh
./bin/ara596 demo                                   # demonstração offline (JSON)
./bin/ara596 biblioteca exemplo/biblioteca.json     # analisa a sua biblioteca
./bin/ara596 biblioteca exemplo/biblioteca.json --tema ética
./bin/ara596 grafico assets/grafico.svg             # regenera o gráfico
./bin/ara596 serve                                  # http://127.0.0.1:5960/
./bin/ara596 --version
```

Na página, toque numa **lombada** da estante para trazer o livro à
poltrona, arraste o controle de ritmo para recalcular a previsão de
término no servidor local, e folheie os marcadores do caderno:
*Estante · Caderno de ideias · Debates · Citações* (com busca por tema).

## O arquivo da sua biblioteca

Um JSON seu, guardado onde você quiser (veja
[`exemplo/biblioteca.json`](exemplo/biblioteca.json)):

```json
{"hoje": "2026-12-15",
 "leituras": [{"titulo": "...", "autor": "...", "paginas_total": 320,
               "paginas_lidas": 200, "paginas_por_dia": 20}],
 "ideias":   [{"titulo": "...", "tema": "ética", "estado": "germinando"}],
 "debates":  [{"tema": "...", "data": "2026-12-18",
               "participantes": ["Marina", "Paulo"]}],
 "citacoes": [{"texto": "sua anotação", "autor": "...", "obra": "...",
               "tema": "ética"}]}
```

`--hoje AAAA-MM-DD` troca a data de referência sem editar o arquivo.

## Saída real (conferida)

```console
$ ./bin/ara596 biblioteca exemplo/biblioteca.json --tema ética
Biblioteca antiga — referência 2026-12-15
progresso geral: 485/1140 páginas (42,5%) · 1 de 4 leituras concluídas
  Meditações do Farol — Helena Vasques: 200/320 páginas (62,5%), em andamento · ritmo 20,0 pág/dia · término previsto em 2026-12-21 (em 6 dias)
  Tratado da Dúvida Serena — Tomás Ribeiro: 240/240 páginas (100,0%), concluída · ritmo 15,0 pág/dia
  Cartas sobre o Tempo — Inês Almeida: 45/180 páginas (25,0%), em andamento · ritmo 9,0 pág/dia · término previsto em 2026-12-30 (em 15 dias)
  A Cidade e a Consciência — Rui Tavares: 0/400 páginas (0,0%), não iniciada · ritmo 10,0 pág/dia · término previsto em 2027-01-24 (em 40 dias)
ideias: 5 registradas (semente 2 · germinando 1 · madura 1 · arquivada 1)
debates próximos: 3 (1 já realizados)
  🗣 O que devemos uns aos outros? — 2026-12-18 (em 3 dia(s), com Marina, Paulo, Lúcia)
citações sobre "ética": 2
```

A demo (`./bin/ara596 demo`) é determinística e 100% offline, com
obras, autores, ideias e anotações **fictícios** e data fixa
2026-12-15. Começo da saída real:

```json
{"agente":"ara596","versao":"1.0.0","hoje":"2026-12-15","leituras":[{"titulo":"Meditações do Farol","autor":"Helena Vasques","paginas_total":320,"paginas_lidas":200,"paginas_por_dia":20,"pct":62.5,"restantes":120,"status":"em andamento","dias_restantes":6,"previsao_termino":"2026-12-21"}, …]}
```

## API local

Servidor apenas em `127.0.0.1:5960`:

| Rota | Descrição |
|---|---|
| `GET /` | a biblioteca antiga (estantes, poltrona e caderno) |
| `GET /api/health` | `{"ok":true,"agente":"ara596","porta":5960}` |
| `GET /api/demo` | análise da biblioteca fictícia da demo (JSON) |
| `POST /api/biblioteca` | corpo = arquivo da biblioteca → análise completa (JSON) |
| `POST /api/citacoes/busca` | corpo `{"citacoes":[…],"tema":"ética"}` → citações do tema |

## Testes

```sh
make check   # cargo test + gráfico byte a byte + comando no exemplo
```

11 testes de integração cobrem: datas civis e soma (incl. ano
bissexto), progresso e previsão de término da demo, arredondamento
para cima e ausência de previsão sem ritmo, leituras/estados
inválidos, ideias por estado e tema, debates próximos ordenados (com
o debate de hoje), busca de citações por tema sem acento, parser JSON,
demo/gráfico determinísticos e o servidor (health, demo, página e os
dois POSTs).

## Privacidade

Tudo roda na sua máquina: o servidor escuta só em `127.0.0.1`, não há
rede externa, contas, telemetria nem dependências. Suas leituras,
ideias e anotações vivem no seu arquivo JSON — o agente só lê o que
você apontar.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
