//! Núcleo do ARA 596: leituras e progresso (páginas lidas/total, ritmo,
//! previsão de término), ideias registradas por tema e estado, debates
//! agendados e citações anotadas pelo usuário com busca por tema.
//! Tudo determinístico a partir de uma data de referência informada.

use crate::json::{escapar, lista_textos, Valor};

pub const VERSAO: &str = "1.0.0";
/// Data de referência fixa da demonstração (determinística, offline).
pub const HOJE_DEMO: &str = "2026-12-15";

pub const ESTADOS_IDEIA: [&str; 4] = ["semente", "germinando", "madura", "arquivada"];

// ---------- datas civis (algoritmo de Howard Hinnant) ----------

fn dias_desde_civil(ano: i64, mes: u32, dia: u32) -> i64 {
    let a = if mes <= 2 { ano - 1 } else { ano };
    let era = if a >= 0 { a } else { a - 399 } / 400;
    let yoe = a - era * 400;
    let mp = ((mes + 9) % 12) as i64;
    let doy = (153 * mp + 2) / 5 + dia as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_desde_dias(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let ano = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if mes <= 2 { ano + 1 } else { ano }, mes, dia)
}

fn bissexto(ano: i64) -> bool {
    (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0
}

/// "AAAA-MM-DD" -> dias desde 1970-01-01, com validação de calendário.
pub fn dias_desde_epoch(data: &str) -> Result<i64, String> {
    let partes: Vec<&str> = data.split('-').collect();
    if partes.len() != 3 {
        return Err(format!("data inválida (esperado AAAA-MM-DD): {data}"));
    }
    let ano: i64 = partes[0].parse().map_err(|_| format!("ano inválido: {data}"))?;
    let mes: u32 = partes[1].parse().map_err(|_| format!("mês inválido: {data}"))?;
    let dia: u32 = partes[2].parse().map_err(|_| format!("dia inválido: {data}"))?;
    let dias_no_mes = [31, if bissexto(ano) { 29 } else { 28 }, 31, 30, 31, 30,
                       31, 31, 30, 31, 30, 31];
    if !(1..=12).contains(&mes) || dia == 0 || dia > dias_no_mes[(mes - 1) as usize] {
        return Err(format!("data fora do calendário: {data}"));
    }
    Ok(dias_desde_civil(ano, mes, dia))
}

pub fn somar_dias(data: &str, dias: i64) -> Result<String, String> {
    let (ano, mes, dia) = civil_desde_dias(dias_desde_epoch(data)? + dias);
    Ok(format!("{ano:04}-{mes:02}-{dia:02}"))
}

// ---------- texto ----------

/// Minúsculas sem acentos, para busca por tema tolerante.
pub fn normalizar(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            outro => outro,
        })
        .collect()
}

/// 62.5 -> "62,5" (pt-BR, uma casa).
pub fn fmt1(v: f64) -> String {
    format!("{v:.1}").replace('.', ",")
}

fn arred1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn num_json(v: f64) -> String {
    if v == v.trunc() {
        format!("{}", v as i64)
    } else {
        format!("{v:.1}")
    }
}

// ---------- modelos ----------

#[derive(Debug, Clone, PartialEq)]
pub struct Leitura {
    pub titulo: String,
    pub autor: String,
    pub paginas_total: u32,
    pub paginas_lidas: u32,
    /// Ritmo declarado pelo leitor, em páginas por dia.
    pub paginas_por_dia: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ideia {
    pub titulo: String,
    pub tema: String,
    pub estado: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Debate {
    pub tema: String,
    pub data: String,
    pub participantes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Citacao {
    /// Trecho ou anotação registrada pelo próprio usuário.
    pub texto: String,
    pub autor: String,
    pub obra: String,
    pub tema: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LeituraAnalise {
    pub titulo: String,
    pub autor: String,
    pub paginas_total: u32,
    pub paginas_lidas: u32,
    pub paginas_por_dia: f64,
    pub pct: f64,
    pub restantes: u32,
    /// "não iniciada" | "em andamento" | "concluída"
    pub status: String,
    pub dias_restantes: Option<u32>,
    pub previsao_termino: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DebateProximo {
    pub tema: String,
    pub data: String,
    pub participantes: Vec<String>,
    pub dias_ate: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Analise {
    pub hoje: String,
    pub leituras: Vec<LeituraAnalise>,
    pub paginas_total: u32,
    pub paginas_lidas: u32,
    pub pct_geral: f64,
    pub leituras_concluidas: usize,
    pub ideias: Vec<Ideia>,
    pub ideias_por_estado: Vec<(String, usize)>,
    pub ideias_por_tema: Vec<(String, usize)>,
    pub debates_proximos: Vec<DebateProximo>,
    pub debates_passados: usize,
    pub citacoes: Vec<Citacao>,
    pub citacoes_por_tema: Vec<(String, usize)>,
}

fn contar_por<'a>(chaves: impl Iterator<Item = &'a str>) -> Vec<(String, usize)> {
    let mut contagem: Vec<(String, usize)> = Vec::new();
    for chave in chaves {
        if let Some(par) = contagem.iter_mut().find(|(k, _)| k == chave) {
            par.1 += 1;
        } else {
            contagem.push((chave.to_string(), 1));
        }
    }
    contagem.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    contagem
}

/// Análise completa da biblioteca pessoal numa data de referência.
pub fn analisar(
    leituras: &[Leitura],
    ideias: &[Ideia],
    debates: &[Debate],
    citacoes: &[Citacao],
    hoje: &str,
) -> Result<Analise, String> {
    let hoje_dias = dias_desde_epoch(hoje)?;

    let mut leituras_analise = Vec::new();
    for l in leituras {
        if l.paginas_total == 0 {
            return Err(format!("leitura {:?} com paginas_total zero", l.titulo));
        }
        if l.paginas_lidas > l.paginas_total {
            return Err(format!(
                "leitura {:?}: paginas_lidas ({}) maior que paginas_total ({})",
                l.titulo, l.paginas_lidas, l.paginas_total
            ));
        }
        if l.paginas_por_dia < 0.0 {
            return Err(format!("leitura {:?} com ritmo negativo", l.titulo));
        }
        let restantes = l.paginas_total - l.paginas_lidas;
        let status = if restantes == 0 {
            "concluída"
        } else if l.paginas_lidas == 0 {
            "não iniciada"
        } else {
            "em andamento"
        };
        let (dias_restantes, previsao) = if restantes == 0 {
            (Some(0), Some(hoje.to_string()))
        } else if l.paginas_por_dia > 0.0 {
            let dias = (restantes as f64 / l.paginas_por_dia).ceil() as u32;
            (Some(dias), Some(somar_dias(hoje, dias as i64)?))
        } else {
            (None, None) // sem ritmo declarado, sem previsão inventada
        };
        leituras_analise.push(LeituraAnalise {
            titulo: l.titulo.clone(),
            autor: l.autor.clone(),
            paginas_total: l.paginas_total,
            paginas_lidas: l.paginas_lidas,
            paginas_por_dia: l.paginas_por_dia,
            pct: arred1(100.0 * l.paginas_lidas as f64 / l.paginas_total as f64),
            restantes,
            status: status.to_string(),
            dias_restantes,
            previsao_termino: previsao,
        });
    }

    for ideia in ideias {
        if !ESTADOS_IDEIA.contains(&ideia.estado.as_str()) {
            return Err(format!(
                "ideia {:?} com estado desconhecido {:?} (use: {})",
                ideia.titulo,
                ideia.estado,
                ESTADOS_IDEIA.join(", ")
            ));
        }
    }

    let mut proximos = Vec::new();
    let mut passados = 0usize;
    for d in debates {
        let dias_ate = dias_desde_epoch(&d.data)? - hoje_dias;
        if dias_ate >= 0 {
            proximos.push(DebateProximo {
                tema: d.tema.clone(),
                data: d.data.clone(),
                participantes: d.participantes.clone(),
                dias_ate,
            });
        } else {
            passados += 1;
        }
    }
    proximos.sort_by(|a, b| a.dias_ate.cmp(&b.dias_ate).then(a.tema.cmp(&b.tema)));

    let paginas_total: u32 = leituras.iter().map(|l| l.paginas_total).sum();
    let paginas_lidas: u32 = leituras.iter().map(|l| l.paginas_lidas).sum();
    let pct_geral = if paginas_total > 0 {
        arred1(100.0 * paginas_lidas as f64 / paginas_total as f64)
    } else {
        0.0
    };

    Ok(Analise {
        hoje: hoje.to_string(),
        leituras_concluidas: leituras_analise
            .iter()
            .filter(|l| l.status == "concluída")
            .count(),
        leituras: leituras_analise,
        paginas_total,
        paginas_lidas,
        pct_geral,
        ideias: ideias.to_vec(),
        ideias_por_estado: ESTADOS_IDEIA
            .iter()
            .map(|e| {
                (
                    e.to_string(),
                    ideias.iter().filter(|i| &i.estado == e).count(),
                )
            })
            .collect(),
        ideias_por_tema: contar_por(ideias.iter().map(|i| i.tema.as_str())),
        debates_proximos: proximos,
        debates_passados: passados,
        citacoes: citacoes.to_vec(),
        citacoes_por_tema: contar_por(citacoes.iter().map(|c| c.tema.as_str())),
    })
}

/// Busca citações/anotações por tema (sem acento, sem caixa; trecho basta).
pub fn buscar_citacoes<'a>(citacoes: &'a [Citacao], tema: &str) -> Vec<&'a Citacao> {
    let alvo = normalizar(tema.trim());
    if alvo.is_empty() {
        return citacoes.iter().collect();
    }
    citacoes
        .iter()
        .filter(|c| normalizar(&c.tema).contains(&alvo))
        .collect()
}

// ---------- entrada JSON ----------

fn texto_obrigatorio(v: &Valor, chave: &str, contexto: &str) -> Result<String, String> {
    v.get(chave)
        .and_then(|x| x.texto())
        .map(str::to_string)
        .ok_or_else(|| format!("{contexto}: campo de texto {chave:?} ausente"))
}

fn numero_obrigatorio(v: &Valor, chave: &str, contexto: &str) -> Result<f64, String> {
    v.get(chave)
        .and_then(|x| x.numero())
        .ok_or_else(|| format!("{contexto}: campo numérico {chave:?} ausente"))
}

/// Lê o arquivo da biblioteca:
/// {"hoje": "...", "leituras": [...], "ideias": [...],
///  "debates": [...], "citacoes": [...]}
/// Devolve (leituras, ideias, debates, citações, hoje informado).
pub fn biblioteca_do_json(
    v: &Valor,
) -> Result<(Vec<Leitura>, Vec<Ideia>, Vec<Debate>, Vec<Citacao>, Option<String>), String> {
    let lista = |chave: &str| -> Result<Vec<Valor>, String> {
        match v.get(chave) {
            None => Ok(Vec::new()),
            Some(x) => x
                .lista()
                .map(|l| l.to_vec())
                .ok_or_else(|| format!("campo {chave:?} precisa ser uma lista")),
        }
    };

    let mut leituras = Vec::new();
    for item in lista("leituras")? {
        leituras.push(Leitura {
            titulo: texto_obrigatorio(&item, "titulo", "leitura")?,
            autor: texto_obrigatorio(&item, "autor", "leitura")?,
            paginas_total: numero_obrigatorio(&item, "paginas_total", "leitura")? as u32,
            paginas_lidas: numero_obrigatorio(&item, "paginas_lidas", "leitura")? as u32,
            paginas_por_dia: item
                .get("paginas_por_dia")
                .and_then(|x| x.numero())
                .unwrap_or(0.0),
        });
    }
    let mut ideias = Vec::new();
    for item in lista("ideias")? {
        ideias.push(Ideia {
            titulo: texto_obrigatorio(&item, "titulo", "ideia")?,
            tema: texto_obrigatorio(&item, "tema", "ideia")?,
            estado: texto_obrigatorio(&item, "estado", "ideia")?,
        });
    }
    let mut debates = Vec::new();
    for item in lista("debates")? {
        debates.push(Debate {
            tema: texto_obrigatorio(&item, "tema", "debate")?,
            data: texto_obrigatorio(&item, "data", "debate")?,
            participantes: item
                .get("participantes")
                .map(|p| p.textos())
                .unwrap_or_default(),
        });
    }
    let mut citacoes = Vec::new();
    for item in lista("citacoes")? {
        citacoes.push(Citacao {
            texto: texto_obrigatorio(&item, "texto", "citação")?,
            autor: texto_obrigatorio(&item, "autor", "citação")?,
            obra: texto_obrigatorio(&item, "obra", "citação")?,
            tema: texto_obrigatorio(&item, "tema", "citação")?,
        });
    }
    let hoje = v.get("hoje").and_then(|x| x.texto()).map(str::to_string);
    Ok((leituras, ideias, debates, citacoes, hoje))
}

// ---------- saída JSON ----------

fn pares_json(pares: &[(String, usize)]) -> String {
    let partes: Vec<String> = pares
        .iter()
        .map(|(k, n)| format!("{{\"nome\":{},\"quantidade\":{n}}}", escapar(k)))
        .collect();
    format!("[{}]", partes.join(","))
}

impl Analise {
    pub fn json(&self) -> String {
        let leituras: Vec<String> = self
            .leituras
            .iter()
            .map(|l| {
                let dias = l
                    .dias_restantes
                    .map(|d| d.to_string())
                    .unwrap_or_else(|| "null".into());
                let previsao = l
                    .previsao_termino
                    .as_ref()
                    .map(|p| escapar(p))
                    .unwrap_or_else(|| "null".into());
                format!(
                    "{{\"titulo\":{},\"autor\":{},\"paginas_total\":{},\
                     \"paginas_lidas\":{},\"paginas_por_dia\":{},\"pct\":{},\
                     \"restantes\":{},\"status\":{},\"dias_restantes\":{dias},\
                     \"previsao_termino\":{previsao}}}",
                    escapar(&l.titulo),
                    escapar(&l.autor),
                    l.paginas_total,
                    l.paginas_lidas,
                    num_json(l.paginas_por_dia),
                    num_json(l.pct),
                    l.restantes,
                    escapar(&l.status),
                )
            })
            .collect();
        let ideias: Vec<String> = self
            .ideias
            .iter()
            .map(|i| {
                format!(
                    "{{\"titulo\":{},\"tema\":{},\"estado\":{}}}",
                    escapar(&i.titulo),
                    escapar(&i.tema),
                    escapar(&i.estado)
                )
            })
            .collect();
        let debates: Vec<String> = self
            .debates_proximos
            .iter()
            .map(|d| {
                format!(
                    "{{\"tema\":{},\"data\":{},\"participantes\":{},\"dias_ate\":{}}}",
                    escapar(&d.tema),
                    escapar(&d.data),
                    lista_textos(&d.participantes),
                    d.dias_ate
                )
            })
            .collect();
        let citacoes: Vec<String> = self
            .citacoes
            .iter()
            .map(|c| citacao_json(c))
            .collect();
        format!(
            "{{\"agente\":\"ara596\",\"versao\":{},\"hoje\":{},\
             \"leituras\":[{}],\"paginas_total\":{},\"paginas_lidas\":{},\
             \"pct_geral\":{},\"leituras_concluidas\":{},\
             \"ideias\":[{}],\"ideias_por_estado\":{},\"ideias_por_tema\":{},\
             \"debates_proximos\":[{}],\"debates_passados\":{},\
             \"citacoes\":[{}],\"citacoes_por_tema\":{}}}",
            escapar(VERSAO),
            escapar(&self.hoje),
            leituras.join(","),
            self.paginas_total,
            self.paginas_lidas,
            num_json(self.pct_geral),
            self.leituras_concluidas,
            ideias.join(","),
            pares_json(&self.ideias_por_estado),
            pares_json(&self.ideias_por_tema),
            debates.join(","),
            self.debates_passados,
            citacoes.join(","),
            pares_json(&self.citacoes_por_tema),
        )
    }
}

pub fn citacao_json(c: &Citacao) -> String {
    format!(
        "{{\"texto\":{},\"autor\":{},\"obra\":{},\"tema\":{}}}",
        escapar(&c.texto),
        escapar(&c.autor),
        escapar(&c.obra),
        escapar(&c.tema)
    )
}
