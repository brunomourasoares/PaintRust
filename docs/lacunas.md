# Lacunas e decisões pendentes

## Decisões do dono
| # | Decisão | Proposta |
| --- | --- | --- |
| 1 | Nome com "Rust" | Pedir permissão ou trocar antes do primeiro release |
| 2 | Licença (ADR 0004) | Decidir antes de aceitar dependências |
| 3 | Repositório público ou privado | Público; privado exigiria token no app para atualizar |
| 4 | Certificados Windows e conta Apple (pagos) | Sem eles o sistema alerta o usuário |
| 5 | Ícones | Próprios ou de licença permissiva |
| 6 | Conta separada para os agentes | Sim, para você poder aprovar os PRs |

## Riscos a provar
- egui: IME, leitor de tela, faixa de opções, menu nativo do macOS.
- Pressão de caneta e impressão multiplataforma.
- libjxl, AVIF, HEIC, JPEG 2000, RAW: build nativo, licenças e patentes.
- GPUs antigas, máquinas virtuais e diferenças entre drivers.
- Skin macOS fora de Macs e skins Windows fora do Windows: risco de conjunto-imagem.
- Uma imagem 16384×16384 custa 1 GiB por camada em 8 bits (2 em 16, 4 em 32F).

## Melhorias possíveis, fora do escopo
Macros, comparação antes/depois, exportar várias escalas, conta-gotas da tela inteira.
