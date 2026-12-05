# Brain - Implementation plan

- Partire dal codice esistente e dagli approfondimenti dello studente su FSM e Utility AI.
- Mantenere l'architettura Agent/Brain proposta dallo studente: Agent gestisce le interazioni esterne, Brain decide
  l'azione.
- Rimuovere WorldModel e passare i dati tramite DecisionContext.
- Mantenere le priorità P0 e P1 proposte dallo studente.
- Suddividere lo sviluppo:
    - Exploration: Explore, GatherClue, ReachTreasure.
    - Combat: Chase, Attack.
    - Survival: Flee, Repair, priorità.
    - Utility: valutazioni, transizioni, isteresi.
- Concordare il trait Behaviour, proposto dallo studente, e le interfacce comuni.
- Gestire il common code non ancora pubblicato dai contractor tramite placeholder temporanei.
- Progettare Memory incrementale, budget temporale e fallback.
- Integrare le azioni diplomatiche nelle strategie esistenti.
- Implementare, calibrare e testare le strategie nel gruppo.
