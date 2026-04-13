use std::collections::HashMap;
use crate::product::Produto;

pub struct SistemaBusca {
    pub indice: HashMap<String, Vec<Produto>>,
}

impl SistemaBusca {
    pub fn novo() -> Self {
        SistemaBusca {
            indice: HashMap::new(),
        }
    }

    pub fn adicionar_produto(&mut self, chave: &str, produto: Produto) {
        self.indice
            .entry(chave.to_string())
            .or_insert(Vec::new())
            .push(produto);
    }

    pub fn buscar(&self, consulta: &str) -> Option<&Vec<Produto>> {
        self.indice.get(consulta)
    }
}