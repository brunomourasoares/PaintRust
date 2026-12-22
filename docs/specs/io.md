# Spec: io e codecd (Agente A)

`Codec`: identificar pelo conteúdo, ler, gravar, declarar capacidades e avisar perdas.

| Fase | Formatos |
| --- | --- |
| Alfa | PNG, JPEG, BMP, `.paintrust` |
| Beta | GIF, TIFF, ICO, CUR, WebP, AVIF, JPEG XL, QOI, TGA |
| v1 | APNG, HEIC (codec do sistema), ORA, EXR, HDR, PSD e SVG (importar), PNM, PCX |
| Depois | JPEG 2000, DDS, PSB, PDF, RAW/DNG, exportar SVG |

| ID | Requisito |
| --- | --- |
| IO-01 | Entrada hostil: limites antes de alocar, sem pânico |
| IO-02 | Gravação atômica |
| IO-03 | Preservar EXIF, ICC, orientação |
| IO-04 | Progresso e cancelamento |
| IO-05 | `.paintrust`: ZIP com `manifest.json` versionado; versão maior dá erro claro |
| IO-06 | Cada codec em uma feature do Cargo |
| IO-07 | Fuzzing por decodificador |
| IO-08 | `codecd`: IPC local versionado, sem rede; queda ou tempo excedido vira erro e o app continua |

JPEG XL: leitura com [jxl-rs](https://docs.rs/crate/jxl_simd/0.8.0). Gravação: libjxl ou [jxl-encoder](https://docs.rs/crate/jxl-encoder/latest), após revisar licenças.
