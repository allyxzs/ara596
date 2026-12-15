//! CLI do ARA 596 Filosofia & Reflexão: demo, biblioteca, grafico, serve.

use std::process::ExitCode;

use ara596::exemplo::demo_json;
use ara596::grafico::grafico_svg;
use ara596::json;
use ara596::nucleo::{analisar, biblioteca_do_json, buscar_citacoes, fmt1, HOJE_DEMO, VERSAO};
use ara596::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 596 · Filosofia & Reflexão — leituras, debates e diário de ideias
Sua biblioteca antiga local: progresso de leitura com previsão de término,
ideias por tema e estado, debates agendados e citações anotadas por você.

Uso:
  ara596 demo                    demonstração determinística offline (JSON)
  ara596 biblioteca <arquivo.json> [--hoje AAAA-MM-DD] [--tema TEMA]
                                 analisa a sua biblioteca (leituras, ideias,
                                 debates, citações); --tema busca citações
  ara596 grafico [caminho]       gera o SVG do progresso (padrão: assets/grafico.svg)
  ara596 serve [porta]           biblioteca antiga em http://127.0.0.1:5960/
  ara596 --version | --help

Exemplos:
  ara596 biblioteca exemplo/biblioteca.json
  ara596 biblioteca exemplo/biblioteca.json --tema ética

O arquivo é seu: obras, autores e anotações são os que você registrar —
o agente não busca nada na rede nem inventa citações. O servidor escuta
só em 127.0.0.1. Sem crates externas — só a stdlib do Rust.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {msg}");
    ExitCode::FAILURE
}

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2)
        .find(|j| j[0] == nome)
        .map(|j| j[1].clone())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match comando {
        "demo" => {
            println!("{}", demo_json());
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("ara596 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        "grafico" => {
            let caminho = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico gravado em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&format!("não gravei {caminho}: {e}")),
            }
        }
        "serve" => {
            let porta: u16 = args
                .get(1)
                .map(|s| s.parse().unwrap_or(PORTA_PADRAO))
                .unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&e),
            }
        }
        "biblioteca" => {
            let Some(caminho) = args.get(1) else {
                return erro("uso: ara596 biblioteca <arquivo.json> [--hoje AAAA-MM-DD] [--tema TEMA]");
            };
            let resultado = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não li {caminho}: {e}"))
                .and_then(|t| json::analisar(&t))
                .and_then(|v| biblioteca_do_json(&v));
            let (leituras, ideias, debates, citacoes, hoje_arquivo) = match resultado {
                Ok(partes) => partes,
                Err(e) => return erro(&e),
            };
            let hoje = opcao(&args, "--hoje")
                .or(hoje_arquivo)
                .unwrap_or_else(|| HOJE_DEMO.to_string());
            let analise = match analisar(&leituras, &ideias, &debates, &citacoes, &hoje) {
                Ok(a) => a,
                Err(e) => return erro(&e),
            };

            println!("Biblioteca antiga — referência {hoje}");
            println!(
                "progresso geral: {}/{} páginas ({}%) · {} de {} leituras concluídas",
                analise.paginas_lidas,
                analise.paginas_total,
                fmt1(analise.pct_geral),
                analise.leituras_concluidas,
                analise.leituras.len()
            );
            for l in &analise.leituras {
                let previsao = match (&l.previsao_termino, l.dias_restantes) {
                    (Some(data), Some(dias)) if l.status != "concluída" => {
                        format!(" · término previsto em {data} (em {dias} dias)")
                    }
                    _ => String::new(),
                };
                println!(
                    "  {} — {}: {}/{} páginas ({}%), {} · ritmo {} pág/dia{}",
                    l.titulo,
                    l.autor,
                    l.paginas_lidas,
                    l.paginas_total,
                    fmt1(l.pct),
                    l.status,
                    fmt1(l.paginas_por_dia),
                    previsao
                );
            }
            println!(
                "ideias: {} registradas ({})",
                analise.ideias.len(),
                analise
                    .ideias_por_estado
                    .iter()
                    .map(|(e, n)| format!("{e} {n}"))
                    .collect::<Vec<_>>()
                    .join(" · ")
            );
            for ideia in &analise.ideias {
                println!("  ✎ {} [{} · {}]", ideia.titulo, ideia.tema, ideia.estado);
            }
            println!(
                "debates próximos: {} ({} já realizados)",
                analise.debates_proximos.len(),
                analise.debates_passados
            );
            for d in &analise.debates_proximos {
                println!(
                    "  🗣 {} — {} (em {} dia(s), com {})",
                    d.tema,
                    d.data,
                    d.dias_ate,
                    d.participantes.join(", ")
                );
            }
            if let Some(tema) = opcao(&args, "--tema") {
                let encontradas = buscar_citacoes(&citacoes, &tema);
                println!("citações sobre {tema:?}: {}", encontradas.len());
                for c in encontradas {
                    println!("  “{}” — {} · {} [{}]", c.texto, c.autor, c.obra, c.tema);
                }
            } else {
                println!(
                    "citações anotadas: {} ({})",
                    analise.citacoes.len(),
                    analise
                        .citacoes_por_tema
                        .iter()
                        .map(|(t, n)| format!("{t} {n}"))
                        .collect::<Vec<_>>()
                        .join(" · ")
                );
            }
            ExitCode::SUCCESS
        }
        outro => erro(&format!("comando desconhecido: {outro} (tente --help)")),
    }
}
