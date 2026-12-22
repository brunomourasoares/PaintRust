# Spec: render (Agente A)

| ID | Requisito |
| --- | --- |
| REN-01 | Composição em wgpu (DX12, Metal, Vulkan, GL), enviando só blocos alterados |
| REN-02 | Reserva em CPU com resultado equivalente |
| REN-03 | Zoom, rolagem, grade, xadrez; vizinho mais próximo na ampliação |
| REN-04 | Gestão de cor |
| REN-05 | Recuperar de perda de dispositivo |
| REN-06 | `ComputeBackend` em shaders: carimbo de pincel, filtros, transformações, redimensionamento, conversão de cor |
| REN-07 | Escolha de adaptador e opção "desligar GPU"; mostrar qual está em uso |

Metas a medir: traço ≤ 16 ms (p95), ≥ 60 fps em 4K, CPU ociosa perto de 0%. Referência: 4 núcleos, 8 GB, GPU integrada, 1080p.
