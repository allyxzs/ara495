//! Testes de integração: CLI, demo determinística e o grafico.svg
//! conferido byte a byte contra o que o próprio código gera.

use ara495_diagramador::demo;
use std::process::Command;

fn binario() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ara495"))
}

#[test]
fn grafico_do_repo_bate_byte_a_byte() {
    let caminho = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/grafico.svg");
    let gravado = std::fs::read_to_string(caminho).expect("assets/grafico.svg existe");
    assert_eq!(gravado, demo::resumos()[0].svg);
}

#[test]
fn cli_demo_deterministica() {
    let a = binario().arg("demo").output().unwrap();
    let b = binario().arg("demo").output().unwrap();
    assert!(a.status.success());
    assert_eq!(a.stdout, b.stdout);
    let texto = String::from_utf8(a.stdout).unwrap();
    assert!(texto.contains("Total: 3 pranchas, 15 nós, 16 ligações"));
}

#[test]
fn cli_help_e_comando_invalido() {
    let ajuda = binario().arg("help").output().unwrap();
    assert!(ajuda.status.success());
    assert!(String::from_utf8(ajuda.stdout).unwrap().contains("127.0.0.1:4950"));
    let invalido = binario().arg("voar").output().unwrap();
    assert!(!invalido.status.success());
}

#[test]
fn cli_analise_e_desenhar_em_arquivo_temporario() {
    let dir = std::env::temp_dir().join(format!("ara495-teste-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let entrada = dir.join("prancha.dsl");
    let saida = dir.join("prancha.svg");
    std::fs::write(&entrada, demo::ORGANOGRAMA).unwrap();

    let analise = binario().arg("analise").arg(&entrada).output().unwrap();
    assert!(analise.status.success());
    let texto = String::from_utf8(analise.stdout).unwrap();
    assert!(texto.contains("tipo: organograma"));
    assert!(texto.contains("nos: 7"));
    assert!(texto.contains("ligacoes: 6"));

    let desenho = binario()
        .arg("desenhar")
        .arg(&entrada)
        .arg(&saida)
        .output()
        .unwrap();
    assert!(desenho.status.success());
    let svg = std::fs::read_to_string(&saida).unwrap();
    assert_eq!(svg, demo::resumos()[2].svg);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn cli_erro_de_sintaxe_tem_linha_e_codigo_2() {
    let dir = std::env::temp_dir().join(format!("ara495-erro-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let entrada = dir.join("ruim.dsl");
    std::fs::write(&entrada, "no A processo \"x\"\nA -> Z\n").unwrap();
    let saida = binario().arg("desenhar").arg(&entrada).output().unwrap();
    assert_eq!(saida.status.code(), Some(2));
    assert!(String::from_utf8(saida.stderr).unwrap().contains("linha 2"));
    std::fs::remove_dir_all(&dir).ok();
}
