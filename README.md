<p align="center"><img src="assets/logo.svg" alt="WinRust" width="120"></p>

<h1 align="center">WinRust</h1>

<p align="center"><b>Il tuo Windows, senza il superfluo.</b><br>La barra delle applicazioni, Esplora file, la ricerca di file e Gestione attività riscritti in Rust: nativi, minuscoli e veloci.</p>

<p align="center">
  <a href="https://github.com/HuhDept/WinRust/releases/latest"><img src="https://img.shields.io/github/v/release/HuhDept/WinRust?style=for-the-badge&logo=github&label=release&color=B7410E" alt="Ultima versione"></a>
  <a href="https://github.com/HuhDept/WinRust/releases"><img src="https://img.shields.io/github/downloads/HuhDept/WinRust/total?style=for-the-badge&label=downloads&color=0078D4" alt="Download"></a>
  <a href="https://trendshift.io/repositories/364300?utm_source=trendshift-badge&amp;utm_medium=badge&amp;utm_campaign=badge-trendshift-364300"><picture><source media="(prefers-color-scheme: dark)" srcset="https://trendshift.io/api/badge/trendshift/repositories/364300/daily?language=Rust&amp;theme=dark"><img src="https://trendshift.io/api/badge/trendshift/repositories/364300/daily?language=Rust" alt="WinRust | Trendshift" width="127" height="28"></picture></a>
  <a href="https://github.com/HuhDept/WinRust/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/HuhDept/WinRust/build.yml?branch=main&style=for-the-badge&logo=githubactions&logoColor=white&label=build" alt="Compilazione"></a>
  <a href="https://discord.gg/5H4r7kBsxP"><img src="https://img.shields.io/badge/Discord-join-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord"></a>
</p>
<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0078D4?style=flat-square" alt="Windows 10 | 11 x64">
  <img src="https://img.shields.io/badge/made%20with-Rust-B7410E?style=flat-square&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/no-.NET%20%C2%B7%20Electron-6E5494?style=flat-square" alt="Niente .NET, niente Electron">
  <img src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-555?style=flat-square" alt="Licenza">
  <a href="https://github.com/HuhDept/WinRust/stargazers"><img src="https://img.shields.io/github/stars/HuhDept/WinRust?style=flat-square&logo=github&color=E3B341" alt="Stelle"></a>
</p>

<p align="center">
  <a href="https://github.com/HuhDept/WinRust/releases/latest"><b>Scarica WinRust.exe</b></a> ·
  <a href="#installazione">Installazione</a> ·
  <a href="#cosa-viene-installato">Cosa contiene</a> ·
  <a href="#benchmark">Benchmarks</a> ·
  <a href="#community">Community</a> ·
  <a href="https://discord.gg/5H4r7kBsxP">Discord</a> ·
  <a href="CODE_SIGNING.md">Criteri di firma del codice</a>
</p>

<p align="center"><a href="README.en.md">English</a> · <a href="README.ru.md">Русский</a> · <a href="README.uk.md">Українська</a> · <a href="README.ja.md">日本語</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文（台灣）</a> · <a href="README.ko.md">한국어</a> · <a href="README.fr.md">Français</a> · <a href="README.tr.md">Türkçe</a> · <b>Italiano</b></p>

> [!NOTE]
> Questo è un fork di [HuhDept/WinRust](https://github.com/HuhDept/WinRust) (licenza MIT o Apache-2.0, vedi `LICENSE-MIT` e `LICENSE-APACHE`) con l'interfaccia tradotta in italiano. Per usarla scegli **Italiano** nel selettore delle lingue, oppure scrivi `it` in `%ProgramData%\WinRust\lang.txt`. Windows in italiano la seleziona da solo.

<p align="center"><img src="docs/screenshots/taskbar.webp" alt="Il desktop WinRust nello stile Normal: Rust Explorer e Impostazioni su uno sfondo blu e arancione, con la barra lungo il bordo inferiore che mostra icone delle app, CPU e memoria" width="100%"></p>

> [!WARNING]
> **Leggi prima questo.** WinRust disattiva Windows Search, nasconde la barra delle applicazioni e può disattivare Esplora file come shell. L'exe non è firmato digitalmente, quindi SmartScreen ti avviserà. Il programma di installazione prova prima a creare un punto di ripristino (Windows ne crea uno solo se la Protezione del sistema è attiva, al massimo una volta ogni 24 ore), quindi provalo prima su un computer di riserva o in una VM.
>
> Scarica solo da [GitHub Releases](https://github.com/HuhDept/WinRust/releases); `winrust.com` non è nostro.

> [!IMPORTANT]
> **Avviso sull'addestramento dell'IA.** Non permettiamo ad Anthropic di addestrarsi su WinRust né su qualsiasi cosa produciamo. Questo vale per codice, documentazione, issue, pull request e commenti. Leggi la dichiarazione completa in [ANTHROPIC-AI-TRAINING-REFUSAL.md](ANTHROPIC-AI-TRAINING-REFUSAL.md).

<details>
<summary><b>Indice</b></summary>

- [Perché WinRust](#perché-winrust)
- [Guardalo in azione](#guardalo-in-azione)
- [Installazione](#installazione)
- [Avvisi dell'antivirus](#avvisi-dellantivirus)
- [Rimozione](#rimozione)
- [Cosa viene installato](#cosa-viene-installato)
- [Stili](#stili)
- [Benchmark](#benchmark)
- [Community](#community)
- [Cronologia delle stelle](#cronologia-delle-stelle)
- [Contributori](#contributori)
- [Per sviluppatori](#per-sviluppatori)
- [WinRust Store](#winrust-store)
- [Licenza](#licenza)

</details>

## Perché WinRust

<p align="center"><b>185×</b> più veloce nella ricerca · <b>46 MB</b> di memoria per la shell · <b>13</b> stili · <b>14</b> lingue</p>

<table>
<tr>
<td width="33%" valign="top"><b>Veloce</b><br>Una finestra di cartella si apre in 60 ms invece di 420 ms; una ricerca su tutta l'unità C: richiede 45 ms (<a href="#benchmark">misurazioni</a>).</td>
<td width="33%" valign="top"><b>Leggero</b><br>L'intera shell occupa 46 MB di memoria; explorer.exe ne occupava 366 MB.</td>
<td width="33%" valign="top"><b>Nativo</b><br>Piccoli programmi Win32: niente .NET, niente Electron.</td>
</tr>
<tr>
<td width="33%" valign="top"><b>Reversibile</b><br>Ogni valore viene salvato prima di essere modificato e ripristinato alla disinstallazione. Un solo pulsante rimuove tutto.</td>
<td width="33%" valign="top"><b>Tuo</b><br>Tredici stili più look salvati, compreso il dock Oxid in Liquid Glass (BETA), qualsiasi colore, la barra su qualsiasi bordo, 14 lingue.</td>
<td width="33%" valign="top"><b>Insieme</b><br>Aiuto, idee e configurazioni in inglese e russo su <a href="https://discord.gg/5H4r7kBsxP">Discord</a>.</td>
</tr>
</table>

## Guardalo in azione

<table>
<tr>
<td width="50%" valign="top"><img src="docs/screenshots/explorer.webp" alt="Rust Explorer nel tema Normal con schede, Accesso rapido, unità e la cartella WinRustDemo"><br><sub><b>Rust Explorer</b> · Schede, Accesso rapido e una cartella di progetto ordinata</sub></td>
<td width="50%" valign="top"><img src="docs/screenshots/task-manager.webp" alt="Pagina Prestazioni di Gestione attività di WinRust con grafico della CPU, memoria, dischi, Ethernet e GPU nel tema Normal"><br><sub><b>Gestione attività</b> · Pagina Prestazioni con CPU, memoria, dischi, Ethernet e GPU</sub></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/screenshots/settings.webp" alt="Panoramica Schermo e sistema delle Impostazioni di WinRust con navigazione laterale e schede per Schermo, Audio, Alimentazione e archiviazione, Rete, Windows Update e Sicurezza"><br><sub><b>Impostazioni</b> · Navigazione laterale e panoramica di Schermo &amp; Sistema</sub></td>
<td width="50%" valign="top"><img src="docs/screenshots/personalization.webp" alt="La pagina Personalizzazione delle Impostazioni di WinRust con le anteprime di tutti i 13 stili"><br><sub><b>Personalizzazione</b> · Tutti i 13 stili, i tuoi colori, la lingua</sub></td>
</tr>
</table>

## Installazione

1. Scarica `WinRust.exe` dall'[ultima versione](https://github.com/HuhDept/WinRust/releases/latest) (Windows 10/11, x64).
2. Eseguilo come amministratore.
3. La finestra è un piccolo desktop: ogni finestra al suo interno, e la barra delle applicazioni, è un componente. Fai clic su quelli che vuoi e premi **Installa**. Su un sistema senza WinRust, l'analisi del disco, il visualizzatore di foto e le Impostazioni sono già selezionati: non sostituiscono né rimuovono nulla in Windows. Fai clic su un componente installato per rimuoverlo. Prima di sostituire o rimuovere qualcosa in Windows, il programma di installazione dice cosa cambierà e chiede conferma. I componenti vengono installati nell'ordine giusto; uno che fallisce o viene saltato non ferma gli altri, e ogni finestra mostra il proprio risultato alla fine.

**Prova prima:** se non è installato nulla, la finestra offre **Prova per 15 minuti senza installare**: la barra, il menu Start e le impostazioni rapide vengono eseguiti da una cartella temporanea, poi si chiudono e la barra delle applicazioni di Windows torna al suo posto. Non viene installato nulla.

<details>
<summary><b>Aggiornamenti, lingua e altre note di installazione</b></summary>

Windows Search è facoltativo: su un Windows ridotto all'osso (per esempio un'immagine LTSC sfoltita senza il servizio Windows Search) quel passaggio viene saltato con un avviso invece di far fallire l'installazione.

Se UAC chiede la password di **un altro amministratore**, le impostazioni per utente (voci di avvio, attività pianificate, profilo PowerShell, permessi di ricerca) vanno comunque all'utente che ha effettuato l'accesso, non all'amministratore di cui hai digitato la password. Se il programma di installazione non riesce a stabilire chi sia, si ferma prima di modificare qualsiasi cosa.

**Aggiornamenti automatici:** dopo la prima installazione, un'attività pianificata `WinRust-update` (eseguita come SYSTEM, senza richiesta UAC) controlla l'ultima versione all'avvio e ogni ora quando è online (e avvia in background l'eliminazione della quarantena di 30 giorni di `rs-du`). Scarica il nuovo `WinRust.exe` (e ogni programma che una versione distribuisce separatamente), verifica ogni file rispetto a un manifest firmato con la chiave del progetto (una versione manomessa o non firmata viene rifiutata); il nuovo `WinRust.exe` poi sostituisce i programmi installati che differiscono da quelli che contiene. Vengono sostituiti solo i file già installati. Un programma in esecuzione passa alla nuova versione al suo successivo avvio (accesso o riavvio). Registro: `%ProgramData%\plugin-launcher\install.log` (righe `autoupdate:`). Per disattivarlo, disabilita l'attività `WinRust-update` in Utilità di pianificazione; **Rimuovi WinRust** la elimina.

**Ultime build integrate:** ogni push su `main` carica gli artefatti **`WinRust`** (x64) e **`WinRust-arm64`** in **Actions → `build`**, se vuoi le correzioni prima della prossima versione.

**Aggiornamento manuale:** scarica il nuovo `WinRust.exe` dalla pagina delle versioni, eseguilo come amministratore e premi **Aggiorna…** nella prima pagina (mostrato quando almeno un componente installato differisce da quello del programma di installazione): i componenti che differiscono sono selezionati, deseleziona quelli che devono restare come sono e premi **Aggiorna**. Le tue impostazioni e i valori originali di Windows salvati restano.

Il programma di installazione è in inglese. Nell'angolo ha un menu a discesa della lingua — English, Русский, 日本語, Português (Brasil), 简体中文, Čeština, Español, Deutsch, Français, Türkçe, 繁體中文（台灣）, 한국어, Українська, العربية (un testo senza traduzione appare in inglese); lo stesso elenco si trova dietro l'ingranaggio sulla barra (**Impostazioni della barra → Lingua**), e rust-settings lo ha nella pagina Personalizzazione (**Lingua dell'interfaccia**). La scelta è salvata in `%ProgramData%\WinRust\lang.txt` (`en`, `ru`, `ja`, `pt`, `zh`, `cs`, `es`, `de`, `fr`, `tr`, `zh-TW`, `ko`, `uk`, `ar`); ogni programma WinRust in esecuzione cambia lingua entro un secondo, senza riavvio (una finestra che costruisce alcuni testi quando si apre, come menu o intestazioni di colonna, li mostra nella nuova lingua alla successiva apertura).

</details>

## Avvisi dell'antivirus

Alcuni antivirus (Kaspersky, ESET, alcuni motori su VirusTotal) segnalano `WinRust.exe` o eliminano uno dei programmi che estrae. Sono supposizioni euristiche, non una firma di malware nota. WinRust appare loro sospetto perché:

- l'exe non è ancora firmato digitalmente;
- contiene i propri programmi in un unico file e li estrae durante l'installazione;
- fa ciò che deve fare la sostituzione di una shell: avvia i propri programmi all'accesso tramite attività pianificate, ascolta le scorciatoie con il tasto Win, arresta Esplora file e Windows Search.

Per verificare ciò che hai scaricato:

- `Get-FileHash WinRust.exe` deve corrispondere all'hash nel `manifest.txt` della stessa versione (firmato con la chiave del progetto; l'aggiornamento automatico controlla lo stesso file);
- tutto il codice sorgente è in questo repository, e la CI compila e testa ogni push.

Se il programma di installazione dice che un file è stato rimosso, è stato il tuo antivirus: ripristinalo dalla quarantena e segnalalo al produttore come falso positivo (la maggior parte ha un modulo web apposito).

## Rimozione

- **Rimuovi WinRust** nella prima pagina del programma di installazione annulla tutto: Windows Search, la barra delle applicazioni, Esplora file e i servizi tornano come prima.
- Senza il programma di installazione (per esempio, se l'antivirus lo ha eliminato): **Impostazioni → App → App installate → WinRust → Disinstalla** fa lo stesso di Rimuovi WinRust.
- Un plugin alla volta: `plugin-launcher uninstall <plugin>` (vedi [Riga di comando](#riga-di-comando)).
- **Se lo schermo resta senza barra delle applicazioni né desktop:** premi Ctrl+Alt+Canc → Gestione attività → Esegui nuova attività → `explorer.exe`, poi esegui il programma di installazione e premi Rimuovi WinRust.

Alla disinstallazione, `rust-explorer` ripristina i valori di avvio dei servizi e la soglia di raggruppamento di svchost salvati prima dell'installazione. I servizi di cui sono state modificate le impostazioni di avvio tornano anche allo stato di esecuzione o di arresto registrato prima della modifica. Le installazioni più vecchie possono ripristinare solo i valori che avevano salvato.

## Cosa viene installato

<details>
<summary><b>rust-search</b> · Ricerca di file su tutte le unità NTFS, Alt+Spazio</summary>
<br>

Con topbar, Win+R apre la sua modalità Esegui: cronologia, completamento delle cartelle (Tab), Ctrl+Maiusc+Invio esegue come amministratore. Anche Win+S e Win+Q aprono la ricerca. Righe istantanee sopra i file: una calcolatrice (`2+2*2`, Invio copia), strumenti e impostazioni di Windows per nome, `kill <name>` termina un programma, i comandi dei tuoi mod. Lo **store dei mod** è fissato in cima a Start (oppure digita `mods`): mod della community nel linguaggio dei mod di WinRust (scorciatoie, comandi di ricerca, timer, reazioni a finestre / batteria / appunti, widget sulla barra, espansioni di testo; in sandbox, con i permessi mostrati prima dell'installazione), contrassegnati **✓ Verificato da un moderatore** quando sono stati esaminati e firmati ([crea i tuoi](mods/README.md)). Per escludere cartelle dai risultati, elencale in `%APPDATA%\WinRust\search-exclude.txt`, una per riga: `D:\Builds` (quella cartella e tutto il suo contenuto), `W:` (l'intera unità) o `node_modules` (file o cartelle con quel nome ovunque); la ricerca successiva usa il file. Per smettere di indicizzare un'unità, disabilita la sua attività `rs-search-<letter>` in Utilità di pianificazione (amministratore): reinstallazione e aggiornamento la lasciano disabilitata. Cerca dentro i file con `text:phrase *.rs C:\folder` (estensioni e cartella sono facoltative; predefinito: il tuo profilo utente): legge testo semplice, PDF e documenti Office, prima i file modificati di recente. Non c'è indicizzazione in background: la prima ricerca legge i file e può richiedere minuti (l'antivirus analizza ciascun file man mano che viene aperto), le successive richiedono secondi. Ciò che ha imparato è conservato in `%LOCALAPPDATA%\rs-search\content.bin` (qualche centinaio di MB per centinaia di migliaia di file).

**Cosa cambia in Windows:** Disabilita il servizio Windows Search, blocca SearchHost.exe, nasconde la casella di ricerca della barra delle applicazioni

</details>

<details>
<summary><b>rtaskmgr-win32</b> · Gestione attività (Ctrl+Maiusc+Esc lo apre)</summary>
<br>

**Cosa cambia in Windows:** `taskmgr.exe` viene reindirizzato a esso (il file di sistema non viene toccato). Installa anche il pulitore di dischi **rs-du** (la sua quarantena di 30 giorni viene svuotata in background dall'attività di aggiornamento oraria, e `--restore` / `--purge` senza lettera di unità coprono ogni unità). Le Impostazioni permettono anche di disattivare la conferma prima di terminare più processi o un albero di processi. La pagina **Velocità** ha interruttori facoltativi e reversibili: profili Gioco / Lavoro (fermano i servizi in background, chiudono launcher o app di sincronizzazione, poi li riavviano; mentre Gioco è attivo, i programmi in background che tengono occupato un core della CPU ricevono la modalità efficienza), svuotare la cache di standby della memoria (subito, o automaticamente mentre topbar è in esecuzione), tenere silenziosi i programmi ridotti a icona (modalità efficienza e priorità di memoria più bassa mentre topbar è in esecuzione, piena velocità quando la finestra viene ripristinata), bloccare i processi del menu Start di Windows, dei widget e di Collegamento al telefono, un solo `winget upgrade` settimanale al posto degli aggiornatori di terze parti, esclusioni di Defender per le cache di compilazione e le librerie di giochi, NTFS più veloce (niente date di ultimo accesso, niente nomi 8.3), un file hosts che blocca la pubblicità, meno lavoro in background (app dello Store tenute fuori dal background, niente condivisione degli aggiornamenti peer-to-peer, niente ritardo all'avvio, scansioni pianificate di Defender a bassa priorità) e la disattivazione della sicurezza basata sulla virtualizzazione / integrità della memoria (giochi più veloci, protezione del kernel più debole; chiede prima). **Avvio** elenca anche le attività di accesso/avvio e i servizi di terze parti ad avvio automatico, con quanto ciascuno ha rallentato gli ultimi avvii (il registro di avvio di Windows). **Cosa è lento** mostra il tempo dei driver (DPC/interrupt), le finestre bloccate, il disco lento e i tempi di avvio. La disinstallazione ripristina tutto

</details>

<details>
<summary><b>topbar</b> · Una barra in stile Windows 11: finestre, orologio, volume, menu</summary>
<br>

Notifiche a comparsa senza Esplora file; Ricerca, Visualizzazione attività e l'ingranaggio possono essere nascosti; un campo di ricerca ampio, la dimensione del testo e un pulsante per la tastiera virtuale. Nuove opzioni: la riga delle app centrata; ogni barra mostra solo le finestre del proprio monitor; anteprime al clic per più finestre; PrtSc che cattura un'area; niente anteprima al passaggio con Alt+Tab né banner dello Store. Un clic su una notifica ne mostra il testo completo, e l'elenco delle reti ha un pulsante VPN. Dalla v0.8.7: anteprima dell'aggancio durante il trascinamento, Win+frecce senza Esplora file, desktop virtuali dal pulsante Visualizzazione attività, jump list delle app, i file trascinati sul pulsante di un'app si aprono con essa, riquadro VPN e mixer del volume nelle impostazioni rapide, un calendario sotto la data dell'isola, una domanda prima di blocco, sospensione o arresto, pulsante Cestino e widget GPU facoltativi, dimensione delle icone dell'area di notifica e spaziatura delle icone. Win+Maiusc+S apre una barra degli strumenti: acquisisci un'area, una finestra o l'intero schermo, come schermata o come video; Win+Maiusc+R avvia e termina una registrazione (MP4 con l'audio del computer e, se lo attivi, il microfono, in `Videos\Screen Recordings`).

**Cosa cambia in Windows:** Nasconde la barra delle applicazioni di serie. Installa anche **reshell** (scorciatoie: Win+Ctrl+1/2/3 e Win+\` cambiano desktop (Win+1..9 aprono i pulsanti delle app della barra), Win+D mostra il desktop, Win+I apre le Impostazioni, Win+E il gestore di file; riporta la barra delle applicazioni se la barra muore), **rs-du**, e un blocco nel tuo profilo PowerShell (`zoxide`, `grep`=rg, `ll`=eza, `cat`=bat; non fa nulla se mancano). Quando è installato anche **rust-settings**, **Impostazioni della barra** apre la pagina **Topbar** dentro le Impostazioni di WinRust (layout a 8 schede, anteprime dal vivo, editor nativo del menu della barra e interruttori di visibilità di orologio e icona del suono). Senza **rust-settings**, l'ingranaggio (o **Impostazioni della barra** nel menu del clic destro della barra) apre la finestra delle impostazioni autonoma con le sezioni a sinistra: Tema e colori (lo stile, qualsiasi colore della barra e delle finestre WinRust, l'opacità della barra), Look salvati (salva i tuoi look e passa dall'uno all'altro), Posizione e dimensioni (bordo inferiore / superiore / sinistro / destro, nascondimento automatico, dimensioni di barra, icone e testo), Pulsanti sulla barra (centrati o all'estremità sinistra come in Windows 10, Start nell'angolo estremo a sinistra, quali pulsanti mostrare), Finestre e notifiche (aggancio, affiancamento, una barra su ogni monitor, Alt+Tab), Lingua e Ripristino; le modifiche si applicano subito, funziona anche la tastiera (frecce, Invio, Tab, Esc). I pulsanti delle app si riordinano trascinandoli. Inoltre: Start raggruppa le app per cartella del menu Start (le app fissate restano in alto, le altre restano elencate); con il campo di ricerca ampio attivo, scrivi direttamente al suo interno e i risultati si aprono sopra; widget integrati di CPU e memoria; la barra di ogni monitor aggiuntivo può mostrare le proprie icone dell'area di notifica; un clic con il tasto centrale mentre trascini una finestra la sposta sul monitor successivo. Installa anche [View Bar Spotify](plugins/view-bar-spotify/README.md), un widget sulla barra che mostra il brano in riproduzione (`viewbar` lo apre, `viewbar off` lo chiude).

</details>

<details>
<summary><b>rust-explorer</b> · Un gestore di file con schede, e il desktop</summary>
<br>

Cestino, WSL e OneDrive nel riquadro sinistro; Apri nel Terminale / VS Code; facoltativamente tutte le cartelle in una sola finestra; i file si copiano da e verso i telefoni. F11 a schermo intero, Ctrl+Y per ripetere, eliminazione nel Cestino in background, elenchi delle condivisioni `\\server`, fissaggio delle cartelle di rete, salvataggio e ripristino della disposizione delle icone del desktop, menu del trascinamento con il pulsante destro (con conferma per il Cestino e gli eseguibili) e richieste di sblocco BitLocker per le unità bloccate.

**Cosa cambia in Windows:** Cartelle e unità si aprono in esso; **Esplora file smette di essere la shell** (torna da solo se topbar fallisce). Nelle installazioni nuove, regola le impostazioni di avvio di InventorySvc e DoSvc, e la soglia di raggruppamento di svchost, quando i loro valori possono essere salvati. Ha un proprio copiatore (più file alla volta sugli SSD, senza buffer per i file grandi, avanzamento nella riga di stato) e, con il clic destro, **Comprimi in ZIP** (tutti i core) / **Estrai qui** (ZIP e 7z), il nostro motore ZIP; un `.zip` si apre come una cartella (sfoglia, copia fuori, apri i file al suo interno). "Mostra nella cartella" da altri programmi seleziona il file (per le cartelle comuni: Download, Documenti, Desktop, Immagini, Musica, Video e quelle fissate, anche quando non è aperta alcuna finestra); funzionano i pulsanti indietro / avanti del mouse; fai clic destro sul desktop per nascondere o ridimensionare le sue icone e il testo, oppure per le impostazioni dello schermo e Personalizza; i menu del desktop e delle cartelle aprono anche cmd o PowerShell come amministratore in quella cartella; telefoni e fotocamere compaiono sotto Dispositivi portatili (sfoglia, apri i file). Richiede topbar

</details>

<details>
<summary><b>rust-explorer-app</b> · Solo il gestore di file rust-explorer, accanto alla normale barra delle applicazioni di Windows ("WinRust Explorer" nel menu Start); topbar non è necessario</summary>
<br>

**Cosa cambia in Windows:** Nulla, a parte il file e un collegamento

</details>

<details>
<summary><b>wiztree</b> · Una mappa dell'uso del disco ("WinRust Disk" nel menu Start)</summary>
<br>

**Cosa cambia in Windows:** Nulla, a parte il file e un collegamento

</details>

<details>
<summary><b>photoview</b> · Un visualizzatore di foto veloce</summary>
<br>

**Cosa cambia in Windows:** Lo aggiunge a "Apri con" (non diventa quello predefinito)

</details>

<details>
<summary><b>wintools</b> · Blocco note, Calcolatrice, Editor del Registro di sistema, Visualizzatore eventi, Gestione dispositivi, Gestione disco, lettore multimediale e popup di notifica propri</summary>
<br>

Gestione disco formatta, ridimensiona, crea ed elimina solo volumi non di sistema; le notifiche mostrano solo le proprie

**Cosa cambia in Windows:** Seguono lo stile WinRust scelto. Sostituiscono Blocco note, Calcolatrice, regedit, Visualizzatore eventi, Gestione dispositivi, Gestione disco e Windows Media Player tramite IFEO; la disinstallazione li ripristina

</details>

<details>
<summary><b>rust-settings</b> · Impostazioni in Rust</summary>
<br>

Impostazioni in Rust: schermo (risoluzione, frequenza di aggiornamento), audio (volume), piano di alimentazione e spazio sulle unità, volume per app e scelta del dispositivo, luce notturna, impostazioni di **Topbar** (quando `topbar` è installato), disposizione degli schermi tramite trascinamento, schede di rete, Wi-Fi su ogni scheda (password o 802.1X), VPN e proxy, hotspot mobile (nome, password), Bluetooth, app, Windows Update, pulizia disco, tema, panoramica delle scorciatoie, informazioni. La pagina **Menu del clic destro** disattiva ciò che i programmi aggiungono a quel menu (reversibile, ha effetto dopo il riavvio del gestore di file). Trasferimento file via Bluetooth, dati ricevuti e inviati per scheda, e programmi con dimensione e data di installazione. La pagina **Sicurezza** mostra lo stato di antivirus e firewall, esegue una scansione rapida, completa o di una cartella, aggiorna le definizioni dei virus, elenca i rilevamenti recenti e lo stato di SmartScreen, integrità della memoria, Avvio protetto e TPM; disattivare la protezione apre la finestra di Windows. **Sfondi animati:** la pagina Personalizzazione elenca le tue iscrizioni ai video di Wallpaper Engine e ne riproduce uno dietro le icone del desktop (per schermo, con volume, velocità, riempimento o adattamento, pausa nei giochi e a schermo intero); scene e sfondi web non vengono riprodotti. Anche i tuoi video (**Aggiungi un video…**).

**Cosa cambia in Windows:** Nulla, a parte il file e un collegamento. Win+I e i menu della barra aprono questa finestra invece delle Impostazioni di Windows (solo poche pagine rare aprono ancora quelle di sistema)

</details>

<details>
<summary><b>rust-shortcuts</b> · Impostazioni delle scorciatoie (<code>WinRust Shortcuts</code> nel menu Start)</summary>
<br>

Impostazioni delle scorciatoie (`WinRust Shortcuts` nel menu Start): visualizza e personalizza le scorciatoie globali e nelle finestre dei 6 strumenti WinRust nel registro (`rust-search`, `topbar`, `rust-explorer`, `rtaskmgr-win32`, `photoview`, `wiztree`), con registrazione dei tasti, controllo dei conflitti, ricaricamento dal vivo e ripristino dei valori predefiniti. Escluse intenzionalmente da `%APPDATA%\WinRust\shortcuts.txt`: i tasti standard di Windows/finestre di dialogo/shell del sistema operativo (`Ctrl+C`/`X`/`V`/`A`, `Esc`, `Shift+Delete`, `Alt+Tab`, `Win+1..9`, ecc.), `wintools`, `rust-settings` e le scorciatoie dei mod di `rust-search`.

**Cosa cambia in Windows:** Nulla, a parte il file, un collegamento e `%APPDATA%\WinRust\shortcuts.txt`.

</details>

<details>
<summary><b>debloat</b> · Disattiva: telemetria (anche le sue attività pianificate), diagnostica, Copilot, Recall, pubblicità in Start, Edge in background</summary>
<br>

**Cosa cambia in Windows:** Servizi, attività pianificate e criteri del registro; i vecchi valori vengono salvati e ripristinati alla disinstallazione. **Solo riga di comando:** `install debloat --yes`

</details>

<details>
<summary><b>purge</b> · Rimuove il software indesiderato preinstallato come fa Tiny11 · <b>IRREVERSIBILE, nessun annullamento</b></summary>
<br>

Rimuove il software indesiderato preinstallato come fa Tiny11: Clipchamp, Notizie, Meteo, overlay Xbox, Cortana, Widget, Skype e altro, più le attività di telemetria

**Cosa cambia in Windows:** **IRREVERSIBILE, nessun annullamento.** Le app vengono rimosse per tutti gli utenti e dall'immagine; Store, Impostazioni, Start e runtime restano. Esegui prima `purge.exe`: si limita a elencare. **Solo riga di comando:** `install purge --yes` (OneDrive, Edge e le app d'uso quotidiano come Outlook e Teams: `purge.exe --apply --onedrive --edge --all`)

</details>

Sul desktop di WinRust, fai clic destro su uno spazio vuoto e attiva **Usa il tema WinRust per i menu delle icone** per adattare il livello superiore dei menu contestuali delle icone al look attivo. È disattivato per impostazione predefinita e ha effetto alla successiva apertura di un menu. I comandi della shell e i sottomenu delle estensioni mantengono il loro comportamento nativo; le estensioni che disegnano le proprie voci continuano a disegnarle.

Ogni modifica tranne `purge` è reversibile: la disinstallazione ripristina i valori che c'erano prima.

## Stili

L'ingranaggio all'estremità sinistra della barra apre **Impostazioni della barra**; uno stile scelto nella sua pagina **Tema** si applica subito alla barra, al gestore di file (rust-explorer) e alla finestra di ricerca (Alt+Spazio):

<table>
<tr>
<td width="33%" valign="top"><img src="docs/screenshots/styles/normal.webp" alt="Normal"><br><b>Normal</b><br><sub>Blu di Windows 11, la barra in basso</sub></td>
<td width="33%" valign="top"><img src="docs/screenshots/styles/terminal.webp" alt="Terminal"><br><b>Terminal</b><br><sub>Verde su nero, Consolas, angoli squadrati</sub></td>
<td width="33%" valign="top"><img src="docs/screenshots/styles/dock.webp" alt="Floating dock"><br><b>Floating dock</b><br><sub>Una barra a pillola al centro; le finestre ingrandite occupano tutto lo schermo, il dock scivola via sopra di esse e ritorna al bordo inferiore</sub></td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/screenshots/styles/tiling.webp" alt="Tiling"><br><b>Tiling</b><br><sub>Una barra sottile in alto, accento ambra, arrotondata come Normal; "Affianca le finestre" mette le finestre aperte una accanto all'altra</sub></td>
<td width="33%" valign="top"><img src="docs/screenshots/styles/road.webp" alt="White road"><br><b>White road</b><br><sub>Avorio chiaro con oro: deboli triangoli low-poly, alcuni tracciati in oro, dietro la barra, i suoi pannelli e rust-settings</sub></td>
<td width="33%" valign="top"><img src="docs/screenshots/styles/ruby.webp" alt="Ruby"><br><b>Ruby</b><br><sub>Granato profondo con un brillante accento rubino: un morbido gradiente dall'alto in basso con una lucentezza delicata, dietro la barra e i suoi pannelli</sub></td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/screenshots/styles/win98.webp" alt="Windows 98"><br><b>Windows 98</b> (BETA)<br><sub>Grigio classico con accento blu scuro, angoli squadrati, Tahoma. Bordi 3D sulla barra e in Esplora file</sub></td>
<td width="33%" valign="top"><img src="docs/screenshots/styles/win7.webp" alt="Windows 7"><br><b>Windows 7</b><br><sub>Blu vetro in stile Aero con testo bianco</sub></td>
<td width="33%" valign="top"><img src="docs/screenshots/styles/win11-light.webp" alt="Windows 11 Light"><br><b>Windows 11 Light</b><br><sub>I grigi chiari di Windows 11 con accento blu</sub></td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/screenshots/styles/win11-dark.webp" alt="Windows 11 Dark"><br><b>Windows 11 Dark</b><br><sub>I grigi scuri di Windows 11 con accento azzurro</sub></td>
<td width="33%" valign="top"><img src="docs/screenshots/styles/oxid.webp" alt="Oxid"><br><b>Oxid</b> (BETA; di <a href="https://github.com/bloodyhill">@bloodyhill</a>)<br><sub>Dock e pannelli in Liquid Glass renderizzati dalla GPU; il vetro può essere disattivato</sub></td>
<td width="33%" valign="top"><img src="docs/screenshots/styles/sakura.webp" alt="Sakura"><br><b>Sakura</b><br><sub>Rosa pallido con un morbido gradiente dal rosa al lilla</sub></td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/screenshots/styles/lagoon.webp" alt="Lagoon"><br><b>Lagoon</b><br><sub>Verde acqua profondo con un gradiente dal verde al blu</sub></td>
</tr>
</table>

<details>
<summary><b>Look salvati, file dei temi e trasparenza dell'anteprima</b></summary>

La finestra delle impostazioni regola anche la posizione della barra (in basso, in alto, a sinistra o a destra: una barra laterale mostra solo le icone e i pannelli si aprono accanto), la dimensione delle icone e il nascondimento automatico. Win+Alt+T affianca le finestre aperte.

Per cambiare look insieme a Windows, apri **Look salvati → Segui Windows** e scegli un look salvato sia per **Chiaro** sia per **Scuro**. WinRust usa la modalità **app** di Windows, anche quando Windows usa modalità diverse per app e sistema. **Usa il look fisso** ripristina le tue precedenti impostazioni manuali. Anche scegliere un tema o applicare direttamente un look esce dal cambio automatico.

Il file facoltativo `%ProgramData%\WinRust\windows-looks.txt` contiene `light=<saved look name>` e `dark=<saved look name>`, uno per riga. Una coppia incompleta o un look eliminato lasciano in uso l'aspetto fisso. Il cambio di modalità di Windows non scrive i look salvati né i file dell'aspetto manuale.

La scelta è salvata in `%ProgramData%\WinRust\style.txt`.

Per un dock fluttuante verde acqua, aggiungi le due righe di [Mist Teal](assets/themes/mist-teal.txt) a `%ProgramData%\WinRust\themes.txt` (un file di testo UTF-8). Apri **Impostazioni della barra → Look salvati** e scegli **Mist Teal Light** o **Mist Teal Dark**.

Attiva **Sfondo dell'anteprima trasparente** nelle impostazioni della barra (sezione trasparenza) per rendere traslucidi i bordi delle anteprime delle finestre di Alt+Tab e della barra delle applicazioni. Schede delle finestre, titoli e miniature dal vivo restano opachi. Questa opzione è disattivata per impostazione predefinita e indipendente da **Opacità della barra**.

</details>

## Benchmark

Misurazioni singole su una sola macchina (Windows 11 IoT Enterprise 10.0.26300, RTX 4060 Laptop, NTFS). Considerale ordini di grandezza, non numeri da laboratorio.

<p align="center"><img src="docs/screenshots/benchmark.webp" alt="Grafico del benchmark di WinRust: ricerca file 185× più veloce, compressione ZIP 64× più veloce, 8× meno memoria per la shell e finestre di cartella 7× più veloci rispetto a Windows" width="100%"></p>

| Cosa | Windows | WinRust | Differenza |
|---|---:|---:|---:|
| Ricerca di file su tutta C: (`dir /s` contro rust-search) | 8,340 ms | 45 ms | **185×** |
| Aprire una finestra di cartella | 420 ms | 60 ms | **7×** |
| Memoria della shell (quattro processi della shell contro explorer.exe) | 366 MB | 46 MB | **8×** |
| Comprimere 5,000 file in un ZIP | 48.4 s | 0.75 s | **64×** |

In breve: **dal 61% al 99% più veloce o più piccolo nei test di dimensione/velocità, pari sulla CPU a riposo e sulla copia di un singolo file grande.**

<details>
<summary><b>Tutte le righe del benchmark, avvertenze e carico in background</b></summary>

| Cosa | Windows | WinRust | Differenza |
|---|---|---|---|
| Ricerca di file (rust-search su tutta C: contro `dir /s` su una cartella) | 8,340 ms | 45 ms | **185×** · 99.5% più veloce |
| Lo stesso contro `Get-ChildItem -Recurse` | 16,200 – 28,600 ms | 45 ms | **360–636×** · 99.7–99.8% più veloce |
| Aprire una finestra di cartella (rust-explorer, mediana di 5 esecuzioni) | 420 ms | 60 ms | **7×** · 86% più veloce |
| Memoria della shell (topbar + rust-explorer + rs-shell + reshell contro explorer.exe) | 366 MB | 46 MB | **8×** · 87% in meno |
| Lo stesso, più l'indice di ricerca (53 MB) | 366 MB | 99 MB | **3.7×** · 73% in meno |
| Dimensione del binario del gestore di file (ora con ZIP e 7z incorporati) | 3,280 KB | 1,284 KB | **2.6×** · 61% più piccolo |
| Dimensione del binario di Gestione attività | 5,791 KB | 1,186 KB | **4.9×** · 80% più piccolo |
| CPU a riposo della barra (topbar dopo l'ottimizzazione, % di un core) | 0.00–0.10% (explorer) | 0.05–0.10% | pari a Esplora file |
| Copiare 5,000 file piccoli, ~160 MB (rust-explorer: IFileOperation, il motore di Esplora file, contro il proprio copiatore) | 16.3 s | 2.3 s | **7×** · 86% più veloce |
| Copiare un singolo file da 1 GB (idem) | 0.58 s | 0.60 s | pari |
| Comprimere gli stessi 5,000 file in ZIP (`Compress-Archive` contro Comprimi in ZIP di rust-explorer) | 48.4 s | 0.75 s | **64×** · 98% più veloce |

In breve: **dal 61% al 99% più veloce o più piccolo nei test di dimensione/velocità, pari sulla CPU a riposo e sulla copia di un singolo file grande.** Avvertenze: rs cerca in un indice MFT già pronto (paga 53 MB di memoria per questo), mentre `dir` e PowerShell scorrono il disco da zero; explorer.exe era ancora in esecuzione con le sue finestre durante il test, quindi il guadagno di memoria è leggermente sovrastimato; Windows Search e Gestione attività di serie non sono stati confrontati. Le esecuzioni di copia e ZIP (`cargo test -p rust-explorer --release bench -- --ignored`) sono state singole, su dati appena scritti, quindi entrambe le parti leggevano dalla cache in memoria; il nostro ZIP era leggermente più grande (0.9 MB contro 0.7 MB) perché ogni file viene compresso sul proprio core.

### Carico in background

I programmi che restano in esecuzione, prima e dopo la revisione basata sugli eventi della v0.5.7, sulla stessa macchina: tempo di CPU usato in 60 s di desktop inattivo (il `TotalProcessorTime` del processo), memoria privata e handle aperti. "Prima" è la build installata subito prima della revisione.

| Programma | CPU a riposo prima | CPU a riposo dopo | Memoria privata prima | dopo | Handle prima | dopo |
|---|---|---|---|---|---|---|
| topbar | 6.3 ms/s (0.63% di un core) | 0.5 ms/s (0.05%) | 9.2 MB | 7.7 MB | 459 | 426 |
| rs-launcher (Alt+Spazio, nascosto) | 6.3 ms/s (0.63%) | 0 | 12.7 MB | 1.4 MB | 800 | 110 |
| rs-shell | 2.1 ms/s (0.21%) | 0 | 1.2 MB | 1.3 MB | 95 | 102 |
| rs (servizio dell'indice di ricerca) | 0 | 0.26 ms/s | 59.6 MB | 56.7 MB | 70 | 70 |

Cosa è cambiato: la barra segue gli eventi delle finestre invece di elencarle tutte due volte al secondo, e disegna lo sfondo una sola volta invece che a ogni fotogramma; rs-launcher non aggiorna più l'intero elenco dei processi ogni 2 s; rs-shell ha smesso di avviare reg.exe e di acquisire snapshot dei processi. La riga della CPU a riposo della tabella qui sopra è stata misurata in un altro modo, prima di questo lavoro.

</details>

## Community

<p align="center">
  <a href="https://discord.gg/5H4r7kBsxP"><img src="https://img.shields.io/badge/Discord-WinRust%20community-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord" height="42"></a>
</p>
<p align="center">Domande, aiuto, idee e le tue configurazioni: chatta con gli altri utenti e con lo sviluppatore, in inglese e russo.</p>

- **Hai trovato un bug o vuoi una funzione?** [Apri una issue](https://github.com/HuhDept/WinRust/issues/new). Indica la tua versione di Windows e quali plugin sono installati; se è coinvolto il programma di installazione, allega la fine di `%ProgramData%\plugin-launcher\install.log`. Vanno bene sia l'inglese sia il russo.
- **Le pull request sono benvenute.** Una correzione o una funzione per PR, compilata e testata (`cargo test --workspace`). Le PR grandi che mescolano molte modifiche sono difficili da rivedere e vengono chiuse.
- **Le traduzioni** vivono nel codice: le macro `t!` / `tf!` in `common/`. Una nuova lingua significa aggiungerla lì e a ogni testo.

## Cronologia delle stelle

<p align="center">
  <a href="https://star-history.com/#HuhDept/WinRust&amp;Date">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=HuhDept/WinRust&amp;type=Date&amp;theme=dark">
      <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=HuhDept/WinRust&amp;type=Date">
      <img alt="Grafico della cronologia delle stelle di HuhDept/WinRust" src="https://api.star-history.com/svg?repos=HuhDept/WinRust&amp;type=Date" width="100%">
    </picture>
  </a>
</p>

## Contributori

<p align="center">Grazie a tutti coloro che aiutano a costruire WinRust.</p>
<p align="center">
  <a href="https://github.com/HuhDept/WinRust/graphs/contributors">
    <img src="https://contrib.rocks/image?repo=HuhDept/WinRust" alt="Contributori di WinRust">
  </a>
</p>

## Per sviluppatori

### Come si incastrano i componenti

```mermaid
flowchart LR
  installer["WinRust.exe<br/>plugin-launcher"]

  subgraph shell["Shell"]
    topbar["topbar"]
    reshell["ReShell"]
    explorer["rust-explorer"]
    rsshell["rs-shell"]
    search["rust-search"]
    launcher["rs-launcher"]
    oxid["oxid-settings"]
    spotify["view-bar-spotify"]
  end

  subgraph tools["Apps and tools"]
    taskmgr["rtaskmgr-win32"]
    rsdu["rs-du"]
    wiztree["wiztree"]
    photoview["photoview"]
    wintools["wintools"]
    settings["rust-settings"]
    wallpaper["rs-wallpaper"]
    shortcuts["rust-shortcuts"]
  end

  installer --> topbar
  installer --> explorer
  installer --> search
  installer --> taskmgr
  installer --> wintools
  installer --> settings
  installer --> shortcuts
  installer --> wiztree
  installer --> photoview

  topbar --> reshell
  topbar --> rsdu
  topbar --> oxid
  topbar --> spotify
  explorer --> rsshell
  search --> launcher
  taskmgr --> rsdu
  settings --> wallpaper
```

Ogni componente è incorporato nell'unico programma di installazione e installato in ordine di dipendenza. Ogni plugin salva i valori di Windows che modifica, così la disinstallazione può ripristinarli.

### Struttura

```
src/            the installer (plugin-launcher.exe)
  main.rs         the plugin table PLUGINS: name, texts, install/uninstall pair, icon
  install/        what each plugin changes and how it is undone (one file per plugin)
  cli.rs, ui.rs   the command line and the window; both call the same install functions
common/         winrust-common: language switch (t!/tf!: 14 languages), UI styles and palettes, reg.exe output parser, NTFS MFT reader
plugins/        sources of every plugin, each its own crate
ReShell/        reshell (desktop hotkeys, topbar safety net), ships with topbar
payload.txt     the exes embedded into the installer, and where the build puts them
payload/        those exes once built (not in git)
scripts/        build, update, release
```
Tutto è un unico workspace cargo (un solo `Cargo.lock`, ogni exe in `target\release`). `plugins/rust-search` si compila separatamente perché richiede `panic = "unwind"` (vedi `Cargo.toml`).

### Aggiungere una lingua

`t!("русский", "english", ja: "日本語", pt: "português", zh: "中文", ko: "한국어", uk: "українська")` e `tf!(…)` restituiscono ogni testo nella lingua corrente. Russo e inglese sono obbligatori; le altre sono facoltative (`ja:`, `pt:`, `zh:`, `cs:`, `es:`, `de:`, `fr:`, `tr:`, `tw:`, `ko:`, `uk:`, `ar:`) e mostrano il testo inglese se mancano. Le lingue sono l'enum `Lang` in `common/src/i18n.rs`.

### Compilazione

Richiede Windows x64, Rust stable (1.95+) con la toolchain MSVC.
```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
```
Risultato: `target\release\plugin-launcher.exe`, con ogni plugin al suo interno. Chiudi prima un programma di installazione in esecuzione. Test: `cargo test --workspace` (e `cargo test` in `plugins\rust-search`). La CI esegue lo stesso a ogni push sia per x64 sia per ARM64 (`.github/workflows/build.yml`).

| Script | Cosa fa |
|---|---|
| `build-all.ps1` | tutto: plugin → `payload\` → programma di installazione |
| `build-plugins.ps1` | solo i plugin → `payload\` (senza ricompilare il programma di installazione) |
| `update-plugin.ps1 <plugin>` | ricompila e reinstalla un plugin installato senza ricompilare il programma di installazione (chiede i privilegi di amministratore tramite UAC) |
| `user-mode.ps1`, `dev-update.ps1` | modalità sviluppatore: esegue topbar, rust-explorer, rs-shell e reshell da `%LOCALAPPDATA%` sopra Esplora file, e li sostituisce senza amministratore |
| `check.ps1` | clippy e test di tutti e tre i progetti; le note per gli agenti di programmazione sono in [AGENTS.md](AGENTS.md) |
| `bench.ps1` | il benchmark di ricerca e Gestione attività |
| `publish.ps1`, `release.ps1` | commit e push; release su GitHub con `WinRust.exe` |

### Riga di comando

Da un terminale **con privilegi di amministratore**:
```
plugin-launcher list
plugin-launcher install <plugin>... --yes (one or more names, or `all` for the default components; without --yes it only prints warnings)
plugin-launcher install <plugin>...|all --dry-run --json
plugin-launcher update <plugin>|all        (reinstall from payload\ in a cargo target\release build)
plugin-launcher uninstall <plugin>
plugin-launcher rollback --yes           (remove everything)
plugin-launcher try [minutes]            (the bar for 15 min from a temporary folder, then everything as it was)
plugin-launcher autoupdate               (one update check now: what the WinRust-update task runs)
```

Prima di installare, esegui `plugin-launcher install rust-explorer topbar --dry-run --json`. Stampa su stdout un oggetto JSON con un array `components`. Ogni voce ha un `order` a base uno, un `name` e un `warning`. Per esempio, `topbar` è elencato prima di `rust-explorer` anche se lo nomini per secondo. Questo è l'ordine in cui `install` considera i componenti selezionati. Un'installazione effettiva salta i componenti già installati. L'anteprima non tocca impostazioni e file, lingua del programma di installazione compresa. Usa entrambi i flag senza `--yes` o `--lang`.

Per includere `rust-explorer` in una nuova installazione in blocco, esegui `plugin-launcher install all rust-explorer --yes`. Se `topbar` è già installato, puoi installare `rust-explorer` da solo.
Più plugin in un solo comando vengono installati nell'ordine della tabella (topbar prima di rust-explorer); uno che fallisce non ferma gli altri. Codici di uscita: 0 successo, 1 errore (almeno un plugin è fallito), 2 argomenti errati o `--yes` mancante. Senza argomenti si apre la finestra. Registro di installazione: `%ProgramData%\plugin-launcher\install.log`.

### Compatibilità con il desktop nativo

Per i wallpaper engine e gli organizzatori del desktop che hanno bisogno del desktop di Esplora file di Windows,
l'overlay supporta una [modalità desktop nativa](docs/native-desktop.md) facoltativa.
Mantiene la barra delle applicazioni e gli strumenti di WinRust mentre Windows gestisce icone e menu del desktop.

### Aggiungere un plugin

1. Un crate in `plugins/<name>`, aggiunto a `members` nel `Cargo.toml` principale.
2. Una riga in `payload.txt`.
3. `src/install/<name>.rs` con una coppia install/uninstall (e una riga `mod` in `src/install/mod.rs`). Salva i valori originali prima di modificare qualsiasi cosa, così la disinstallazione può ripristinarli.
4. Una voce in `PLUGINS` (`src/main.rs`). La finestra, la sua altezza e la riga di comando la recepiscono da sole.

## WinRust Store

WinRust non conserva dati dei progetti: ogni progetto distribuisce il proprio `winrust.toml`, i propri contenuti multimediali e download, e WinRust conserva solo un indice dei progetti approvati e degli hash dei file. Le approvazioni sono vincolate a un commit più un hash SHA-256 (immagini incluse). L'installazione avviene per utente, mai come amministratore. Vedi `docs/store.md` per la specifica completa e `docs/examples/winrust.toml` per un manifest di esempio.

## Licenza

Distribuito a tua scelta con licenza [MIT](LICENSE-MIT) oppure [Apache-2.0](LICENSE-APACHE).

---

<p align="center">
  <img src="assets/logo.svg" alt="" width="42"><br>
  <sub>Realizzato con Rust · <a href="https://discord.gg/5H4r7kBsxP">Discord</a> · <a href="https://github.com/HuhDept/WinRust/issues/new">Segnala un bug</a> · Metti una stella al repository se WinRust ti è utile</sub>
</p>
