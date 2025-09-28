use megastore_search::{InvertedIndex, Graph, add_product_with_auto_recommendation};

#[test]
fn teste_integracao_busca_e_recomendacao() {
    // --- Preparação ---
    let mut index = InvertedIndex::new();
    let mut graph = Graph::new();
    let mut produtos_para_grafo = vec![];

    let produtos = vec![
        "Notebook Dell Inspiron 15".to_string(),
        "Notebook Lenovo IdeaPad 3".to_string(),
        "Smartphone Samsung Galaxy".to_string(),
        "Camiseta Azul Nike".to_string(),
    ];

    for p in &produtos {
        index.add_document(p);
        add_product_with_auto_recommendation(&mut graph, &produtos_para_grafo, p);
        produtos_para_grafo.push(p.clone());
    }

    // --- Teste de busca ---
    let resultados = index.search("Notebook Dell");
    assert_eq!(resultados.len(), 1);
    assert!(resultados[0].0.contains("Dell"));

    // --- Teste de recomendação ---
    let recomendacoes = graph.recommend("Notebook Dell Inspiron 15");
    assert!(recomendacoes.is_some());
    let recs = recomendacoes.unwrap();
    assert!(recs.contains(&"Notebook Lenovo IdeaPad 3".to_string()));

    // --- Teste de busca de outro produto ---
    let resultados_cam = index.search("Camiseta Nike");
    assert_eq!(resultados_cam.len(), 1);
    assert!(resultados_cam[0].0.contains("Camiseta"));

    // --- Teste de recomendação inexistente ---
    let recomendacoes_cam = graph.recommend("Camiseta Azul Nike");
    assert!(recomendacoes_cam.is_none() || recomendacoes_cam.unwrap().is_empty());
}
