# Spec: core (Agente A)

| ID | Requisito | Aceite |
| --- | --- | --- |
| CORE-01 | Documento: dimensões, formato de pixel, ICC, metadados, camadas | Clonar é barato |
| CORE-02 | Blocos 256×256 com cópia na escrita | Editar 1 px copia só 1 bloco |
| CORE-03 | RGBA8, RGBA16, RGBA32F, alfa pré-multiplicado | Conversão com testes |
| CORE-04 | Camadas: ordem, nome, visível, bloqueada, opacidade, mesclagem | Criar, excluir, duplicar, reordenar, mesclar |
| CORE-05 | `Command` aplicar/reverter e histórico nomeado | Desfazer e refazer dão os mesmos bytes |
| CORE-06 | Histórico com orçamento, compressão e disco | Sem limite fixo de passos |
| CORE-07 | Seleção como máscara: retangular, livre, inverter, transparente | Testes de borda |
| CORE-08 | Recortar, redimensionar, inclinar, girar, espelhar, inverter cores | Vizinho mais próximo disponível |
| CORE-09 | Orçamento de memória antes de criar ou abrir | Erro tratável, sem encerrar |
| CORE-10 | Trait `ComputeBackend` | CPU e GPU intercambiáveis |
