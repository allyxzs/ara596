//! UI-objeto do ARA 596: uma biblioteca antiga — estantes de madeira
//! escura com lombadas douradas à esquerda, poltrona de couro com
//! capitonê sob a luminária e, à direita, o caderno de anotações aberto
//! sobre a mesinha, onde leituras, ideias, debates e citações aparecem
//! escritos à mão. Servidor HTTP mínimo só com stdlib, só em 127.0.0.1.

use std::io::{Read, Write};
use std::net::TcpListener;

use crate::exemplo::demo_json;
use crate::json::{self, escapar};
use crate::nucleo::{analisar, biblioteca_do_json, buscar_citacoes, citacao_json, HOJE_DEMO};

pub const PORTA_PADRAO: u16 = 5960;

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 596 — Filosofia &amp; Reflexão · biblioteca antiga</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Georgia,'Times New Roman',serif;
background:radial-gradient(ellipse at 78% 12%,#5a4028,#241608 72%);color:#2e2013;
min-height:100vh;padding:22px 14px 36px}
.placa{max-width:1060px;margin:0 auto 16px;text-align:center;
background:linear-gradient(#8a6a34,#6e5226);border:3px solid #4a3614;
border-radius:8px;padding:10px 16px;box-shadow:0 6px 18px rgba(0,0,0,.55),
inset 0 1px 0 #d9b878}
.placa h1{margin:0;font-size:27px;letter-spacing:2px;color:#f7ead0;
text-shadow:0 2px 2px rgba(0,0,0,.6);font-variant:small-caps}
.placa p{margin:3px 0 0;color:#ecd9ac;font-style:italic;font-size:14px}
.sala{max-width:1060px;margin:0 auto;display:grid;
grid-template-columns:300px 1fr;gap:18px;align-items:start}
@media(max-width:820px){.sala{grid-template-columns:1fr}}
/* estante de madeira */
.estante{background:linear-gradient(90deg,#3a2413,#4c2f18 12%,#4c2f18 88%,#33200f);
border:6px solid #2a180a;border-radius:4px;padding:14px 14px 6px;
box-shadow:0 16px 34px rgba(0,0,0,.6),inset 0 0 40px rgba(0,0,0,.5)}
.prateleira{display:flex;align-items:flex-end;gap:3px;min-height:148px;
border-bottom:12px solid #2a180a;padding:0 4px;
box-shadow:0 8px 10px -6px rgba(0,0,0,.8)}
.lombada{flex:1;border:none;cursor:pointer;padding:8px 0 6px;border-radius:3px 3px 0 0;
color:#e8cf96;font-family:Georgia,serif;writing-mode:vertical-rl;
font-size:12px;letter-spacing:1px;box-shadow:inset -4px 0 6px rgba(0,0,0,.45),
inset 3px 0 4px rgba(255,235,190,.18);position:relative}
.lombada:hover{filter:brightness(1.25)}
.lombada.sel{outline:2px solid #e8cf96;outline-offset:-2px;filter:brightness(1.3)}
.lombada .fio{display:block;height:3px;background:#c9a24d;margin:5px 3px}
.vaso{align-self:flex-end;font-size:30px;padding-bottom:2px}
/* poltrona de couro */
.canto{margin-top:14px;position:relative;height:190px}
.luminaria{position:absolute;right:16px;top:-6px;text-align:center}
.luminaria .cupula{width:74px;height:42px;margin:0 auto;
background:linear-gradient(#2f5d46,#1d3d2d);border-radius:38px 38px 6px 6px;
border:2px solid #12261b;box-shadow:0 14px 34px 8px rgba(255,196,92,.35)}
.luminaria .haste{width:6px;height:104px;background:#8a6a34;margin:0 auto}
.luminaria .base{width:52px;height:10px;background:#6e5226;border-radius:6px;margin:0 auto}
.poltrona{position:absolute;left:8px;bottom:0;width:196px}
.poltrona .encosto{height:112px;background:radial-gradient(circle at 25% 30%,#7a3b26,#542613 70%);
border:4px solid #3c1a0c;border-radius:44px 44px 14px 14px;position:relative;
box-shadow:inset 0 0 26px rgba(0,0,0,.55)}
.poltrona .botao{position:absolute;width:9px;height:9px;border-radius:50%;
background:#2c1206;box-shadow:inset 0 2px 3px #000,0 1px 1px rgba(255,210,160,.35)}
.poltrona .assento{height:38px;background:linear-gradient(#8a4630,#5f2c18);
border:4px solid #3c1a0c;border-radius:12px;margin:-16px 14px 0;position:relative;z-index:2}
.poltrona .braco{position:absolute;bottom:22px;width:40px;height:76px;z-index:3;
background:radial-gradient(circle at 50% 18%,#8a4630,#542613 75%);
border:4px solid #3c1a0c;border-radius:20px 20px 12px 12px}
.poltrona .braco.esq{left:-8px}.poltrona .braco.dir{right:-8px}
.poltrona .pes{display:flex;justify-content:space-between;padding:0 22px}
.poltrona .pes i{width:12px;height:20px;background:#2a180a;display:block}
/* caderno aberto */
.caderno{background:linear-gradient(90deg,#f3e8cd,#fff8e6 8%,#fff8e6 92%,#efe0bd);
border:3px solid #6e5226;border-radius:6px 14px 14px 6px;
box-shadow:0 18px 38px rgba(0,0,0,.6);padding:0 0 18px;overflow:hidden}
.caderno .capa{background:#542613;color:#e8cf96;padding:9px 20px;
font-variant:small-caps;letter-spacing:3px;font-size:14px;
display:flex;justify-content:space-between}
.marcadores{display:flex;gap:6px;padding:12px 20px 0;flex-wrap:wrap}
.marcador{font:inherit;font-size:14px;cursor:pointer;padding:6px 14px 9px;
border:2px solid #b39b62;border-bottom:none;border-radius:8px 8px 0 0;
background:#e9d9ae;color:#5d4429}
.marcador.ativo{background:#fff8e6;font-weight:bold;transform:translateY(2px)}
.pagina{margin:0 20px;border:2px solid #b39b62;border-radius:3px;min-height:430px;
padding:20px 24px 20px 52px;position:relative;
background:repeating-linear-gradient(#fff8e6 0 27px,#e3d3a8 27px 28px)}
.pagina:before{content:"";position:absolute;top:0;bottom:0;left:36px;
border-left:2px solid #d9a08a}
.pagina h2{margin:2px 0 10px;font-variant:small-caps;letter-spacing:2px;
font-size:20px;color:#542613}
.linha{display:flex;justify-content:space-between;gap:14px;
border-bottom:1px dashed #c9b586;padding:5px 2px;font-size:15px}
.barra{background:#e9d9ae;border:1px solid #b39b62;height:16px;border-radius:8px;
overflow:hidden;flex:1;min-width:90px}.barra i{display:block;height:100%;background:#5d2f28}
.livro{display:flex;align-items:center;gap:12px;padding:7px 0;
border-bottom:1px dashed #c9b586}.livro .quem{width:230px}.livro b{width:58px;text-align:right}
.estado{font-variant:small-caps;letter-spacing:1px;padding:1px 9px;border-radius:10px;
border:2px solid #8a6a34;background:#f3e8cd;font-size:13px;white-space:nowrap}
.estado.madura{background:#274435;color:#e8f2e4;border-color:#274435}
.estado.germinando{background:#7d8c3f;color:#fff;border-color:#5c682c}
.estado.arquivada{opacity:.55}
.cartao{border-left:4px solid #c9a24d;background:rgba(255,255,255,.5);
padding:8px 14px;margin:10px 0;font-style:italic}
.cartao small{display:block;font-style:normal;color:#7a5c33;margin-top:4px}
input[type=text]{font:inherit;font-size:15px;padding:7px 12px;width:240px;
border:2px solid #b39b62;border-radius:16px;background:#fffdf4}
input[type=range]{accent-color:#5d2f28;width:190px;vertical-align:middle}
button.acao{font:inherit;font-size:14px;padding:7px 16px;cursor:pointer;
background:#542613;color:#e8cf96;border:2px solid #3c1a0c;border-radius:16px}
.rodape{text-align:center;color:#c9ab7c;margin-top:18px;font-size:13px;font-style:italic}
.oculta{display:none}
</style></head><body>
<div class="placa"><h1>ARA 596 · Filosofia &amp; Reflexão</h1>
<p>leituras, debates e diário de ideias — sua biblioteca antiga, 100% local</p></div>
<div class="sala">
  <div>
    <div class="estante" id="estante"><div class="prateleira" id="prateleira1"></div>
    <div class="prateleira" id="prateleira2"></div></div>
    <div class="canto">
      <div class="poltrona"><div class="encosto" id="capitone"></div>
      <div class="braco esq"></div><div class="braco dir"></div>
      <div class="assento"></div><div class="pes"><i></i><i></i></div></div>
      <div class="luminaria"><div class="cupula"></div><div class="haste"></div>
      <div class="base"></div></div>
    </div>
  </div>
  <div class="caderno">
    <div class="capa"><span>caderno de anotações</span><span id="hoje"></span></div>
    <div class="marcadores" id="marcadores"></div>
    <div class="pagina" id="pagina">acendendo a luminária…</div>
  </div>
</div>
<p class="rodape">nenhuma nuvem nesta sala: os livros, as ideias e as anotações
ficam nesta máquina</p>
<script>
let dados=null, marcador="Estante", livroSel=0;
const $=id=>document.getElementById(id);
const esc=s=>String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");
const pct=v=>String(v).replace(".",",")+"%";
const CORES=["#5d2f28","#274435","#2e3a5c","#6b4a1f","#4a2c4f","#704214"];
async function carregar(){
  dados=await (await fetch("/api/demo")).json();
  $("hoje").textContent="referência: "+dados.hoje;
  montarEstante(); montarMarcadores(); mostrar();
  $("capitone").innerHTML=[18,38,58,78].map(y=>[22,50,78].map(x=>
    `<span class="botao" style="left:${x}%;top:${y}%"></span>`).join("")).join("");
}
function montarEstante(){
  const metade=Math.ceil(dados.leituras.length/2);
  const prateleiras=[dados.leituras.slice(0,metade),dados.leituras.slice(metade)];
  prateleiras.forEach((livros,p)=>{
    $("prateleira"+(p+1)).innerHTML=livros.map((l,i)=>{
      const idx=p*metade+i, altura=104+((idx*37)%38);
      return `<button class="lombada ${idx===livroSel?"sel":""}" data-livro="${idx}"
        style="background:${CORES[idx%CORES.length]};height:${altura}px"
        title="${esc(l.titulo)} — ${esc(l.autor)}">
        <span class="fio"></span>${esc(l.titulo)}<span class="fio"></span></button>`;
    }).join("")+(p===1?'<span class="vaso">🏺</span>':"");
  });
  document.querySelectorAll(".lombada").forEach(b=>b.onclick=()=>{
    livroSel=+b.dataset.livro; marcador="Estante";
    montarEstante(); montarMarcadores(); mostrar();});
}
function montarMarcadores(){
  $("marcadores").innerHTML=["Estante","Caderno de ideias","Debates","Citações"]
    .map(m=>`<button class="marcador ${m===marcador?"ativo":""}" data-m="${m}">${m}</button>`)
    .join("");
  document.querySelectorAll(".marcador").forEach(b=>b.onclick=()=>{
    marcador=b.dataset.m; montarMarcadores(); mostrar();});
}
function mostrar(){
  if(marcador==="Estante") paginaEstante();
  else if(marcador==="Caderno de ideias") paginaIdeias();
  else if(marcador==="Debates") paginaDebates();
  else paginaCitacoes(dados.citacoes,"");
}
function paginaEstante(){
  const l=dados.leituras[livroSel];
  $("pagina").innerHTML=`<h2>Na poltrona agora</h2>
  <p style="font-size:19px;margin:4px 0"><b>${esc(l.titulo)}</b><br>
  <i>${esc(l.autor)}</i> · <span class="estado">${esc(l.status)}</span></p>
  <div class="livro"><span class="quem">${l.paginas_lidas}/${l.paginas_total} páginas</span>
    <span class="barra"><i style="width:${l.pct}%"></i></span><b>${pct(l.pct)}</b></div>
  <div class="linha"><span>restam</span><b>${l.restantes} páginas</b></div>
  <div class="linha"><span>ritmo declarado</span><b>${String(l.paginas_por_dia).replace(".",",")} pág/dia</b></div>
  <div class="linha"><span>término previsto</span>
    <b>${l.previsao_termino?esc(l.previsao_termino)+(l.dias_restantes?` (em ${l.dias_restantes} dias)`:""):"sem ritmo, sem previsão"}</b></div>
  <h2 style="margin-top:18px">E se eu ler mais rápido?</h2>
  <p><label>páginas por dia: <b id="ritmo-valor">${l.paginas_por_dia}</b>
    <input type="range" id="ritmo" min="1" max="60" value="${Math.max(1,l.paginas_por_dia)}"></label>
    <button class="acao" id="recalcular">Recalcular nesta máquina</button></p>
  <p id="nova-previsao"></p>
  <h2 style="margin-top:18px">A estante inteira</h2>
  <div class="linha"><span>progresso geral</span>
    <b>${dados.paginas_lidas}/${dados.paginas_total} páginas (${pct(dados.pct_geral)})</b></div>
  <div class="linha"><span>leituras concluídas</span><b>${dados.leituras_concluidas} de ${dados.leituras.length}</b></div>
  ${dados.leituras.map((x,i)=>`<div class="livro"><span class="quem">${esc(x.titulo)}<br>
    <small>${esc(x.status)}${x.previsao_termino&&x.status!=="concluída"?" · até "+esc(x.previsao_termino):""}</small></span>
    <span class="barra"><i style="width:${x.pct}%;background:${CORES[i%CORES.length]}"></i></span>
    <b>${pct(x.pct)}</b></div>`).join("")}
  <p><small>Toque numa lombada da estante para trazer o livro à poltrona.</small></p>`;
  $("ritmo").oninput=e=>$("ritmo-valor").textContent=e.target.value;
  $("recalcular").onclick=async()=>{
    const copia=JSON.parse(JSON.stringify(entradaAtual()));
    copia.leituras[livroSel].paginas_por_dia=+$("ritmo").value;
    const r=await (await fetch("/api/biblioteca",{method:"POST",
      headers:{"Content-Type":"application/json"},body:JSON.stringify(copia)})).json();
    const novo=r.leituras[livroSel];
    $("nova-previsao").innerHTML=`✎ a ${$("ritmo").value} pág/dia, <b>${esc(novo.titulo)}</b>
      termina em <b>${esc(novo.previsao_termino||"—")}</b> (${novo.dias_restantes} dias).`;
  };
}
function entradaAtual(){
  return {hoje:dados.hoje,
    leituras:dados.leituras.map(l=>({titulo:l.titulo,autor:l.autor,
      paginas_total:l.paginas_total,paginas_lidas:l.paginas_lidas,
      paginas_por_dia:l.paginas_por_dia})),
    ideias:dados.ideias,
    debates:dados.debates_proximos.map(d=>({tema:d.tema,data:d.data,participantes:d.participantes})),
    citacoes:dados.citacoes};
}
function paginaIdeias(){
  $("pagina").innerHTML=`<h2>Diário de ideias</h2>
  <div class="linha"><span>por estado</span><b>${dados.ideias_por_estado
    .map(e=>e.nome+" "+e.quantidade).join(" · ")}</b></div>
  <div class="linha"><span>por tema</span><b>${dados.ideias_por_tema
    .map(e=>e.nome+" "+e.quantidade).join(" · ")}</b></div>
  ${dados.ideias.map(i=>`<div class="linha"><span>✎ ${esc(i.titulo)}<br>
    <small>tema: ${esc(i.tema)}</small></span>
    <span class="estado ${esc(i.estado)}">${esc(i.estado)}</span></div>`).join("")}
  <p><small>semente → germinando → madura (ou arquivada, sem culpa).</small></p>`;
}
function paginaDebates(){
  $("pagina").innerHTML=`<h2>Debates na agenda da sala</h2>
  ${dados.debates_proximos.map(d=>`<div class="linha"><span>🗣 ${esc(d.tema)}<br>
    <small>com ${d.participantes.map(esc).join(", ")}</small></span>
    <b>${esc(d.data)}<br><small>${d.dias_ate===0?"é hoje!":"em "+d.dias_ate+" dia(s)"}</small></b></div>`).join("")}
  <div class="linha"><span>debates já realizados</span><b>${dados.debates_passados}</b></div>`;
}
function paginaCitacoes(lista, tema){
  $("pagina").innerHTML=`<h2>Citações e anotações</h2>
  <p><input type="text" id="busca" placeholder="buscar por tema (ex.: ética)"
    value="${esc(tema)}"> <button class="acao" id="buscar">Buscar no caderno</button></p>
  <div class="linha"><span>temas anotados</span><b>${dados.citacoes_por_tema
    .map(e=>e.nome+" "+e.quantidade).join(" · ")}</b></div>
  ${lista.length?lista.map(c=>`<div class="cartao">“${esc(c.texto)}”
    <small>${esc(c.autor)} · ${esc(c.obra)} · tema: ${esc(c.tema)}</small></div>`).join("")
    :"<p>nenhuma anotação com esse tema — o caderno aguarda.</p>"}`;
  $("buscar").onclick=async()=>{
    const t=$("busca").value;
    const r=await (await fetch("/api/citacoes/busca",{method:"POST",
      headers:{"Content-Type":"application/json"},
      body:JSON.stringify({citacoes:dados.citacoes,tema:t})})).json();
    paginaCitacoes(r.encontradas,t);
  };
}
carregar();
</script></body></html>
"##;

fn responder(stream: &mut std::net::TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = if codigo == 200 {
        "200 OK"
    } else if codigo == 404 {
        "404 Not Found"
    } else {
        "400 Bad Request"
    };
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn erro_json(stream: &mut std::net::TcpStream, mensagem: &str) {
    responder(
        stream,
        400,
        "application/json; charset=utf-8",
        &format!("{{\"erro\":{}}}", escapar(mensagem)),
    );
}

fn tratar(mut stream: std::net::TcpStream, porta: u16) {
    let mut buf = Vec::new();
    let mut pedaco = [0u8; 8192];
    let mut corpo_inicio = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&pedaco[..n]);
                if corpo_inicio.is_none() {
                    if let Some(pos) = buf.windows(4).position(|j| j == b"\r\n\r\n") {
                        corpo_inicio = Some(pos + 4);
                        let cabecalhos = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for linha in cabecalhos.lines() {
                            if let Some(v) = linha.strip_prefix("content-length:") {
                                tamanho_corpo = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(inicio) = corpo_inicio {
                    if buf.len() >= inicio + tamanho_corpo {
                        break;
                    }
                }
                if buf.len() > 2_000_000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buf);
    let mut partes = texto.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let rota = partes.next().unwrap_or("/").split('?').next().unwrap_or("/");
    let corpo = corpo_inicio.map(|i| &texto[i..]).unwrap_or("");

    match (metodo, rota) {
        ("GET", "/") => responder(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => responder(
            &mut stream,
            200,
            "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara596\",\"porta\":{porta}}}"),
        ),
        ("GET", "/api/demo") => {
            responder(&mut stream, 200, "application/json; charset=utf-8", &demo_json())
        }
        ("POST", "/api/biblioteca") => {
            let resultado = json::analisar(corpo)
                .and_then(|v| biblioteca_do_json(&v))
                .and_then(|(leituras, ideias, debates, citacoes, hoje)| {
                    analisar(
                        &leituras,
                        &ideias,
                        &debates,
                        &citacoes,
                        hoje.as_deref().unwrap_or(HOJE_DEMO),
                    )
                });
            match resultado {
                Ok(analise) => responder(
                    &mut stream,
                    200,
                    "application/json; charset=utf-8",
                    &analise.json(),
                ),
                Err(e) => erro_json(&mut stream, &e),
            }
        }
        ("POST", "/api/citacoes/busca") => {
            let resultado = json::analisar(corpo).and_then(|v| {
                let tema = v
                    .get("tema")
                    .and_then(|t| t.texto())
                    .unwrap_or("")
                    .to_string();
                // reusa o leitor da biblioteca embrulhando a lista
                let embrulho = crate::json::Valor::Objeto(vec![(
                    "citacoes".to_string(),
                    v.get("citacoes").cloned().unwrap_or(crate::json::Valor::Lista(vec![])),
                )]);
                biblioteca_do_json(&embrulho)
                    .map(|(_, _, _, citacoes, _)| (citacoes, tema))
            });
            match resultado {
                Ok((citacoes, tema)) => {
                    let encontradas: Vec<String> = buscar_citacoes(&citacoes, &tema)
                        .iter()
                        .map(|c| citacao_json(c))
                        .collect();
                    responder(
                        &mut stream,
                        200,
                        "application/json; charset=utf-8",
                        &format!(
                            "{{\"tema\":{},\"encontradas\":[{}]}}",
                            escapar(&tema),
                            encontradas.join(",")
                        ),
                    );
                }
                Err(e) => erro_json(&mut stream, &e),
            }
        }
        _ => responder(
            &mut stream,
            404,
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

pub fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui escutar em 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 596 Filosofia & Reflexão em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for conexao in ouvinte.incoming() {
        match conexao {
            Ok(stream) => {
                std::thread::spawn(move || tratar(stream, porta));
            }
            Err(_) => break,
        }
    }
    Ok(())
}
