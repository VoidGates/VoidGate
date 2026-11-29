---
name: Decisão técnica simples
description: Escolher entre abordagens de implementação ou arquitetura, preferindo a solução completa mais simples e compatível com o código existente.
---

# Fluxo

1. Identifique os requisitos obrigatórios, as restrições do projeto e os pontos que podem mudar no futuro com evidência concreta.
2. Considere primeiro uma alteração local usando os padrões já presentes. Compare com outras opções somente se houver uma diferença material de correção, manutenção, desempenho ou segurança.
3. Para cada opção relevante, avalie custo de implementação, número de conceitos novos, risco de regressão e facilidade de remover ou evoluir depois.
4. Escolha a menor solução que cumpre o contrato inteiro. Evite frameworks, camadas, flags, configuração e APIs genéricas para casos ainda hipotéticos.
5. Registre a decisão em poucas linhas quando ela não for óbvia; caso contrário, implemente diretamente.

Não confunda poucas linhas com simplicidade: lógica obscura, nomes vagos e comportamento implícito aumentam o custo de manutenção.
