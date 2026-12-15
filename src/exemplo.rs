//! Demonstração determinística e offline: biblioteca fictícia completa
//! (obras, autores, ideias e anotações inventados para a demo) analisada
//! na data fixa de referência. Nenhuma citação real é reproduzida — os
//! textos são anotações fictícias do leitor, como as que o usuário
//! registra no próprio arquivo.

use crate::json;
use crate::nucleo::{analisar, biblioteca_do_json, HOJE_DEMO};

pub const BIBLIOTECA_JSON: &str = include_str!("../exemplo/biblioteca.json");

pub fn demo_json() -> String {
    let valor = json::analisar(BIBLIOTECA_JSON).expect("exemplo válido");
    let (leituras, ideias, debates, citacoes, _) =
        biblioteca_do_json(&valor).expect("biblioteca da demo");
    analisar(&leituras, &ideias, &debates, &citacoes, HOJE_DEMO)
        .expect("análise da demo")
        .json()
}
