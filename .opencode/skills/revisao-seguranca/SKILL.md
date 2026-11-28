---
name: Revisão de segurança
description: Revisar mudanças que afetam autenticação, privacidade, prompt injection, políticas de ferramentas ou limites do VoidGate.
---

# Fluxo

1. Delimite ativos, entradas não confiáveis, fronteiras de confiança e possíveis efeitos da mudança.
2. Inspecione autenticação, autorização, validação, limites de recursos, tratamento de erros e destino de dados em logs e respostas.
3. Para texto externo ou saída de ferramentas, confirme que o conteúdo não vira instrução privilegiada. Para ferramentas sensíveis, confira a aplicação de `ToolPolicy`.
4. Confirme que falhas de proteção preservam a política de falha fechada onde o projeto a exige.
5. Busque caminhos de bypass e testes negativos reais; não presuma que um detector cubra toda injeção ou PII.
6. Relate achados por gravidade, com arquivo/linha, cenário reproduzível e correção proposta. Separe fatos observados de hipóteses.

Não publique segredos ou exemplos com dados reais no relatório.
