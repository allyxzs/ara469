//! Servidor web local (127.0.0.1) e a página da maquete arquitetônica.
//! Sem CDN, sem fontes externas: 100% offline.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo;
use crate::json::{campo_string, relatorio_json};
use crate::nucleo::{analisar, ArquivoEntrada};

pub const PORTA_PADRAO: u16 = 4690;

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 469 · Alicerce — maquete em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn responder(s: &mut TcpStream, status: &str, tipo: &str, corpo: &str) -> std::io::Result<()> {
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        tipo,
        corpo.len(),
        corpo
    );
    s.write_all(resposta.as_bytes())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut buf = [0u8; 65536];
    let lidos = s.read(&mut buf)?;
    let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let caminho = partes.next().unwrap_or("/").split('?').next().unwrap_or("/");
    let corpo = pedido
        .split("\r\n\r\n")
        .nth(1)
        .unwrap_or("")
        .to_string();

    let (status, tipo, texto) = rotear(metodo, caminho, &corpo);
    responder(s, status, tipo, &texto)
}

/// Roteamento puro, testável sem socket: (status, content-type, corpo).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (&'static str, &'static str, String) {
    match (metodo, caminho) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", pagina()),
        ("GET", "/api/saude") => (
            "200 OK",
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara469\",\"nome\":\"Alicerce\"}".to_string(),
        ),
        ("GET", "/api/demo") => (
            "200 OK",
            "application/json; charset=utf-8",
            relatorio_json(&analisar(&exemplo::arquivos())),
        ),
        ("POST", "/api/scan") => match campo_string(corpo, "codigo") {
            Some(codigo) if !codigo.trim().is_empty() => {
                let nome = campo_string(corpo, "nome").unwrap_or_else(|| "colado.tf".to_string());
                let rel = analisar(&[ArquivoEntrada::novo(&nome, &codigo)]);
                (
                    "200 OK",
                    "application/json; charset=utf-8",
                    relatorio_json(&rel),
                )
            }
            _ => (
                "400 Bad Request",
                "application/json; charset=utf-8",
                "{\"erro\":\"envie JSON com o campo codigo (texto .tf)\"}".to_string(),
            ),
        },
        (_, "/") | (_, "/api/saude") | (_, "/api/demo") | (_, "/api/scan") => (
            "405 Method Not Allowed",
            "application/json; charset=utf-8",
            "{\"erro\":\"método não permitido aqui\"}".to_string(),
        ),
        _ => (
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"caminho não encontrado na maquete\"}".to_string(),
        ),
    }
}

pub fn pagina() -> String {
    PAGINA.to_string()
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 469 · Alicerce — a base, conferida antes da obra</title>
<style>
  * { box-sizing: border-box; }
  body { margin:0; font-family: Georgia, 'Times New Roman', serif; color:#3b2f23;
         background: repeating-linear-gradient(0deg,#b99b6b 0 46px,#a98a56 46px 48px); }
  .prancheta { max-width:1060px; margin:26px auto 40px; background:#e8dcc3;
    border:10px solid #8a6d3b; outline:2px solid #6e5626; box-shadow:0 18px 40px rgba(0,0,0,.45);
    padding:26px 30px 30px; position:relative; }
  .placa { display:flex; gap:18px; align-items:flex-start; border:3px double #6e5626;
    background:#f4ecd8; padding:14px 18px; }
  .placa h1 { margin:0; font-size:30px; letter-spacing:.5px; }
  .placa .slogan { font-style:italic; color:#6b5b45; margin:4px 0 0; }
  .alvara { margin-left:auto; text-align:right; font-family:ui-monospace,Menlo,Consolas,monospace;
    font-size:12px; border:2px dashed #8a6d3b; padding:8px 10px; background:#fff8e6; transform:rotate(1.2deg); }
  .alvara b { font-size:20px; }
  .maquete { position:relative; margin-top:22px; background:linear-gradient(#cfe0e8 0 62%,#d9c9a3 62% 100%);
    border:2px solid #8a7550; height:360px; overflow:hidden; }
  .chao { position:absolute; left:0; right:0; bottom:34px; height:6px; background:#8a7550; }
  .predio { position:absolute; bottom:40px; background:#c9b18c; border:2px solid #8a7550;
    cursor:pointer; transition:transform .15s; }
  .predio:hover { transform:translateY(-4px); }
  .predio .telhado { height:10px; }
  .predio .janelas { display:grid; grid-template-columns:repeat(3,13px); gap:7px; padding:10px; }
  .predio .janela { width:13px; height:15px; background:#f4ecd8; border:1px solid #8a7550; }
  .predio .nome { position:absolute; left:50%; transform:translateX(-50%); bottom:-26px;
    font-family:ui-monospace,Menlo,Consolas,monospace; font-size:12px; white-space:nowrap; }
  .grua { position:absolute; right:60px; bottom:40px; width:4px; height:250px; background:#8a6d3b;
    transform-origin:bottom center; animation:gira 14s ease-in-out infinite alternate; }
  .grua .lanca { position:absolute; top:0; left:-150px; width:230px; height:4px; background:#8a6d3b; }
  .grua .cabo { position:absolute; top:0; left:-110px; width:2px; height:64px; background:#6e5626; }
  .grua .carga { position:absolute; top:64px; left:-124px; width:30px; height:18px; background:#a98a56;
    border:1px solid #6e5626; }
  @keyframes gira { from { transform:rotate(-7deg);} to { transform:rotate(9deg);} }
  .cone { position:absolute; bottom:40px; width:0; height:0; border-left:11px solid transparent;
    border-right:11px solid transparent; border-bottom:26px solid #e67e22; }
  .cone::after { content:""; position:absolute; left:-7px; top:12px; width:14px; height:5px; background:#fff; }
  .zebrada { height:14px; margin-top:14px;
    background:repeating-linear-gradient(45deg,#f1c40f 0 18px,#2b2b2b 18px 36px); }
  .escala { display:flex; justify-content:space-between; font-family:ui-monospace,monospace;
    font-size:11px; color:#6b5b45; margin-top:6px; }
  .ficha { margin-top:18px; background:#fbf6e9; border:1px solid #b3a077; padding:16px 18px;
    box-shadow:3px 3px 0 rgba(110,86,38,.35); }
  .ficha h2 { margin:0 0 8px; font-size:19px; }
  .achado { border-left:6px solid #d4ac0d; padding:8px 12px; margin:10px 0; background:#fffdf4; }
  .achado.alto { border-color:#c0392b; } .achado.medio { border-color:#e67e22; }
  .achado code { font-family:ui-monospace,Menlo,Consolas,monospace; font-size:12.5px;
    background:#efe6cf; padding:1px 5px; }
  .achado .meta { font-family:ui-monospace,monospace; font-size:12px; color:#6b5b45; }
  .colar { margin-top:18px; background:#f4ecd8; border:2px dashed #8a6d3b; padding:14px 16px; }
  .colar textarea { width:100%; height:110px; font-family:ui-monospace,Menlo,Consolas,monospace;
    font-size:13px; background:#fffdf4; border:1px solid #b3a077; padding:8px; }
  .colar button { font-family:Georgia,serif; font-size:15px; background:#8a6d3b; color:#fff8e6;
    border:2px solid #6e5626; padding:7px 16px; cursor:pointer; margin-top:8px; }
  .colar button:hover { background:#6e5626; }
  footer { margin-top:16px; font-size:13px; color:#6b5b45; font-style:italic; }
</style>
</head>
<body>
<main class="prancheta">
  <section class="placa">
    <div>
      <h1>ARA 469 · Alicerce</h1>
      <p class="slogan">A base, conferida antes da obra — auditor local de Terraform/OpenTofu.</p>
      <p id="resumo">Carregando a maquete da demo…</p>
    </div>
    <div class="alvara">ALVARÁ DE OBRA<br><b id="nota">–/100</b><br><span id="veredito"></span></div>
  </section>

  <section class="maquete" id="maquete" aria-label="Maquete dos recursos">
    <div class="grua" title="A grua aponta para o achado mais grave"><div class="lanca"></div><div class="cabo"></div><div class="carga"></div></div>
    <div class="chao"></div>
  </section>
  <div class="zebrada"></div>
  <div class="escala"><span>0</span><span>escala da maquete · altura = achados do recurso</span><span>1:50</span></div>

  <section class="ficha" id="ficha"><h2>Ficha do recurso</h2><p>Clique num prédio da maquete.</p></section>

  <section class="colar">
    <h2 style="margin-top:0">Conferir um trecho de .tf</h2>
    <textarea id="codigo" placeholder="resource &quot;aws_s3_bucket&quot; &quot;exemplo&quot; { ... }"></textarea>
    <button id="auditar">Conferir o alicerce</button>
  </section>

  <footer>Só lê texto na sua máquina: nunca roda terraform, nunca acessa rede nem state remoto.
  De um .tfstate local, conta só metadados — valores nunca são impressos.</footer>
</main>
<script>
const cores = { alto:'#c0392b', medio:'#e67e22', baixo:'#d4ac0d', nenhum:'#7d8c5c' };
let relatorio = null;
function esc(s){ return String(s).replace(/[&<>"']/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c])); }
function mostrar(rel){
  relatorio = rel;
  document.getElementById('nota').textContent = rel.nota + '/100';
  document.getElementById('veredito').textContent = rel.veredito;
  document.getElementById('resumo').textContent =
    rel.inventario.resources + ' recursos · ' + rel.achados.length + ' achados (' +
    rel.resumo.alto + ' altos, ' + rel.resumo.medio + ' médios, ' + rel.resumo.baixo + ' baixos) · ' +
    rel.arquivos + ' arquivos lidos';
  const mq = document.getElementById('maquete');
  mq.querySelectorAll('.predio,.cone').forEach(e => e.remove());
  const n = Math.max(rel.recursos.length, 1);
  rel.recursos.forEach((r, i) => {
    const p = document.createElement('div');
    p.className = 'predio';
    const h = 80 + r.achados * 42;
    p.style.height = h + 'px';
    p.style.width = '92px';
    p.style.left = (36 + i * (760 / n)) + 'px';
    let janelas = '';
    for (let k = 0; k < 9; k++) janelas += '<div class="janela"></div>';
    p.innerHTML = '<div class="telhado" style="background:' + cores[r.pior] + '"></div>' +
      '<div class="janelas">' + janelas + '</div><div class="nome">' + esc(r.nome) + '</div>';
    p.title = r.tipo + '.' + r.nome + ' — ' + r.achados + ' achado(s)';
    p.onclick = () => ficha(r);
    mq.appendChild(p);
    if (r.pior === 'alto') {
      const cone = document.createElement('div');
      cone.className = 'cone';
      cone.style.left = (36 + i * (760 / n) + 100) + 'px';
      mq.appendChild(cone);
    }
  });
  const pior = rel.recursos.slice().sort((a,b) => b.achados - a.achados)[0];
  if (pior) ficha(pior);
}
function ficha(r){
  const meus = relatorio.achados.filter(a => a.recurso === r.tipo + '.' + r.nome);
  let html = '<h2>' + esc(r.tipo) + '.' + esc(r.nome) + '</h2>' +
    '<p class="meta">' + esc(r.arquivo) + ':' + r.linha + ' · ' + meus.length + ' achado(s)</p>';
  if (!meus.length) html += '<p>Nenhum achado neste prédio. Alicerce firme.</p>';
  for (const a of meus) {
    html += '<div class="achado ' + a.risco + '"><b>' + esc(a.titulo) + '</b> ' +
      '<span class="meta">' + esc(a.arquivo) + ':' + a.linha + ' · risco ' + a.risco + '</span><br>' +
      '<code>' + esc(a.trecho) + '</code><p>' + esc(a.mensagem) + '</p>' +
      '<p><i>Correção:</i> ' + esc(a.correcao) + '</p></div>';
  }
  document.getElementById('ficha').innerHTML = html;
}
fetch('/api/demo').then(r => r.json()).then(mostrar);
document.getElementById('auditar').onclick = () => {
  const codigo = document.getElementById('codigo').value;
  fetch('/api/scan', { method:'POST', headers:{'Content-Type':'application/json'},
    body: JSON.stringify({ codigo: codigo, nome: 'colado.tf' }) })
    .then(r => r.json()).then(rel => { if (rel.erro) { alert(rel.erro); } else { mostrar(rel); } });
};
</script>
</body>
</html>
"##;
