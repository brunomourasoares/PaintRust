# ADR 0005: mais de um executável
**Status:** proposto.
**Opções:** um executável (simples); bibliotecas dinâmicas (Rust não tem ABI estável); processos separados.
**Decisão:** app e `paintrust-codecd`, além do atualizador. CLI pode virar outro binário depois.
**Ganho:** falha de codec nativo não derruba o editor. **Custo:** IPC e cópia de pixels (usar memória compartilhada se a medição pedir).
