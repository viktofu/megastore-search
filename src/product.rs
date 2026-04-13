pub struct Produto {
    pub nome: String,
    pub categoria: String,
}

impl Produto {
    pub fn novo(nome: &str, categoria: &str) -> Self {
        Produto {
            nome: nome.to_string(),
            categoria: categoria.to_string(),
        }
    }
}