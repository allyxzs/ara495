//! Traçado SVG das pranchas: papel vegetal, grade milimetrada, cotas e
//! carimbo de prancha — desenhado à mão, sem biblioteca gráfica.

use crate::dsl::{Diagrama, Tipo};

pub struct Prancha {
    pub svg: String,
    pub largura: i64,
    pub altura: i64,
}

pub fn escapar(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Quebra o rótulo em linhas de até `max` caracteres (por palavras).
pub fn quebrar(rotulo: &str, max: usize) -> Vec<String> {
    let mut linhas: Vec<String> = Vec::new();
    let mut atual = String::new();
    for palavra in rotulo.split_whitespace() {
        if atual.is_empty() {
            atual = palavra.to_string();
        } else if atual.chars().count() + 1 + palavra.chars().count() <= max {
            atual.push(' ');
            atual.push_str(palavra);
        } else {
            linhas.push(std::mem::take(&mut atual));
            atual = palavra.to_string();
        }
    }
    if !atual.is_empty() {
        linhas.push(atual);
    }
    if linhas.is_empty() {
        linhas.push(String::new());
    }
    if linhas.len() > 3 {
        linhas.truncate(3);
        let ultima = linhas[2].clone();
        linhas[2] = format!("{}…", ultima.chars().take(max.saturating_sub(1)).collect::<String>());
    }
    linhas
}

fn texto_centralizado(x: i64, y_centro: i64, rotulo: &str, max: usize, classe: &str) -> String {
    let linhas = quebrar(rotulo, max);
    let inicio = y_centro - ((linhas.len() as i64 - 1) * 15) / 2 + 4;
    let mut s = String::new();
    for (i, l) in linhas.iter().enumerate() {
        s.push_str(&format!(
            "<text x=\"{x}\" y=\"{}\" text-anchor=\"middle\" class=\"{classe}\">{}</text>\n",
            inicio + i as i64 * 15,
            escapar(l)
        ));
    }
    s
}

/// Moldura comum: papel, grade, título, cota superior e carimbo.
fn moldura(d: &Diagrama, largura: i64, altura: i64, corpo: &str) -> String {
    let mut grade = String::new();
    let mut x = 20;
    while x < largura - 10 {
        let forte = x % 50 == 0;
        grade.push_str(&format!(
            "<line x1=\"{x}\" y1=\"14\" x2=\"{x}\" y2=\"{}\" class=\"{}\"/>\n",
            altura - 14,
            if forte { "grade-forte" } else { "grade" }
        ));
        x += 10;
    }
    let mut y = 20;
    while y < altura - 10 {
        let forte = y % 50 == 0;
        grade.push_str(&format!(
            "<line x1=\"14\" y1=\"{y}\" x2=\"{}\" y2=\"{y}\" class=\"{}\"/>\n",
            largura - 14,
            if forte { "grade-forte" } else { "grade" }
        ));
        y += 10;
    }
    let cota_fim = largura - 44;
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{largura}" height="{altura}" viewBox="0 0 {largura} {altura}" role="img" aria-label="{titulo_esc}">
<title>{titulo_esc}</title>
<style>
.papel {{ fill: #f6f1de; }}
.grade {{ stroke: #b9c8b4; stroke-width: 0.5; opacity: 0.55; }}
.grade-forte {{ stroke: #93ac8d; stroke-width: 0.7; opacity: 0.6; }}
.margem {{ fill: none; stroke: #33523f; stroke-width: 1.6; }}
.titulo {{ font-family: Georgia, 'Times New Roman', serif; font-size: 21px; font-weight: bold; fill: #22392c; }}
.subtitulo {{ font-family: 'Courier New', monospace; font-size: 11px; letter-spacing: 2px; fill: #5a6e5e; }}
.rotulo {{ font-family: 'Courier New', monospace; font-size: 13px; fill: #1e2b22; }}
.rotulo-pequeno {{ font-family: 'Courier New', monospace; font-size: 11px; fill: #40534a; }}
.seta {{ fill: none; stroke: #33523f; stroke-width: 1.7; }}
.seta-tracejada {{ fill: none; stroke: #33523f; stroke-width: 1.5; stroke-dasharray: 6 4; }}
.caixa {{ fill: #fdfaf0; stroke: #33523f; stroke-width: 1.8; }}
.caixa-decisao {{ fill: #f3e9c8; stroke: #7a5c1e; stroke-width: 1.8; }}
.caixa-terminal {{ fill: #dce8d8; stroke: #33523f; stroke-width: 1.8; }}
.linha-vida {{ stroke: #7d927f; stroke-width: 1.3; stroke-dasharray: 5 5; }}
.nota {{ fill: #fdf3c9; stroke: #a98a2e; stroke-width: 1.2; }}
.cota {{ stroke: #8a4b2a; stroke-width: 1; }}
.cota-texto {{ font-family: 'Courier New', monospace; font-size: 10px; fill: #8a4b2a; }}
.carimbo {{ fill: none; stroke: #33523f; stroke-width: 1.4; }}
.carimbo-texto {{ font-family: 'Courier New', monospace; font-size: 10px; fill: #33523f; }}
</style>
<defs>
<marker id="ponta" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
<path d="M0,0 L10,5 L0,10 z" fill="#33523f"/>
</marker>
</defs>
<rect x="0" y="0" width="{largura}" height="{altura}" class="papel"/>
{grade}<rect x="14" y="14" width="{}" height="{}" class="margem"/>
<text x="36" y="46" class="titulo">{titulo_esc}</text>
<text x="36" y="64" class="subtitulo">ARA 495 · DIAGRAMADOR · {tipo_rotulo}</text>
<line x1="44" y1="82" x2="{cota_fim}" y2="82" class="cota"/>
<line x1="44" y1="76" x2="44" y2="88" class="cota"/>
<line x1="{cota_fim}" y1="76" x2="{cota_fim}" y2="88" class="cota"/>
<text x="{}" y="76" text-anchor="middle" class="cota-texto">{} mm</text>
{corpo}<g>
<rect x="{}" y="{}" width="196" height="44" class="carimbo"/>
<line x1="{}" y1="{}" x2="{}" y2="{}" class="carimbo"/>
<text x="{}" y="{}" class="carimbo-texto">PRANCHA 01 · ESC 1:1</text>
<text x="{}" y="{}" class="carimbo-texto">DESENHADO LOCALMENTE</text>
</g>
</svg>
"##,
        largura - 28,
        altura - 28,
        largura / 2,
        largura / 2,
        largura - 224,
        altura - 62,
        largura - 224,
        altura - 40,
        largura - 28,
        altura - 40,
        largura - 214,
        altura - 46,
        largura - 214,
        altura - 27,
        titulo_esc = escapar(&d.titulo),
        tipo_rotulo = d.tipo.rotulo().to_uppercase(),
    )
}

fn largura_no(rotulo: &str) -> i64 {
    let maior = quebrar(rotulo, 24).iter().map(|l| l.chars().count()).max().unwrap_or(0) as i64;
    (maior * 8 + 36).clamp(150, 240)
}

fn desenhar_fluxograma(d: &Diagrama) -> Prancha {
    let n = d.nos.len() as i64;
    let largura = 680;
    let cx = largura / 2;
    let topo = 118;
    let passo = 108;
    let altura = topo + n * passo + 84;
    let centro_y = |i: usize| topo + i as i64 * passo + 30;
    let alt_no = |forma: &str| if forma == "decisao" { 78 } else { 56 };

    let mut corpo = String::new();
    // Setas primeiro (ficam sob as caixas).
    for lig in &d.ligacoes {
        let (Some(i), Some(j)) = (d.indice(&lig.de), d.indice(&lig.para)) else { continue };
        let classe = if lig.tracejada { "seta-tracejada" } else { "seta" };
        let (y1, y2) = (centro_y(i), centro_y(j));
        let caminho = if i == j {
            let w = largura_no(&d.nos[i].rotulo) / 2;
            format!("M{} {} C{} {}, {} {}, {} {}", cx + w, y1 - 14, cx + w + 64, y1 - 34, cx + w + 64, y1 + 34, cx + w, y1 + 14)
        } else if j == i + 1 {
            format!("M{cx} {} L{cx} {}", y1 + alt_no(&d.nos[i].forma) / 2, y2 - alt_no(&d.nos[j].forma) / 2)
        } else if j > i {
            let x = cx + 190;
            format!(
                "M{} {y1} L{x} {y1} L{x} {y2} L{} {y2}",
                cx + largura_no(&d.nos[i].rotulo) / 2,
                cx + largura_no(&d.nos[j].rotulo) / 2 + 2
            )
        } else {
            let x = cx - 190;
            format!(
                "M{} {y1} L{x} {y1} L{x} {y2} L{} {y2}",
                cx - largura_no(&d.nos[i].rotulo) / 2,
                cx - largura_no(&d.nos[j].rotulo) / 2 - 2
            )
        };
        corpo.push_str(&format!("<path d=\"{caminho}\" class=\"{classe}\" marker-end=\"url(#ponta)\"/>\n"));
        if !lig.rotulo.is_empty() {
            let (lx, ly) = if j == i + 1 {
                (cx + 12, (y1 + y2) / 2 + 4)
            } else if j > i {
                (cx + 198, (y1 + y2) / 2 + 4)
            } else if i == j {
                (cx + largura_no(&d.nos[i].rotulo) / 2 + 70, y1 + 4)
            } else {
                (cx - 198, (y1 + y2) / 2 + 4)
            };
            let ancora = if j < i && i != j { "end" } else { "start" };
            corpo.push_str(&format!(
                "<text x=\"{lx}\" y=\"{ly}\" text-anchor=\"{ancora}\" class=\"rotulo-pequeno\">{}</text>\n",
                escapar(&lig.rotulo)
            ));
        }
    }
    for (i, no) in d.nos.iter().enumerate() {
        let y = centro_y(i);
        let w = largura_no(&no.rotulo);
        let h = alt_no(&no.forma);
        let (x0, y0) = (cx - w / 2, y - h / 2);
        let forma_svg = match no.forma.as_str() {
            "inicio" | "fim" => format!(
                "<rect x=\"{x0}\" y=\"{y0}\" width=\"{w}\" height=\"{h}\" rx=\"{}\" class=\"caixa-terminal\"/>\n",
                h / 2
            ),
            "decisao" => format!(
                "<polygon points=\"{cx},{} {},{y} {cx},{} {},{y}\" class=\"caixa-decisao\"/>\n",
                y - h / 2,
                cx + w / 2 + 26,
                y + h / 2,
                cx - w / 2 - 26
            ),
            "documento" => format!(
                "<path d=\"M{x0} {y0} L{} {y0} L{} {} Q{} {}, {} {} Q{} {}, {x0} {} Z\" class=\"caixa\"/>\n",
                x0 + w,
                x0 + w,
                y0 + h - 8,
                cx + w / 4,
                y0 + h + 4,
                cx,
                y0 + h - 8,
                cx - w / 4,
                y0 + h - 20,
                y0 + h - 8
            ),
            "entrada" => format!(
                "<polygon points=\"{},{} {},{} {},{} {},{}\" class=\"caixa\"/>\n",
                x0 + 18, y0, x0 + w, y0, x0 + w - 18, y0 + h, x0, y0 + h
            ),
            _ => format!("<rect x=\"{x0}\" y=\"{y0}\" width=\"{w}\" height=\"{h}\" class=\"caixa\"/>\n"),
        };
        corpo.push_str(&forma_svg);
        let max = if no.forma == "decisao" { 18 } else { 24 };
        corpo.push_str(&texto_centralizado(cx, y, &no.rotulo, max, "rotulo"));
    }
    Prancha { svg: moldura(d, largura, altura, &corpo), largura, altura }
}

fn desenhar_sequencia(d: &Diagrama) -> Prancha {
    let n_atores = d.nos.len() as i64;
    let passo_x = 196;
    let largura = (120 + n_atores * passo_x).max(680);
    let x_ator = |i: usize| 110 + i as i64 * passo_x;
    let topo = 118;
    let passo_y = 58;
    let eventos = d.ligacoes.len() as i64 + d.notas.len() as i64;
    let altura = topo + 76 + eventos.max(1) * passo_y + 96;
    let fundo_vida = altura - 84;

    let mut corpo = String::new();
    for (i, no) in d.nos.iter().enumerate() {
        let x = x_ator(i);
        corpo.push_str(&format!("<line x1=\"{x}\" y1=\"{}\" x2=\"{x}\" y2=\"{fundo_vida}\" class=\"linha-vida\"/>\n", topo + 56));
        corpo.push_str(&format!("<rect x=\"{}\" y=\"{topo}\" width=\"156\" height=\"56\" class=\"caixa\"/>\n", x - 78));
        corpo.push_str(&texto_centralizado(x, topo + 28, &no.rotulo, 18, "rotulo"));
    }
    // Mensagens e notas intercaladas na ordem declarada é complexa sem
    // posição comum; mensagens vêm primeiro e notas fecham a prancha,
    // cada nota ao lado da linha de vida do seu ator.
    let mut y = topo + 116;
    for lig in &d.ligacoes {
        let (Some(i), Some(j)) = (d.indice(&lig.de), d.indice(&lig.para)) else { continue };
        let (x1, x2) = (x_ator(i), x_ator(j));
        let classe = if lig.tracejada { "seta-tracejada" } else { "seta" };
        if i == j {
            corpo.push_str(&format!(
                "<path d=\"M{x1} {y} L{} {y} L{} {} L{x1} {}\" class=\"{classe}\" marker-end=\"url(#ponta)\"/>\n",
                x1 + 62, x1 + 62, y + 30, y + 30
            ));
            if !lig.rotulo.is_empty() {
                corpo.push_str(&format!(
                    "<text x=\"{}\" y=\"{}\" class=\"rotulo-pequeno\">{}</text>\n",
                    x1 + 70, y + 18, escapar(&lig.rotulo)
                ));
            }
            y += passo_y + 18;
        } else {
            corpo.push_str(&format!(
                "<line x1=\"{x1}\" y1=\"{y}\" x2=\"{x2}\" y2=\"{y}\" class=\"{classe}\" marker-end=\"url(#ponta)\"/>\n"
            ));
            if !lig.rotulo.is_empty() {
                corpo.push_str(&format!(
                    "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" class=\"rotulo-pequeno\">{}</text>\n",
                    (x1 + x2) / 2, y - 8, escapar(&lig.rotulo)
                ));
            }
            y += passo_y;
        }
    }
    for (ator, texto) in &d.notas {
        let Some(i) = d.indice(ator) else { continue };
        let x = x_ator(i) + 16;
        let linhas = quebrar(texto, 26);
        let h = 18 + linhas.len() as i64 * 15;
        corpo.push_str(&format!("<rect x=\"{x}\" y=\"{}\" width=\"196\" height=\"{h}\" class=\"nota\"/>\n", y - 14));
        for (k, l) in linhas.iter().enumerate() {
            corpo.push_str(&format!(
                "<text x=\"{}\" y=\"{}\" class=\"rotulo-pequeno\">{}</text>\n",
                x + 10,
                y + 8 + k as i64 * 15,
                escapar(l)
            ));
        }
        y += h + 22;
    }
    Prancha { svg: moldura(d, largura, altura, &corpo), largura, altura }
}

fn desenhar_organograma(d: &Diagrama) -> Prancha {
    let filhos = |id: &str| -> Vec<usize> {
        d.nos.iter().enumerate().filter(|(_, n)| n.pai.as_deref() == Some(id)).map(|(i, _)| i).collect()
    };
    fn largura_subarvore(d: &Diagrama, idx: usize, filhos: &dyn Fn(&str) -> Vec<usize>) -> i64 {
        let f = filhos(&d.nos[idx].id);
        if f.is_empty() {
            186
        } else {
            f.iter().map(|&c| largura_subarvore(d, c, filhos)).sum::<i64>().max(186)
        }
    }
    fn profundidade(d: &Diagrama, idx: usize, filhos: &dyn Fn(&str) -> Vec<usize>) -> i64 {
        let f = filhos(&d.nos[idx].id);
        1 + f.iter().map(|&c| profundidade(d, c, filhos)).max().unwrap_or(0)
    }
    let raizes: Vec<usize> = d.nos.iter().enumerate().filter(|(_, n)| n.pai.is_none()).map(|(i, _)| i).collect();
    let largura_total: i64 = raizes.iter().map(|&r| largura_subarvore(d, r, &filhos)).sum();
    let largura = (largura_total + 88).max(680);
    let niveis = raizes.iter().map(|&r| profundidade(d, r, &filhos)).max().unwrap_or(1);
    let topo = 128;
    let passo_y = 116;
    let altura = topo + niveis * passo_y + 84;

    fn posicionar(
        d: &Diagrama,
        idx: usize,
        x_ini: i64,
        nivel: i64,
        filhos: &dyn Fn(&str) -> Vec<usize>,
        largura_sub: &dyn Fn(&Diagrama, usize, &dyn Fn(&str) -> Vec<usize>) -> i64,
        pos: &mut Vec<(i64, i64)>,
    ) {
        let total = largura_sub(d, idx, filhos);
        let cx = x_ini + total / 2;
        pos[idx] = (cx, 128 + nivel * 116 + 28);
        let mut x = x_ini;
        for c in filhos(&d.nos[idx].id) {
            let w = largura_sub(d, c, filhos);
            posicionar(d, c, x, nivel + 1, filhos, largura_sub, pos);
            x += w;
        }
    }
    let mut pos = vec![(0i64, 0i64); d.nos.len()];
    let mut x = (largura - largura_total) / 2;
    for &r in &raizes {
        posicionar(d, r, x, 0, &filhos, &largura_subarvore, &mut pos);
        x += largura_subarvore(d, r, &filhos);
    }

    let mut corpo = String::new();
    for (i, no) in d.nos.iter().enumerate() {
        if let Some(pai) = &no.pai {
            if let Some(p) = d.indice(pai) {
                let (px, py) = pos[p];
                let (cx, cy) = pos[i];
                let meio = (py + 28 + cy - 28) / 2;
                corpo.push_str(&format!(
                    "<path d=\"M{px} {} L{px} {meio} L{cx} {meio} L{cx} {}\" class=\"seta\"/>\n",
                    py + 28,
                    cy - 28
                ));
            }
        }
    }
    for (i, no) in d.nos.iter().enumerate() {
        let (cx, cy) = pos[i];
        let classe = if no.pai.is_none() { "caixa-terminal" } else { "caixa" };
        corpo.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"168\" height=\"56\" class=\"{classe}\"/>\n",
            cx - 84,
            cy - 28
        ));
        corpo.push_str(&texto_centralizado(cx, cy, &no.rotulo, 19, "rotulo"));
    }
    Prancha { svg: moldura(d, largura, altura, &corpo), largura, altura }
}

pub fn desenhar(d: &Diagrama) -> Prancha {
    match d.tipo {
        Tipo::Fluxograma => desenhar_fluxograma(d),
        Tipo::Sequencia => desenhar_sequencia(d),
        Tipo::Organograma => desenhar_organograma(d),
    }
}

/// Soma FNV-1a de 64 bits — impressão digital determinística da prancha.
pub fn soma_fnv(texto: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in texto.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::dsl::analisar;

    #[test]
    fn escapar_xml() {
        assert_eq!(escapar("a<b>&\"c\""), "a&lt;b&gt;&amp;&quot;c&quot;");
    }

    #[test]
    fn quebrar_respeita_limite_e_teto() {
        assert_eq!(quebrar("um dois três", 7), vec!["um dois", "três"]);
        assert_eq!(quebrar("a b c d e f g h", 3).len(), 3);
    }

    #[test]
    fn svg_deterministico_e_com_carimbo() {
        let d = analisar("titulo: T & <x>\nno A inicio \"Começo\"\nno B fim \"Fim\"\nA -> B\n").unwrap();
        let p1 = desenhar(&d);
        let p2 = desenhar(&d);
        assert_eq!(p1.svg, p2.svg);
        assert!(p1.svg.contains("PRANCHA 01"));
        assert!(p1.svg.contains("T &amp; &lt;x&gt;"));
        assert!(!p1.svg.contains("<x>"));
    }

    #[test]
    fn tres_tipos_desenham() {
        for texto in [
            "no A decisao \"Vale?\"\nno B processo \"Faz\"\nA -> B : sim\nB -> A : repete\n",
            "tipo: sequencia\nator A\nator B\nA -> B : oi\nB --> A : olá\nnota B : pensa\n",
            "tipo: organograma\ncargo R \"Raiz\"\ncargo F \"Filho\" pai=R\n",
        ] {
            let p = desenhar(&analisar(texto).unwrap());
            assert!(p.svg.starts_with("<svg"));
            assert!(p.largura >= 680 && p.altura > 200);
        }
    }
}
