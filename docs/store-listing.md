# Microsoft Store listing: in-app purchase disclosure and release notes

A draft for Partner Center, for District AI 2.0 for Windows, written to be pasted. It
covers what changes from 1.0's listing (a client for an existing account): from 2.0 a
person can create an account from the app and buy a District AI plan in it.

What is true of the app, and what the text below says:

- **Accounts.** The welcome screen offers "Create an account". It opens the District AI
  sign-in page in the person's own browser, where they create the account (Google,
  Microsoft, or an email address and a password) and come back to the app signed in. The
  app never sees the password.
- **Purchases.** District AI plans are subscriptions. They are sold by District AI
  through its own checkout, with Stripe as the payment processor, not through the
  Microsoft Store's commerce. The checkout names Stripe at the step where the person
  confirms the purchase, before anything is charged.
- **What is sold.** Subscriptions to District AI plans, billed on a recurring basis, and
  the usage they meter. Nothing is sold as a one-off digital item, and nothing in the app
  is a game.
- **Where it is managed.** A subscription is changed or cancelled with District AI (the
  app's billing screen, where the build has one, or the District AI website), never
  through Microsoft. From 3.6.1, a workspace whose data is stored outside the United States
  buys and manages its plan on the District AI website only: the app's billing screen shows
  its plan and invoices and opens the website in the person's own browser.

Before pasting, check each point against the build being submitted (its billing and
checkout screens) and against the current text of Microsoft Store Policy 10.8
(financial transactions) in Partner Center, which is the authority; this draft follows
its requirement that an app using its own payment processing for digital items says so,
identifies the processor at the transaction, and keeps purchases under the developer's
own terms.

## Partner Center fields

**Properties, "This product has in-app purchases":** yes.

**Pricing and availability, base price:** Free (the app is free to install; plans are
bought in the app through District AI's checkout).

## Description: the paragraph to add

> District AI is free to install. To use it you need a District AI account: sign in with
> one you have, or create one from the welcome screen, which opens the District AI
> sign-in page in your browser. District AI plans are subscriptions sold by District AI,
> not by Microsoft, through District AI's own secure checkout, with payments processed by
> Stripe. The checkout shows the plan, its price and how often it is billed, and names
> Stripe, before you confirm. You can change or cancel your plan at any time from the
> app's billing screen or on the District AI website. If your data is stored outside the
> United States, you buy and manage your plan on the District AI website, which the app
> opens in your browser.

## Notes for certification (Partner Center "Notes for certification")

> District AI for Windows is a client for the District AI service. It sells District AI
> subscriptions (not games, and no one-off digital items) through the developer's own
> checkout, with Stripe as the payment processor, as Store Policy 10.8 permits for apps
> other than games; the processor is named on the confirmation step of the checkout. A
> workspace whose data is stored outside the United States buys and manages its plan on the
> District AI website, which the app opens in the person's own browser.
> Account creation happens in the browser, on the District AI sign-in page.
> [Test account: the reviewer account's email address, and where its password is kept,
> added at submission. Never put the password in this file.]

## Short in-app purchase line, if a field asks for one

> Subscriptions to District AI plans, sold by District AI through its own checkout
> (payments by Stripe).

## When the Store skipped a version

Before a release goes to the Store, check which version Partner Center last published. The
`Store` workflow sends one version's notes: those of the release it is started for. If a
version in between was never in the Store, its notes would be missing, so:

1. Start the workflow with `mode` set to `draft`, not `submit`. The submission stays
   uncommitted in Partner Center.
2. There, add the notes of each skipped version below the new ones, newest first, in both
   listings.
3. If a listing's text passes 1500 characters, shorten the oldest notes first. A shortened
   French text needs the maintainers' approval like any other.
4. Commit the submission in Partner Center: once it was edited there, the workflow can no
   longer commit it.

## What's new in this version: 3.6.1

Partner Center, Store listings, "What's new in this version" (1500 characters), one text
per listing language: en-US below (469 characters) and, in the fr-CA listing, the French
below (510 characters). Paste each block as it is: the French holds a no-break space
(U+00A0) before each colon and inside the guillemets.

The notes carry every entry of the CHANGELOG's 3.6.1 section that a person can see; the
headings shown as words are named in English only, as the French ones always were words.
The French names on screen (« Gérer la facturation sur le Web », « Fiche de recherche IA »,
« Déconnecter tous les appareils ») are the app's and the core's reviewed strings; the rest
of the French is new for 3.6.1 and is signed off by the maintainers' approval of this file's
pull request. If Partner Center's last published version is not 3.6.0, see "When the Store
skipped a version" above.

en-US:

```text
District AI 3.6.1:
- Billing: an account whose data is stored outside the United States manages its plan on the web. Billing shows the plan, the subscriptions and the invoices, and "Manage billing on the web" opens the page in your browser.
- Contacts: the AI dossier starts with its summary and shows its headings as words. Tags and an internal number are no longer listed as research results.
- Devices: "Sign out of every device" is there when the list is empty too.
```

fr-CA:

```text
District AI 3.6.1 :
- Facturation : un compte dont les données sont stockées hors des États-Unis gère son forfait sur le Web. La facturation affiche le forfait, les abonnements et les factures, et « Gérer la facturation sur le Web » ouvre la page dans votre navigateur.
- Contacts : la fiche de recherche IA commence par son résumé. Les étiquettes et un numéro interne n'y figurent plus parmi les résultats de recherche.
- Appareils : « Déconnecter tous les appareils » est offert même quand la liste est vide.
```

## What's new in this version: 3.6.0

Partner Center, Store listings, "What's new in this version" (1500 characters), one text
per listing language: en-US below (494 characters) and, in the fr-CA listing, the French
below (550 characters). Paste each block as it is: the French holds a no-break space
(U+00A0) before each colon.

The notes carry every entry of the CHANGELOG's 3.6.0 section that a person can see; the
serde_json update is left out. The French is new for 3.6.0 and is signed off by the
maintainers' approval of this file's pull request. If Partner Center's last published
version is not 3.5.0, see "When the Store skipped a version" above.

en-US:

```text
District AI 3.6.0:
- Calls: a call that rings while the app is starting or signing in is no longer lost when a message or another call arrives at the same moment. The first call rings, and if it ends, the other one does.
- Calls: a call that has ended no longer rings when its notification arrives late.
- The call bar shows a call of an hour or more in hours, for example 1:01:06.
- The navigation pane keeps its entries when others join or leave, so a click right after the start is not lost.
```

fr-CA:

```text
District AI 3.6.0 :
- Appels : un appel qui sonne pendant le démarrage de l'application ou la connexion n'est plus perdu quand un message ou un autre appel arrive au même moment. Le premier appel sonne et, s'il se termine, l'autre sonne.
- Appels : un appel terminé ne sonne plus quand sa notification arrive en retard.
- La barre d'appel affiche en heures un appel d'une heure ou plus, par exemple 1:01:06.
- Le volet de navigation garde ses éléments quand d'autres s'ajoutent ou disparaissent. Un clic juste après le démarrage n'est donc pas perdu.
```

## What's new in this version: 3.5.0

Partner Center, Store listings, "What's new in this version" (1500 characters), one text
per listing language: en-US below (683 characters) and, in the fr-CA listing, the French
below (870 characters). Paste each block as it is: the French holds no-break spaces
(U+00A0) before each colon and inside the guillemets.

The notes carry every user-visible entry of the CHANGELOG's 3.5.0 section, two-step
verification first. Two entries are left out: "Built on district-core-rust 13.0.0", which
changes nothing on its own, and the sideload test package's certificate, which concerns
the test build on GitHub Releases, not the Store copy. The French names on screen
(« Copier la clé », « Ouvrir dans une application d'authentification », « Supprimer le
compte », « Vérification en deux étapes ») are the app's and the core's reviewed strings;
the rest of the French is new for 3.5.0 and is signed off by the maintainers' approval of
this file's pull request. Before pasting, check which version Partner Center last
published: if it is not 3.4.0, the notes of each version in between go above these.

en-US:

```text
District AI 3.5.0:
- Account: two-step verification. Turn it on with an authenticator app (the key is shown as a QR code and as text, with Copy key and Open in an authenticator app), keep the recovery codes it shows once, and see how many are left. You can turn it off after confirming it is you.
- Account: delete your account in the app. Delete account says what is deleted and what is kept. Once you confirm it is you and type the account's email address, the account is deleted and this computer is signed out.
- Both start by confirming it is you: a fresh sign-in with Google, Microsoft or Apple in your browser, or your password and, when two-step verification is on, its code.
```

fr-CA:

```text
District AI 3.5.0 :
- Compte : la vérification en deux étapes. Activez-la avec une application d'authentification (la clé s'affiche en code QR et en texte, avec « Copier la clé » et « Ouvrir dans une application d'authentification »), conservez les codes de récupération affichés une seule fois et voyez combien il en reste. Vous pouvez la désactiver après avoir confirmé votre identité.
- Compte : supprimez votre compte dans l'application. « Supprimer le compte » indique ce qui est supprimé et ce qui est conservé. Une fois votre identité confirmée et l'adresse courriel du compte saisie, le compte est supprimé et cet ordinateur est déconnecté.
- Dans les deux cas, vous confirmez d'abord votre identité : une nouvelle connexion avec Google, Microsoft ou Apple dans votre navigateur, ou votre mot de passe et, si la vérification en deux étapes est activée, son code.
```

## What's new in this version: 3.4.0

Partner Center, Store listings, "What's new in this version" (1500 characters), one text
per listing language: en-US below (835 characters) and, in the fr-CA listing, the French
below (1085 characters). Paste each block as it is: the French holds no-break spaces
(U+00A0) before each colon, inside the guillemets and between 10 and Mo.

The notes carry every user-visible entry of the CHANGELOG's 3.4.0 section, the
Registrations tab first; "Built on district-core-rust 12.0.0" is left out, as it changes
nothing on its own. The French names on screen (« Numéros de téléphone », « Inscriptions »,
« Maintenir pour parler », « Boîte de réception », « pièces jointes », « images jointes »)
are the app's and the core's reviewed strings; the rest of the French is new for 3.4.0 and
was signed off by the maintainers on 2026-11-15 as written. Before pasting, check which version Partner
Center last published: if it is not 3.3.0, the notes of each version in between go above
these.

en-US:

```text
District AI 3.4.0:
- Phone numbers: a new Registrations tab. See what a country's regulator asks for before you use its numbers, start a registration, add the details and documents it asks for (PDF, PNG or JPEG, up to 10 MB), and file it with the carrier. Each filing shows its status and anything the carrier objected to.
- District HQ by voice: push to talk. When your HQ voice settings use push to talk, hold the Hold to talk button (with the mouse, Space or Enter) while you speak, and let go to stop.
- Inbox: a file sent in a conversation, such as a PDF, is shown by its name instead of as an image, and a message with a file among its attachments counts them as attachments ("2 attachments") instead of images ("2 images attached").
- When a District HQ voice session ends, however it ends, only the minutes it used are counted.
```

fr-CA:

```text
District AI 3.4.0 :
- Numéros de téléphone : un nouvel onglet « Inscriptions ». Voyez ce que l'organisme de réglementation d'un pays exige avant d'utiliser ses numéros, commencez une inscription, ajoutez les renseignements et les documents demandés (PDF, PNG ou JPEG, jusqu'à 10 Mo), puis déposez-la auprès du transporteur. Chaque dépôt affiche son état et les objections du transporteur, s'il y en a.
- District HQ par la voix : le mode « appuyer pour parler ». Si vos paramètres vocaux de HQ utilisent ce mode, gardez le bouton « Maintenir pour parler » enfoncé (avec la souris, la barre d'espace ou Entrée) pendant que vous parlez, puis relâchez-le pour arrêter.
- Boîte de réception : un fichier envoyé dans une conversation, comme un PDF, s'affiche sous son nom plutôt que comme une image, et un message dont les pièces jointes comprennent un fichier les compte comme des pièces jointes (« 2 pièces jointes ») plutôt que comme des images (« 2 images jointes »).
- Quand une session vocale de District HQ se termine, peu importe comment, seules les minutes utilisées sont comptées.
```

## What's new in this version: 3.3.0

Partner Center, Store listings, "What's new in this version" (1500 characters), one text
per listing language: en-US below (1073 characters) and, in the fr-CA listing, the French
below (1277 characters). Paste each block as it is: the French holds no-break spaces
(U+00A0) before each colon and inside the guillemets.

The notes carry every user-visible entry of the CHANGELOG's 3.3.0 section, the inbox
first. Three entries are left out: the district-ffi additions and "Built on
district-core-rust 9.0.0", which change nothing on their own, and the Microsoft Store
channel, which changes how the Store copy is sent, not the app. The French names on
screen (« Boîte de réception », « Envoyer », « Appeler », « Clavier ») are the app's and
the core's reviewed strings, and « Appels en cours » and « souffler une consigne » are the
reviewed French of the web dashboard's Live calls page; the rest of the French is new for
3.3.0 and was signed off by the maintainers on 2026-11-06 as written. Before pasting, check
which version Partner Center last published: if it is not 3.2.0, the notes of each version
in between go above these.

en-US:

```text
District AI 3.3.0:
- Inbox: Messenger and Instagram conversations, labelled by channel, with each conversation's owner under its row.
- Reply by text message, email, WhatsApp, Messenger or Instagram: choose the channel in the conversation. Images go by text message.
- Assign a conversation to a member of your team, or leave it unassigned.
- WhatsApp: once its 24-hour window has closed, choose an approved template, fill in its fields and send it.
- Messenger and Instagram: the reply window, as on the web Inbox. In the 7-day human agent window you can still reply yourself, without an AI draft; once the window has closed, Send is off until the customer writes again.
- Live calls: listen in on a call under way, send your receptionist a note, or take the call over and hand it back.
- Dialler: a country button with a searchable list of countries. Type the number the local way; the line above Call says which country it rings.
- Calls no longer drop when the connection is rebuilt, and a call hung up while it was still connecting no longer leaves your microphone on.
```

fr-CA:

```text
District AI 3.3.0 :
- Boîte de réception : les conversations Messenger et Instagram, identifiées par canal, avec la personne assignée sous chaque conversation.
- Répondez par texto, courriel, WhatsApp, Messenger ou Instagram : choisissez le canal dans la conversation. Les images partent par texto.
- Assignez une conversation à un membre de votre équipe, ou laissez-la non assignée.
- WhatsApp : après la fenêtre de 24 heures, choisissez un modèle approuvé, remplissez ses champs et envoyez-le.
- Messenger et Instagram : la fenêtre de réponse, comme dans la boîte de réception Web. Pendant la fenêtre de 7 jours d'un agent humain, vous pouvez encore répondre vous-même, sans brouillon de l'IA; une fois la fenêtre fermée, « Envoyer » est désactivé jusqu'à ce que le client écrive de nouveau.
- Appels en cours : vous pouvez écouter un appel en direct, souffler une consigne à votre réceptionniste, ou prendre l'appel et le lui redonner ensuite.
- Clavier : un bouton de pays et une liste de pays où chercher. Saisissez le numéro comme vous le composeriez sur place; la ligne au-dessus de « Appeler » indique le pays de destination.
- Les appels ne sont plus coupés quand la connexion est rétablie, et un appel raccroché pendant sa connexion ne laisse plus votre micro ouvert.
```

## What's new in this version: 3.2.0

Partner Center, Store listings, "What's new in this version" (1500 characters), one text
per listing language: en-US below (776 characters) and, in the fr-CA listing, the French
below (1029 characters). Paste each block as it is: the French holds no-break spaces
(U+00A0) before each colon and inside the guillemets.

The notes carry every user-visible entry of the CHANGELOG's 3.2.0 section, District HQ by
voice first; "Built on district-core-rust 7.0.0" is left out, as it changes nothing on its
own. The French names on screen (« Démarrer le mode vocal », « Arrêter le mode vocal »,
« je confirme ») are the core's reviewed strings; the rest of the French is new for 3.2.0
and was reviewed by the maintainers on 2026-10-27. 3.1.0 was the last published submission, so each text
below goes in alone.

en-US:

```text
District AI 3.2.0:
- District HQ by voice: press Start voice on District HQ and talk to the assistant. It first says where your voice is processed and starts nothing until you accept. Both sides' words join the conversation as they are spoken, and a change you ask for is a card, made only when you say "confirm" or click Confirm.
- Voice dock: the session goes on when you leave District HQ, with what the assistant is doing, the microphone, Stop voice and every change waiting under the call strip on every screen. Closing the window to the tray ends the session; minimising keeps it.
- District HQ: Try again after a question that failed sends your last typed question.
- Voice: the time to first word of an unsaved edit counts the assistant's measured thinking time again.
```

fr-CA:

```text
District AI 3.2.0 :
- District HQ par la voix : appuyez sur « Démarrer le mode vocal » dans District HQ et parlez à l'assistant. Il indique d'abord où votre voix est traitée et ne démarre rien avant que vous acceptiez. Les paroles des deux côtés s'ajoutent à la conversation au fil de l'échange, et un changement que vous demandez devient une carte et n'est appliqué que lorsque vous dites « je confirme » ou cliquez sur Confirmer.
- Mode vocal sur les autres écrans : la session continue quand vous quittez District HQ. Ce que fait l'assistant, le microphone, « Arrêter le mode vocal » et chaque changement en attente restent affichés sous la barre d'appel, sur chaque écran. Fermer la fenêtre (elle passe dans la zone de notification) met fin à la session; la réduire la conserve.
- District HQ : « Réessayer » après une question qui a échoué envoie votre dernière question tapée.
- Voix : pour une modification non enregistrée, le délai avant le premier mot tient de nouveau compte du temps de réflexion mesuré de l'assistant.
```

## What's new in this version: 3.1.0

Partner Center, Store listings, "What's new in this version" (1500 characters), one text
per listing language: en-US below (1064 characters) and, in the fr-CA listing, the French
below (1489 characters). Paste each block as it is: the French holds no-break spaces
(U+00A0) before each colon and inside the guillemets, and its times keep a plain space
(« 9 h 30 », U+0020), as the app writes them.

The notes carry every user-visible entry of the CHANGELOG's 3.1.0 section, crash reports
first. The Security entry (webpki-root-certs 1.0.10) is left out: no build the app ships
compiles that crate. The crash-report line is the copy reviewed 2026-10-25, with the
default and what a report leaves out added from the same reviewed copy. The rest of the
French is new for 3.1.0, reviewed by the maintainers 2026-10-25. 3.0.3 was the last published
submission, so each text below goes in alone.

en-US:

```text
District AI 3.1.0:
- Crash reports: off until you allow them. The app asks once, with Don't send as the default, and you can change it on the Account screen. A report never holds your computer's name, your user name or your IP address.
- Calls: declining a call now tells the service, so once everyone it rang has declined, your receptionist takes a message right away.
- Calls: a call's outcome now reads "Callback requested", "Passed to a person" or "Information only", instead of "Callback", "Escalated" or "Info".
- Desk: the help desk is now called the Desk in the navigation pane, on its page and in its settings.
- Booking pages: your working hours read "9 h" or "9 h 30" in French, accept 9:30 as well as 09:30, and refuse a time past 23:59 before you save.
- Phone numbers: where numbers are bought is explained once, above the tabs, and the link to the web marketplace says it opens in your browser.
- Notifications: clicking a call or message notification left in Action Center after you quit District AI now opens the conversation or call it was about.
```

fr-CA:

```text
District AI 3.1.0 :
- Rapports de plantage : désactivés tant que vous ne les avez pas autorisés. L'application vous pose la question une fois, « Ne pas envoyer » est le choix par défaut, et vous pouvez changer ce choix à l'écran Compte. Un rapport ne contient ni le nom de votre ordinateur, ni votre nom d'utilisateur, ni votre adresse IP.
- Appels : quand vous refusez un appel, le service en est maintenant avisé. Dès que tous les membres sollicités l'ont refusé, votre réceptionniste prend un message sans attendre.
- Appels : le résultat d'un appel s'affiche maintenant « Rappel demandé », « Transmis à une personne » ou « Information seulement », au lieu de « À rappeler », « Transmis à l'équipe » ou « Information ».
- Comptoir : la section s'appelle maintenant « Comptoir » dans le volet de navigation, sur sa page et dans ses paramètres, au lieu de « Comptoir clients ».
- Pages de réservation : vos heures de disponibilité s'affichent maintenant « 9 h » ou « 9 h 30 », vous pouvez taper 9:30 aussi bien que 09:30, et une heure après 23 h 59 est refusée avant d'être enregistrée.
- Numéros de téléphone : l'endroit où acheter des numéros n'est plus expliqué qu'une fois, au-dessus des onglets, et le lien vers la place de marché Web indique qu'il s'ouvre dans votre navigateur.
- Notifications : un clic sur une notification d'appel ou de message restée dans le centre de notifications après que vous avez quitté District AI ouvre maintenant la conversation ou l'appel en question.
```

## What's new in this version: 3.0.3

Partner Center, Store listings, "What's new in this version" (1500 characters), one text
per listing language: en-US below (418 characters) and, in the fr-CA listing, the French
below (541 characters). Paste each block as it is: the French holds no-break spaces
(U+00A0) before each colon and inside the guillemets.

The notes carry every user-visible entry of the CHANGELOG's 3.0.3 section, the security
update first. The French is new for 3.0.3, reviewed by the maintainers 2026-10-23. 3.0.2 was
the last published submission, so each text below went in alone, as written here
(submission 1152921505702209071).

en-US:

```text
District AI 3.0.3:
- Security update: secure connections no longer trust a certificate chain that passes through one of the distrusted emSign certificate authorities, whose private keys are now public (rustls-webpki 0.103.16, RUSTSEC-2026-0382). The app and its shared core both carry the fix.
- Inbox: a voicemail is now labelled "Voicemail" in a conversation's channels and on its message, instead of "Text message".
```

fr-CA:

```text
District AI 3.0.3 :
- Mise à jour de sécurité : les connexions sécurisées ne font plus confiance à une chaîne de certificats qui passe par l'une des autorités de certification emSign retirées de la liste de confiance, dont les clés privées sont maintenant publiques (rustls-webpki 0.103.16, RUSTSEC-2026-0382). L'application et son noyau partagé intègrent tous deux le correctif.
- Boîte de réception : un message vocal porte maintenant la mention « Boîte vocale » dans les canaux d'une conversation et sur son message, au lieu de « Texto ».
```

## What's new in this version: 3.0.2

Partner Center, Store listings, "What's new in this version" (1500 characters), one text
per listing language: en-US below (1092 characters) and, in the fr-CA listing, the French
below (1412 characters). Paste each block as it is: the French holds no-break spaces
(U+00A0) before each colon, inside the guillemets and inside the call length.

The French is new for 3.0.2, reviewed by the maintainers 2026-10-16. The notes carry every
user-visible entry of the CHANGELOG's 3.0.2 section. If 3.0.1 never reached the Store,
the 3.0.1 text below followed by these lines without their first one would be 1835
and 2351 characters, over the limit: that case needs a shorter text of its own.

en-US:

```text
District AI 3.0.2:
- Workflows: in French, a run's skipped or failed action now gives its reason in French.
- In French, a call's length such as "1 min 5 s" no longer breaks across two lines.
- Contacts: when another contact already has the phone number or email address, the message now says so in French too, and no longer offers to try again.
- Inbox: the page is now headed "Inbox", like its entry in the navigation pane, instead of "Conversations".
- Help desk: it has its own icon in the navigation pane (a headset), and a ticket's row in the queue updates as soon as you reply or change its status.
- Call handling: the ring length slider shows its value, such as "20 seconds", as you move it.
- Booking pages: a form's error goes away as soon as you change the value, a webhook's new signing secret has its own warning, and in Team, someone who left with bookings still assigned is shown as a warning.
- In high contrast, messages sent from your workspace keep an outline, as received ones do.
- Persona: in French, both messages shown when you try your receptionist now say "aperçu".
```

fr-CA:

```text
District AI 3.0.2 :
- Flux de travail : dans une exécution, une action ignorée ou en échec indique maintenant sa raison en français, par exemple « ignoré (aucun destinataire) ».
- La durée d'un appel, comme « 1 min 5 s », ne se coupe plus sur deux lignes.
- Contacts : lorsqu'un autre contact a déjà ce numéro de téléphone ou cette adresse courriel, le message le dit maintenant en français et ne propose plus de réessayer.
- Boîte de réception : la page s'intitule maintenant « Boîte de réception », comme dans le volet de navigation, au lieu de « Conversations ».
- Comptoir clients : la section a sa propre icône dans le volet de navigation (un casque d'écoute), et la ligne d'un billet dans la file d'attente se met à jour dès que vous y répondez ou changez son état.
- Gestion des appels : le curseur de durée de sonnerie affiche sa valeur, par exemple « 20 secondes », pendant que vous le déplacez.
- Pages de réservation : l'erreur d'un formulaire disparaît dès que vous modifiez la valeur, le nouveau secret de signature d'un webhook a son propre avertissement, et dans Équipe, une personne partie à qui des rendez-vous sont encore attribués s'affiche comme un avertissement.
- En contraste élevé, les messages envoyés par votre espace de travail gardent un contour, comme les messages reçus.
- Persona : les deux messages affichés quand vous appelez votre réceptionniste parlent maintenant d'« aperçu ».
```

## What's new in this version: 3.0.1

Partner Center, Store listings, "What's new in this version" (1500 characters), one text
per listing language: en-US below (761 characters) and, in the fr-CA listing, the French
below (958 characters). Paste each block as it is: the French holds no-break spaces
(U+00A0) before each colon and inside the guillemets.

The French is new for 3.0.1, reviewed by the maintainers 2026-10-15 and 2026-10-16. The sideload
dependencies fix (the x86 Windows App Runtime) is left out: it concerns the GitHub
test build, not the Store copy. If 3.0.0 never reached the Store, the 3.0.0 text below
followed by these lines without their first one would be 1516 and 1934 characters,
over the limit: that case needs a shorter text of its own.

en-US:

```text
District AI 3.0.1:
- A call ringing on this computer stops as soon as it is answered on another device, the caller hangs up or the ring times out, and its notification goes away.
- Call routing rules: the caller details and comparisons show the web portal's labels, in English and in French.
- Phone numbers: monthly prices show two decimals and their currency.
- Screens fit large text and narrow windows better, and support requests show their status in your language.
- Booking pages: when your working hours, an event type's hosts or a webhook's deliveries can't be loaded, Try again loads them again.
- Analytics: the caller sentiment bands keep their colours in French.
- The app no longer closes unexpectedly while you edit your working hours exceptions.
```

fr-CA:

```text
District AI 3.0.1 :
- Un appel qui sonne sur cet ordinateur s'arrête dès qu'il est pris sur un autre appareil, que l'appelant raccroche ou que la sonnerie expire, et sa notification disparaît.
- Règles d'acheminement : les champs du contact et les comparaisons affichent les libellés du portail Web, en français comme en anglais.
- Numéros de téléphone : les prix mensuels s'affichent avec deux décimales et leur devise.
- Les écrans s'adaptent mieux au texte agrandi et aux fenêtres étroites, et les demandes de soutien affichent leur état dans votre langue.
- Pages de réservation : lorsque vos heures de disponibilité, les hôtes d'un type de rendez-vous ou les envois d'un webhook ne se chargent pas, « Réessayer » les charge de nouveau.
- Analytique : les barres du sentiment de l'appelant conservent leurs couleurs en français.
- L'application ne se ferme plus de façon inattendue pendant que vous modifiez les exceptions de vos heures de disponibilité.
```

## What's new in this version: 3.0.0

Partner Center, Store listings, "What's new in this version" (1500 characters), one text
per listing language: en-US below (773 characters) and, in the fr-CA listing, the French
below (995 characters). Paste each block as it is: the French holds no-break spaces
(U+00A0) before each colon and inside the guillemets.

The French is the reviewed translation (id `windows.msstore.whats_new_3_0_0`), with one line
left out in both languages: the draft said that calls ring and messages arrive while the
app is closed. That is not confirmed (Microsoft's mapping of this package for Windows push
is not confirmed, and the push credentials are not verified in production), so these
notes do not claim it. The booking pages line was added after that review, for the
scheduling administration that 3.0.0 makes native, and reviewed by the maintainers 2026-10-15.

en-US:

```text
District AI is now in Canadian French.
- Booking pages: every section is now in the app: Overview, Event types, Working hours, Bookings, Calendar, Team, Settings and Developer. Connecting a Google or Microsoft calendar finishes in your browser.
- New message: start a conversation from the Inbox, by text message or email.
- Phone numbers: reapply a number's call routing, release a number and run a paid number lookup, each asked first. A new Carrier tab shows the carrier accounts and SIP trunks, turns one-time passcodes on or off, and files the A2P 10DLC and toll-free registrations. Buying a number stays on the web.
- A call's details word two values as the web portal does: a negative sentiment reads "Friction", and a transfer that went through reads "Transferred".
```

fr-CA:

```text
District AI est maintenant en français canadien.
- Pages de réservation : chaque section est maintenant dans l'application (Vue d'ensemble, Types de rendez-vous, Heures de disponibilité, Rendez-vous, Calendrier, Équipe, Paramètres et Développeur). La connexion d'un calendrier Google ou Microsoft se termine dans votre navigateur.
- Nouveau message : lancez une conversation depuis la boîte de réception, par texto ou par courriel.
- Numéros de téléphone : rétablissez l'acheminement d'un numéro, libérez un numéro et lancez une recherche payante sur un numéro, chaque fois après confirmation. Le nouvel onglet Transporteur affiche les comptes de transporteur et les raccordements SIP, active ou désactive les codes à usage unique, et dépose les inscriptions A2P 10DLC et de numéros sans frais. L'achat d'un numéro se fait toujours sur le Web.
- Le détail d'un appel présente deux valeurs comme le portail Web : un sentiment négatif s'affiche « Friction », et un transfert réussi, « Transféré ».
```
