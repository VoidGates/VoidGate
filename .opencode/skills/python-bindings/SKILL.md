---
name: Binding Python
description: Alterar a API Python e o binding PyO3 do VoidGate mantendo tipos, compatibilidade e testes.
---

# Fluxo

1. Leia `bindings/python/README.md`, `pyproject.toml`, a implementação, stubs e testes relevantes.
2. Se mudar a API pública, atualize `__init__.pyi`, documentação e exemplos afetados. Preserve comportamento síncrono e assíncrono quando ambos existirem.
3. Valide entradas na fronteira Python/Rust. Não inclua texto sensível em exceções ou logs.
4. Adicione testes para retorno, erro, tipos e compatibilidade. Use dados fictícios.
5. Em ambiente virtual com Python 3.10+, rode `maturin develop -m bindings/python/Cargo.toml`, `pytest bindings/python/tests` e um exemplo pertinente, se as dependências estiverem instaladas.
6. Informe testes não executados e a razão concreta.
