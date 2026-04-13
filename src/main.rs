mod product;
mod search;
mod graph;

use std::io;
use product::Produto;
use search::SistemaBusca;
use graph::Grafo;

fn main() {
    let mut sistema = SistemaBusca::novo();
    let mut grafo = Grafo::novo();

    // produto principal
    sistema.adicionar_produto("nintendo", Produto::novo("console nintendo 64", "console"));

    // jogos famosos do n64
    sistema.adicionar_produto("nintendo", Produto::novo("super mario 64", "jogo"));
    sistema.adicionar_produto("nintendo", Produto::novo("zelda ocarina of time", "jogo"));
    sistema.adicionar_produto("nintendo", Produto::novo("goldeneye 007", "jogo"));
    sistema.adicionar_produto("nintendo", Produto::novo("mario kart 64", "jogo"));

    // acessorios retro
    sistema.adicionar_produto("nintendo", Produto::novo("controle n64 original", "acessorio"));
    sistema.adicionar_produto("nintendo", Produto::novo("expansion pak", "acessorio"));
    sistema.adicionar_produto("nintendo", Produto::novo("rumble pak", "acessorio"));

    // recomendacoes (grafo)
    grafo.adicionar_relacao("console nintendo 64", vec![
        "controle n64 original",
        "expansion pak",
        "super mario 64"
    ]);

    grafo.adicionar_relacao("super mario 64", vec![
        "controle n64 original",
        "memory card",
        "mario kart 64"
    ]);

    grafo.adicionar_relacao("zelda ocarina of time", vec![
        "expansion pak",
        "controle n64 original",
        "zelda majoras mask"
    ]);

    grafo.adicionar_relacao("goldeneye 007", vec![
        "controle extra n64",
        "rumble pak",
        "perfect dark"
    ]);

    println!("digite sua busca (ex: nintendo):");

    let mut entrada = String::new();
    io::stdin().read_line(&mut entrada).expect("erro");

    let entrada = entrada.trim().to_lowercase();

    if let Some(resultados) = sistema.buscar(&entrada) {
        println!("\nresultados:");

        for produto in resultados {
            println!("- {}", produto.nome);

            if let Some(recs) = grafo.obter_recomendacoes(&produto.nome) {
                println!("  recomendacoes:");
                for r in recs {
                    println!("   - {}", r);
                }
            }
        }
    } else {
        println!("nenhum produto encontrado");
    }
}