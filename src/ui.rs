//! A mesa de desenho técnico: régua T, papel vegetal sobre grade
//! milimetrada, cotas e carimbo. HTML/CSS/JS desenhados à mão, offline,
//! fontes do sistema — nenhum CDN, nenhuma fonte externa.

use crate::demo;

pub fn pagina() -> String {
    let fluxo = demo::FLUXO.replace('\\', "\\\\").replace('`', "\\`");
    let sequencia = demo::SEQUENCIA.replace('\\', "\\\\").replace('`', "\\`");
    let organograma = demo::ORGANOGRAMA.replace('\\', "\\\\").replace('`', "\\`");
    format!(
        r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 495 · Diagramador — mesa de desenho</title>
<style>
  * {{ box-sizing: border-box; }}
  body {{
    margin: 0; min-height: 100vh; color: #e9e4d2;
    font-family: Georgia, 'Times New Roman', serif;
    /* tampo da mesa: madeira escura com veios */
    background:
      repeating-linear-gradient(93deg, rgba(0,0,0,.16) 0 2px, transparent 2px 90px),
      linear-gradient(160deg, #4a3826, #38291b 55%, #2c2015);
  }}
  /* régua T atravessada no topo da mesa */
  .regua-t {{
    position: sticky; top: 0; z-index: 5; height: 46px;
    background: linear-gradient(#d8c493, #c9ae72 70%, #b39455);
    border-bottom: 3px solid #6e5426;
    box-shadow: 0 4px 10px rgba(0,0,0,.45);
    display: flex; align-items: center; gap: 18px; padding: 0 18px;
  }}
  .regua-t::before {{
    content: ""; position: absolute; inset: auto 0 4px 0; height: 14px;
    background:
      repeating-linear-gradient(90deg, #5c4718 0 1px, transparent 1px 10px),
      repeating-linear-gradient(90deg, #5c4718 0 2px, transparent 2px 50px);
    background-size: 100% 7px, 100% 14px; background-repeat: no-repeat;
    opacity: .75; pointer-events: none;
  }}
  .cabeca-t {{
    width: 26px; height: 64px; margin-top: 18px; flex: none;
    background: linear-gradient(90deg, #8a6a33, #c9ae72, #8a6a33);
    border: 2px solid #6e5426; border-radius: 3px;
  }}
  .regua-t h1 {{ margin: 0; font-size: 22px; letter-spacing: 1px; color: #33270f; }}
  .regua-t h1 small {{ font-family: 'Courier New', monospace; font-size: 12px; letter-spacing: 3px; }}
  .regua-t .slogan {{ font-style: italic; color: #57431c; font-size: 14px; }}
  main {{
    display: grid; grid-template-columns: minmax(320px, 460px) 1fr;
    gap: 26px; padding: 30px 28px 40px; max-width: 1500px; margin: 0 auto;
    align-items: start;
  }}
  @media (max-width: 900px) {{ main {{ grid-template-columns: 1fr; }} }}
  /* folha de especificação pautada, presa por clipes */
  .especificacao {{
    background:
      repeating-linear-gradient(#f3ecd7 0 27px, #d9d2b8 27px 28px);
    color: #2c2a20; padding: 20px 20px 16px; position: relative;
    box-shadow: 0 10px 24px rgba(0,0,0,.5); transform: rotate(-.4deg);
  }}
  .especificacao::before, .especificacao::after {{
    content: ""; position: absolute; top: -12px; width: 16px; height: 34px;
    border: 3px solid #9aa0a3; border-radius: 8px; background: transparent;
  }}
  .especificacao::before {{ left: 34px; }} .especificacao::after {{ right: 34px; }}
  .especificacao h2 {{
    margin: 2px 0 4px; font-family: 'Courier New', monospace;
    font-size: 13px; letter-spacing: 3px; color: #6b5a2e;
  }}
  .pranchas {{ display: flex; gap: 8px; margin: 10px 0; flex-wrap: wrap; }}
  .pranchas button {{
    font-family: 'Courier New', monospace; font-size: 12px; letter-spacing: 1px;
    background: #fffdf4; border: 1.5px solid #33523f; color: #33523f;
    padding: 6px 10px; cursor: pointer;
  }}
  .pranchas button.ativa {{ background: #33523f; color: #f6f1de; }}
  textarea {{
    width: 100%; height: 330px; resize: vertical; padding: 10px 12px;
    font-family: 'Courier New', monospace; font-size: 13.5px; line-height: 1.55;
    background: rgba(255,253,244,.82); color: #22301f;
    border: 1.5px solid #8a7c52; outline: none;
  }}
  textarea:focus {{ border-color: #33523f; }}
  .acoes {{ display: flex; gap: 10px; margin-top: 12px; flex-wrap: wrap; }}
  .acoes button, .acoes a {{
    font-family: 'Courier New', monospace; font-size: 13px; letter-spacing: 1px;
    padding: 9px 14px; cursor: pointer; text-decoration: none;
    border: 2px solid #33523f;
  }}
  #tracar {{ background: #33523f; color: #f6f1de; font-weight: bold; }}
  #baixar {{ background: transparent; color: #33523f; }}
  #baixar[aria-disabled="true"] {{ opacity: .4; pointer-events: none; }}
  .ajuda {{ font-size: 13px; line-height: 1.5; color: #4c4630; margin: 12px 0 2px; }}
  .ajuda code {{ font-family: 'Courier New', monospace; background: rgba(51,82,63,.12); padding: 0 4px; }}
  /* papel vegetal sobre a prancheta */
  .prancheta {{
    position: relative; padding: 34px 30px 30px 52px;
    background: linear-gradient(150deg, #2e4a3a, #22392c 60%, #1a2c21);
    box-shadow: 0 14px 30px rgba(0,0,0,.55); border: 2px solid #16241b;
  }}
  /* régua vertical na lateral esquerda da prancheta */
  .prancheta::before {{
    content: ""; position: absolute; left: 12px; top: 20px; bottom: 20px; width: 22px;
    background:
      repeating-linear-gradient(0deg, #d8c493 0 1px, transparent 1px 10px),
      linear-gradient(90deg, #c9ae72, #b39455);
    background-size: 9px 100%, 100% 100%; background-repeat: no-repeat;
    border: 1.5px solid #6e5426;
  }}
  .cota-topo {{
    position: absolute; top: 10px; left: 52px; right: 30px; height: 14px;
    border-left: 1.5px solid #c98a5a; border-right: 1.5px solid #c98a5a;
    color: #e0a878; font-family: 'Courier New', monospace; font-size: 11px;
    text-align: center;
  }}
  .cota-topo::before {{
    content: ""; position: absolute; left: 0; right: 0; top: 7px;
    border-top: 1px solid #c98a5a;
  }}
  .cota-topo span {{ background: #2a4436; padding: 0 8px; position: relative; }}
  .papel-vegetal {{
    background: rgba(246,241,222,.96); padding: 14px; overflow: auto;
    box-shadow: 0 4px 14px rgba(0,0,0,.4); transform: rotate(.25deg);
    min-height: 420px;
  }}
  .papel-vegetal svg {{ max-width: 100%; height: auto; display: block; margin: 0 auto; }}
  .aguardando {{
    font-family: 'Courier New', monospace; color: #7d927f; text-align: center;
    padding: 120px 20px; letter-spacing: 2px; font-size: 13px;
  }}
  .carimbo-status {{
    position: absolute; right: 44px; bottom: 40px; transform: rotate(-7deg);
    border: 3px double #33523f; color: #33523f; padding: 6px 14px;
    font-family: 'Courier New', monospace; font-weight: bold; letter-spacing: 3px;
    font-size: 15px; opacity: 0; transition: opacity .25s; pointer-events: none;
    background: rgba(246,241,222,.55);
  }}
  .carimbo-status.visivel {{ opacity: .88; }}
  .carimbo-status.erro {{ border-color: #9c3226; color: #9c3226; }}
  #recado {{
    margin: 14px 2px 0; font-family: 'Courier New', monospace; font-size: 13px;
    color: #d8e2d2; min-height: 18px;
  }}
  #recado.erro {{ color: #f0b3a6; }}
  footer {{
    text-align: center; padding: 0 20px 26px; color: #cbbfa3;
    font-family: 'Courier New', monospace; font-size: 12px; letter-spacing: 1px;
  }}
</style>
</head>
<body>
<header class="regua-t">
  <div class="cabeca-t" aria-hidden="true"></div>
  <h1>Diagramador <small>ARA 495</small></h1>
  <span class="slogan">texto entra, prancha sai — traçado na sua mesa, sem nuvem.</span>
</header>
<main>
  <section class="especificacao" aria-label="Folha de especificação">
    <h2>FOLHA DE ESPECIFICAÇÃO · DSL</h2>
    <div class="pranchas" role="tablist" aria-label="Pranchas de exemplo">
      <button data-exemplo="fluxo" class="ativa">PRANCHA 01 · FLUXOGRAMA</button>
      <button data-exemplo="sequencia">PRANCHA 02 · SEQUÊNCIA</button>
      <button data-exemplo="organograma">PRANCHA 03 · ORGANOGRAMA</button>
    </div>
    <textarea id="texto" spellcheck="false" aria-label="Texto do diagrama"></textarea>
    <div class="acoes">
      <button id="tracar">✎ TRAÇAR PRANCHA</button>
      <a id="baixar" href="#" download="prancha.svg" aria-disabled="true">↓ BAIXAR SVG</a>
    </div>
    <p class="ajuda">
      Uma instrução por linha. <code>tipo:</code> e <code>titulo:</code> abrem a folha;
      <code>no A decisao "Vale?"</code> declara, <code>A -&gt; B : sim</code> liga.
      Na sequência, <code>ator</code>, <code>--&gt;</code> é resposta e <code>nota</code> anota.
      No organograma, <code>cargo X "X" pai=Y</code>. Linhas com <code>#</code> são comentários.
    </p>
  </section>
  <section class="prancheta" aria-label="Prancheta">
    <div class="cota-topo"><span id="cota">— mm</span></div>
    <div class="papel-vegetal" id="papel">
      <p class="aguardando">PAPEL VEGETAL EM BRANCO<br>escreva à esquerda e trace a prancha</p>
    </div>
    <div class="carimbo-status" id="carimbo">CONFERIDO</div>
    <p id="recado" role="status"></p>
  </section>
</main>
<footer>127.0.0.1:4950 · tudo local e privado · o texto nunca sai desta mesa</footer>
<script>
const exemplos = {{
  fluxo: `{fluxo}`,
  sequencia: `{sequencia}`,
  organograma: `{organograma}`
}};
const texto = document.getElementById('texto');
const papel = document.getElementById('papel');
const recado = document.getElementById('recado');
const carimbo = document.getElementById('carimbo');
const baixar = document.getElementById('baixar');
const cota = document.getElementById('cota');
let urlSvg = null;

async function tracar() {{
  recado.className = ''; recado.textContent = 'traçando com a régua T…';
  try {{
    const r = await fetch('/api/desenhar', {{
      method: 'POST',
      headers: {{ 'Content-Type': 'application/json' }},
      body: JSON.stringify({{ texto: texto.value }})
    }});
    const dados = await r.json();
    if (!r.ok) throw new Error(dados.erro || ('HTTP ' + r.status));
    papel.innerHTML = dados.svg;
    cota.textContent = Math.round(dados.largura / 2) + ' mm × ' + Math.round(dados.altura / 2) + ' mm';
    recado.textContent = dados.tipo + ' "' + dados.titulo + '" — ' + dados.nos +
      ' nós, ' + dados.ligacoes + ' ligações, prancha ' + dados.largura + '×' + dados.altura +
      ', soma ' + dados.soma;
    carimbo.textContent = 'CONFERIDO';
    carimbo.className = 'carimbo-status visivel';
    if (urlSvg) URL.revokeObjectURL(urlSvg);
    urlSvg = URL.createObjectURL(new Blob([dados.svg], {{ type: 'image/svg+xml' }}));
    baixar.href = urlSvg;
    baixar.setAttribute('aria-disabled', 'false');
  }} catch (e) {{
    recado.className = 'erro';
    recado.textContent = '✗ lápis vermelho: ' + e.message;
    carimbo.textContent = 'REVISAR';
    carimbo.className = 'carimbo-status visivel erro';
  }}
}}
document.getElementById('tracar').addEventListener('click', tracar);
document.querySelectorAll('.pranchas button').forEach(function (b) {{
  b.addEventListener('click', function () {{
    document.querySelectorAll('.pranchas button').forEach(x => x.classList.remove('ativa'));
    b.classList.add('ativa');
    texto.value = exemplos[b.dataset.exemplo];
    tracar();
  }});
}});
texto.value = exemplos.fluxo;
tracar();
</script>
</body>
</html>
"##
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn pagina_offline_e_com_mesa() {
        let p = pagina();
        assert!(p.contains("regua-t"));
        assert!(p.contains("papel-vegetal"));
        assert!(p.contains("ARA 495"));
        assert!(!p.contains("http://") && !p.contains("https://"));
        assert!(p.contains("Revisão da prancha"));
    }
}
