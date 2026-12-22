# Spec: ui e skins (Agente B)

| ID | Requisito |
| --- | --- |
| UI-01 | Registro único de comandos: id, rótulo, ícone, atalho, estado |
| UI-02 | Barra, controles laterais, tela, camadas, status, miniatura, réguas |
| UI-03 | Diálogos: novo, redimensionar, propriedades, cor, exportar, preferências |
| UI-04 | Atalhos remapeáveis; Cmd no macOS |
| UI-05 | pt-BR e inglês |
| UI-06 | Teclado, leitor de tela, alto contraste, DPI |
| UI-07 | Abas com aviso de não salvo |
| UI-08 | Fonte do sistema em tempo de execução, com reserva aberta embutida |

## Skins
| ID | Skin | Layout | Padrão em |
| --- | --- | --- | --- |
| SK-01 | Clássico 10 | Faixa de opções, acesso rápido, cantos retos | - |
| SK-02 | Moderno 11 | Barra simplificada, controles laterais, cantos arredondados | Windows, Linux |
| SK-03 | macOS | Menu nativo no macOS, barra unificada, inspetor à direita | macOS |

Todas nos três sistemas, claro e escuro, troca sem reiniciar. Fora do macOS, o menu fica na janela e os botões de janela são os do sistema. Skin é `assets/skins/<id>/skin.toml`; inválida volta à padrão.

Fontes: interface Windows 10/11 usa a Segoe instalada; macOS a do sistema; Linux a configurada. Skin fora de seu sistema usa a reserva aberta.

Aceite: todo comando aparece nas três skins.
