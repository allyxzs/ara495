//! Demo determinística: as mesmas três pranchas, os mesmos números,
//! em qualquer máquina e dentro de qualquer clone.

use crate::desenho::{desenhar, soma_fnv};
use crate::dsl::{analisar, Diagrama};

pub const FLUXO: &str = "\
tipo: fluxograma
titulo: Revisão da prancha
no A inicio \"Receber o texto\"
no B processo \"Traçar o diagrama\"
no C decisao \"Está legível?\"
no D documento \"Prancha em SVG\"
no E fim \"Entregar\"
A -> B
B -> C
C -> D : sim
C -> B : não, refazer
D -> E
";

pub const SEQUENCIA: &str = "\
tipo: sequencia
titulo: Pedido na mesa de desenho
ator Cliente \"Cliente\"
ator Mesa \"Diagramador\"
ator Arquivo \"Arquivo SVG\"
Cliente -> Mesa : texto da DSL
Mesa -> Mesa : conferir a sintaxe
Mesa -> Arquivo : gravar a prancha
Arquivo --> Mesa : gravado
Mesa --> Cliente : SVG pronto
nota Mesa : tudo local, sem nuvem
";

pub const ORGANOGRAMA: &str = "\
tipo: organograma
titulo: Escritório de desenho
cargo Direcao \"Direção\"
cargo Projeto \"Projeto\" pai=Direcao
cargo Obra \"Obra\" pai=Direcao
cargo Arquivo \"Arquivo\" pai=Direcao
cargo Tracado \"Traçado\" pai=Projeto
cargo Revisao \"Revisão\" pai=Projeto
cargo Fiscal \"Fiscalização\" pai=Obra
";

pub struct Resumo {
    pub diagrama: Diagrama,
    pub largura: i64,
    pub altura: i64,
    pub bytes_svg: usize,
    pub soma: String,
    pub svg: String,
}

pub fn resumos() -> Vec<Resumo> {
    [FLUXO, SEQUENCIA, ORGANOGRAMA]
        .iter()
        .map(|texto| {
            let diagrama = analisar(texto).expect("demo interna válida");
            let prancha = desenhar(&diagrama);
            Resumo {
                largura: prancha.largura,
                altura: prancha.altura,
                bytes_svg: prancha.svg.len(),
                soma: soma_fnv(&prancha.svg),
                svg: prancha.svg,
                diagrama,
            }
        })
        .collect()
}

pub fn texto_demo() -> String {
    let resumos = resumos();
    let mut s = String::new();
    s.push_str("ARA 495 · Diagramador — demo\n");
    s.push_str("Três pranchas traçadas a partir de texto, sem sair da máquina.\n\n");
    let (mut nos, mut ligacoes, mut bytes) = (0usize, 0usize, 0usize);
    for r in &resumos {
        let d = &r.diagrama;
        nos += d.nos.len();
        ligacoes += d.ligacoes_efetivas();
        bytes += r.bytes_svg;
        s.push_str(&format!(
            "{} \"{}\": {} nós, {} ligações, {} {}, prancha {}x{}, SVG {} bytes, soma {}\n",
            d.tipo.rotulo(),
            d.titulo,
            d.nos.len(),
            d.ligacoes_efetivas(),
            d.notas.len(),
            if d.notas.len() == 1 { "nota" } else { "notas" },
            r.largura,
            r.altura,
            r.bytes_svg,
            r.soma
        ));
    }
    s.push_str(&format!(
        "\nTotal: {} pranchas, {} nós, {} ligações, {} bytes de SVG.\n",
        resumos.len(),
        nos,
        ligacoes,
        bytes
    ));
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn demo_tem_tres_pranchas_e_totais() {
        let r = resumos();
        assert_eq!(r.len(), 3);
        assert_eq!(r.iter().map(|x| x.diagrama.nos.len()).sum::<usize>(), 15);
        assert_eq!(r.iter().map(|x| x.diagrama.ligacoes_efetivas()).sum::<usize>(), 16);
        assert!(texto_demo().contains("Total: 3 pranchas, 15 nós, 16 ligações"));
    }

    #[test]
    fn demo_e_deterministica() {
        assert_eq!(texto_demo(), texto_demo());
    }
}
