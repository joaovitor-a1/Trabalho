# Sistema de Busca Otimizado para Catálogo de Produtos - MegaStore

Este projeto implementa um sistema de busca otimizado para catálogos de produtos, com suporte a recomendações automáticas baseadas em categorias.
O objetivo é oferecer um mecanismo simples e eficiente para que usuários realizem buscas em um catálogo de produtos e recebam sugestões relacionadas.



## Tecnologias utilizadas:
Linguagem: Rust
Crates utilizadas:
deunicode
 – Normalização de textos e remoção de acentos

Ferramentas:
cargo (gerenciador de pacotes e build do Rust)
cargo test (execução de testes unitários e de integração)


## Como executar o sistema

1 - Clone o repositório com:

```bash
   git clone <url-do-repositorio>
   cd megastore-search
   ```

2 - Compile e execute o sistema com cargo run

```bash
   cargo run
   ```


   ## Como executar os testes

   ### testes unitários  
Para rodar os testes unitários definidos em `lib.rs`:  
```bash
cargo test
```

### testes de integração  
Para rodar o teste de integração definido em `tests/integracao.rs`:  


```bash
cargo test --test integracao
```



## Exemplos de uso  

Após executar o sistema com o comando cargo run, o terminal solicitará uma busca:  


Digite sua busca (ou 'sair' para encerrar):

ao digitar a busca como notebook por exemplo teremos uma saída do tipo:

 Resultados da busca:
-> Notebook Dell Inspiron 15 (score: 1.9452)

 Quem viu 'Notebook Dell Inspiron 15' também se interessou por:
   -> Notebook Lenovo IdeaPad 3

Para encerrar o programa utiliza-se:  

sair


## Arquitetura do sitema

- **`src/lib.rs`** → Responsável pela lógica principal:  
  - `InvertedIndex` (índice invertido para busca de produtos)  
  - `Graph` (grafo de recomendações entre os produtos)  
  - Funções auxiliares (`add_product_with_auto_recommendation`, `carregar_produtos`)  

- **`src/main.rs`** → Responsável pela interação com o usuário.  

- **`tests/integracao.rs`** → Testes de integração que validam o comportamento completo do sistema.  



##  Algoritmos e estruturas de dados utilizados  

- Índice Invertido (`HashMap<String, Vec<usize>>`)**  
- Associa palavras-chave aos IDs dos produtos, utilizado para realizar buscas eficientes.  
  
- Grafo de Recomendações (`HashMap<String, Vec<String>>`)**  
 - Cria conexões entre produtos de mesma categoria, permitindo relacionar produtos da mesma categoria.  
  

- Normalização de textos com `deunicode`**  
  - Remove acentos e padroniza as buscas como chapéu que vira chapeu. 



## Considerações sobre desempenho e escalabilidade  

- Desempenho atual:**  
  - Estruturas baseadas em `HashMap` oferecem inserções e buscas em tempo médio `O(1)`.  
  - O sistema lida bem com catálogos de tamanho pequeno a médio.  

- Escalabilidade futura:**  
  - Pode ser expandido com técnicas como persistência em banco de dados e sharding do índice invertido.  


## Licença  

Este projeto é distribuído sob a licença MIT.