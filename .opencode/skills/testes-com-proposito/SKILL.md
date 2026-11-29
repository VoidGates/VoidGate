---
name: Testes com propósito
description: Escolher testes úteis e proporcionais ao risco, cobrindo comportamento sem duplicar implementação nem criar uma suíte frágil.
---

# Fluxo

1. Liste os comportamentos que podem quebrar com a mudança e priorize os de maior impacto ou menor visibilidade.
2. Teste pela interface pública mais próxima do comportamento. Prefira resultados e efeitos observáveis a detalhes internos.
3. Cubra ao menos o cenário principal e as bordas que revelariam uma falha real. Para bugs, use a reprodução como teste de regressão.
4. Use dados pequenos, determinísticos e fictícios. Evite tempo real, rede e mocks extensos quando um teste local simples basta.
5. Não escreva testes para getters triviais, cópias literais da lógica ou combinações sem risco distinto.
6. Rode primeiro o teste específico; amplie para lint, build e suíte completa quando a área ou o contrato afetado justificar.
7. Informe o que foi testado e os limites da evidência.
