---
name: Performance com evidência
description: Investigar lentidão ou uso de recursos com medição antes de otimizar, preservando clareza e correção.
---

# Fluxo

1. Defina a métrica, o cenário e o limite relevante: latência, memória, CPU, tamanho de payload ou throughput.
2. Reproduza e meça uma linha de base com entrada representativa. Identifique o gargalo antes de alterar código.
3. Verifique primeiro algoritmos, I/O e trabalho repetido. Prefira a menor mudança que reduz o custo medido.
4. Evite cache, concorrência, alocação manual ou código difícil de entender quando o ganho não for demonstrado.
5. Compare antes e depois no mesmo cenário, rode testes de correção e observe se houve regressão em casos menores ou bordas.
6. Relate números, método de medição e custo da solução. Se não houver ganho relevante, reverta a otimização.
