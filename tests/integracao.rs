use ara469::exemplo;
use ara469::grafico;
use ara469::json::{campo_string, relatorio_json};
use ara469::nucleo::{analisar, ArquivoEntrada, Risco};
use ara469::web::rotear;

fn rel_demo() -> ara469::nucleo::Relatorio {
    analisar(&exemplo::arquivos())
}

fn regras(rel: &ara469::nucleo::Relatorio, regra: &str) -> usize {
    rel.achados.iter().filter(|a| a.regra == regra).count()
}

fn um(codigo: &str) -> ara469::nucleo::Relatorio {
    analisar(&[ArquivoEntrada::novo("main.tf", codigo)])
}

#[test]
fn demo_ancoras() {
    let rel = rel_demo();
    assert_eq!(rel.arquivos, 3);
    assert_eq!(rel.linhas, 67);
    assert_eq!(rel.inventario.resources, 4);
    assert_eq!(rel.inventario.data, 0);
    assert_eq!(rel.inventario.modules, 1);
    assert_eq!(rel.inventario.variables, 3);
    assert_eq!(rel.inventario.outputs, 2);
    assert_eq!(rel.inventario.providers, 1);
    assert_eq!(rel.achados.len(), 17);
    assert_eq!(rel.contar(Risco::Alto), 6);
    assert_eq!(rel.contar(Risco::Medio), 6);
    assert_eq!(rel.contar(Risco::Baixo), 5);
    assert_eq!(rel.nota(), 23);
    assert_eq!(rel.veredito(), "não concretar: risco estrutural");
}

#[test]
fn demo_por_regra() {
    let rel = rel_demo();
    assert_eq!(regras(&rel, "publico"), 3);
    assert_eq!(regras(&rel, "sem-criptografia"), 2);
    assert_eq!(regras(&rel, "sem-backup"), 1);
    assert_eq!(regras(&rel, "sem-tags"), 3);
    assert_eq!(regras(&rel, "segredo-sem-sensitive"), 1);
    assert_eq!(regras(&rel, "variavel-sem-tipo"), 1);
    assert_eq!(regras(&rel, "variavel-nao-usada"), 1);
    assert_eq!(regras(&rel, "provider-sem-pin"), 1);
    assert_eq!(regras(&rel, "backend-local"), 1);
    assert_eq!(regras(&rel, "count-fragil"), 1);
    assert_eq!(regras(&rel, "output-segredo"), 1);
    assert_eq!(regras(&rel, "modulo-sem-versao"), 1);
}

#[test]
fn demo_por_recurso() {
    let rel = rel_demo();
    let busca = |nome: &str| rel.recursos.iter().find(|r| r.nome == nome).unwrap();
    assert_eq!(busca("web").achados, 2);
    assert_eq!(busca("assets").achados, 3);
    assert_eq!(busca("principal").achados, 4);
    assert_eq!(busca("app").achados, 1);
    assert_eq!(busca("principal").pior, Some(Risco::Alto));
    assert_eq!(busca("app").pior, Some(Risco::Medio));
}

#[test]
fn exemplo_em_disco_igual_ao_embutido() {
    for arq in exemplo::arquivos() {
        let caminho = format!("{}/exemplo/{}", env!("CARGO_MANIFEST_DIR"), arq.nome);
        let disco = std::fs::read_to_string(&caminho).unwrap();
        assert_eq!(disco, arq.conteudo, "exemplo/{} divergiu", arq.nome);
    }
}

#[test]
fn projeto_arrumado_sem_achados() {
    let codigo = r#"
terraform {
  required_providers {
    aws = {
      source  = "hashicorp/aws"
      version = "~> 5.0"
    }
  }
  backend "s3" {
    bucket = "meu-state"
    key    = "loja/terraform.tfstate"
    region = "sa-east-1"
  }
}

provider "aws" {
  region = "sa-east-1"
}

variable "db_password" {
  type      = string
  sensitive = true
}

resource "aws_db_instance" "principal" {
  engine                  = "postgres"
  publicly_accessible     = false
  storage_encrypted       = true
  backup_retention_period = 7
  password                = var.db_password
  tags = {
    Projeto = "loja"
  }
}

module "rede" {
  source = "./modules/rede"
}

output "endpoint" {
  value = aws_db_instance.principal.endpoint
}
"#;
    let rel = um(codigo);
    assert_eq!(rel.achados.len(), 0, "{:?}", rel.achados);
    assert_eq!(rel.nota(), 100);
}

#[test]
fn comentarios_e_strings_nao_enganam() {
    let codigo = r#"
# resource "aws_s3_bucket" "fantasma" { acl = "public-read" }
resource "aws_s3_bucket" "real" {
  bucket = "texto com } chave e 0.0.0.0/0 dentro de string de descricao"
  // acl = "public-read"
  tags = { Projeto = "loja" }
  server_side_encryption_configuration {
    rule {
      apply_server_side_encryption_by_default {
        sse_algorithm = "AES256"
      }
    }
  }
}
"#;
    let rel = um(codigo);
    assert_eq!(rel.inventario.resources, 1);
    // a string menciona 0.0.0.0/0: o parser textual acusa (limitação declarada),
    // mas o comentário com public-read não vira achado
    assert_eq!(regras(&rel, "publico"), 1);
    assert_eq!(regras(&rel, "sem-criptografia"), 0);
    assert_eq!(regras(&rel, "sem-tags"), 0);
}

#[test]
fn backend_local_explicito() {
    let rel = um("terraform {\n  backend \"local\" {\n    path = \"state.tfstate\"\n  }\n}\n");
    assert_eq!(regras(&rel, "backend-local"), 1);
}

#[test]
fn variavel_usada_sem_declarar() {
    let rel = um("resource \"aws_instance\" \"app\" {\n  ami = var.imagem\n  tags = { Projeto = \"x\" }\n}\n");
    assert_eq!(regras(&rel, "variavel-nao-declarada"), 1);
}

#[test]
fn modulo_local_sem_versao_nao_acusa() {
    let rel = um("module \"rede\" {\n  source = \"./modules/rede\"\n}\n");
    assert_eq!(regras(&rel, "modulo-sem-versao"), 0);
}

#[test]
fn for_each_nao_e_count_fragil() {
    let codigo = "variable \"subnets\" {\n  type = map(string)\n}\nresource \"aws_instance\" \"app\" {\n  for_each  = var.subnets\n  subnet_id = each.value\n  tags = { Projeto = \"x\" }\n}\n";
    let rel = um(codigo);
    assert_eq!(regras(&rel, "count-fragil"), 0);
}

#[test]
fn backup_zerado_acusa() {
    let codigo = "resource \"aws_db_instance\" \"db\" {\n  storage_encrypted = true\n  backup_retention_period = 0\n  tags = { Projeto = \"x\" }\n}\n";
    let rel = um(codigo);
    assert_eq!(regras(&rel, "sem-backup"), 1);
    assert_eq!(regras(&rel, "sem-criptografia"), 0);
}

#[test]
fn tfstate_so_conta_metadados() {
    let state = "{\"resources\":[{\"mode\": \"managed\",\"type\":\"aws_instance\",\"instances\":[{\"attributes\":{\"password\":\"SEGREDO-QUE-NAO-PODE-SAIR\"}}]},{\"mode\": \"managed\",\"type\":\"aws_s3_bucket\"},{\"mode\": \"data\",\"type\":\"aws_ami\"}]}";
    let rel = analisar(&[
        ArquivoEntrada::novo("main.tf", "resource \"aws_vpc\" \"rede\" {\n  tags = { Projeto = \"x\" }\n}\n"),
        ArquivoEntrada::novo("terraform.tfstate", state),
    ]);
    assert_eq!(rel.inventario.recursos_no_state, 2);
    let texto = ara469::nucleo::texto_relatorio(&rel);
    assert!(!texto.contains("SEGREDO-QUE-NAO-PODE-SAIR"));
    assert!(!relatorio_json(&rel).contains("SEGREDO-QUE-NAO-PODE-SAIR"));
}

#[test]
fn grafico_deterministico_e_igual_ao_asset() {
    let a = grafico::gerar_svg();
    let b = grafico::gerar_svg();
    assert_eq!(a, b);
    assert!(a.ends_with('\n'));
    assert!(a.contains("nota 23/100"));
    let caminho = format!("{}/assets/grafico.svg", env!("CARGO_MANIFEST_DIR"));
    let disco = std::fs::read_to_string(&caminho).unwrap();
    assert_eq!(disco, a);
}

#[test]
fn json_da_demo() {
    let json = relatorio_json(&rel_demo());
    assert!(json.contains("\"nota\":23"));
    assert!(json.contains("\"resources\":4"));
    assert!(json.contains("\"regra\":\"publico\""));
    assert!(json.contains("\"nome\":\"principal\""));
}

#[test]
fn campo_string_do_scan() {
    let corpo = "{\"codigo\":\"resource \\\"aws_vpc\\\" \\\"rede\\\" {\\n}\",\"nome\":\"rede.tf\"}";
    assert_eq!(
        campo_string(corpo, "codigo").unwrap(),
        "resource \"aws_vpc\" \"rede\" {\n}"
    );
    assert_eq!(campo_string(corpo, "nome").unwrap(), "rede.tf");
    assert!(campo_string("{}", "codigo").is_none());
}

#[test]
fn api_rotas() {
    let (status, _, corpo) = rotear("GET", "/", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("Alicerce"));
    assert!(!corpo.contains("http://cdn"));
    assert!(!corpo.contains("https://fonts"));

    let (status, _, corpo) = rotear("GET", "/api/saude", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"ok\":true"));

    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"nota\":23"));

    let (status, _, _) = rotear("POST", "/api/scan", "{\"codigo\":\"resource \\\"aws_vpc\\\" \\\"r\\\" {}\"}");
    assert_eq!(status, "200 OK");

    let (status, _, _) = rotear("POST", "/api/scan", "{}");
    assert_eq!(status, "400 Bad Request");

    let (status, _, _) = rotear("GET", "/nada", "");
    assert_eq!(status, "404 Not Found");

    let (status, _, _) = rotear("POST", "/api/demo", "");
    assert_eq!(status, "405 Method Not Allowed");

    let (status, _, _) = rotear("DELETE", "/", "");
    assert_eq!(status, "405 Method Not Allowed");
}
