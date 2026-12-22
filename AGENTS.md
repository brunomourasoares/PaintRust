# Regras para os agentes

**Agente A (motor)** e **Agente B (aplicação)**. Antes de qualquer tarefa leia este arquivo, `docs/PRS.md`, seu plano e a spec do módulo, e carregue as skills `clean-room` e `fluxo-pr`.

## Regra número 1: um PR aberto por vez
No repositório inteiro, considerando os dois agentes. Antes de criar um PR, rode `gh pr list --state open`. Se houver algum, não abra outro: resolva os comentários dele ou espere. Só o dono faz merge. Detalhes em `docs/git.md`.

## Clean room
- Implemente somente a partir de `docs/` e de padrões abertos.
- Não descompile nem extraia recursos do Paint; não consulte código de clones (ReactOS, jspaint etc.).
- Não copie ícones, textos, cursores ou sons da Microsoft ou da Apple.
- Spec ambígua: abra uma issue.

## Posse de código
| Agente | Pastas |
| --- | --- |
| A | crates core, tools, text, render, io, codecd |
| B | crates ui, platform, update, app; assets; .github |

Contrato público entre crates só muda em PR próprio, com o rótulo `contrato`.

## Qualidade
- `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` e build limpos.
- Sem `unwrap`/`expect` sobre entrada externa. `unsafe` só em platform ou bindings, com comentário `SAFETY`.
- Dependência nova: justificar no PR e passar no `cargo deny check`.
- Mudança de comportamento atualiza spec, CHANGELOG e `docs/PRS.md` no mesmo PR.
- Você escreve os testes; o dono os executa. Não declare que passaram.
