# Plano do Agente A (motor)

| ID | Tarefa | Depende de |
| --- | --- | --- |
| A-01 | Contratos do core e implementações falsas (CORE-01, 02, 05, 10) | PR-001 |
| A-02 | Render mínimo e zoom (REN-01, 03, 07) | A-01 |
| A-03 | Pincel redondo de ponta a ponta, CPU e GPU | A-02 |
| A-04 | Pixels, histórico, orçamento | A-01 |
| A-05 | Ferramentas, formas, seleção, transformações | A-04 |
| A-06 | PNG, JPEG, BMP, `.paintrust` | A-04 |
| A-07 | Camadas, texto, pincéis, filtros em GPU, reserva CPU | A-05 |
| A-08 | `codecd` e formatos beta com fuzzing | A-06 |
| A-09 | Formatos v1 | A-08 |
