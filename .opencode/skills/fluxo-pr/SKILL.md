---
name: fluxo-pr
description: Use para criar branch, fazer commit ou abrir um pull request
---

1. `gh pr list --state open` deve estar vazio antes de abrir um PR.
2. `git switch main && git pull --ff-only`
3. `git switch -c <tipo>/PR-NNN-<tarefa>-descricao`, com o número da fila em `docs/PRS.md`.
4. Commits pequenos, Conventional Commits, com o ID: `feat(core): blocos com cópia na escrita (A-01)`.
5. Rode fmt, clippy e build. Atualize spec, CHANGELOG e `docs/PRS.md`.
6. `git push -u origin HEAD` e `gh pr create --title "PR-NNN: A-01 descrição" --body-file <arquivo>`.
7. Pare. Espere o dono. Corrija no mesmo branch. Nunca faça merge nem force push.
