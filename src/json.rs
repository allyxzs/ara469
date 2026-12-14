//! JSON mínimo, sem crates: escape para saída e um parser pequeno
//! para o corpo de POST /api/scan.

use crate::nucleo::Relatorio;

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn relatorio_json(rel: &Relatorio) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "{{\"arquivos\":{},\"linhas\":{},\"nota\":{},\"veredito\":\"{}\",\"resumo\":{{\"alto\":{},\"medio\":{},\"baixo\":{}}},\"inventario\":{{\"resources\":{},\"data\":{},\"modules\":{},\"variables\":{},\"outputs\":{},\"providers\":{},\"recursos_no_state\":{}}},\"recursos\":[",
        rel.arquivos,
        rel.linhas,
        rel.nota(),
        escapar(rel.veredito()),
        rel.contar(crate::nucleo::Risco::Alto),
        rel.contar(crate::nucleo::Risco::Medio),
        rel.contar(crate::nucleo::Risco::Baixo),
        rel.inventario.resources,
        rel.inventario.data,
        rel.inventario.modules,
        rel.inventario.variables,
        rel.inventario.outputs,
        rel.inventario.providers,
        rel.inventario.recursos_no_state
    ));
    for (i, r) in rel.recursos.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "{{\"tipo\":\"{}\",\"nome\":\"{}\",\"arquivo\":\"{}\",\"linha\":{},\"achados\":{},\"pior\":\"{}\"}}",
            escapar(&r.tipo),
            escapar(&r.nome),
            escapar(&r.arquivo),
            r.linha,
            r.achados,
            r.pior.map(|p| p.chave()).unwrap_or("nenhum")
        ));
    }
    s.push_str("],\"achados\":[");
    for (i, a) in rel.achados.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "{{\"regra\":\"{}\",\"titulo\":\"{}\",\"risco\":\"{}\",\"arquivo\":\"{}\",\"linha\":{},\"recurso\":\"{}\",\"trecho\":\"{}\",\"mensagem\":\"{}\",\"correcao\":\"{}\"}}",
            a.regra,
            escapar(a.titulo),
            a.risco.chave(),
            escapar(&a.arquivo),
            a.linha,
            escapar(&a.recurso),
            escapar(&a.trecho),
            escapar(&a.mensagem),
            escapar(a.correcao)
        ));
    }
    s.push_str("]}");
    s
}

/// Extrai o valor string de uma chave de um objeto JSON simples.
/// Suficiente para {"codigo": "...", "nome": "..."} do /api/scan.
pub fn campo_string(corpo: &str, chave: &str) -> Option<String> {
    let agulha = format!("\"{}\"", chave);
    let pos = corpo.find(&agulha)?;
    let resto = corpo[pos + agulha.len()..].trim_start();
    let resto = resto.strip_prefix(':')?.trim_start();
    let resto = resto.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = resto.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let n = u32::from_str_radix(&hex, 16).ok()?;
                    out.push(char::from_u32(n).unwrap_or('\u{fffd}'));
                }
                outro => out.push(outro),
            },
            c => out.push(c),
        }
    }
    None
}
