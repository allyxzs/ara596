//! Gráfico SVG do progresso das leituras da demo, gerado pelo próprio
//! código do agente (determinístico byte a byte): cada leitura é uma
//! lombada na estante, preenchida até onde o marcador de página chegou.

use crate::json;
use crate::nucleo::{analisar, biblioteca_do_json, fmt1, HOJE_DEMO};

fn escapar_xml(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn grafico_svg() -> String {
    let valor = json::analisar(crate::exemplo::BIBLIOTECA_JSON).expect("exemplo válido");
    let (leituras, ideias, debates, citacoes, _) =
        biblioteca_do_json(&valor).expect("biblioteca da demo");
    let analise =
        analisar(&leituras, &ideias, &debates, &citacoes, HOJE_DEMO).expect("análise da demo");
    let cores = ["#5d2f28", "#274435", "#2e3a5c", "#6b4a1f", "#4a2c4f"];
    let altura = 150 + analise.leituras.len() * 54;
    let mut svg = String::new();
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"{altura}\" \
         viewBox=\"0 0 820 {altura}\">\n"
    ));
    svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#2a1c12\"/>\n");
    svg.push_str(
        "<text x=\"410\" y=\"36\" text-anchor=\"middle\" font-family=\"Georgia,serif\" \
         font-size=\"22\" fill=\"#e8d5ae\">ARA 596 Filosofia &amp; Reflexão — \
         progresso das leituras</text>\n",
    );
    svg.push_str(&format!(
        "<text x=\"410\" y=\"58\" text-anchor=\"middle\" font-family=\"Georgia,serif\" \
         font-size=\"13\" fill=\"#c9ab7c\">{} de {} páginas lidas ({}%) · referência {} · \
         gerado pelo próprio código</text>\n",
        analise.paginas_lidas,
        analise.paginas_total,
        fmt1(analise.pct_geral),
        analise.hoje
    ));
    for (i, leitura) in analise.leituras.iter().enumerate() {
        let y = 84 + i * 54;
        let cor = cores[i % cores.len()];
        let largura = 420.0 * leitura.pct / 100.0;
        svg.push_str(&format!(
            "<text x=\"262\" y=\"{}\" text-anchor=\"end\" font-family=\"Georgia,serif\" \
             font-size=\"15\" fill=\"#e8d5ae\">{}</text>\n",
            y + 21,
            escapar_xml(&leitura.titulo)
        ));
        // lombada vazia (o livro inteiro) + parte já lida em couro colorido
        svg.push_str(&format!(
            "<rect x=\"274\" y=\"{y}\" width=\"420\" height=\"30\" fill=\"#453122\" \
             stroke=\"#c9ab7c\" stroke-width=\"1\"/>\n"
        ));
        if largura > 0.0 {
            svg.push_str(&format!(
                "<rect x=\"274\" y=\"{y}\" width=\"{largura:.1}\" height=\"30\" fill=\"{cor}\"/>\n"
            ));
        }
        svg.push_str(&format!(
            "<text x=\"706\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"15\" \
             font-weight=\"bold\" fill=\"#e8d5ae\">{}%</text>\n",
            y + 21,
            fmt1(leitura.pct)
        ));
        let detalhe = match &leitura.previsao_termino {
            Some(data) if leitura.status != "concluída" => {
                format!("{} · término previsto em {data}", leitura.status)
            }
            _ => leitura.status.clone(),
        };
        svg.push_str(&format!(
            "<text x=\"274\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"12\" \
             fill=\"#c9ab7c\">{} — {}/{} páginas · {}</text>\n",
            y + 46,
            escapar_xml(&leitura.autor),
            leitura.paginas_lidas,
            leitura.paginas_total,
            escapar_xml(&detalhe)
        ));
    }
    svg.push_str(&format!(
        "<text x=\"410\" y=\"{}\" text-anchor=\"middle\" font-family=\"Georgia,serif\" \
         font-size=\"12\" fill=\"#c9ab7c\">a parte colorida da lombada é o que já foi lido; \
         a previsão usa o ritmo declarado</text>\n",
        altura - 14
    ));
    svg.push_str("</svg>\n");
    svg
}
