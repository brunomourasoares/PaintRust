# Testes (executados pelo dono)

```sh
gh pr checkout <número do GitHub>
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p paintrust-app
```
Siga o "Como testar" do PR. A CI compila e analisa, mas não executa testes.

## Antes de cada release (Windows 11, macOS, Linux)
Abrir, desenhar, salvar e reabrir; copiar e colar com transparência; DPI e dois monitores; caneta; três skins em claro e escuro; teclado e leitor de tela; GPU ligada e desligada; atualizar da versão anterior; abrir sem rede; recuperar após encerrar à força.
