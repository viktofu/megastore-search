<<<<<<< HEAD
# Sistema de Busca Otimizado para Catalogo de Produtos - MegaStore

## Descricao do projeto

A aplicacao simula uma loja de jogos retro, com foco em produtos do Nintendo 64. O sistema permite buscar produtos e receber recomendacoes com base em relacoes entre itens.

---

## Tecnologias utilizadas

- Rust
- HashMap
- Grafos
- Cargo
- Testes com cargo test

---

## Como executar o sistema

1. Abra o terminal na pasta do projeto
2. Execute:

cargo run

3. Digite uma busca (ex: nintendo)

---

## Como executar os testes

cargo test

---

## Exemplo de uso

Entrada:
nintendo

Saida:
- console nintendo 64
- super mario 64
- zelda ocarina of time
- goldeneye 007

Com recomendacoes de acessorios e outros jogos.

---

## Arquitetura

- main.rs: controle principal
- product.rs: estrutura de produtos
- search.rs: sistema de busca
- graph.rs: recomendacoes

---

## Estruturas utilizadas

- HashMap para busca rapida
- Grafos para recomendacao
- Vec para listas

---

## Desempenho

O uso de HashMap permite buscas rapidas mesmo com muitos produtos. O sistema pode ser expandido para suportar grandes volumes de dados.

---

## Licenca

Projeto elaborado por Viktor para disciplina de "Data Structure Strategy and Implementation".
=======
# megastore-search
>>>>>>> bdd1664f467b9273639c8097a869a252d0400f31
