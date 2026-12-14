//! CLI do ARA 495 Diagramador: demo, serve, grafico, desenhar, analise, help.

use ara495_diagramador::demo;
use ara495_diagramador::desenho::{desenhar, soma_fnv};
use ara495_diagramador::dsl::analisar;
use ara495_diagramador::servidor::{servir, PORTA_PADRAO};
use std::io::Read;
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 495 · Diagramador — texto entra, prancha sai.
Diagramas a partir de texto (DSL própria) gerando SVG local:
fluxograma, sequência e organograma. 100% local e privado.

Uso:
  ara495 demo                     três pranchas de demonstração (determinística)
  ara495 serve [porta]            mesa de desenho em http://127.0.0.1:4950/
  ara495 grafico [caminho]        grava a prancha da demo (padrão: assets/grafico.svg)
  ara495 desenhar <arq|-> [saida] traça o diagrama do arquivo (padrão: stdout)
  ara495 analise <arq|->          conta nós, ligações e mede a prancha, sem desenhar
  ara495 help                     esta ajuda

DSL (uma instrução por linha, # comenta):
  tipo: fluxograma | sequencia | organograma
  titulo: Revisão da prancha
  no A inicio \"Começo\"            formas: inicio, fim, processo, decisao,
  no B decisao \"Está válido?\"     documento, entrada
  A -> B : sim                    seta com rótulo opcional
  ator Cliente \"Cliente\"          (sequência)  Cliente -> Mesa : pedido
  Mesa --> Cliente : resposta     --> é resposta tracejada
  nota Mesa : tudo local          (sequência) anotação ao lado do ator
  cargo Prod \"Produto\" pai=Dir   (organograma) ou: Dir > Prod

Exemplos prontos em exemplos/. Nada sai da sua máquina:
o servidor escuta só em 127.0.0.1 e não há rede nem nuvem.
";

fn ler_entrada(caminho: &str) -> Result<String, String> {
    if caminho == "-" {
        let mut s = String::new();
        std::io::stdin()
            .read_to_string(&mut s)
            .map_err(|e| format!("não consegui ler stdin: {e}"))?;
        Ok(s)
    } else {
        std::fs::read_to_string(caminho)
            .map_err(|e| format!("não consegui ler '{caminho}': {e}"))
    }
}

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("help");
    match comando {
        "help" | "-h" | "--help" | "ajuda" => {
            print!("{AJUDA}");
            Ok(())
        }
        "demo" => {
            print!("{}", demo::texto_demo());
            Ok(())
        }
        "serve" | "servir" => {
            let porta: u16 = match args.get(1) {
                None => PORTA_PADRAO,
                Some(p) => p
                    .parse()
                    .map_err(|_| format!("porta inválida '{p}' (use 1024–65535)"))?,
            };
            servir(porta).map_err(|e| format!("não consegui abrir 127.0.0.1:{porta}: {e}"))
        }
        "grafico" | "gráfico" => {
            let caminho = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            let svg = &demo::resumos()[0].svg;
            if let Some(pai) = std::path::Path::new(caminho).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai)
                        .map_err(|e| format!("não consegui criar '{}': {e}", pai.display()))?;
                }
            }
            std::fs::write(caminho, svg)
                .map_err(|e| format!("não consegui gravar '{caminho}': {e}"))?;
            println!(
                "Prancha da demo gravada em {caminho} ({} bytes, soma {})",
                svg.len(),
                soma_fnv(svg)
            );
            Ok(())
        }
        "desenhar" => {
            let entrada = args.get(1).ok_or("uso: ara495 desenhar <arquivo|-> [saida.svg]")?;
            let texto = ler_entrada(entrada)?;
            let diagrama = analisar(&texto).map_err(|e| e.to_string())?;
            let prancha = desenhar(&diagrama);
            match args.get(2).map(|s| s.as_str()) {
                None | Some("-") => print!("{}", prancha.svg),
                Some(saida) => {
                    std::fs::write(saida, &prancha.svg)
                        .map_err(|e| format!("não consegui gravar '{saida}': {e}"))?;
                    println!(
                        "{} \"{}\" traçado em {saida}: {} nós, {} ligações, {}x{}, {} bytes, soma {}",
                        diagrama.tipo.rotulo(),
                        diagrama.titulo,
                        diagrama.nos.len(),
                        diagrama.ligacoes_efetivas(),
                        prancha.largura,
                        prancha.altura,
                        prancha.svg.len(),
                        soma_fnv(&prancha.svg)
                    );
                }
            }
            Ok(())
        }
        "analise" | "análise" => {
            let entrada = args.get(1).ok_or("uso: ara495 analise <arquivo|->")?;
            let texto = ler_entrada(entrada)?;
            let diagrama = analisar(&texto).map_err(|e| e.to_string())?;
            let prancha = desenhar(&diagrama);
            println!("tipo: {}", diagrama.tipo.nome());
            println!("titulo: {}", diagrama.titulo);
            println!("nos: {}", diagrama.nos.len());
            println!("ligacoes: {}", diagrama.ligacoes_efetivas());
            println!("notas: {}", diagrama.notas.len());
            println!("prancha: {}x{}", prancha.largura, prancha.altura);
            println!("svg_bytes: {}", prancha.svg.len());
            println!("soma: {}", soma_fnv(&prancha.svg));
            Ok(())
        }
        outro => Err(format!("comando desconhecido '{outro}' — rode: ara495 help")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(mensagem) => {
            eprintln!("erro: {mensagem}");
            ExitCode::from(2)
        }
    }
}
