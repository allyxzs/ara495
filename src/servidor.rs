//! Servidor HTTP mínimo sobre TcpListener — só 127.0.0.1, só stdlib.
//! API JSON com 200/400/404/405.

use crate::demo;
use crate::desenho::{desenhar, soma_fnv};
use crate::dsl::analisar;
use crate::ui;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

pub const PORTA_PADRAO: u16 = 4950;
const MAX_CORPO: usize = 256 * 1024;

pub fn escapar_json(s: &str) -> String {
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

/// Extrai um campo string de um JSON simples ({"texto": "..."}),
/// com os escapes usuais e \uXXXX (incl. pares substitutos).
pub fn campo_texto_json(corpo: &str, campo: &str) -> Option<String> {
    let chave = format!("\"{campo}\"");
    let pos = corpo.find(&chave)? + chave.len();
    let resto = corpo[pos..].trim_start();
    let resto = resto.strip_prefix(':')?.trim_start();
    let mut chars = resto.chars();
    if chars.next()? != '"' {
        return None;
    }
    let mut out = String::new();
    let mut it = chars.peekable();
    while let Some(c) = it.next() {
        match c {
            '"' => return Some(out),
            '\\' => match it.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'b' => out.push('\u{0008}'),
                'f' => out.push('\u{000c}'),
                'u' => {
                    let hex: String = it.by_ref().take(4).collect();
                    let mut codigo = u32::from_str_radix(&hex, 16).ok()?;
                    if (0xD800..0xDC00).contains(&codigo) {
                        // par substituto: \uDC00–\uDFFF logo em seguida
                        if it.next()? == '\\' && it.next()? == 'u' {
                            let hex2: String = it.by_ref().take(4).collect();
                            let baixo = u32::from_str_radix(&hex2, 16).ok()?;
                            codigo = 0x10000 + ((codigo - 0xD800) << 10) + baixo.wrapping_sub(0xDC00);
                        }
                    }
                    out.push(char::from_u32(codigo).unwrap_or('\u{FFFD}'));
                }
                _ => return None,
            },
            c => out.push(c),
        }
    }
    None
}

fn json_erro(mensagem: &str) -> String {
    format!("{{\"ok\":false,\"erro\":\"{}\"}}", escapar_json(mensagem))
}

/// Núcleo da API, sem socket — testável diretamente.
/// Devolve (status, content-type, corpo).
pub fn responder(metodo: &str, caminho: &str, corpo: &str, porta: u16) -> (u16, &'static str, String) {
    let caminho = caminho.split('?').next().unwrap_or(caminho);
    match (metodo, caminho) {
        ("GET", "/") => (200, "text/html; charset=utf-8", ui::pagina()),
        ("GET", "/api/saude") => (
            200,
            "application/json; charset=utf-8",
            format!("{{\"ok\":true,\"servico\":\"ara495-diagramador\",\"porta\":{porta}}}"),
        ),
        ("GET", "/api/demo") => {
            let itens: Vec<String> = demo::resumos()
                .iter()
                .map(|r| {
                    format!(
                        "{{\"tipo\":\"{}\",\"titulo\":\"{}\",\"nos\":{},\"ligacoes\":{},\"notas\":{},\"largura\":{},\"altura\":{},\"bytes_svg\":{},\"soma\":\"{}\"}}",
                        r.diagrama.tipo.nome(),
                        escapar_json(&r.diagrama.titulo),
                        r.diagrama.nos.len(),
                        r.diagrama.ligacoes_efetivas(),
                        r.diagrama.notas.len(),
                        r.largura,
                        r.altura,
                        r.bytes_svg,
                        r.soma
                    )
                })
                .collect();
            (
                200,
                "application/json; charset=utf-8",
                format!("{{\"ok\":true,\"pranchas\":[{}]}}", itens.join(",")),
            )
        }
        ("POST", "/api/desenhar") | ("POST", "/api/analise") => {
            let texto = if corpo.trim_start().starts_with('{') {
                match campo_texto_json(corpo, "texto") {
                    Some(t) => t,
                    None => {
                        return (
                            400,
                            "application/json; charset=utf-8",
                            json_erro("JSON sem campo \"texto\" (string)"),
                        )
                    }
                }
            } else {
                corpo.to_string()
            };
            if texto.trim().is_empty() {
                return (400, "application/json; charset=utf-8", json_erro("texto vazio"));
            }
            match analisar(&texto) {
                Err(e) => (400, "application/json; charset=utf-8", json_erro(&e.to_string())),
                Ok(d) => {
                    let prancha = desenhar(&d);
                    let base = format!(
                        "\"ok\":true,\"tipo\":\"{}\",\"titulo\":\"{}\",\"nos\":{},\"ligacoes\":{},\"notas\":{},\"largura\":{},\"altura\":{},\"soma\":\"{}\"",
                        d.tipo.nome(),
                        escapar_json(&d.titulo),
                        d.nos.len(),
                        d.ligacoes_efetivas(),
                        d.notas.len(),
                        prancha.largura,
                        prancha.altura,
                        soma_fnv(&prancha.svg)
                    );
                    let corpo_json = if caminho == "/api/desenhar" {
                        format!("{{{base},\"svg\":\"{}\"}}", escapar_json(&prancha.svg))
                    } else {
                        format!("{{{base}}}")
                    };
                    (200, "application/json; charset=utf-8", corpo_json)
                }
            }
        }
        (_, "/") | (_, "/api/saude") | (_, "/api/demo") | (_, "/api/desenhar") | (_, "/api/analise") => {
            (405, "application/json; charset=utf-8", json_erro("método não permitido nesta rota"))
        }
        _ => (404, "application/json; charset=utf-8", json_erro("rota não encontrada")),
    }
}

fn tratar(mut fluxo: TcpStream, porta: u16) {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut cabecalho_fim: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match fluxo.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                dados.extend_from_slice(&buf[..n]);
                if cabecalho_fim.is_none() {
                    if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                        cabecalho_fim = Some(pos + 4);
                        let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                        for linha in cab.lines() {
                            if let Some(v) = linha.strip_prefix("content-length:") {
                                tamanho_corpo = v.trim().parse().unwrap_or(0);
                            }
                        }
                        if tamanho_corpo > MAX_CORPO {
                            let corpo = json_erro("corpo maior que 256 KiB");
                            let _ = fluxo.write_all(
                                format!(
                                    "HTTP/1.1 400 Bad Request\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                                    corpo.len(),
                                    corpo
                                )
                                .as_bytes(),
                            );
                            return;
                        }
                    } else if dados.len() > 64 * 1024 {
                        break;
                    }
                }
                if let Some(fim) = cabecalho_fim {
                    if dados.len() >= fim + tamanho_corpo {
                        break;
                    }
                }
            }
            Err(_) => return,
        }
    }
    let Some(fim) = cabecalho_fim else { return };
    let cabecalho = String::from_utf8_lossy(&dados[..fim]).to_string();
    let mut partes = cabecalho.lines().next().unwrap_or("").split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let corpo = String::from_utf8_lossy(&dados[fim..]).to_string();

    let (status, tipo, resposta) = responder(&metodo, &caminho, &corpo, porta);
    let razao = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "OK",
    };
    let _ = fluxo.write_all(
        format!(
            "HTTP/1.1 {status} {razao}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n{}",
            resposta.len(),
            resposta
        )
        .as_bytes(),
    );
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 495 · Diagramador na mesa: http://127.0.0.1:{porta}/  (Ctrl+C para guardar a régua)");
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || tratar(fluxo, porta));
        }
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn json_escapa_e_le_campo() {
        assert_eq!(escapar_json("a\"b\nç"), "a\\\"b\\nç");
        assert_eq!(
            campo_texto_json("{\"texto\": \"no A processo \\\"x\\\"\\nA -> A\"}", "texto").unwrap(),
            "no A processo \"x\"\nA -> A"
        );
        assert_eq!(campo_texto_json("{\"texto\": \"\\u00e7\"}", "texto").unwrap(), "ç");
        assert!(campo_texto_json("{\"outro\": 1}", "texto").is_none());
    }

    #[test]
    fn rotas_e_status() {
        assert_eq!(responder("GET", "/api/saude", "", 4950).0, 200);
        assert_eq!(responder("GET", "/api/demo", "", 4950).0, 200);
        assert_eq!(responder("GET", "/", "", 4950).0, 200);
        assert_eq!(responder("GET", "/nada", "", 4950).0, 404);
        assert_eq!(responder("DELETE", "/api/demo", "", 4950).0, 405);
        assert_eq!(responder("GET", "/api/desenhar", "", 4950).0, 405);
        assert_eq!(responder("POST", "/api/desenhar", "", 4950).0, 400);
        assert_eq!(responder("POST", "/api/desenhar", "{\"texto\": \"blá\"}", 4950).0, 400);
        let (status, _, corpo) = responder(
            "POST",
            "/api/desenhar",
            "{\"texto\": \"no A inicio \\\"Oi\\\"\"}",
            4950,
        );
        assert_eq!(status, 200);
        assert!(corpo.contains("\\u003c") || corpo.contains("<svg"));
        assert!(corpo.contains("\"nos\":1"));
    }
}
