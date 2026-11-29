---
name: Diagnóstico de bugs
description: Investigar e corrigir bugs com reprodução, causa raiz e teste de regressão no VoidGate.
---

# Fluxo

1. Localize o comportamento relatado, o caminho de execução e os testes existentes no repositório VoidGate.
2. Reproduza a falha com o menor caso realista possível. Registre entrada, saída esperada e saída observada.
3. Identifique a causa na camada correta; evite corrigir apenas o sintoma na interface ou no teste.
4. Acrescente um teste de regressão que falhe antes da correção, quando viável.
5. Corrija com o menor diff coerente. Verifique casos vizinhos e efeitos colaterais.
6. Rode o teste específico e as verificações da área. Resuma causa, correção e evidência.

Para incidentes de segurança ou vazamento de dados, carregue também `@revisao-seguranca`.
