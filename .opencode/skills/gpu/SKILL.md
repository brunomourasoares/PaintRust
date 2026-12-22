---
name: gpu
description: Use ao implementar algo que processa muitos pixels ou usa wgpu
---

- Siga docs/adr/0006-gpu.md: GPU quando a medição mostrar ganho.
- Toda operação em GPU tem versão em CPU com o mesmo resultado dentro da tolerância.
- Evite ler a GPU de volta durante um traço; envie só blocos alterados.
- Inclua no PR o benchmark CPU contra GPU e o adaptador usado.
- Trate perda de dispositivo e limites do adaptador.
