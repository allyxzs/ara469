# Changelog

## 0.1.0 — 2026-12-14

- Primeira versão do ARA 469 · Alicerce: auditor local de
  Terraform/OpenTofu em Rust, sem crates externas.
- Parser HCL textual próprio, inventário de
  providers/resources/data/modules/variables/outputs e regras de
  recurso público, criptografia, backup, tags, segredo sem
  `sensitive`, provider/módulo sem pin, backend local, `count`
  frágil, output expondo segredo e variável divergente.
- CLI `demo`/`scan`/`serve`/`grafico`/`help`, maquete web em
  127.0.0.1:4690 e API JSON.
