# Prompt sugli indizi

Rivedi la raccolta degli indizi, le soglie per una dichiarazione `Probable` e il peso assegnato agli indizi. Usa gli appunti riportati qui sotto come contesto.

Gli appunti provengono dai commenti dei sorgenti. Il testo originale delle richieste inviate all’AI non è disponibile nei commenti.

## `all_clues` in `ship/src/clues/mod.rs`

```text
ChatGPT suggested to substitute:
let mut ret: Vec<_> = self.verified_clues.values().cloned().collect();
let mut unverified = self.unverified_clues.values().flatten().cloned().collect();
ret.append(&mut unverified);
ret
with the code below
```

## `declare` in `ship/src/clues/mod.rs`

```text
Problematiche per caso Probable:
    - tutte le celle sono a 0: sono irrilevanti
    - con due alte, devono avere un certo distacco: es first > `k` * second
         - k suggerito da Claude: irrilevante dalla simulazione
    - se i punteggi sono tutti bassi è facile verificare [first > k*second]
      possiamo mettere first / sum(others) > t
         - t suggerito da Claude:
             - 20% aggressivo
             - 50% prudente
    - se sono tutte candidate e ad esempio first > k*second è comunque troppo vago.
      bisogna mettere un limite superiore per renderle valide: es rimangono massimo `j` celle
         - j suggerito da Claude:
             - 80 aggressivo
             - 10 prudente
    - Più di un mittente altrimenti la sua bugia sarebbe molto efficace.

//scegliamo una via di mezzo come direbbe Montresor
```

## `clue_weight` in `ship/src/clues/ship_candidate.rs`

```text
//suggested by AI to take the log2
```
