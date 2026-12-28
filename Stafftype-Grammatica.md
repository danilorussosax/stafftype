# Stafftype — Grammatica del linguaggio

**Versione 1.0 · Sintassi del motore · 28 dicembre 2026**

Le direttive opzionali `S: weight: light` e `S: weight: regular` regolano il tratto indipendentemente dal profilo. Con `S: part-pitch: 25.3mm` si indica il passo desiderato tra le prime linee di due sistemi singoli consecutivi nelle pagine. Il valore deve essere positivo. Restano attivi i vincoli di ingombro. Vedi [Guida 1.0](README.md).

Un file `.stf` contiene musica in testo UTF-8. Per una melodia bastano le note. Le dichiarazioni iniziali cambiano le impostazioni predefinite, i blocchi organizzano le parti e le direttive aggiungono indicazioni espressive.

```stafftype
CDEF GABc | cBAG FEDC |]
```

Con le impostazioni iniziali si leggono due battute di 4/4 in Do maggiore. Ogni lettera vale un ottavo. Gli spazi dividono le crome in gruppi di quattro.

I test del compilatore comprendono gli esempi della specifica. La sintassi musicale riprende un sottoinsieme di [ABC 2.1](https://abcnotation.com/wiki/abc:standard:v2.1). Le intestazioni, le direttive con `@` e i blocchi appartengono a Stafftype. L'importazione dei file `.abc` richiederà un lettore dedicato.

## Forma breve

In 1.0 il campo P raggruppa due righi V sotto una graffa. Il nome dopo P identifica la parte esportabile. Sul rigo superiore `!x!` unisce quattro attacchi, `!x8!` otto. Una `x` ha la stessa durata della nota simultanea nell’altra mano e resta invisibile. Servono due sequenze complementari di figure uguali. Esempio completo in [Passaggi.stf](examples/edizione-1000/Passaggi.stf).

Le righe w consecutive da una a sedici si applicano alla stessa riga di musica. Il gruppo irregolare `(3`, `(5` o `(7` può contenere un gruppo interno, che occupa una posizione del genitore. I rapporti si moltiplicano. Il limite è otto livelli nella stessa battuta.


Dal motore 0.950, le sigle si scrivono anche tra virgolette prima della nota e i segni fra punti esclamativi. Una riga `w:` segue una riga musicale nella forma breve. Assegna una sillaba per nota o accordo, salta le pause e usa `*` per lasciare una nota senza sillaba. Per le opzioni dei righi sono validi anche `V: Vc bass` e `V: Cl clarinet`. Per disambiguare alto e tenor usa sempre `clef=` o `instrument=` dopo il nome del rigo.

Se la prima riga significativa inizia con un campo T, C, M, L, K, Q, S, P o V seguito da due punti, Stafftype espande le intestazioni prima di leggere la musica. T e C accettano testo libero. M, L, K e Q definiscono metro, unità, tonalità e tempo. Ogni S contiene una proprietà di stile. V apre o riprende un rigo a suoni reali con opzioni facoltative `instrument=` e `clef=`. Scrivi gli altri campi prima del primo V. Vedi la [guida breve](README.md).

```text
T: Duetto
M: 4/4
K: G
V: Violino
G2 A2 B2 c2 | B4 G4 |]
V: Violoncello clef=bass
G,4 D,4 | G,8 |]
```

## 1. Un primo spartito

```stafftype
title "Legato e staccato"
composer "Danilo Russo"
instrument alto
pitch written
key G
meter 4/4
unit 1/8
tempo 96

@text("Dolce") @p (GABc d2 c2) | @cresc (BAGF E2 D2) |
@f .G.A.B.c .d.c.B.A | @dim G4 @p G4 |]
```

Il sax contralto legge in Sol maggiore. Il Fa della seconda battuta è diesis per effetto dell'armatura. Il crescendo comincia sul Si e termina sul primo Sol della terza battuta. Il diminuendo occupa la prima metà dell'ultima battuta.

## 2. Struttura del documento

Le dichiarazioni precedono la musica, in ordine libero, una per riga. Ogni campo può comparire una sola volta. Seguono un eventuale blocco `style` e una melodia oppure un blocco `score`. Il documento deve contenere almeno una battuta.

| Campo | Valore iniziale | Significato |
|---|---|---|
| `title`, `composer` | stringa vuota | Testo tra virgolette doppie |
| `instrument` | `concert` | Strumento della melodia singola |
| `pitch` | `written` | Altezze e tonalità scritte oppure reali con `concert` |
| `clef` | `treble` | Chiave predefinita per tutti i righi |
| `key` | `C` | Tonica e modo, per esempio `Bb`, `F#m`, `Gm` |
| `meter` | `4/4` | Durata della battuta |
| `unit` | `1/8` | Durata di base di note, accordi e pause |
| `tempo` | `120` | Semiminime al minuto, anche nei tempi composti |

In una partitura con più strumenti, `instrument` è vietato e `pitch concert` è obbligatorio. La scelta esplicita evita di interpretare la stessa armatura scritta come tonalità reale di strumenti diversi.

### Convenzioni lessicali

- Il linguaggio distingue maiuscole e minuscole. I nomi delle direttive e delle parole chiave sono in inglese.
- Si normalizzano CRLF e CR a LF. Sono ammessi spazi, tabulazioni, righe vuote e commenti da `%` a fine riga fuori dalle stringhe. Un commento conserva il ritorno a capo.
- Una stringa occupa una riga. Sono valide le sequenze `\"` e `\\` per virgolette e barra inversa. Il carattere `%` dentro una stringa è letterale.
- Parole chiave e identificatori si leggono per intero. Tra il nome di un campo e il valore serve almeno uno spazio o una tabulazione. Nel corpo musicale le lettere adiacenti sono note distinte.
- Le interruzioni di riga nella musica equivalgono a spazi. L'impaginazione decide dove andare a capo sul pentagramma.

## 3. Scrittura musicale

### 3.1 Altezze e alterazioni

| Segno | Lettura |
|---|---|
| `C D E F G A B` | Do4, Re4, Mi4, Fa4, Sol4, La4, Si4 |
| `c d e f g a b` | Da Do5 a Si5 |
| `C,`, `C,,`, `c'` | Do3, Do2, Do6 |
| `^F`, `_B`, `=E` | Fa diesis, Si bemolle, Mi naturale |
| `^^C`, `__A` | Do doppio diesis, La doppio bemolle |

Do4 è il Do centrale. Ogni virgola abbassa di un'ottava e ogni apostrofo alza di un'ottava. I due segni non si mescolano sulla stessa nota. L'alterazione precede la lettera e sostituisce quella in armatura per lo stesso nome e la stessa ottava fino alla stanghetta. Vale anche dentro gli accordi. Le parti conservano stati indipendenti.

In `key G`, la sequenza `=F F f F | F` produce Fa4 naturale, Fa4 naturale, Fa5 diesis, Fa4 naturale e infine Fa4 diesis. È un frammento illustrativo.

### 3.2 Durate e raggruppamenti

La durata è `unit × moltiplicatore × fattore del gruppo irregolare`. Il calcolo usa frazioni esatte di semibreve. Senza suffisso il moltiplicatore vale 1.

| Con `unit 1/8` | Durata | Figura |
|---|---|---|
| `C/2` oppure `C/` | 1/16 | Semicroma |
| `C` | 1/8 | Croma |
| `C3/2` | 3/16 | Croma puntata |
| `C2` | 1/4 | Semiminima |
| `C3` | 3/8 | Semiminima puntata |
| `C4` | 1/2 | Minima |
| `C8` | 1 | Semibreve |

`z` è una pausa. Un accordo come `[CEG]2` occupa un solo quarto con l'unità iniziale. La durata si scrive dopo la parentesi quadra. Un accordo richiede almeno due note distinte e vieta due versioni dello stesso grado nella stessa ottava.

Note brevi contigue formano una travatura. Spazio, pausa, stanghetta o figura di durata almeno pari al quarto la interrompono. Articolazioni e parentesi di frase non la interrompono da sole. `CDEF` e `CD EF` durano ugualmente, ma il secondo esempio richiede due travature. Il punto prima della nota indica staccato. Per il valore puntato si usa il moltiplicatore.

### 3.3 Battute, ritornelli e legature

| Sintassi | Regola |
|---|---|
| `\|` | Chiude la battuta |
| `\|\|` | Doppia stanghetta |
| `\|]` | Fine della parte, ammessa solo in ultima posizione |
| `\|: … :\|` | Sezione eseguita due volte |
| `(CDEF)` | Legatura di espressione |
| `C4-C4` | Legatura di valore |
| `(3CDE` | Tre eventi nel tempo di due |

Ogni battuta termina con una stanghetta. `|:` può aprire la prima battuta o contemporaneamente chiudere quella precedente e aprire il ritornello. `:|` chiude già la battuta. I ritornelli devono essere espliciti, bilanciati e senza annidamenti.

Una legatura di espressione racchiude almeno due eventi sonori consecutivi. Può attraversare una stanghetta semplice. La versione 0.1 esclude pause, annidamenti e attraversamenti di ritornelli nella stessa legatura.

Il trattino segue immediatamente la durata e collega al prossimo evento della stessa parte. Le altezze devono coincidere per nome, ottava e alterazione, anche negli accordi. Oltre una stanghetta semplice, la nota di arrivo senza alterazione esplicita eredita quella legata solo per la propria durata. La legatura non modifica l'armatura della nuova battuta. Sono ammesse catene di legature.

I prefissi `(3`, `(5` e `(7` aprono terzine, quintine e settimine. I fattori di durata sono rispettivamente 2/3, 4/5 e 4/7. Si contano anche pause e accordi. Il gruppo termina automaticamente dopo il numero di eventi indicato e deve chiudersi entro la battuta. I gruppi non si possono annidare.

Dalla seconda battuta si possono indicare `@meter("3/4")` e `@key("F")` prima di ogni altro prefisso, una sola volta ciascuno, nella prima voce della prima parte. Valgono per tutte le voci fino al cambio successivo. Lo strumento determina la trasposizione della nuova armatura. Per la prima battuta si usano le dichiarazioni iniziali.

La 0.700 aggiunge `@grace(B,)` per una singola acciaccatura barrata senza durata metrica. L’alterazione locale non modifica le note successive. Su una nota o un accordo è ammesso un solo segno superiore fra abbellimenti, corona, arcate e articolazioni estese. Vedi [segni.stf](examples/studio-0700/segni.stf).

Per cominciare un crescendo a metà della durata e chiuderlo alla fine usare `@at("1/2","cresc") @at("1/1","end") A8`. La frazione è positiva, al massimo pari a uno, con denominatore potenza di due. Le azioni ammesse sono `cresc`, `dim` ed `end`, in ordine cronologico.

`@trill`, `@turn` e `@mordent` indicano trillo, gruppetto e mordente. È ammesso un solo ornamento per nota o accordo. `@tremolo` disegna due tratti sul gambo di una semiminima o minima, anche puntata. Questi segni non aggiungono eventi. Vedi [Figure mobili](examples/ornamenti.stf).

```stafftype
meter 2/4
unit 1/8

|: (3CDE F2 | G2-G2 :|
[CEG]2 z2 | C4 |]
```

Nella prima battuta le tre crome valgono insieme un quarto. Il Fa completa i due quarti.

## 4. Direttive espressive

Le direttive precedono l'evento a cui si riferiscono. Più direttive possono condividere lo stesso attacco. La loro portata è sempre locale alla parte.

| Direttiva | Portata |
|---|---|
| `@ppp @pp @p @mp @mf @f @ff @fff` | Dinamica fino al cambio successivo |
| `@cresc`, `@dim` | Forcella fino alla prossima dinamica o a `@end` |
| `@text("Cantabile")` | Testo ancorato all'evento |
| `@slap`, `@frullato`, `@subtone` | Tecnica applicata al singolo evento sonoro |
| `@multiphonic("M12")` | Etichetta di diteggiatura associata a una nota o a un accordo |

La chiusura di una forcella coincide con l'attacco dell'evento di arrivo. Una dinamica e l'apertura di una forcella sullo stesso evento si valutano in quest'ordine. Sono errori una seconda apertura con forcella attiva, una chiusura senza apertura e una forcella ancora aperta a fine parte. Le tecniche sono indicazioni grafiche. Il codice di un multifonico identifica una diteggiatura scelta dall'autore e non determina automaticamente le altezze.

```stafftype
instrument tenor
@slap C2 @frullato D2 @subtone G,4 |
@multiphonic("M12") [CEG]4 z4 |]
```

## 5. Partiture e trasposizione

```stafftype
title "Studio in Sol minore"
pitch concert
key Gm
meter 4/4
unit 1/8
tempo 96

score {
  soprano  { @mf (GABc d2 c2) | B4 G4 |] }
  alto     { D2 G2 B2 G2      | G4 D4 |] }
  tenor    { B,2 D2 G2 D2     | D4 B,4 |] }
  baritone { G,,4 D,4         | G,,8 |] }
}
```

Ogni parte indica uno strumento e contiene da una a quattro voci sullo stesso rigo. L'ordine dei blocchi determina l'ordine verticale. Per raddoppiare uno strumento si aggiunge un identificatore, per esempio `alto primo { … }` e `alto secondo { … }`. Senza identificatore si usa il nome dello strumento. Gli identificatori devono essere univoci nell'intera partitura.

| Strumento | Da suono reale a nota scritta | Do4 reale diventa | Sol minore reale diventa |
|---|---|---|---|
| `concert` | Unisono | Do4 | Sol minore |
| `soprano` in Si♭ | Seconda maggiore sopra | Re4 | La minore |
| `alto` in Mi♭ | Sesta maggiore sopra | La4 | Mi minore |
| `tenor` in Si♭ | Nona maggiore sopra | Re5 | La minore |
| `baritone` in Mi♭ | Tredicesima maggiore sopra | La5 | Mi minore |
| `clarinet`, `trumpet` in Si♭ | Seconda maggiore sopra | Re4 | La minore |
| `horn` in Fa | Quinta giusta sopra | Sol4 | Re minore |
| `piccolo` | Ottava sotto | Do3 | Sol minore |
| `contrabass` | Ottava sopra | Do5 | Sol minore |

In modalità `written` si applica l'intervallo inverso per ottenere il suono reale. Si conservano grado diatonico e distanza cromatica per scrivere correttamente le alterazioni. La trasposizione avviene dopo aver risolto armatura, accidenti e legature. Tutte le parti devono avere le stesse battute e le stesse stanghette nelle medesime posizioni temporali.

### Chiavi, voci e famiglie

La chiave determina la posizione delle note scritte e dell’armatura. Si può specificare nel preambolo o dopo il nome dello strumento. La scelta locale imposta la chiave iniziale del pentagramma. Le chiavi sono `treble` (violino), `bass` (basso), `alto` (contralto) e `tenor` (tenore). Lo strumento `alto` resta il sax contralto.

```text
pitch concert
score {
  group Archi {
    concert Viole clef alto { A2 B2 c4 |] & F4 E4 |] }
    concert Violoncelli clef bass { C,4 G,4 |] }
  }
}
```

Il separatore `&` segue la stanghetta finale della prima voce e introduce la seconda dalla prima battuta. Vale anche per una melodia fuori da `score`. Ogni voce rispetta il metro e mantiene le proprie alterazioni, legature e direttive. Le voci devono avere le stesse stanghette (E302). Si possono scrivere fino a quattro voci complete. La prima e la terza hanno gambi in su, la seconda e la quarta in giù. Una quinta voce genera E305.

Il prefisso `@clef("tenor")` cambia la chiave prima dell’attacco successivo, senza consumare tempo o cambiare il suono. La chiave resta attiva fino a un nuovo cambio. Con più voci si scrive nella prima (E306 nelle altre). All’inizio di una battuta successiva alla prima, il segno viene inciso prima della stanghetta precedente. All’inizio di ogni sistema ricompare la chiave attiva a grandezza normale.

```text
clef bass
C,2 G,2 @clef("tenor") D2 G2 | @clef("treble") c4 e4 |]
```

Un blocco `group` riunisce almeno due righi consecutivi con parentesi quadra e stanghette comuni. Può alternarsi a parti singole. La variante `brace Piano { … }` usa una graffa. Entrambe le forme possono contenere altre parti o gruppi, fino a 16 livelli. Il gruppo esterno unisce le stanghette senza duplicarle nei sottogruppi. Un nome mancante o un gruppo troppo piccolo genera E304. Una chiave locale sconosciuta genera E303.

## 6. Stile editoriale

```stafftype
style {
  music-font: "Bravura"
  text-font: "Libertinus Serif"
  staff-size: 7mm
  staff-spacing: 9mm
  system-spacing: 20mm
  page: A4
  margin: 18mm
}

CDEF GABc | c8 |]
```

I profili editoriali usano la geometria delle legature selezionabile con `engraving: "Henle"`. Il parametro regola la curva e non carica font esterni.

Nei profili Print, Screen e Historical le parti estratte su un solo rigo calcolano gli a capo in autonomia. Nel blocco `style`, `part-breaks: score` conserva quelli della partitura, mentre `part-breaks: auto` li ricalcola anche con i profili precedenti. Il direttore mantiene la propria impaginazione.

Con `break-after: "5 11 17 23"` si impongono gli a capo dopo le battute indicate. Usare numeri positivi crescenti, separati da spazi, esclusa l’ultima battuta. Nelle parti polifoniche `@skip z3` riserva la durata di una pausa semplice senza disegnarla. La direttiva richiede una pausa priva di altre indicazioni.

I profili Print, Screen, Historical e Vintage applicano impostazioni di incisione al repertorio di Bravura. Print e Vintage hanno lo stesso tratto in questa edizione.

Per `music-font` usa `"Bravura"` (predefinito) o il nome Stafftype seguito dal profilo, ad esempio `"Stafftype Print"`.

Ogni proprietà occupa una riga e compare al massimo una volta. I valori mostrati sono quelli iniziali proposti. `staff-size` misura la distanza tra prima e quinta linea. Le spaziature sono distanze minime libere tra pentagrammi dello stesso sistema e tra sistemi. Il valore predefinito di `staff-spacing` è 9 mm. Il motore mantiene almeno nove spazi di rigo tra le linee superiori di due pentagrammi e aumenta la distanza in presenza di ingombri sovrapposti. Il margine vale sui quattro lati. Le misure sono positive. La scelta dello stile non cambia gli eventi musicali.

## 7. Grammatica formale EBNF

Le virgolette delimitano terminali, la virgola concatena, `|` separa alternative, le parentesi tonde raggruppano, le quadre indicano opzionalità e le graffe ripetono zero o più volte. Il punto e virgola termina una produzione EBNF. I simboli tra virgolette sono caratteri del sorgente.

Il lexer applica le convenzioni del `2. `eol` indica la fine di una riga di dichiarazione o proprietà. Altrove gli spazi sono facoltativi tra elementi strutturali ed eventi. Sono vietati all'interno di un'altezza, un accordo, una durata, una direttiva, una frazione, una misura in mm o un evento dalla prima articolazione fino all'eventuale trattino. Si preferisce sempre il simbolo valido più lungo. Le verifiche di stato sono descritte nei ``3–5 e 8.

### Documento e stile

```ebnf
document   = { field, eol }, [ style ], ( voices | score ) ;
field      = "title", string | "composer", string
           | "instrument", instrument | "pitch", ("written" | "concert")
           | "key", key | "meter", fraction | "unit", fraction
           | "tempo", integer | "clef", clef ;
key        = upper, [ "#" | "b" ], [ "m" ] ;
instrument = "concert" | "soprano" | "alto" | "tenor" | "baritone"
           | "clarinet" | "trumpet" | "horn" | "piccolo" | "contrabass" ;
clef       = "treble" | "bass" | "alto" | "tenor" ;
score      = "score", "{", ( part | group ), { part | group }, "}" ;
group      = ("group" | "brace"), identifier, "{", ( part | group ), { part | group }, "}" ;
part       = instrument, [ identifier ], [ "clef", clef ], "{", voices, "}" ;
voices     = music, [ "&", music, [ "&", music, [ "&", music ] ] ] ;
style      = "style", "{", eol, { property, eol }, "}" ;
property   = "part-breaks", ":", ("auto" | "score")
           | ("music-font" | "text-font" | "engraving" | "break-after"), ":", string
           | ("staff-size" | "staff-spacing" | "system-spacing" | "margin"),
             ":", length
           | "page", ":", ("A4" | "A3" | "Letter") ;
length     = (integer | "0"), [ ".", digit, { digit } ], "mm" ;
```

### Musica

```ebnf
music      = [ "|:" ], measure, { measure } ;
measure    = { change }, item, { item }, bar ;
change     = ("@meter" | "@key"), "(", string, ")" ;
bar        = "|]" | "||" | "|:" | ":|" | "|" ;
item       = { prefix }, event, [ ")" ] ;
prefix     = directive | "(7" | "(5" | "(3" | "(" ;
event      = [ "." ], (note | chord), [ duration ], [ "-" ]
           | "z", [ duration ] ;
chord      = "[", note, note, { note }, "]" ;
note       = [ accidental ], (upper | lower), [ octave ] ;
accidental = "^^" | "__" | "^" | "_" | "=" ;
octave     = ",", { "," } | "'", { "'" } ;
upper      = "A" | "B" | "C" | "D" | "E" | "F" | "G" ;
lower      = "a" | "b" | "c" | "d" | "e" | "f" | "g" ;
duration   = integer, [ "/", integer ] | "/", [ integer ] ;
directive  = "@", (dynamic | "skip" | "cresc" | "dim" | "end"
           | "trill" | "turn" | "mordent" | "tremolo" | "invertedturn" | "lowermordent"
           | "fermata" | "upbow" | "downbow" | "tenuto" | "accent" | "marcato" | "staccatissimo"
           | "grace", "(", note, ")" | "at", "(", string, ",", string, ")"
           | "slap" | "frullato" | "subtone"
           | ("text" | "multiphonic" | "clef"), "(", string, ")") ;
dynamic    = "sf" | "fz" | "ppp" | "pp" | "p" | "mp" | "mf" | "fff" | "ff" | "f" ;
```

Dopo una direttiva senza argomenti serve uno spazio se il carattere successivo è una lettera. Si scrive `@p c`, mentre `@p(cdef)` è già delimitato. Per le aperture di frase e gruppo irregolare il parser conserva lo stato tra eventi. Un prefisso ripetuto sullo stesso evento è un errore, come due dinamiche simultanee.

### Elementi lessicali

```ebnf
fraction   = integer, "/", integer ;
integer    = nonzero, { digit } ;
digit      = "0" | nonzero ;
nonzero    = "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" ;
identifier = letter, { letter | digit | "_" } ;
letter     = ? lettera ASCII da A a Z o da a a z ? ;
string     = quote, { plain | escape }, quote ;
quote      = ? U+0022 ? ;
plain      = ? carattere Unicode esclusi U+0022, U+005C, CR e LF ? ;
escape     = ? U+005C seguito da U+0022 oppure U+005C ? ;
eol        = ? LF dopo eventuali spazi e commento ? ;
```

## 8. Validazione e diagnostica

1. **Dichiarazioni.** Ammettere tonalità maggiori e minori con al massimo sette alterazioni in chiave. Il denominatore del metro e dell'unità deve essere una potenza di due. Il numeratore di `unit` deve essere 1. Il tempo deve essere un intero positivo.
2. **Eventi.** Risolvere le altezze, calcolare la durata razionale di ciascun evento e controllare i prefissi. Controllare il numero di eventi del gruppo irregolare e impedire sovrapposizioni.
3. **Battute.** Alla stanghetta confrontare la somma delle durate con il metro. Conservare separatamente il metro originale per distinguere, per esempio, 6/8 da 3/4. La versione 0.1 richiede battute complete anche all'inizio e alla fine.
4. **Parti.** Verificare chiusure, legature, forcelle, ritornelli e corrispondenza temporale tra strumenti. Calcolare quindi le altezze trasposte.
5. **Diagnostica.** Segnalare codice, posizione nel sorgente, parte, numero di battuta e correzione suggerita quando disponibili. Riga, colonna e battuta si contano da 1. Per una battuta incompleta si indica la stanghetta.

Esempio per il sorgente `CDEF GAB |` con i valori iniziali.

```text
E201 · riga 1, colonna 10 · parte concert · battuta 1
Durata trovata 7/8, attesa 4/4. Manca 1/8.
Aggiungi una croma o una pausa z prima della stanghetta.
```

### Casi di prova minimi

Ogni riga rappresenta un documento indipendente con impostazioni iniziali.

| Sorgente | Risultato atteso |
|---|---|
| `CDEF GABc \|]` | 8 eventi, 2 travature, 1 battuta |
| `C3/2D/ E2 [CEG]2 z2 \|]` | 5 eventi, durata totale 1 |
| `(3CDE (3FGA B2 c2 \|]` | 2 terzine, durata totale 1 |
| `^F8- \| F4 F4 \|]` | Fa diesis legato, poi Fa naturale |
| `C/0 D8 \|]` | E101 · divisore non valido |
| `[C2EG]8 \|]` | E102 · durata interna all'accordo |
| `CDEF GAB \|` | E201 · manca un ottavo |
| `C8 z \|` | E202 · un ottavo in eccesso |
| `(3CD \|` | E203 · terzina incompleta |
| `C4-D4 \|]` | E204 · altezze diverse nella legatura di valore |
| `@cresc C8 \|]` | E205 · forcella aperta |
| `C8 :\|` | E206 · manca l'apertura del ritornello |

In presenza di errori collegati si segnala prima la causa più vicina all'evento. Per esempio, una terzina incompleta ha precedenza sul conseguente errore di durata della battuta.

## 9. Confini della versione 0.1

Il primo parser deve poter leggere gli esempi completi, produrre eventi con posizione nel sorgente, istante iniziale e durata esatta, e restituire gli errori della tabella. Deve preservare le indicazioni di travatura anche quando gli spazi vengono eliminati dal flusso dei token.

Restano da specificare anacrusi, rapporti irregolari arbitrari, finali alternativi, acciaccature, microtoni, testi cantati e diagrammi di diteggiatura. La versione 0.1 segnala le costruzioni sconosciute senza ignorarle.
