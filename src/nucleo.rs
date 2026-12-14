//! Núcleo do ARA 469 — Alicerce.
//! Parser HCL textual próprio (blocos, atributos, comentários e strings),
//! inventário e regras de auditoria. Só lê texto: nunca roda terraform,
//! nunca acessa rede nem state remoto. De um .tfstate local, conta apenas
//! metadados (quantos recursos gerenciados) e nunca imprime valores.

use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Risco {
    Baixo,
    Medio,
    Alto,
}

impl Risco {
    pub fn chave(&self) -> &'static str {
        match self {
            Risco::Alto => "alto",
            Risco::Medio => "medio",
            Risco::Baixo => "baixo",
        }
    }
    pub fn rotulo(&self) -> &'static str {
        match self {
            Risco::Alto => "ALTO",
            Risco::Medio => "MÉDIO",
            Risco::Baixo => "BAIXO",
        }
    }
    fn peso(&self) -> i32 {
        match self {
            Risco::Alto => 8,
            Risco::Medio => 4,
            Risco::Baixo => 1,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Achado {
    pub regra: &'static str,
    pub titulo: &'static str,
    pub risco: Risco,
    pub arquivo: String,
    pub linha: usize,
    pub trecho: String,
    pub mensagem: String,
    pub correcao: &'static str,
    pub recurso: String,
}

#[derive(Debug, Clone, Default)]
pub struct RecursoInfo {
    pub tipo: String,
    pub nome: String,
    pub arquivo: String,
    pub linha: usize,
    pub achados: usize,
    pub pior: Option<Risco>,
}

#[derive(Debug, Clone, Default)]
pub struct Inventario {
    pub providers: usize,
    pub resources: usize,
    pub data: usize,
    pub modules: usize,
    pub variables: usize,
    pub outputs: usize,
    pub recursos_no_state: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Relatorio {
    pub arquivos: usize,
    pub linhas: usize,
    pub inventario: Inventario,
    pub recursos: Vec<RecursoInfo>,
    pub achados: Vec<Achado>,
}

impl Relatorio {
    pub fn contar(&self, risco: Risco) -> usize {
        self.achados.iter().filter(|a| a.risco == risco).count()
    }
    pub fn nota(&self) -> i32 {
        let desconto: i32 = self.achados.iter().map(|a| a.risco.peso()).sum();
        (100 - desconto).max(0)
    }
    pub fn veredito(&self) -> &'static str {
        match self.nota() {
            90..=100 => "alicerce firme",
            70..=89 => "obra liberada com ressalvas",
            40..=69 => "revisar antes de concretar",
            _ => "não concretar: risco estrutural",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ArquivoEntrada {
    pub nome: String,
    pub conteudo: String,
}

impl ArquivoEntrada {
    pub fn novo(nome: &str, conteudo: &str) -> Self {
        ArquivoEntrada {
            nome: nome.to_string(),
            conteudo: conteudo.to_string(),
        }
    }
}

// ---------- parser HCL textual ----------

#[derive(Debug, Clone)]
struct Bloco {
    tipo: String,
    rotulos: Vec<String>,
    arquivo: String,
    linha: usize,
    corpo: String,
    linha_corpo: usize, // linha (1-based) do primeiro caractere do corpo
}

impl Bloco {
    fn endereco(&self) -> String {
        match self.tipo.as_str() {
            "resource" if self.rotulos.len() >= 2 => {
                format!("{}.{}", self.rotulos[0], self.rotulos[1])
            }
            "data" if self.rotulos.len() >= 2 => {
                format!("data.{}.{}", self.rotulos[0], self.rotulos[1])
            }
            _ if !self.rotulos.is_empty() => format!("{}.{}", self.tipo, self.rotulos[0]),
            _ => self.tipo.clone(),
        }
    }
    /// Valor bruto de um atributo de primeiro nível (linha `nome = ...`).
    fn atributo(&self, nome: &str) -> Option<String> {
        for linha in self.corpo.lines() {
            let t = linha.trim();
            if let Some(resto) = t.strip_prefix(nome) {
                let resto = resto.trim_start();
                if let Some(valor) = resto.strip_prefix('=') {
                    if !valor.starts_with('=') {
                        return Some(valor.trim().trim_end_matches(',').trim().to_string());
                    }
                }
            }
        }
        None
    }
    fn tem_atributo(&self, nome: &str) -> bool {
        self.atributo(nome).is_some()
    }
    fn tem_bloco(&self, nome: &str) -> bool {
        self.corpo.lines().any(|l| {
            let t = l.trim();
            t == format!("{} {{", nome)
                || t.starts_with(&format!("{} {{", nome))
                || t.starts_with(&format!("{}{{", nome))
        })
    }
    /// Linha absoluta (1-based) da primeira ocorrência de `agulha` no corpo.
    fn linha_de(&self, agulha: &str) -> usize {
        for (i, linha) in self.corpo.lines().enumerate() {
            if linha.contains(agulha) {
                return self.linha_corpo + i;
            }
        }
        self.linha
    }
    fn trecho_de(&self, agulha: &str) -> String {
        for linha in self.corpo.lines() {
            if linha.contains(agulha) {
                return resumir(linha.trim());
            }
        }
        resumir(&format!("{} {}", self.tipo, self.rotulos.join(" ")))
    }
}

fn resumir(s: &str) -> String {
    let limpo: String = s.chars().take(110).collect();
    if s.chars().count() > 110 {
        format!("{}…", limpo)
    } else {
        limpo
    }
}

/// Remove comentários (#, //, /* */) preservando strings e quebras de linha.
fn sem_comentarios(src: &str) -> String {
    let bytes: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    let mut em_string = false;
    while i < bytes.len() {
        let c = bytes[i];
        if em_string {
            out.push(c);
            if c == '\\' && i + 1 < bytes.len() {
                out.push(bytes[i + 1]);
                i += 2;
                continue;
            }
            if c == '"' {
                em_string = false;
            }
            i += 1;
            continue;
        }
        match c {
            '"' => {
                em_string = true;
                out.push(c);
                i += 1;
            }
            '#' => {
                while i < bytes.len() && bytes[i] != '\n' {
                    out.push(' ');
                    i += 1;
                }
            }
            '/' if i + 1 < bytes.len() && bytes[i + 1] == '/' => {
                while i < bytes.len() && bytes[i] != '\n' {
                    out.push(' ');
                    i += 1;
                }
            }
            '/' if i + 1 < bytes.len() && bytes[i + 1] == '*' => {
                out.push(' ');
                out.push(' ');
                i += 2;
                while i < bytes.len()
                    && !(bytes[i] == '*' && i + 1 < bytes.len() && bytes[i + 1] == '/')
                {
                    out.push(if bytes[i] == '\n' { '\n' } else { ' ' });
                    i += 1;
                }
                if i + 1 < bytes.len() {
                    out.push(' ');
                    out.push(' ');
                    i += 2;
                }
            }
            _ => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

const BLOCOS_TOPO: [&str; 8] = [
    "terraform",
    "provider",
    "resource",
    "data",
    "module",
    "variable",
    "output",
    "locals",
];

/// Extrai blocos de primeiro nível com casamento de chaves ciente de strings.
fn blocos(arquivo: &str, conteudo: &str) -> Vec<Bloco> {
    let limpo = sem_comentarios(conteudo);
    let chars: Vec<char> = limpo.chars().collect();
    let mut resultado = Vec::new();
    let mut i = 0usize;
    let mut linha = 1usize;
    while i < chars.len() {
        // lê uma palavra no início de uma linha lógica
        if chars[i] == '\n' {
            linha += 1;
            i += 1;
            continue;
        }
        if !(chars[i].is_ascii_alphabetic() || chars[i] == '_') {
            i += 1;
            continue;
        }
        let inicio_palavra = i;
        let linha_palavra = linha;
        while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
            i += 1;
        }
        let palavra: String = chars[inicio_palavra..i].iter().collect();
        if !BLOCOS_TOPO.contains(&palavra.as_str()) {
            continue;
        }
        // rótulos entre aspas até a chave de abertura (na mesma linha lógica)
        let mut rotulos = Vec::new();
        let mut j = i;
        let mut achou_chave = false;
        while j < chars.len() && chars[j] != '\n' {
            match chars[j] {
                '"' => {
                    let mut k = j + 1;
                    let mut rotulo = String::new();
                    while k < chars.len() && chars[k] != '"' {
                        rotulo.push(chars[k]);
                        k += 1;
                    }
                    rotulos.push(rotulo);
                    j = k + 1;
                }
                '{' => {
                    achou_chave = true;
                    break;
                }
                '=' => break, // atributo, não bloco
                _ => j += 1,
            }
        }
        if !achou_chave {
            continue;
        }
        // casa as chaves a partir de j
        let mut profundidade = 0i32;
        let mut k = j;
        let mut em_string = false;
        let mut fim = chars.len();
        while k < chars.len() {
            let c = chars[k];
            if em_string {
                if c == '\\' {
                    k += 1;
                } else if c == '"' {
                    em_string = false;
                }
            } else {
                match c {
                    '"' => em_string = true,
                    '{' => profundidade += 1,
                    '}' => {
                        profundidade -= 1;
                        if profundidade == 0 {
                            fim = k;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            k += 1;
        }
        let corpo: String = chars[j + 1..fim.min(chars.len())].iter().collect();
        resultado.push(Bloco {
            tipo: palavra,
            rotulos,
            arquivo: arquivo.to_string(),
            linha: linha_palavra,
            corpo,
            linha_corpo: linha_palavra,
        });
        // avança contando linhas até o fim do bloco
        while i <= fim && i < chars.len() {
            if chars[i] == '\n' {
                linha += 1;
            }
            i += 1;
        }
    }
    resultado
}

// ---------- regras ----------

fn segredo_aparente(nome: &str) -> bool {
    let n = nome.to_lowercase();
    [
        "password",
        "senha",
        "secret",
        "segredo",
        "token",
        "private_key",
        "api_key",
        "apikey",
        "credential",
    ]
    .iter()
    .any(|p| n.contains(p))
}

const TAGUEAVEIS: [&str; 14] = [
    "aws_instance",
    "aws_s3_bucket",
    "aws_db_instance",
    "aws_rds_cluster",
    "aws_vpc",
    "aws_subnet",
    "aws_security_group",
    "aws_ebs_volume",
    "aws_lambda_function",
    "aws_dynamodb_table",
    "aws_eks_cluster",
    "aws_ecs_cluster",
    "azurerm_resource_group",
    "google_storage_bucket",
];

struct Coletor {
    achados: Vec<Achado>,
}

impl Coletor {
    fn add(
        &mut self,
        regra: &'static str,
        titulo: &'static str,
        risco: Risco,
        bloco: &Bloco,
        agulha: Option<&str>,
        mensagem: String,
        correcao: &'static str,
    ) {
        let (linha, trecho) = match agulha {
            Some(a) => (bloco.linha_de(a), bloco.trecho_de(a)),
            None => (
                bloco.linha,
                resumir(&format!(
                    "{} {}",
                    bloco.tipo,
                    bloco
                        .rotulos
                        .iter()
                        .map(|r| format!("\"{}\"", r))
                        .collect::<Vec<_>>()
                        .join(" ")
                )),
            ),
        };
        self.achados.push(Achado {
            regra,
            titulo,
            risco,
            arquivo: bloco.arquivo.clone(),
            linha,
            trecho,
            mensagem,
            correcao,
            recurso: bloco.endereco(),
        });
    }
}

pub fn analisar(arquivos: &[ArquivoEntrada]) -> Relatorio {
    let mut rel = Relatorio::default();
    let mut todos: Vec<Bloco> = Vec::new();
    let mut texto_todo = String::new();
    let mut tem_tfvars = false;

    for arq in arquivos {
        rel.arquivos += 1;
        rel.linhas += arq.conteudo.lines().count();
        if arq.nome.ends_with(".tfstate") || arq.nome.ends_with(".tfstate.backup") {
            // só metadados contados; valores nunca são lidos nem impressos
            rel.inventario.recursos_no_state += arq.conteudo.matches("\"mode\": \"managed\"").count()
                + arq.conteudo.matches("\"mode\":\"managed\"").count();
            continue;
        }
        if arq.nome.ends_with(".tfvars") {
            tem_tfvars = true;
        }
        texto_todo.push_str(&sem_comentarios(&arq.conteudo));
        texto_todo.push('\n');
        todos.extend(blocos(&arq.nome, &arq.conteudo));
    }

    let mut c = Coletor { achados: Vec::new() };

    // inventário
    for b in &todos {
        match b.tipo.as_str() {
            "provider" => rel.inventario.providers += 1,
            "resource" => rel.inventario.resources += 1,
            "data" => rel.inventario.data += 1,
            "module" => rel.inventario.modules += 1,
            "variable" => rel.inventario.variables += 1,
            "output" => rel.inventario.outputs += 1,
            _ => {}
        }
    }

    // providers declarados em required_providers (nome -> tem versão?)
    let terraform: Vec<&Bloco> = todos.iter().filter(|b| b.tipo == "terraform").collect();
    let mut required: Vec<(String, bool, &Bloco)> = Vec::new();
    for t in &terraform {
        if let Some(pos) = t.corpo.find("required_providers") {
            let trecho = &t.corpo[pos..];
            let linhas: Vec<&str> = trecho.lines().collect();
            let mut profundidade = 0i32;
            let mut atual: Option<(String, bool)> = None;
            for linha in linhas.iter().skip(1) {
                let l = linha.trim();
                let abre = l.matches('{').count() as i32;
                let fecha = l.matches('}').count() as i32;
                if profundidade == 0 {
                    // linha de entrada: nome = { ... } ou nome = "versão"
                    if let Some((nome, resto)) = l.split_once('=') {
                        let nome = nome.trim().to_string();
                        if !nome.is_empty()
                            && nome.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
                        {
                            let tem = resto.contains("version");
                            if abre > fecha {
                                atual = Some((nome, tem));
                            } else {
                                required.push((nome, tem, t));
                            }
                        }
                    }
                } else if let Some((nome, tem)) = atual.as_mut() {
                    if l.starts_with("version") {
                        *tem = true;
                    }
                    let _ = nome;
                }
                profundidade += abre - fecha;
                if profundidade == 0 {
                    if let Some((nome, tem)) = atual.take() {
                        required.push((nome, tem, t));
                    }
                }
                if profundidade < 0 {
                    break;
                }
            }
            if let Some((nome, tem)) = atual.take() {
                required.push((nome, tem, t));
            }
        }
    }

    // regra: backend local / ausente em projeto com cara de equipe
    let parece_equipe = rel.arquivos >= 3 || rel.inventario.modules > 0 || tem_tfvars;
    for t in &terraform {
        if t.corpo.contains("backend \"local\"") {
            c.add(
                "backend-local",
                "Backend local explícito",
                Risco::Medio,
                t,
                Some("backend"),
                "O state fica na máquina de quem roda: sem trava nem histórico compartilhado."
                    .to_string(),
                "Use backend remoto com lock (S3+DynamoDB, GCS, Terraform Cloud) e versionamento.",
            );
        } else if !t.corpo.contains("backend \"") && parece_equipe {
            c.add(
                "backend-local",
                "Sem backend remoto declarado",
                Risco::Medio,
                t,
                None,
                "Projeto com vários arquivos/módulos e nenhum backend: o state tende a ficar local e divergir entre pessoas.".to_string(),
                "Declare um backend remoto com lock antes da primeira obra em equipe.",
            );
        }
    }

    // regra: provider sem versão pinada
    for (nome, tem_versao, bloco) in &required {
        if !tem_versao {
            c.add(
                "provider-sem-pin",
                "Provider sem versão pinada",
                Risco::Medio,
                bloco,
                Some(nome),
                format!(
                    "required_providers declara \"{}\" sem version: cada init pode trazer um provider diferente.",
                    nome
                ),
                "Pine com faixa fechada, ex.: version = \"~> 5.0\", e commite o .terraform.lock.hcl.",
            );
        }
    }
    for b in todos.iter().filter(|b| b.tipo == "provider") {
        let nome = b.rotulos.first().cloned().unwrap_or_default();
        let declarado = required.iter().any(|(n, _, _)| n == &nome);
        if !declarado && !b.tem_atributo("version") {
            c.add(
                "provider-sem-pin",
                "Provider sem versão pinada",
                Risco::Medio,
                b,
                None,
                format!(
                    "Provider \"{}\" sem required_providers nem version: a versão fica ao acaso do init.",
                    nome
                ),
                "Declare em required_providers com version = \"~> X.Y\" e commite o lock.",
            );
        }
    }

    // variáveis: declaradas x usadas
    let declaradas: BTreeSet<String> = todos
        .iter()
        .filter(|b| b.tipo == "variable")
        .filter_map(|b| b.rotulos.first().cloned())
        .collect();
    let mut usadas: BTreeSet<String> = BTreeSet::new();
    {
        let mut resto = texto_todo.as_str();
        while let Some(pos) = resto.find("var.") {
            let depois = &resto[pos + 4..];
            let nome: String = depois
                .chars()
                .take_while(|ch| ch.is_ascii_alphanumeric() || *ch == '_')
                .collect();
            if !nome.is_empty() {
                usadas.insert(nome);
            }
            resto = depois;
        }
    }

    for b in todos.iter().filter(|b| b.tipo == "variable") {
        let nome = b.rotulos.first().cloned().unwrap_or_default();
        if segredo_aparente(&nome) && b.atributo("sensitive").as_deref() != Some("true") {
            c.add(
                "segredo-sem-sensitive",
                "Variável de segredo sem sensitive",
                Risco::Alto,
                b,
                None,
                format!(
                    "Variável \"{}\" parece segredo e não declara sensitive = true: o valor pode vazar em plan/log.",
                    nome
                ),
                "Marque sensitive = true e injete o valor por variável de ambiente ou cofre.",
            );
        }
        if !b.tem_atributo("type") {
            c.add(
                "variavel-sem-tipo",
                "Variável sem tipo",
                Risco::Baixo,
                b,
                None,
                format!(
                    "Variável \"{}\" sem type: qualquer valor entra, o erro só aparece no apply.",
                    nome
                ),
                "Declare type (string, number, list(string)…) e validation quando fizer sentido.",
            );
        }
        if !usadas.contains(&nome) {
            c.add(
                "variavel-nao-usada",
                "Variável declarada e não usada",
                Risco::Baixo,
                b,
                None,
                format!(
                    "Variável \"{}\" é declarada mas nenhum var.{} aparece nos arquivos lidos.",
                    nome, nome
                ),
                "Remova a declaração ou ligue a variável ao recurso que deveria usá-la.",
            );
        }
    }
    for nome in usadas.difference(&declaradas) {
        // âncora: primeiro bloco que menciona var.nome, senão o primeiro bloco
        let bloco = todos
            .iter()
            .find(|b| b.corpo.contains(&format!("var.{}", nome)))
            .or_else(|| todos.first());
        if let Some(b) = bloco {
            c.add(
                "variavel-nao-declarada",
                "Variável usada e não declarada",
                Risco::Medio,
                b,
                Some(&format!("var.{}", nome)),
                format!(
                    "var.{} é usado mas não há variable \"{}\" nos arquivos lidos.",
                    nome, nome
                ),
                "Declare a variável com tipo (e sensitive, se for segredo).",
            );
        }
    }

    // outputs expondo segredo
    for b in todos.iter().filter(|b| b.tipo == "output") {
        let nome = b.rotulos.first().cloned().unwrap_or_default();
        let valor = b.atributo("value").unwrap_or_default();
        let expoe = segredo_aparente(&nome)
            || valor.contains("password")
            || valor.contains("secret")
            || usadas
                .iter()
                .any(|v| segredo_aparente(v) && valor.contains(&format!("var.{}", v)));
        if expoe && b.atributo("sensitive").as_deref() != Some("true") {
            c.add(
                "output-segredo",
                "Output expondo segredo",
                Risco::Alto,
                b,
                Some("value"),
                format!(
                    "Output \"{}\" expõe valor que parece segredo sem sensitive = true.",
                    nome
                ),
                "Marque sensitive = true ou não exponha o segredo como output.",
            );
        }
    }

    // módulos sem versão
    for b in todos.iter().filter(|b| b.tipo == "module") {
        let nome = b.rotulos.first().cloned().unwrap_or_default();
        let source = b.atributo("source").unwrap_or_default();
        let local = source.contains("\"./") || source.contains("\"../");
        if !local && !source.is_empty() && !b.tem_atributo("version") {
            c.add(
                "modulo-sem-versao",
                "Módulo remoto sem versão",
                Risco::Medio,
                b,
                Some("source"),
                format!(
                    "Módulo \"{}\" vem de fora ({}) sem version: a obra muda sem ninguém pedir.",
                    nome,
                    source.trim_matches('"')
                ),
                "Pine version do módulo e revise o changelog antes de subir.",
            );
        }
    }

    // recursos
    let tem_cripto_bucket = todos.iter().any(|b| {
        b.tipo == "resource"
            && b.rotulos
                .first()
                .map(|t| t == "aws_s3_bucket_server_side_encryption_configuration")
                .unwrap_or(false)
    });
    for b in todos.iter().filter(|b| b.tipo == "resource") {
        let tipo = b.rotulos.first().cloned().unwrap_or_default();
        let nome = b.rotulos.get(1).cloned().unwrap_or_default();
        let endereco = format!("{}.{}", tipo, nome);
        let corpo = &b.corpo;

        // público por padrão
        if corpo.contains("0.0.0.0/0") || corpo.contains("::/0") {
            c.add(
                "publico",
                "Aberto para a internet inteira",
                Risco::Alto,
                b,
                Some("0.0.0.0/0"),
                format!(
                    "{} aceita tráfego de 0.0.0.0/0 (ou ::/0): a porta fica virada para a rua.",
                    endereco
                ),
                "Restrinja cidr_blocks ao menor alcance possível (VPC, VPN, IP fixo).",
            );
        }
        if corpo.contains("public-read") {
            c.add(
                "publico",
                "Bucket/objeto público por ACL",
                Risco::Alto,
                b,
                Some("public-read"),
                format!("{} usa ACL public-read: leitura aberta para qualquer um.", endereco),
                "Remova a ACL pública, bloqueie acesso público e sirva via CDN/URL assinada.",
            );
        }
        if b.atributo("publicly_accessible").as_deref() == Some("true") {
            c.add(
                "publico",
                "Banco acessível publicamente",
                Risco::Alto,
                b,
                Some("publicly_accessible"),
                format!(
                    "{} declara publicly_accessible = true: banco com endereço na rua.",
                    endereco
                ),
                "publicly_accessible = false e acesso só de dentro da VPC/bastion.",
            );
        }
        if corpo.contains("Principal = \"*\"") || corpo.contains("\"Principal\": \"*\"") {
            c.add(
                "publico",
                "Política com Principal curinga",
                Risco::Alto,
                b,
                Some("Principal"),
                format!("{} concede acesso a Principal \"*\".", endereco),
                "Nomeie os principals exatos; curinga só com condição muito restrita.",
            );
        }

        // criptografia ausente aparente
        let cripto = match tipo.as_str() {
            "aws_db_instance" | "aws_rds_cluster" => {
                if b.atributo("storage_encrypted").as_deref() != Some("true") {
                    Some((Risco::Alto, "storage_encrypted = true (com KMS própria, se o caso)."))
                } else {
                    None
                }
            }
            "aws_ebs_volume" => {
                if b.atributo("encrypted").as_deref() != Some("true") {
                    Some((Risco::Medio, "encrypted = true no volume."))
                } else {
                    None
                }
            }
            "aws_s3_bucket" => {
                if !b.tem_bloco("server_side_encryption_configuration") && !tem_cripto_bucket {
                    Some((
                        Risco::Medio,
                        "server_side_encryption_configuration (SSE-S3 ou SSE-KMS) no bucket.",
                    ))
                } else {
                    None
                }
            }
            "aws_dynamodb_table" => {
                if !b.tem_bloco("server_side_encryption") {
                    Some((Risco::Baixo, "server_side_encryption { enabled = true }."))
                } else {
                    None
                }
            }
            _ => None,
        };
        if let Some((risco, correcao)) = cripto {
            c.add(
                "sem-criptografia",
                "Criptografia em repouso ausente aparente",
                risco,
                b,
                None,
                format!(
                    "{} não declara criptografia em repouso nos arquivos lidos.",
                    endereco
                ),
                correcao,
            );
        }

        // backup / retenção
        if tipo == "aws_db_instance" || tipo == "aws_rds_cluster" {
            let ret = b.atributo("backup_retention_period");
            let ok = ret
                .as_deref()
                .and_then(|v| v.parse::<i64>().ok())
                .map(|n| n > 0)
                .unwrap_or(false);
            if !ok {
                c.add(
                    "sem-backup",
                    "Backup/retenção ausente ou zerado",
                    Risco::Medio,
                    b,
                    ret.as_ref().map(|_| "backup_retention_period"),
                    format!(
                        "{} sem backup_retention_period positivo: sem cópia, sem volta.",
                        endereco
                    ),
                    "backup_retention_period >= 7 (e teste a restauração de vez em quando).",
                );
            }
        }
        if tipo == "aws_dynamodb_table" && !b.tem_bloco("point_in_time_recovery") {
            c.add(
                "sem-backup",
                "Sem point-in-time recovery",
                Risco::Baixo,
                b,
                None,
                format!("{} sem point_in_time_recovery declarado.", endereco),
                "point_in_time_recovery { enabled = true }.",
            );
        }

        // tags
        if TAGUEAVEIS.contains(&tipo.as_str())
            && !b.tem_atributo("tags")
            && !b.tem_atributo("labels")
        {
            c.add(
                "sem-tags",
                "Recurso sem tags",
                Risco::Baixo,
                b,
                None,
                format!(
                    "{} sem tags: na fatura e no inventário, é um prédio sem placa.",
                    endereco
                ),
                "tags = { Projeto = \"...\", Ambiente = \"...\", Dono = \"...\" } (ou default_tags no provider).",
            );
        }

        // count frágil por índice
        if b.tem_atributo("count") && corpo.contains("count.index") {
            c.add(
                "count-fragil",
                "count endereçado por índice",
                Risco::Medio,
                b,
                Some("count.index"),
                format!(
                    "{} usa count + count.index: tirar um item do meio renumera e recria os seguintes.",
                    endereco
                ),
                "Prefira for_each com mapa/conjunto de chaves estáveis.",
            );
        }
    }

    rel.achados = c.achados;
    rel.achados
        .sort_by(|a, b| b.risco.cmp(&a.risco).then(a.arquivo.cmp(&b.arquivo)).then(a.linha.cmp(&b.linha)));

    // ficha por recurso (para a maquete)
    for b in todos.iter().filter(|b| b.tipo == "resource") {
        let endereco = b.endereco();
        let meus: Vec<&Achado> = rel
            .achados
            .iter()
            .filter(|a| a.recurso == endereco)
            .collect();
        rel.recursos.push(RecursoInfo {
            tipo: b.rotulos.first().cloned().unwrap_or_default(),
            nome: b.rotulos.get(1).cloned().unwrap_or_default(),
            arquivo: b.arquivo.clone(),
            linha: b.linha,
            achados: meus.len(),
            pior: meus.iter().map(|a| a.risco).max(),
        });
    }

    rel
}

pub fn texto_relatorio(rel: &Relatorio) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "Arquivos lidos: {} · linhas: {}\n",
        rel.arquivos, rel.linhas
    ));
    s.push_str(&format!(
        "Inventário: {} resource(s), {} data, {} module(s), {} variable(s), {} output(s), {} provider(s)",
        rel.inventario.resources,
        rel.inventario.data,
        rel.inventario.modules,
        rel.inventario.variables,
        rel.inventario.outputs,
        rel.inventario.providers
    ));
    if rel.inventario.recursos_no_state > 0 {
        s.push_str(&format!(
            " · state local com {} recurso(s) gerenciado(s) (só contagem, valores não lidos)",
            rel.inventario.recursos_no_state
        ));
    }
    s.push_str("\n\n");
    if rel.achados.is_empty() {
        s.push_str("Nenhum achado: a base está conferida.\n");
    }
    for a in &rel.achados {
        s.push_str(&format!(
            "[{}] {} — {}:{} ({})\n  {}\n  {}\n  Correção: {}\n\n",
            a.risco.rotulo(),
            a.titulo,
            a.arquivo,
            a.linha,
            a.recurso,
            a.trecho,
            a.mensagem,
            a.correcao
        ));
    }
    s.push_str(&format!(
        "Resumo: {} achado(s) — {} alto(s), {} médio(s), {} baixo(s).\nNota do alicerce: {}/100 — {}.\n",
        rel.achados.len(),
        rel.contar(Risco::Alto),
        rel.contar(Risco::Medio),
        rel.contar(Risco::Baixo),
        rel.nota(),
        rel.veredito()
    ));
    s
}
