use std::io; // para ler a entrada do usuário
use megastore_search::{InvertedIndex, Graph, add_product_with_auto_recommendation, carregar_produtos};

fn main() {
    let mut index = InvertedIndex::new();
    let mut graph = Graph::new();

    let produtos = carregar_produtos("produtos.txt");
    if produtos.is_empty() {
        println!("Nenhum produto carregado. Encerrando");
        return;
    }

    let mut produtos_para_grafo = vec![];
    for p in &produtos {
        index.add_document(p);
        add_product_with_auto_recommendation(&mut graph, &produtos_para_grafo, p);
        produtos_para_grafo.push(p.to_string());
    }

    println!("=== Sistema de Busca + recomendações MegaStore ===");

    loop {
        println!("\nDigite sua busca (ou 'sair' para encerrar):");

        let mut query = String::new();
        io::stdin().read_line(&mut query).unwrap();
        let query = query.trim();

        if query.eq_ignore_ascii_case("sair") {
            println!("Encerrando...");
            break;
        }

        let results = index.search(query);

        if results.is_empty() {
            println!("Nenhum resultado encontrado.");
        } else {
            println!("🔎 Resultados da busca:");
            for (produto, score) in &results {
                println!("-> {} (score: {:.4})", produto, score);
            }

            for (produto, _score) in results.iter().take(3) {
                if let Some(recs) = graph.recommend(produto) {
                    if !recs.is_empty() {
                        println!("\n Quem viu '{}' também se interessou por:", produto);
                        println!("   -> {}", recs[0]);
                    }
                }
            }
        }
    }
}
