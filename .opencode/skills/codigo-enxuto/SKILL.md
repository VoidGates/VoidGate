---
name: Código enxuto e claro
description: Escrever ou simplificar código com boas práticas, legibilidade, responsabilidade bem definida e sem abstrações ou trabalho desnecessários.
---

# Fluxo

1. Encontre o local natural da mudança e reutilize funções, tipos e componentes já existentes.
2. Implemente o caminho normal de modo direto. Trate erros e bordas exigidos pelo contrato sem espalhar validações duplicadas.
3. Use nomes que expliquem intenção. Prefira fluxo de controle simples, funções pequenas quando isso melhorar a leitura e dados com forma explícita.
4. Extraia uma função ou tipo somente se isso nomear uma regra importante, remover duplicação real ou isolar uma fronteira. Evite helpers de uma linha que escondem comportamento.
5. Não adicione dependências, opções, cache, paralelismo ou compatibilidade futura sem benefício concreto para o pedido.
6. Revise o diff: elimine código morto, comentários que repetem o código, caminhos alternativos desnecessários e mudanças fora do escopo.
7. Rode as verificações pertinentes e explique qualquer escolha não óbvia.
