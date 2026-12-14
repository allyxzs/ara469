use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ara469::exemplo;
use ara469::grafico;
use ara469::nucleo::{analisar, texto_relatorio, ArquivoEntrada};
use ara469::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 469 · Alicerce — A base, conferida antes da obra.
Auditor local de infraestrutura como código (Terraform/OpenTofu).
Só lê texto: nunca roda terraform, nunca acessa rede nem state remoto.

Uso:
  ara469 demo              Audita o exemplo embutido (a loja com a base torta)
  ara469 scan [caminho]    Audita .tf/.tfvars de um arquivo ou diretório (padrão: .)
  ara469 serve [porta]     Maquete web em 127.0.0.1 (padrão: 4690)
  ara469 grafico [saida]   Regenera o gráfico SVG (padrão: assets/grafico.svg)
  ara469 help              Esta ajuda (também --help e -h)
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("help");
    match comando {
        "demo" => {
            let rel = analisar(&exemplo::arquivos());
            println!("ARA 469 · Alicerce — demo com o exemplo embutido\n");
            print!("{}", texto_relatorio(&rel));
            ExitCode::SUCCESS
        }
        "scan" => {
            let caminho = args.get(1).map(|s| s.as_str()).unwrap_or(".");
            match ler_caminho(Path::new(caminho)) {
                Ok(arquivos) => {
                    if arquivos.is_empty() {
                        eprintln!("Nenhum .tf/.tfvars legível em {}", caminho);
                        return ExitCode::from(2);
                    }
                    let rel = analisar(&arquivos);
                    println!("ARA 469 · Alicerce — auditoria de {}\n", caminho);
                    print!("{}", texto_relatorio(&rel));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Erro ao ler {}: {}", caminho, e);
                    ExitCode::from(2)
                }
            }
        }
        "serve" => {
            let porta = match args.get(1) {
                Some(texto) => match texto.parse::<u16>() {
                    Ok(p) => p,
                    Err(_) => {
                        eprintln!("Porta inválida: {}", texto);
                        return ExitCode::from(2);
                    }
                },
                None => PORTA_PADRAO,
            };
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("Não consegui abrir a maquete na porta {}: {}", porta, e);
                    ExitCode::from(2)
                }
            }
        }
        "grafico" => {
            let saida = args
                .get(1)
                .map(|s| s.as_str())
                .unwrap_or("assets/grafico.svg");
            match std::fs::write(saida, grafico::gerar_svg()) {
                Ok(()) => {
                    println!("Gráfico escrito em {}", saida);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Erro ao escrever {}: {}", saida, e);
                    ExitCode::from(2)
                }
            }
        }
        "help" | "--help" | "-h" => {
            print!("{}", AJUDA);
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("Comando desconhecido: {}\n", outro);
            print!("{}", AJUDA);
            ExitCode::from(2)
        }
    }
}

fn interessante(nome: &str) -> bool {
    nome.ends_with(".tf")
        || nome.ends_with(".tfvars")
        || nome.ends_with(".tfstate")
        || nome.ends_with(".tfstate.backup")
}

fn ler_caminho(caminho: &Path) -> std::io::Result<Vec<ArquivoEntrada>> {
    let mut arquivos = Vec::new();
    if caminho.is_file() {
        let conteudo = std::fs::read_to_string(caminho)?;
        let nome = caminho
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| caminho.display().to_string());
        arquivos.push(ArquivoEntrada::novo(&nome, &conteudo));
        return Ok(arquivos);
    }
    let mut pilha: Vec<PathBuf> = vec![caminho.to_path_buf()];
    let mut encontrados: Vec<PathBuf> = Vec::new();
    while let Some(dir) = pilha.pop() {
        for entrada in std::fs::read_dir(&dir)? {
            let entrada = entrada?;
            let p = entrada.path();
            let nome = entrada.file_name().to_string_lossy().to_string();
            if p.is_dir() {
                if nome != ".terraform" && nome != ".git" && nome != "target" {
                    pilha.push(p);
                }
            } else if interessante(&nome) {
                encontrados.push(p);
            }
        }
    }
    encontrados.sort();
    for p in encontrados {
        if let Ok(conteudo) = std::fs::read_to_string(&p) {
            let nome = p
                .strip_prefix(caminho)
                .unwrap_or(&p)
                .display()
                .to_string();
            arquivos.push(ArquivoEntrada::novo(&nome, &conteudo));
        }
    }
    Ok(arquivos)
}
