# Arquitetura

Workspace Cargo em camadas. O núcleo não conhece interface, GPU, disco nem rede.

```mermaid
flowchart TD
  app[paintrust] --> ui
  app --> platform
  app --> update
  app --> render
  app --> tools
  app -. IPC .-> codecd[paintrust-codecd]
  codecd --> io
  ui --> core
  platform --> core
  render --> core
  io --> core
  tools --> core
  tools --> text
  text --> core
```

| Crate | Responsabilidade | Dono |
| --- | --- | --- |
| core | Documento, blocos, comandos, histórico, traits | A |
| tools / text | Ferramentas e texto | A |
| render | wgpu: composição e computação | A |
| io | Codecs e `.paintrust` | A |
| codecd | Processo separado que decodifica e grava | A |
| ui | Widgets, comandos, skins, i18n | B |
| platform | Diálogos, área de transferência, impressão | B |
| update | Atualização | B |
| app | Binário principal | B |

## Regras
1. `ui` emite `AppIntent`; `app` executa.
2. Toda alteração do documento é um `Command` reversível.
3. Extensões entram por trait e registro.
4. `tools` não depende de wgpu: usa a trait `ComputeBackend`, definida no core e implementada por `render` (GPU) e pela reserva em CPU.
5. O documento oficial são os blocos do core. A GPU mantém cópias; ao confirmar um comando, os blocos alterados voltam de forma assíncrona.

## Binários
A instalação tem mais de um executável: aplicativo, `paintrust-codecd` e o atualizador do Velopack. Ver [ADR 0005](adr/0005-binarios.md).

## Threads
Interface (nunca bloqueia), motor (dono do documento), pool (filtros), atualização (rede).
