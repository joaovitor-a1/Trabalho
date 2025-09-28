use std::collections::HashMap;
use std::fs;
use deunicode::deunicode;

pub struct InvertedIndex {
    pub index: HashMap<String, Vec<usize>>,
    pub documents: Vec<String>,
}

impl InvertedIndex {
    pub fn new() -> Self {
        InvertedIndex {
            index: HashMap::new(),
            documents: Vec::new(),
        }
    }

    pub fn normalize(text: &str) -> String {
        deunicode(text).to_lowercase()
    }

    pub fn add_document(&mut self, doc: &str) {
        let id = self.documents.len();
        self.documents.push(doc.to_string());

        let tokens: Vec<String> = Self::normalize(doc)
            .split_whitespace()
            .map(|s| s.to_string())
            .collect();

        for token in tokens {
            self.index.entry(token).or_default().push(id);
        }
    }

    pub fn search(&self, query: &str) -> Vec<(String, f64)> {
        let tokens: Vec<String> = Self::normalize(query)
            .split_whitespace()
            .map(|s| s.to_string())
            .collect();

        let mut scores: HashMap<usize, f64> = HashMap::new();

        for token in &tokens {
            if let Some(doc_ids) = self.index.get(token) {
                let df = doc_ids.len() as f64;
                let idf = (self.documents.len() as f64 / (1.0 + df)).ln() + 1.0;

                for &doc_id in doc_ids {
                    *scores.entry(doc_id).or_insert(0.0) += idf;
                }
            }
        }

        let mut results: Vec<(usize, f64)> = scores.into_iter().collect();
        results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

        results
            .into_iter()
            .filter(|(id, _score)| {
                let doc = Self::normalize(&self.documents[*id]);
                tokens.iter().all(|t| doc.contains(t))
            })
            .map(|(id, score)| (self.documents[id].clone(), score))
            .collect()
    }
}

pub struct Graph {
    pub edges: HashMap<String, Vec<String>>,
}

impl Graph {
    pub fn new() -> Self {
        Graph {
            edges: HashMap::new(),
        }
    }

    pub fn add_edge(&mut self, a: &str, b: &str) {
        self.edges.entry(a.to_string()).or_default().push(b.to_string());
        self.edges.entry(b.to_string()).or_default().push(a.to_string());
    }

    pub fn recommend(&self, product: &str) -> Option<&Vec<String>> {
        self.edges.get(product)
    }
}

pub fn add_product_with_auto_recommendation(graph: &mut Graph, produtos: &Vec<String>, novo_produto: &str) {
    for produto_existente in produtos {
        let categoria_existente = produto_existente.split_whitespace().next().unwrap_or("");
        let categoria_novo = novo_produto.split_whitespace().next().unwrap_or("");
        if categoria_existente == categoria_novo && produto_existente != novo_produto {
            graph.add_edge(produto_existente, novo_produto);
        }
    }
}

pub fn carregar_produtos(caminho: &str) -> Vec<String> {
    match fs::read_to_string(caminho) {
        Ok(conteudo) => conteudo
            .lines()
            .map(|linha| linha.trim().to_string())
            .filter(|linha| !linha.is_empty())
            .collect(),
        Err(_) => Vec::new(),
    }
}


#[cfg(test)]
mod tests {
    use super::*; // importa as structs e funções do lib.rs

    #[test]
    fn teste_normalizacao() {
        let entrada = "Chapéu Azul";
        let resultado = InvertedIndex::normalize(entrada);
        assert_eq!(resultado, "chapeu azul"); // deve remover acento e ficar minúsculo
    }
}


