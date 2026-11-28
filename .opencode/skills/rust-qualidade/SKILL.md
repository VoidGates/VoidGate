---
name: Qualidade Rust
description: Implementar ou refatorar código Rust nos serviços e no núcleo VoidGate com arquitetura, testes, fmt e Clippy.
---

# Fluxo

1. Leia o `Cargo.toml`, o módulo afetado e testes próximos. No repositório principal, consulte `CONTRIBUTING.md`.
2. Mantenha as camadas: handlers adaptam HTTP, services coordenam, domain decide; detectores compartilhados pertencem a `crates/voidgate-core/`.
3. Prefira tipos explícitos para estados e erros. Trate erros sem `unwrap()` em caminhos de produção quando a entrada ou I/O puder falhar.
4. Preserve contratos públicos, limites de tamanho e tempo, e semântica de falha fechada. Ao mudar rota ou DTO, atualize `src/docs/openapi.json` e testes de contrato.
5. Acrescente testes para sucesso, entradas inválidas e bordas relevantes, usando fixtures sem segredos.
6. No diretório do repositório afetado, execute `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings` e `cargo test --locked --workspace --all-targets`, quando as ferramentas estiverem disponíveis.
7. Revise o diff e informe verificações executadas e riscos restantes.
