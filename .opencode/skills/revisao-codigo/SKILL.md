---
name: Revisão de código
description: Revisar diffs do VoidGate para encontrar bugs, regressões, falhas de segurança e lacunas de testes antes de concluir.
---

# Fluxo

1. Leia o diff e o código adjacente, além dos contratos e testes afetados. Distinga alterações preexistentes das mudanças sob revisão.
2. Priorize problemas concretos de correção, segurança, compatibilidade e desempenho. Verifique se documentação e OpenAPI acompanham contratos alterados.
3. Para cada achado, indique gravidade, arquivo/linha, condição que dispara o problema e consequência. Evite comentários apenas de estilo.
4. Se não houver achados, diga isso e registre verificações e limites da revisão.
5. Não altere código durante uma revisão solicitada como somente leitura.
