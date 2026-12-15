use ara596::exemplo::{demo_json, BIBLIOTECA_JSON};
use ara596::grafico::grafico_svg;
use ara596::json;
use ara596::nucleo::{
    analisar, biblioteca_do_json, buscar_citacoes, dias_desde_epoch, normalizar, somar_dias,
    Citacao, Debate, Ideia, Leitura, HOJE_DEMO,
};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

fn biblioteca_demo() -> (Vec<Leitura>, Vec<Ideia>, Vec<Debate>, Vec<Citacao>) {
    let (l, i, d, c, _) =
        biblioteca_do_json(&json::analisar(BIBLIOTECA_JSON).unwrap()).unwrap();
    (l, i, d, c)
}

#[test]
fn normaliza_acentos_e_caixa() {
    assert_eq!(normalizar("Ética ÇÃÕ"), "etica cao");
}

#[test]
fn datas_civis_e_soma() {
    assert_eq!(dias_desde_epoch("1970-01-01").unwrap(), 0);
    assert_eq!(somar_dias("2026-12-15", 6).unwrap(), "2026-12-21");
    assert_eq!(somar_dias("2026-12-15", 40).unwrap(), "2027-01-24");
    // ano bissexto
    assert_eq!(somar_dias("2024-02-28", 1).unwrap(), "2024-02-29");
    assert!(dias_desde_epoch("15/12/2026").is_err());
    assert!(dias_desde_epoch("2026-02-30").is_err());
}

#[test]
fn leituras_da_demo_com_previsao() {
    let (l, i, d, c) = biblioteca_demo();
    let a = analisar(&l, &i, &d, &c, HOJE_DEMO).unwrap();
    assert_eq!((a.paginas_lidas, a.paginas_total), (485, 1140));
    assert_eq!(a.pct_geral, 42.5);
    assert_eq!(a.leituras_concluidas, 1);

    let farol = &a.leituras[0];
    assert_eq!(farol.pct, 62.5);
    assert_eq!(farol.restantes, 120);
    assert_eq!(farol.status, "em andamento");
    assert_eq!(farol.dias_restantes, Some(6)); // 120 páginas a 20/dia
    assert_eq!(farol.previsao_termino.as_deref(), Some("2026-12-21"));

    let tratado = &a.leituras[1];
    assert_eq!(tratado.status, "concluída");
    assert_eq!(tratado.pct, 100.0);
    assert_eq!(tratado.dias_restantes, Some(0));

    let cartas = &a.leituras[2];
    assert_eq!(cartas.pct, 25.0);
    assert_eq!(cartas.dias_restantes, Some(15)); // 135 a 9/dia
    assert_eq!(cartas.previsao_termino.as_deref(), Some("2026-12-30"));

    let cidade = &a.leituras[3];
    assert_eq!(cidade.status, "não iniciada");
    assert_eq!(cidade.dias_restantes, Some(40));
    assert_eq!(cidade.previsao_termino.as_deref(), Some("2027-01-24"));
}

#[test]
fn previsao_arredonda_para_cima_e_sem_ritmo_nao_inventa() {
    let leituras = vec![
        Leitura {
            titulo: "X".into(),
            autor: "Y".into(),
            paginas_total: 100,
            paginas_lidas: 95,
            paginas_por_dia: 2.0, // 5 restantes -> 3 dias (teto)
        },
        Leitura {
            titulo: "Z".into(),
            autor: "Y".into(),
            paginas_total: 100,
            paginas_lidas: 10,
            paginas_por_dia: 0.0,
        },
    ];
    let a = analisar(&leituras, &[], &[], &[], HOJE_DEMO).unwrap();
    assert_eq!(a.leituras[0].dias_restantes, Some(3));
    assert_eq!(a.leituras[0].previsao_termino.as_deref(), Some("2026-12-18"));
    assert_eq!(a.leituras[1].dias_restantes, None);
    assert_eq!(a.leituras[1].previsao_termino, None);
}

#[test]
fn leitura_invalida_e_erro() {
    let leituras = vec![Leitura {
        titulo: "X".into(),
        autor: "Y".into(),
        paginas_total: 100,
        paginas_lidas: 101,
        paginas_por_dia: 5.0,
    }];
    assert!(analisar(&leituras, &[], &[], &[], HOJE_DEMO).is_err());
    let ideias = vec![Ideia {
        titulo: "t".into(),
        tema: "ética".into(),
        estado: "voando".into(),
    }];
    assert!(analisar(&[], &ideias, &[], &[], HOJE_DEMO).is_err());
}

#[test]
fn ideias_por_estado_e_tema() {
    let (l, i, d, c) = biblioteca_demo();
    let a = analisar(&l, &i, &d, &c, HOJE_DEMO).unwrap();
    assert_eq!(
        a.ideias_por_estado,
        vec![
            ("semente".to_string(), 2),
            ("germinando".to_string(), 1),
            ("madura".to_string(), 1),
            ("arquivada".to_string(), 1),
        ]
    );
    assert_eq!(a.ideias_por_tema[0], ("ética".to_string(), 2));
}

#[test]
fn debates_proximos_ordenados_e_passados_fora() {
    let (l, i, d, c) = biblioteca_demo();
    let a = analisar(&l, &i, &d, &c, HOJE_DEMO).unwrap();
    assert_eq!(a.debates_passados, 1);
    let dias: Vec<i64> = a.debates_proximos.iter().map(|x| x.dias_ate).collect();
    assert_eq!(dias, vec![3, 7, 25]);
    assert_eq!(a.debates_proximos[0].tema, "O que devemos uns aos outros?");
    // debate no próprio dia de referência conta como próximo (0 dias)
    let hoje_debate = vec![Debate {
        tema: "Hoje".into(),
        data: HOJE_DEMO.into(),
        participantes: vec![],
    }];
    let a2 = analisar(&[], &[], &hoje_debate, &[], HOJE_DEMO).unwrap();
    assert_eq!(a2.debates_proximos[0].dias_ate, 0);
}

#[test]
fn busca_de_citacoes_por_tema_sem_acento() {
    let (_, _, _, c) = biblioteca_demo();
    assert_eq!(buscar_citacoes(&c, "etica").len(), 2);
    assert_eq!(buscar_citacoes(&c, "ÉTICA").len(), 2);
    assert_eq!(buscar_citacoes(&c, "temp").len(), 1);
    assert_eq!(buscar_citacoes(&c, "astrologia").len(), 0);
    assert_eq!(buscar_citacoes(&c, "").len(), 5);
}

#[test]
fn json_parser_e_escape() {
    let v = json::analisar(r#"{"a":[1,2.5,"xç\n",true,null],"b":{"c":"d"}}"#).unwrap();
    assert_eq!(v.get("b").unwrap().get("c").unwrap().texto(), Some("d"));
    assert_eq!(json::escapar("a\"b\nç"), "\"a\\\"b\\nç\"");
    assert!(json::analisar("{invalido").is_err());
    assert!(biblioteca_do_json(&json::analisar(r#"{"leituras":[{"titulo":"X"}]}"#).unwrap())
        .is_err());
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(demo_json(), demo_json());
    assert!(demo_json().contains("\"pct_geral\":42.5"));
    assert!(demo_json().contains("\"previsao_termino\":\"2026-12-21\""));
    let svg = grafico_svg();
    assert_eq!(svg, grafico_svg());
    let asset = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/grafico.svg"
    ))
    .unwrap();
    assert_eq!(svg, asset);
}

struct Servidor(Child);
impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn requisicao(porta: u16, pedido: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    s.read_to_string(&mut resposta).unwrap();
    resposta
}

fn post(porta: u16, rota: &str, corpo: &str) -> String {
    let pedido = format!(
        "POST {rota} HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        corpo.len(),
        corpo
    );
    requisicao(porta, &pedido)
}

#[test]
fn servidor_health_demo_pagina_e_posts() {
    let porta = 15960;
    let filho = Command::new(env!("CARGO_BIN_EXE_ara596"))
        .args(["serve", &porta.to_string()])
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let _servidor = Servidor(filho);
    let mut health = String::new();
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            health = requisicao(
                porta,
                "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
            );
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(health.contains("200 OK"), "health: {health}");
    assert!(
        health.contains(&format!(
            "{{\"ok\":true,\"agente\":\"ara596\",\"porta\":{porta}}}"
        )),
        "health: {health}"
    );

    let pagina = requisicao(porta, "GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert!(pagina.contains("biblioteca antiga"));
    assert!(pagina.contains("poltrona"));
    assert!(pagina.contains("caderno de anotações"));

    let demo = requisicao(
        porta,
        "GET /api/demo HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
    );
    assert!(demo.contains("\"pct_geral\":42.5"));

    // POST principal: ritmo dobrado encurta a previsão do Farol
    let corpo = r#"{"hoje":"2026-12-15","leituras":[{"titulo":"Meditações do Farol","autor":"Helena Vasques","paginas_total":320,"paginas_lidas":200,"paginas_por_dia":40}],"ideias":[],"debates":[],"citacoes":[]}"#;
    let resposta = post(porta, "/api/biblioteca", corpo);
    assert!(
        resposta.contains("\"previsao_termino\":\"2026-12-18\""),
        "resposta: {resposta}"
    );

    // busca de citações por tema sem acento
    let corpo = r#"{"tema":"etica","citacoes":[{"texto":"anotação","autor":"A","obra":"O","tema":"ética"},{"texto":"outra","autor":"B","obra":"P","tema":"tempo"}]}"#;
    let resposta = post(porta, "/api/citacoes/busca", corpo);
    assert!(resposta.contains("\"anotação\""), "resposta: {resposta}");
    assert!(!resposta.contains("\"outra\""));

    // entrada inválida vira 400 com erro legível
    let resposta = post(porta, "/api/biblioteca", "{quebrado");
    assert!(resposta.contains("400"), "resposta: {resposta}");
}
