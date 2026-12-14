//! A DSL do Diagramador: texto simples, uma instrução por linha.
//!
//! ```text
//! tipo: fluxograma
//! titulo: Revisão da prancha
//! no A inicio "Começo"
//! no B processo "Ler o texto"
//! no C decisao "Está válido?"
//! no D fim "Entregar"
//! A -> B
//! B -> C
//! C -> D : sim
//! C -> B : não
//! ```
//!
//! Sequência usa `ator` e mensagens (`-->` é resposta tracejada, `nota` anota).
//! Organograma usa `cargo ... pai=Outro` (ou `Pai > Filho`).

use std::collections::HashMap;
use std::fmt;

pub const MAX_NOS: usize = 200;
pub const MAX_LIGACOES: usize = 400;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Fluxograma,
    Sequencia,
    Organograma,
}

impl Tipo {
    pub fn nome(&self) -> &'static str {
        match self {
            Tipo::Fluxograma => "fluxograma",
            Tipo::Sequencia => "sequencia",
            Tipo::Organograma => "organograma",
        }
    }
    pub fn rotulo(&self) -> &'static str {
        match self {
            Tipo::Fluxograma => "Fluxograma",
            Tipo::Sequencia => "Sequência",
            Tipo::Organograma => "Organograma",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct No {
    pub id: String,
    pub rotulo: String,
    pub forma: String,
    pub pai: Option<String>,
    pub linha: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ligacao {
    pub de: String,
    pub para: String,
    pub rotulo: String,
    pub tracejada: bool,
    pub linha: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagrama {
    pub tipo: Tipo,
    pub titulo: String,
    pub nos: Vec<No>,
    pub ligacoes: Vec<Ligacao>,
    pub notas: Vec<(String, String)>,
}

impl Diagrama {
    pub fn indice(&self, id: &str) -> Option<usize> {
        self.nos.iter().position(|n| n.id == id)
    }
    /// No organograma as ligações nascem do `pai=`; nos outros, das setas.
    pub fn ligacoes_efetivas(&self) -> usize {
        if self.tipo == Tipo::Organograma {
            self.nos.iter().filter(|n| n.pai.is_some()).count()
        } else {
            self.ligacoes.len()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Erro {
    pub linha: usize,
    pub mensagem: String,
}

impl fmt::Display for Erro {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.linha == 0 {
            write!(f, "{}", self.mensagem)
        } else {
            write!(f, "linha {}: {}", self.linha, self.mensagem)
        }
    }
}
impl std::error::Error for Erro {}

fn erro(linha: usize, mensagem: impl Into<String>) -> Erro {
    Erro { linha, mensagem: mensagem.into() }
}

fn id_valido(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 40
        && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        && !id.chars().next().unwrap().is_ascii_digit()
}

/// Extrai o primeiro trecho entre aspas e devolve (antes, dentro, depois).
fn extrair_aspas(s: &str) -> Option<(String, String, String)> {
    let ini = s.find('"')?;
    let resto = &s[ini + 1..];
    let fim = resto.find('"')?;
    Some((
        s[..ini].to_string(),
        resto[..fim].to_string(),
        resto[fim + 1..].to_string(),
    ))
}

const FORMAS_FLUXO: [&str; 6] = ["inicio", "fim", "processo", "decisao", "documento", "entrada"];

pub fn analisar(texto: &str) -> Result<Diagrama, Erro> {
    let mut tipo: Option<Tipo> = None;
    let mut titulo = String::new();
    let mut nos: Vec<No> = Vec::new();
    let mut posicao: HashMap<String, usize> = HashMap::new();
    let mut ligacoes: Vec<Ligacao> = Vec::new();
    let mut notas: Vec<(String, String, usize)> = Vec::new();
    // Relações Pai > Filho aplicadas depois de todas as declarações.
    let mut filiacoes: Vec<(String, String, usize)> = Vec::new();

    for (i, bruta) in texto.lines().enumerate() {
        let linha = i + 1;
        let s = bruta.trim();
        if s.is_empty() || s.starts_with('#') {
            continue;
        }
        let minuscula = s.to_lowercase();

        if let Some(v) = minuscula.strip_prefix("tipo:").or_else(|| minuscula.strip_prefix("tipo=")) {
            let v = v.trim();
            let novo = match v {
                "fluxograma" | "fluxo" => Tipo::Fluxograma,
                "sequencia" | "sequência" => Tipo::Sequencia,
                "organograma" | "org" => Tipo::Organograma,
                outro => {
                    return Err(erro(
                        linha,
                        format!("tipo desconhecido '{outro}' (use fluxograma, sequencia ou organograma)"),
                    ))
                }
            };
            if tipo.is_some() {
                return Err(erro(linha, "tipo declarado duas vezes"));
            }
            tipo = Some(novo);
            continue;
        }
        if minuscula.starts_with("titulo:") || minuscula.starts_with("título:") {
            titulo = s.splitn(2, ':').nth(1).unwrap_or("").trim().to_string();
            continue;
        }

        // Declaração: no / cargo / ator
        let mut palavras = s.splitn(2, char::is_whitespace);
        let cabeca = palavras.next().unwrap_or("").to_lowercase();
        if ["no", "nó", "cargo", "ator"].contains(&cabeca.as_str()) {
            let resto = palavras.next().unwrap_or("").trim();
            if resto.is_empty() {
                return Err(erro(linha, format!("'{cabeca}' sem identificador")));
            }
            let (antes, rotulo_aspas, depois) = match extrair_aspas(resto) {
                Some((a, d, dep)) => (a, Some(d), dep),
                None => (resto.to_string(), None, String::new()),
            };
            let mut tokens: Vec<String> = antes
                .split_whitespace()
                .map(|t| t.trim_matches(|c| c == '[' || c == ']').to_string())
                .collect();
            tokens.extend(depois.split_whitespace().map(|t| t.to_string()));
            if tokens.is_empty() {
                return Err(erro(linha, format!("'{cabeca}' sem identificador")));
            }
            let id = tokens.remove(0);
            if !id_valido(&id) {
                return Err(erro(
                    linha,
                    format!("identificador inválido '{id}' (letras, dígitos, _ e -, sem começar por dígito)"),
                ));
            }
            if posicao.contains_key(&id) {
                return Err(erro(linha, format!("identificador '{id}' declarado duas vezes")));
            }
            let mut forma = match cabeca.as_str() {
                "ator" => "ator".to_string(),
                "cargo" => "cargo".to_string(),
                _ => "processo".to_string(),
            };
            let mut pai: Option<String> = None;
            for tok in &tokens {
                let t = tok.to_lowercase();
                if let Some(p) = t.strip_prefix("pai=") {
                    // pai= preserva o id como escrito (ids são sensíveis a caixa)
                    let original = tok[4..].to_string();
                    if !id_valido(&original) {
                        return Err(erro(linha, format!("pai inválido '{p}'")));
                    }
                    pai = Some(original);
                } else if FORMAS_FLUXO.contains(&t.as_str())
                    || t == "decisão"
                    || t == "início"
                {
                    forma = match t.as_str() {
                        "decisão" => "decisao".to_string(),
                        "início" => "inicio".to_string(),
                        _ => t.clone(),
                    };
                } else {
                    return Err(erro(
                        linha,
                        format!("termo não reconhecido '{tok}' (formas: {}; ou pai=Outro)", FORMAS_FLUXO.join(", ")),
                    ));
                }
            }
            let rotulo = rotulo_aspas.unwrap_or_else(|| id.clone());
            if rotulo.trim().is_empty() {
                return Err(erro(linha, format!("rótulo vazio para '{id}'")));
            }
            if nos.len() >= MAX_NOS {
                return Err(erro(linha, format!("limite de {MAX_NOS} nós por prancha")));
            }
            posicao.insert(id.clone(), nos.len());
            nos.push(No { id, rotulo, forma, pai, linha });
            continue;
        }

        if cabeca == "nota" {
            let resto = palavras.next().unwrap_or("").trim();
            // nota Ator : texto   |   nota Ator "texto"
            if let Some((antes, dentro, _)) = extrair_aspas(resto) {
                let ator = antes.trim().to_string();
                if !id_valido(&ator) || dentro.trim().is_empty() {
                    return Err(erro(linha, "nota precisa de ator e texto: nota Ator \"texto\""));
                }
                notas.push((ator, dentro, linha));
            } else if let Some((ator, txt)) = resto.split_once(':') {
                let ator = ator.trim().to_string();
                if !id_valido(&ator) || txt.trim().is_empty() {
                    return Err(erro(linha, "nota precisa de ator e texto: nota Ator : texto"));
                }
                notas.push((ator, txt.trim().to_string(), linha));
            } else {
                return Err(erro(linha, "nota precisa de ator e texto: nota Ator : texto"));
            }
            continue;
        }

        // Setas: A -> B : rótulo   |   A --> B : resposta
        let seta = if s.contains("-->") {
            Some(("-->", true))
        } else if s.contains("->") {
            Some(("->", false))
        } else {
            None
        };
        if let Some((simbolo, tracejada)) = seta {
            let (esq, dir) = s.split_once(simbolo).unwrap();
            let de = esq.trim().to_string();
            let dir = dir.trim();
            let (para, rotulo) = match dir.split_once(':') {
                Some((p, r)) => (p.trim().to_string(), r.trim().to_string()),
                None => (dir.to_string(), String::new()),
            };
            if !id_valido(&de) || !id_valido(&para) {
                return Err(erro(linha, format!("seta malformada '{s}' (esperado: A -> B : rótulo)")));
            }
            if ligacoes.len() >= MAX_LIGACOES {
                return Err(erro(linha, format!("limite de {MAX_LIGACOES} ligações por prancha")));
            }
            ligacoes.push(Ligacao { de, para, rotulo, tracejada, linha });
            continue;
        }

        // Filiação do organograma: Pai > Filho
        if s.contains('>') {
            let (esq, dir) = s.split_once('>').unwrap();
            let (pai, filho) = (esq.trim().to_string(), dir.trim().to_string());
            if !id_valido(&pai) || !id_valido(&filho) {
                return Err(erro(linha, format!("filiação malformada '{s}' (esperado: Pai > Filho)")));
            }
            filiacoes.push((pai, filho, linha));
            continue;
        }

        return Err(erro(
            linha,
            format!("não entendi '{s}' — veja a sintaxe em help ou nos exemplos"),
        ));
    }

    let tipo = tipo.unwrap_or(Tipo::Fluxograma);
    if nos.is_empty() {
        return Err(erro(0, "prancha vazia: declare ao menos um nó (no, ator ou cargo)"));
    }

    for (pai, filho, linha) in &filiacoes {
        let Some(&idx) = posicao.get(filho) else {
            return Err(erro(*linha, format!("'{filho}' não foi declarado")));
        };
        if !posicao.contains_key(pai) {
            return Err(erro(*linha, format!("'{pai}' não foi declarado")));
        }
        if nos[idx].pai.is_some() {
            return Err(erro(*linha, format!("'{filho}' já tem pai declarado")));
        }
        nos[idx].pai = Some(pai.clone());
    }

    for lig in &ligacoes {
        for ponta in [&lig.de, &lig.para] {
            if !posicao.contains_key(ponta.as_str()) {
                return Err(erro(lig.linha, format!("'{ponta}' não foi declarado")));
            }
        }
    }
    let mut notas_ok = Vec::new();
    for (ator, txt, linha) in notas {
        if !posicao.contains_key(&ator) {
            return Err(erro(linha, format!("nota para '{ator}', que não foi declarado")));
        }
        notas_ok.push((ator, txt));
    }

    if tipo == Tipo::Organograma {
        for no in &nos {
            if let Some(pai) = &no.pai {
                if pai == &no.id {
                    return Err(erro(no.linha, format!("'{pai}' não pode ser pai de si mesmo")));
                }
                if !posicao.contains_key(pai) {
                    return Err(erro(no.linha, format!("pai '{pai}' de '{}' não foi declarado", no.id)));
                }
            }
        }
        // Ciclo: subir a cadeia de pais de cada nó.
        for no in &nos {
            let mut atual = no;
            for _ in 0..=nos.len() {
                match &atual.pai {
                    None => break,
                    Some(p) => {
                        atual = &nos[posicao[p]];
                        if atual.id == no.id {
                            return Err(erro(no.linha, format!("ciclo no organograma envolvendo '{}'", no.id)));
                        }
                    }
                }
            }
        }
    }

    if titulo.is_empty() {
        titulo = match tipo {
            Tipo::Fluxograma => "Fluxograma sem título".to_string(),
            Tipo::Sequencia => "Sequência sem título".to_string(),
            Tipo::Organograma => "Organograma sem título".to_string(),
        };
    }

    Ok(Diagrama { tipo, titulo, nos, ligacoes, notas: notas_ok })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn fluxograma_basico() {
        let d = analisar("tipo: fluxograma\ntitulo: T\nno A inicio \"Começo\"\nno B fim \"Fim\"\nA -> B : vai\n").unwrap();
        assert_eq!(d.tipo, Tipo::Fluxograma);
        assert_eq!(d.nos.len(), 2);
        assert_eq!(d.ligacoes[0].rotulo, "vai");
        assert_eq!(d.nos[0].forma, "inicio");
    }

    #[test]
    fn sequencia_com_nota_e_tracejada() {
        let d = analisar("tipo: sequência\nator Cliente\nator Servidor\nCliente -> Servidor : pedido\nServidor --> Cliente : resposta\nnota Servidor : valida\n").unwrap();
        assert_eq!(d.tipo, Tipo::Sequencia);
        assert!(d.ligacoes[1].tracejada);
        assert_eq!(d.notas.len(), 1);
    }

    #[test]
    fn organograma_pai_e_filiacao() {
        let d = analisar("tipo: organograma\ncargo Dir \"Diretoria\"\ncargo Prod \"Produto\" pai=Dir\ncargo Eng \"Engenharia\"\nDir > Eng\n").unwrap();
        assert_eq!(d.ligacoes_efetivas(), 2);
        assert_eq!(d.nos[2].pai.as_deref(), Some("Dir"));
    }

    #[test]
    fn erros_tem_linha() {
        assert_eq!(analisar("no A processo \"x\"\nno A processo \"y\"\n").unwrap_err().linha, 2);
        assert_eq!(analisar("no A processo \"x\"\nA -> Z\n").unwrap_err().linha, 2);
        assert!(analisar("tipo: pizza\nno A processo \"x\"\n").is_err());
        assert!(analisar("   \n# só comentário\n").is_err());
        assert!(analisar("no 9A processo \"x\"\n").is_err());
        assert!(analisar("blá blá blá\n").is_err());
    }

    #[test]
    fn ciclo_no_organograma_e_recusado() {
        let r = analisar("tipo: organograma\ncargo A \"A\" pai=B\ncargo B \"B\" pai=A\n");
        assert!(r.is_err());
        assert!(r.unwrap_err().mensagem.contains("ciclo"));
    }

    #[test]
    fn forma_entre_colchetes_e_acentos() {
        let d = analisar("no A [decisão] \"Vale?\"\nno B [início] \"Oi\"\nB -> A\n").unwrap();
        assert_eq!(d.nos[0].forma, "decisao");
        assert_eq!(d.nos[1].forma, "inicio");
        assert_eq!(d.tipo, Tipo::Fluxograma); // padrão
    }
}
