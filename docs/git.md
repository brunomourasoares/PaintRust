# Git, versionamento e PRs

- `main` protegida e sempre compilável. Sem push direto nem force push.
- Branches curtos: `feat|fix|docs|chore/PR-NNN-<tarefa>-descricao`.
- [Conventional Commits](https://www.conventionalcommits.org/pt-br/); merge por squash.
- Versão [SemVer](https://semver.org/lang/pt-BR/): 0.x até a v1.0; tag `vX.Y.Z` feita pelo dono dispara o release.
- **Um PR aberto por vez.** Enquanto espera, o outro agente pode trabalhar localmente, sem abrir PR, e faz rebase depois do merge.
- Numeração própria `PR-NNN` no título, na ordem de [PRS.md](PRS.md). Correção urgente entra como `PR-NNNa`, sem renumerar.

## Configurar no GitHub (dono)
1. Proteger `main`: exigir PR, os checks da CI e histórico linear.
2. Dar aos agentes uma conta própria, separada da sua. O GitHub não deixa o autor aprovar o próprio PR, e o token do agente não deve poder fazer merge: verifique o que o seu plano permite restringir.
