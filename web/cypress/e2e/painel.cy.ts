describe('painel público', () => {
  it('identifica a simulação e não consulta a API', () => {
    cy.intercept('GET', '/api/**').as('api')
    cy.visit('/#painel')
    cy.get('.dash__demo').should('have.class', 'dash__demo--simulated')
      .and('contain.text', 'simulados')
    cy.contains('Este painel não monitora um chatbot real.')
    cy.get('@api.all').should('have.length', 0)
  })
})
