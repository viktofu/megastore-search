use std::collections::HashMap;

pub struct Grafo {
    pub relacoes: HashMap<String, Vec<String>>,
}

impl Grafo {
    pub fn novo() -> Self {
        Grafo {
            relacoes: HashMap::new(),
        }
    }

    pub fn adicionar_relacao(&mut self, produto: &str, relacionados: Vec<&str>) {
        self.relacoes.insert(
            produto.to_string(),
            relacionados.iter().map(|r| r.to_string()).collect(),
        );
    }

    pub fn obter_recomendacoes(&self, produto: &str) -> Option<&Vec<String>> {
        self.relacoes.get(produto)
    }
}