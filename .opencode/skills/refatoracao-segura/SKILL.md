---
name: Refatoração segura
description: Melhorar estrutura e legibilidade de código existente sem mudar comportamento, com escopo pequeno e evidência de equivalência.
---

# Fluxo

1. Defina o incômodo concreto: duplicação, acoplamento, nomes ruins, fluxo confuso ou responsabilidade no lugar errado. Não refatore só por preferência estética.
2. Identifique o contrato atual e os testes que o protegem. Se a cobertura faltar, acrescente testes de comportamento úteis antes de mexer na estrutura.
3. Faça uma transformação por vez, preservando entradas, saídas, erros e efeitos observáveis.
4. Não misture limpeza geral com nova funcionalidade. Se a tarefa exigir as duas, deixe o diff fácil de revisar e descreva cada parte.
5. Pare quando o incômodo estiver resolvido. Evite uma arquitetura nova para substituir um trecho pequeno e compreensível.
6. Execute testes pertinentes e compare o diff com o objetivo declarado.
