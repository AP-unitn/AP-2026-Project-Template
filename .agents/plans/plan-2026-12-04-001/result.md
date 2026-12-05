# Brain - Discussion results

## Stato del lavoro

La discussione è partita dal codice e dalle idee dello studente. Attraverso domande, osservazioni e proposte reciproche
sono state elaborate una possibile architettura e interfacce comuni. ChatGPT ha fornito anche esempi e scheletri Rust.
Non è stata completata l'implementazione della strategia. Non sono state apportate direttamente modifiche al repository
da ChatGPT.

## Percorso della discussione

- Lo studente ha portato il codice iniziale, la ricerca e gli approfondimenti su FSM e Utility AI, la proposta di
  separare Agent e Brain, gli stati strategici e le priorità P0/P1.
- Nella discussione congiunta sono state confrontate le alternative per organizzare le transizioni, distribuire il
  lavoro e gestire le dipendenze dai contractor. ChatGPT ha proposto DecisionContext, interfacce e scheletri Rust; lo
  studente ha riesaminato le proposte e suggerito modifiche.
- Lo studente ha introdotto il problema della deadline e delle scansioni ripetute della memoria, l'uso delle attese
  degli indizi per la diplomazia e la proposta del trait Behaviour. La discussione ha approfondito aggiornamento
  incrementale, budget computazionale e vantaggi e limiti del trait.
- Il risultato condiviso è una base modulare da implementare e verificare nel gruppo, non una strategia completa.

## Decisioni emerse dalla discussione

- Brain restituisce un'Action; lo stato strategico rimane interno.
- Agent gestisce il protocollo con Admiralty, secondo l’astrazione proposta dallo studente.
- WorldModel viene rimosso, come già concordato.
- DecisionContext raccoglie riferimenti ai dati necessari al round, evitando di conservare StaticWorld nel Brain.
- Exploration, Combat e Survival separano le responsabilità sui sette stati strategici.
- Il trait Behaviour propone un contratto comune tramite evaluate e select_action.
- StateEvaluation associa uno stato candidato a un punteggio; il coordinatore confronta le candidate.
- P0 può restituire Declare; P1 può forzare Flee senza passare dalla normale selezione degli stati.
- Memory dovrebbe elaborare gli eventi incrementalmente; la deadline deve essere considerata anche nelle elaborazioni
  costose.

## Validazione

La struttura è stata discussa a livello logico e sono stati suggeriti scenari di test per priorità, transizioni e
selezione delle azioni. Gli scheletri proposti non sono stati compilati o testati contro il repository. Il common code,
le interfacce definitive, la legalità delle azioni e il rispetto della deadline richiedono ancora verifica.

## Passaggi della discussione: domande, proposte e risposte

Ricostruzione sintetica dei passaggi tecnici: le domande comprendono anche proposte e osservazioni dello studente. Le
risposte riportano gli esiti del confronto, non necessariamente una risposta attribuibile a un solo interlocutore. Non è
una trascrizione integrale.

| Domanda o proposta discussa                                                             | Risposta ed esito del confronto                                                                                                   |
|-----------------------------------------------------------------------------------------|-----------------------------------------------------------------------------------------------------------------------------------|
| Il Brain definisce l'azione per round?                                                  | Sì, restituisce Action; Agent gestisce la comunicazione.                                                                          |
| Quali stati utilizzare?                                                                 | Explore, GatherClue, Chase, Attack, Repair, ReachTreasure e Flee. Allied e Declare non richiedono necessariamente stati dedicati. |
| Considerare gli eventi precedenti?                                                      | Sì, tramite osservazioni recenti e memoria persistente.                                                                           |
| Come ottenere una strategia semplice ma efficace?                                       | Combinare FSM, Utility AI e poche priorità urgenti.                                                                               |
| Restituire Goal oppure Action?                                                          | Action, mantenendo gli obiettivi come dettagli interni.                                                                           |
| Proposta dello studente: ShipAgent si interfaccia con Admiralty.                        | Architettura mantenuta: coordina i moduli e costruisce le risposte del protocollo.                                                |
| Le priorità urgenti vengono prima?                                                      | Sì, prima della normale valutazione strategica.                                                                                   |
| Proposta dello studente: distinguere P0 e P1.                                           | P0 propone Declare; P1 forza Flee.                                                                                                |
| Come considerare l'ordine dei turni?                                                    | Con aritmetica modulare, se l'offset di rotazione è disponibile.                                                                  |
| Da dove derivano le formule di rotazione?                                               | Dalla progressione ciclica degli ID e dalla distanza modulare dalla nave iniziale.                                                |
| Perché aggiungere 6 a ship_id?                                                          | Per evitare sottrazioni negative con interi unsigned senza cambiare il risultato modulo 6.                                        |
| Perché il compilatore segnala un errore nella somma di u32?                             | La somma è valida in Rust; senza diagnostica completa non è stato possibile identificare la causa. È stato suggerito cargo check. |
| Come organizzare StaticWorld e GameSnapshot dopo la rimozione concordata di WorldModel? | Passarli direttamente tramite DecisionContext.                                                                                    |
| Si possono implementare le priorità prima di Memory?                                    | Sì, usando le informazioni disponibili e lasciando temporanea la dipendenza dagli indizi.                                         |
| Cosa fare dopo update_state?                                                            | Definire ammissibilità, valutazione delle candidate, transizioni e politiche di azione.                                           |
| Come dividere il lavoro tra i membri?                                                   | Separare esplorazione, combattimento, sopravvivenza e coordinamento strategico, concordando prima le interfacce.                  |
| Proposta dello studente: sfruttare Explore e le attese degli indizi per le alleanze.    | Come azioni trasversali agli stati, ad esempio durante Explore o l'attesa degli indizi, verificando le regole del gioco.          |
| Approfondimento condiviso di Utility AI, a partire dalla ricerca dello studente.        | Si confrontano punteggi di convenienza degli obiettivi ammissibili su una scala condivisa; l'isteresi limita oscillazioni.        |
| Osservazione dello studente: più getter potrebbero scorrere gli stessi eventi.          | Accorpare scansioni oppure aggiornare riepiloghi incrementalmente quando arrivano gli eventi.                                     |
| Osservazione dello studente: progettare fin da subito per la deadline.                  | Usare un cutoff condiviso, limitare le elaborazioni, riutilizzare i calcoli e predisporre un fallback.                            |
| Come rimodellare la base Rust?                                                          | Separare contesto, stati, priorità, comportamenti e selezione delle utilities.                                                    |
| Proposta dello studente: rendere evaluate e select_action un trait.                     | Sì, Behaviour può imporre le firme comuni senza richiedere dynamic dispatch.                                                      |

## Lavoro rimanente

Implementare e calibrare le strategie, concordare la semantica dei punteggi, integrare Memory e common code, compilare
ed eseguire i test. Aggiornare questo documento dopo l'implementazione effettiva.
