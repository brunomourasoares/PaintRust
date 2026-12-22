# Spec: update (Agente B)

A cada abertura, verificar o GitHub Releases e oferecer a atualização, com [Velopack](https://docs.rs/crate/velopack/latest/source/src/lib.rs).

1. `VelopackApp::build().run()` é a primeira chamada do `main`.
2. Verificar em segundo plano, com limite de 5 s. Falha só vai para o log.
3. Havendo versão: notas e botões **Atualizar agora**, **Depois**, **Ignorar esta versão**.
4. Baixar com progresso e cancelamento. Preservar documentos antes de reiniciar.

| ID | Requisito |
| --- | --- |
| UPD-01 | Não atrasar a abertura |
| UPD-02 | Trait `Updater` com implementação falsa para testes |
| UPD-03 | Verificar integridade e autenticidade; pacote adulterado é recusado |
| UPD-04 | Só HTTPS, repositório fixo, sem downgrade |
| UPD-05 | Opção de desligar e botão de verificar |
| UPD-06 | Instalação não gerenciada não oferece instalar |
| UPD-07 | Falha mantém a versão atual |
| UPD-08 | Atualiza aplicativo e `codecd` juntos |

Antes de codar, confirmar na documentação do Velopack as verificações existentes. Sem assinatura própria, adicionar Ed25519, com a chave privada fora do repositório.

Release (B-09): tag `v*`, compilar, `vpk pack` (exige .NET SDK), assinar, publicar.
