use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::process::{Command, ExitCode};

use snip::Biblioteca;

const AJUDA: &str = "uso: snip [-f arquivo] <comando>

  list                   lista todos os snippets
  find <termo>           busca por nome ou comando
  add <nome> <comando>   salva (ou substitui) um snippet
  rm <nome>              remove um snippet
  run <nome>             mostra o comando e pede confirmação antes de executar

O arquivo padrão é ~/.config/snip/snippets.tsv (ou $SNIP_FILE).";

fn caminho_padrao() -> PathBuf {
    if let Ok(p) = std::env::var("SNIP_FILE") {
        return PathBuf::from(p);
    }
    let base = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|_| PathBuf::from("."));
    base.join("snip").join("snippets.tsv")
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut caminho = caminho_padrao();
    if args.first().map(String::as_str) == Some("-f") && args.len() >= 2 {
        caminho = PathBuf::from(&args[1]);
        args.drain(0..2);
    }
    if let Some(parent) = caminho.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut biblioteca = match Biblioteca::abrir(&caminho) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("snip: {e}");
            return ExitCode::FAILURE;
        }
    };

    let resultado = match args.first().map(String::as_str) {
        None | Some("-h") | Some("--help") => {
            println!("{AJUDA}");
            Ok(())
        }
        Some("list") => {
            listar(&biblioteca.snippets.iter().collect::<Vec<_>>());
            Ok(())
        }
        Some("find") if args.len() == 2 => {
            listar(&biblioteca.buscar(&args[1]));
            Ok(())
        }
        Some("add") if args.len() >= 3 => biblioteca.adicionar(&args[1], &args[2..].join(" ")),
        Some("rm") if args.len() == 2 => biblioteca.remover(&args[1]),
        Some("run") if args.len() == 2 => rodar(&biblioteca, &args[1]),
        Some(_) => Err(format!("uso inválido\n\n{AJUDA}")),
    };

    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("snip: {e}");
            ExitCode::FAILURE
        }
    }
}

fn listar(snippets: &[&snip::Snippet]) {
    if snippets.is_empty() {
        println!("(nenhum snippet)");
    }
    for s in snippets {
        println!("{:<18} {}", s.nome, s.comando);
    }
}

fn rodar(biblioteca: &Biblioteca, nome: &str) -> Result<(), String> {
    let s = biblioteca
        .obter(nome)
        .ok_or_else(|| format!("snippet não encontrado: {nome}"))?;
    println!("$ {}", s.comando);
    print!("executar? [s/N] ");
    io::stdout().flush().map_err(|e| e.to_string())?;
    let mut resposta = String::new();
    io::stdin()
        .lock()
        .read_line(&mut resposta)
        .map_err(|e| e.to_string())?;
    if !resposta.trim().eq_ignore_ascii_case("s") {
        println!("cancelado");
        return Ok(());
    }
    let status = Command::new("sh")
        .arg("-c")
        .arg(&s.comando)
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("comando terminou com código {:?}", status.code()))
    }
}
