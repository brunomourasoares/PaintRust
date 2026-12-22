---
name: rust-qualidade
description: Use ao escrever ou revisar código Rust do PaintRust
---

- Erros tipados por crate; sem pânico com entrada externa.
- Valide dimensões e memória antes de alocar.
- A thread da interface nunca bloqueia; trabalho longo tem progresso e cancelamento.
- Confirme APIs na documentação da versão fixada (MCP context7 ou docs.rs); não escreva de memória.
- Teste de propriedade para operações reversíveis; fuzzing para decodificadores.
