---
name: Frontend React e TypeScript
description: Alterar o frontend VoidGate em React, TypeScript e Vite com acessibilidade, tipagem e verificações.
---

# Fluxo

1. Trabalhe em `web/`. Leia `package.json`, a estrutura do componente e testes próximos antes de alterar.
2. Reutilize componentes e padrões visuais existentes. Mantenha componentes focados e tipos explícitos; evite `any` e estados duplicados.
3. Garanta semântica HTML, rótulos, navegação por teclado, foco visível e estados de carregamento/erro quando aplicáveis.
4. Não exponha credenciais ou dados pessoais no navegador, logs, telemetria ou exemplos.
5. Teste comportamento observável, inclusive bordas. Para alterações visuais, confira o resultado no navegador quando houver ambiente disponível.
6. Em `web/`, execute `npm run build`, `npm run lint` e `npm test` conforme a área modificada. Corrija falhas introduzidas pela mudança.
