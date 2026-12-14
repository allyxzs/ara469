//! Gráfico SVG gerado pelo próprio código a partir da demo:
//! prédios da maquete com a altura dos achados por recurso.
//! Determinístico, byte a byte, com newline final.

use crate::exemplo;
use crate::nucleo::{analisar, Risco};

fn cor(pior: Option<Risco>) -> &'static str {
    match pior {
        Some(Risco::Alto) => "#c0392b",
        Some(Risco::Medio) => "#e67e22",
        Some(Risco::Baixo) => "#d4ac0d",
        None => "#7d8c5c",
    }
}

pub fn gerar_svg() -> String {
    let rel = analisar(&exemplo::arquivos());
    let largura = 820;
    let altura = 460;
    let base = 380;
    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">\n",
        largura, altura, largura, altura
    ));
    s.push_str("<rect width=\"820\" height=\"460\" fill=\"#e8dcc3\"/>\n");
    s.push_str("<text x=\"40\" y=\"52\" font-family=\"Georgia, serif\" font-size=\"26\" fill=\"#3b2f23\">ARA 469 · Alicerce</text>\n");
    s.push_str("<text x=\"40\" y=\"80\" font-family=\"Georgia, serif\" font-size=\"15\" fill=\"#6b5b45\">A base, conferida antes da obra — achados da demo por recurso</text>\n");
    // grua
    s.push_str("<g stroke=\"#8a6d3b\" stroke-width=\"4\"><line x1=\"700\" y1=\"380\" x2=\"700\" y2=\"120\"/><line x1=\"560\" y1=\"120\" x2=\"780\" y2=\"120\"/><line x1=\"700\" y1=\"120\" x2=\"600\" y2=\"170\"/></g>\n");
    s.push_str("<line x1=\"600\" y1=\"120\" x2=\"600\" y2=\"170\" stroke=\"#8a6d3b\" stroke-width=\"2\"/>\n");
    s.push_str("<rect x=\"588\" y=\"170\" width=\"24\" height=\"16\" fill=\"#a98a56\"/>\n");
    // prédios
    let n = rel.recursos.len().max(1);
    let passo = 620 / n;
    for (i, r) in rel.recursos.iter().enumerate() {
        let x = 50 + i * passo;
        let w = passo - 26;
        let h = 60 + r.achados * 38;
        let y = base - h;
        s.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#c9b18c\"/>\n",
            x, y, w, h
        ));
        s.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"10\" fill=\"{}\"/>\n",
            x,
            y,
            w,
            cor(r.pior)
        ));
        // janelas recortadas
        let mut wy = y + 22;
        while wy + 14 < base - 6 {
            let mut wx = x + 10;
            while wx + 14 < x + w - 4 {
                s.push_str(&format!(
                    "<rect x=\"{}\" y=\"{}\" width=\"13\" height=\"14\" fill=\"#f4ecd8\" stroke=\"#8a7550\"/>\n",
                    wx, wy
                ));
                wx += 24;
            }
            wy += 26;
        }
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"monospace\" font-size=\"12\" fill=\"#3b2f23\">{}</text>\n",
            x,
            base + 22,
            r.nome
        ));
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"monospace\" font-size=\"11\" fill=\"#6b5b45\">{} achado(s)</text>\n",
            x,
            base + 40,
            r.achados
        ));
    }
    // chão da maquete + fita zebrada
    s.push_str(&format!(
        "<rect x=\"30\" y=\"{}\" width=\"760\" height=\"8\" fill=\"#8a7550\"/>\n",
        base
    ));
    for i in 0..19 {
        let x = 30 + i * 40;
        s.push_str(&format!(
            "<polygon points=\"{},{} {},{} {},{} {},{}\" fill=\"{}\"/>\n",
            x,
            base + 52,
            x + 20,
            base + 52,
            x + 10,
            base + 64,
            x - 10,
            base + 64,
            if i % 2 == 0 { "#f1c40f" } else { "#2b2b2b" }
        ));
    }
    s.push_str(&format!(
        "<text x=\"40\" y=\"448\" font-family=\"monospace\" font-size=\"13\" fill=\"#3b2f23\">nota {}/100 · {} achados · {}</text>\n",
        rel.nota(),
        rel.achados.len(),
        rel.veredito()
    ));
    s.push_str("</svg>\n");
    s
}
