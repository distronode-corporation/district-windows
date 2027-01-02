# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [3.6.1] - 2027-01-02

District AI 3.6.1 holds fixes: where an account outside the United States manages its plan,
what a contact's research shows, and signing out of every device.

### Changed

- Accounts outside the US manage their plan on the web. Billing shows them their plan,
  subscriptions and invoices, and Manage billing on the web opens the page in the browser.
  The account page shows Purchases on this computer only where plans are bought in the app.
- Crash reports are sent only to the address the app was built with.

### Fixed

- A contact's dossier no longer lists the contact's tags and an internal id among the research
  results.
- A contact's dossier starts with its executive summary, as on the web, instead of placing it
  among the other headings by name.
- A contact's dossier in English shows its headings as words, such as "Executive Dossier
  Summary". It showed the name the service stores, "ExecutiveSummary".
- Devices: an empty list offers Sign out of every device too. The button was missing there.

## [3.6.0] - 2026-12-26

District AI 3.6.0 holds fixes only: calls that arrive while the app is starting, the time a
long call shows, and the navigation pane.

### Fixed

- A message that arrives while the app is still signing in no longer throws away a call
  that rang just before it. Only the last push was kept, so the call never showed. A
  waiting call and a waiting message are now kept side by side, and the call is shown
  first.
- Two calls pushed while the app is still starting no longer replace each other: the first
  rings, and if one of them ends before then, the other does. A push that arrives late or
  again for a call whose ring has ended no longer rings during the 30 seconds after the
  end, and an end that comes over the live connection now stops a waiting call too.
- The call bar shows a call of an hour or more as `1:01:06`, as the bar itself does once
  the call has ended, and no longer as `61:06`.
- The navigation pane keeps its entries when others join or leave. It made them all again
  when the Workspace group appeared shortly after the start. A press on Overview, Inbox or
  Account at that moment, or the keyboard focus, could have been lost.

### Security

- url 2.5.9, for RUSTSEC-2026-0592: a stack overflow in `Url::origin` (#154).
- serde_json 1.0.157, which fixes RUSTSEC-2026-0649 (a `RawValue` deserialized from a map skipped
  JSON validation), RUSTSEC-2026-0650 (parsing a `Value` from untrusted input could overflow the
  stack) and RUSTSEC-2026-0659 (a `bool` map key could produce a non-UTF-8 error message).

## [3.5.0] - 2026-11-20

District AI 3.5.0 brings two-step verification and deleting your account to Windows,
and fixes the test build on GitHub Releases, which stopped installing a day after each
release.

### Added

- Two-step verification, on the account page: turn it on with an authenticator app
  (the key shown as a QR code and as text, with Copy key and Open in an authenticator
  app), keep the recovery codes it shows once, and see how many are left. Turn it off
  after confirming it is you.
- Delete your account in the app: the account page's Delete account says what is
  deleted and what is kept, then, once you confirm it is you and type the account's
  email address, deletes it and signs this computer out.
- Both start by confirming it is you: a fresh sign-in with Google, Microsoft or Apple in
  your browser, or your password with, when two-step verification is on, its code.

### Changed

- Built on district-core-rust 13.0.0 (from 12.0.0).

### Fixed

- Fix: sideload test package certificate expired after one day. The test build on
  GitHub Releases (`DistrictAI_<version>_x64_sideload-test.msix`) was signed with a
  certificate valid for one day and no timestamp, so from the day after each release
  Windows refused to install it (0x800B0101, a certificate not within its validity
  period). Its certificate is now valid for two years and the signature carries an
  RFC 3161 timestamp, so it keeps installing after the certificate expires, and a
  release whose test package would not is refused. The Microsoft Store copy was never
  affected: the Store signs what it ships.

## [3.4.0] - 2026-11-15

District AI 3.4.0 brings number registrations to Windows and push to talk to District HQ
by voice, and a file sent in a conversation now reads by its own name.

### Added

- Registrations, a new tab on the Phone numbers screen: see what a country's regulator
  asks for before you use its numbers, start a registration, add the details and
  documents it asks for (PDF, PNG or JPEG, up to 10 MB), and file it with the carrier.
  Each filing shows its status and anything the carrier objected to.
- Push to talk in District HQ by voice: when your HQ voice settings use push to talk,
  hold the Hold to talk button (with the pointer, Space or Enter) while you speak, and
  let go to stop.

### Changed

- A file sent in a conversation, such as a PDF, is shown by its name instead of as an
  image, and a message with a file among its attachments counts them as attachments
  ("2 attachments") instead of images ("2 images attached").
- When a District HQ voice session ends, however it ends, only the minutes it used are
  counted.
- Built on district-core-rust 12.0.0 (from 9.0.0).

## 3.4.0 and 3.5.0 in detail

The detail of both releases for developers. Their notes are the sections above.

### Added

- The Registrations tab on the phone numbers screen, as on Android: a country's regulatory
  registration for its numbers. Type the country, choose the number type and whether the
  number is for a business or an individual, and Check requirements lists what the
  country's regulator asks for (or says it asks for nothing). Start registration makes a
  draft. A draft of the country checked shows a field for each detail the regulation asks
  about the end user and an Upload button for each document it asks for (a PDF, PNG or
  JPEG, at most 10 MB, its type read from the file itself), and its documents can be
  removed. File it sends the draft to the carrier, after asking. Each filing shows its
  status, what the carrier objected to, and where each document is. A filing whose
  answer was lost is not offered again until the list shows where it stands. A viewer is
  offered nothing, and the tab reads nothing for one.
- Push to talk in District HQ voice. When your HQ voice settings use push to talk, the
  session starts with the microphone off, and District HQ and the voice dock show Hold to
  talk in place of the microphone button: the microphone is on while you hold it down
  with the pointer, or with Space or Enter, and off when you let go, when the pointer or
  the keyboard leaves it, or when the button goes from the screen.
- Two-step verification for your account, on the account page, as on the iPhone. It
  says whether it is on, since when and how many recovery codes are left. Turning it on
  shows the new secret as a QR code and a key, with Copy key and Open in an authenticator
  app, asks for the authenticator's first code, and shows the recovery codes once, with
  Copy all. Turning it off needs only confirming it is you, so an account without a
  password turns it off after a provider sign-in. At zero recovery codes the screen says
  to turn it off and on again for new ones.
- Delete your account in the app. The account page's Delete account opens a screen that
  says what is deleted and what is kept; you confirm it is you, then type the account's
  email address and choose Delete my account. A refusal says whether anything was
  deleted. After the deletion this computer is signed out and the sign-in page says the
  account was deleted.
- Both start with confirming it is you: a fresh sign-in with Google, Microsoft or Apple in
  your browser, or your password with, when two-step verification is on, its code. What
  you type is read once, handed to the core and cleared from its box; the key, the QR
  code and the recovery codes leave the screen whenever it is not showing, and a copy
  leaves the clipboard after two minutes unless something else was copied since. Nothing
  logs any of them.

### Changed

- district-core-rust 10.0.0. It reads the whole of the service's HQ voice credential (the
  microphone mode and the session's id), which 9.0.0 refused.
- district-core-rust 11.0.0. When a District HQ voice session ends here, however it ends
  (Stop, a workspace switch, signing out, sleep or quitting, the time limit, the agent
  leaving or the room lost), the service is told, so only the minutes used are counted; a
  session whose room was never joined is given back. Quitting does not wait for the
  answer longer than it already waits for its other last work.
- district-core-rust 12.0.0. A message's attachments say which are files, so a thread
  names each file (a PDF, say) by the name it was sent with, as the phone apps do, where
  it read as the last part of its web address; a file sent without a name reads by the
  last part of its address, or as "attachment". A message with a file among its
  attachments is described as "2 attachments", no longer "2 images attached"; a message
  of images alone reads as before.
- district-core-rust 13.0.0: two-step verification and the account's deletion, and their
  words in English and Canadian French.

## [3.3.0] - 2026-11-06

District AI 3.3.0 brings the web Inbox's channels to Windows: Messenger and Instagram
conversations, a reply channel chooser, conversation owners, WhatsApp templates once the
customer-service window has closed, and the Messenger and Instagram reply window. Live
supervise lets you listen in on a call under way, send your receptionist a note, or take
the call over. The dialler knows the country it rings, and calls no longer drop when the
connection is rebuilt. It runs on district-core-rust 9.0.0, and from this release the
Microsoft Store copy is sent from this repository's own Store workflow.

### Added

- Live supervise: a Live calls list over the call log, and on a call under way a card
  to Listen, send the receptionist a note, and Take over the call after a confirmation,
  then hand it back. The card says you are listening or on the call only once the room
  is joined, and the microphone it shows is the one the call engine reports. Closing the
  window to the tray ends the session, as it ends District HQ by voice; minimising
  keeps it.
- The Messenger and Instagram reply window, as the web Inbox shows it: in the human
  agent window a "Human agent reply (7-day window)" badge over the box, and the AI
  button is off; once the window has closed, a warning, the box kept with what was
  typed, and Send and the AI button off. While the window is being read, cannot be read
  or names a state this build does not know, nothing is said and nothing is blocked. No
  countdown.
- Messenger and Instagram conversations in the Inbox, labelled by channel, and each
  conversation's owner under its row ("Assigned to ..."). The app reads the inbox with
  the core's `meta_channels` on, and its presence and WNS channel declare
  `capabilities: ["metaChannels"]`, so the service also pushes those messages to it.
- A reply channel chooser in a conversation, listing the channels the service names for
  it (text message, email, WhatsApp, Messenger, Instagram), the first chosen; images go
  by text message only, and Send says so while they are held on another channel.
- An owner picker in a conversation's header ("Unassigned" and the workspace's Agency and
  Client members, the current owner kept even when a Viewer); a Viewer sees the owner's
  line without the picker. One change is sent at a time.
- On WhatsApp, a closed customer-service window turns the box into a template picker: the
  approved templates, one field per variable, the filled preview as the service will
  store it, and Send template.
- district-ffi: `ComposerView` gains `channel_label`, `channels`, `can_choose_channel`,
  `attachments_note`, `whatsapp` (`WhatsAppView`, `TemplatePickerView`) and `meta`
  (`MetaView`); `ThreadView` gains `assignment` (`AssignmentView`); `ThreadRowView`
  gains `assignee`; `ComposerAction` gains `ChooseChannel`, `Assign`,
  `DismissAssignFailure`, `ChooseTemplate`, `TemplateVariable` and `SendTemplate`.
  `CallsView` gains `live` (`LiveCallsView`), `CallDetailView` gains `supervise`
  (`SuperviseView`), and `UiEvent` gains `Supervise` (`SuperviseAction`), read against
  the model by `UiEvent::events_in` for `SuperviseAction::End`. Every word on the inbox's
  new controls is the core's.

### Changed

- The dialler is country-aware (dialler design A, the core's rules): a country button
  in front of the number (its ISO code and calling code, `CA +1`, since Windows draws a
  flag emoji as two letters) opens a searchable list, Suggested first (the workspace's
  own country, the one chosen, Canada and the United States). The number is typed the
  local way and formatted as it is typed; a pasted `+` number moves the button and the
  box keeps the local form. Before Call a line reads "Rings <country> · <international
  number>", and that E.164 number is what is sent. A wrong length keeps Call off and is
  said once the box loses the keyboard, on Enter, or when the switched-off Call button
  is pressed. district-ffi adds `dial_entry_format`, `dial_pick_format` and
  `dial_country_list`, and the `DialerPickCountry` and `DialerCheckLength` events.
- The core is district-core-rust 9.0.0 (up from 7.0.0): 8.0.0 carries the dialler, app
  parity and live supervise, and 9.0.0 the Messenger and Instagram reply window and the
  call fixes below. It brings livekit 0.10 (webrtc-sys-build 0.3.21), so calls link the
  new audio-only libwebrtc `libwebrtc-a545de4-audio-win-1`, built by
  libwebrtc-windows.yml run 42131057678 from the same WebRTC commit as District AI for
  Linux's, with the same arguments (no H.264, H.265 or FFmpeg).
- The Microsoft Store channel: a release now reaches the Microsoft Store from this
  repository's `store.yml`, which takes the published release's Store package, checks it
  against the release's SHA256SUMS and its provenance attestation, and sends it to
  Partner Center with the "What's new" text of `docs/store-listing.md` at the tagged
  commit, so the Store copy is the tagged build. A draft or a submission needs the
  maintainers' approval; a dry run sends nothing.

### Fixed

- Calls no longer drop when the connection is rebuilt. When the network falls back to a
  full reconnection, the call library briefly reports everyone else in the room as
  having left; a call you placed took that as the other side hanging up, and ended it,
  and District HQ by voice took it as the assistant leaving. Both now wait for the
  connection to come back, then look at who is there: the far end or the HQ voice agent
  leaving ends the call or the session only once the core's 2-second grace window is
  over with them still gone.
- A call hung up while it was still joining no longer leaves its room joined with the
  microphone on.

### Security

- `webrtc-sys-build` takes `zip` 9.3.0 in place of 0.6.6 (from 0.3.20), so the build no
  longer carries RUSTSEC-2026-0429 (and the three zip advisories `deny.toml` ignored,
  whose entries are gone).

## [3.2.0] - 2026-10-27

District AI 3.2.0 brings District HQ by voice: talk to the assistant, see both sides'
words as they are spoken, and confirm or cancel each change it proposes, from District HQ
or from the voice dock on any other screen. It runs on district-core-rust 7.0.0.

### Added

- District HQ by voice. Start voice on District HQ first says where your voice is
  processed (in the United States, for every workspace, with a line of its own for a
  workspace whose data lives in Canada, Europe or Asia-Pacific), and starts nothing until
  you accept; then the assistant joins an end-to-end encrypted room, a line says what it
  is doing, and both sides' words join the conversation as they are spoken. The assistant
  is told which page you are on, and which call, contact or conversation is open, as the
  web dashboard tells it, by the page's name and an id only. A change asked for by voice
  is a card, applied only when you say "confirm" or click its Confirm, and cancelled the
  same ways. The session goes on when you leave District HQ: a voice dock under the call
  strip on every other screen shows what the assistant is doing, the microphone, Stop
  voice and every change waiting, in full, to confirm or cancel there, with Review in
  District HQ to go back to the conversation. The session ends when you press Stop voice
  (on District HQ or in the dock), close the window to the tray, or after 30 minutes;
  minimising the window keeps it. The keyboard goes with the session: to Start voice in
  the statement, to Stop voice once it starts, and back to the voice button (or the
  dock's next control) when it ends. Agency and client members only.

### Changed

- Try again after a District HQ question that failed sends your last typed question, even
  when spoken words or a note came after it.
- Built on district-core-rust 7.0.0.

### Fixed

- Voice Studio's signal chain and meter count the brain's measured time again for an
  unsaved edit, at the setting the service measured it on: an edit could read "At least
  520 ms" for a brain the service measures at about 970 ms.

## [3.1.0] - 2026-10-25

District AI 3.1.0 can send crash reports, only once you allow them, and a declined call
now reaches the service, so the receptionist takes the caller's message as soon as
everyone it rang has declined. It runs on district-core-rust 6.1.0.

### Added

- Crash reports, off until you allow them: the app asks once, with Don't send as the
  default, and Send crash reports on the Account screen changes it. A report holds the
  error, where it happened and the versions, never your computer's name, your user name
  or your IP address.

### Changed

- Declining a call tells the service. Until now Decline only stopped the ring here, so
  the caller waited out the whole ring; now, once every member it rang has declined,
  the receptionist takes a message at once. Only a press of Decline (in the window or
  on the call's notification) is sent: a ring that runs out, one the service withdraws,
  and one dropped because the computer sleeps, the app quits or you sign out still send
  nothing. A ring every member declined, on this computer or another device, stops and
  goes away with no missed call. This comes with district-core-rust 6.0.0.
- A call's outcome reads "Callback requested" (« Rappel demandé »), "Passed to a person"
  (« Transmis à une personne ») and "Information only" (« Information seulement »), where
  it read "Callback", "Escalated" and "Info".
- The shared core is district-core-rust 6.1.0. In English the Desk is called the Desk
  ("The Desk is off", "Turn on the Desk", "Could not load the Desk"). The working hours
  editor shows French times as « 9 h » and « 9 h 30 », reads `9:30` or `9 h 30` as well
  as `09:30`, still saves HH:MM, and refuses a time past 23:59 before the save. The link
  to the web marketplace is captioned "Opens in your browser."; the note above the tabs
  is the one place that says where numbers are bought.
- The help desk is called the Desk, « Comptoir » in French, in the navigation pane, on
  its page and in its settings, where it read "Help desk" and « Comptoir clients ».

### Fixed

- Clicking a call or message notification left in Action Center after District AI was
  quit (or the computer restarted) opens the conversation or call it was about, where it
  only showed the window. The notification now carries what it opens (ids only). Its
  Answer and Decline buttons still do nothing then, since that call stopped ringing when
  the app quit.

### Security

- webpki-root-certs 1.0.10 in Cargo.lock, for RUSTSEC-2026-0383 (CVE-2026-111943): 1.0.9
  still bundles emSign ECC Root CA - G3, the root of the distrusted emSign intermediates.
  It reaches the lock through rustls-platform-verifier, which uses it only on wasm32, so
  no build this project ships compiles it and the app is unchanged; the lock no longer
  names the old roots.

## [3.0.3] - 2026-10-22

### Security

- A security update for secure (TLS) connections: rustls-webpki 0.103.16 in Cargo.lock,
  for RUSTSEC-2026-0382 (CVE-2026-111943). 0.103.15 could accept a certificate chain
  through one of the distrusted emSign intermediates, whose private keys are now public.
- The shared core is district-core-rust 5.0.1, the core's security release for the same
  advisory (its own Cargo.lock takes rustls-webpki 0.103.16, as this app's does); it
  changes nothing the app calls or shows.

### Fixed

- Inbox: a voicemail is called "Voicemail" (« Boîte vocale ») in a conversation's
  channels and on its message in the thread, where it read "Text message" (« Texto »).

## [3.0.2] - 2026-10-16

### Fixed

- In French, a workflow run's skipped or failed action says why in French: the
  service's reason opens with a code (`no-recipient: …`), and the line shows that code's
  label (« ignoré (aucun destinataire) », « HTTP 503 » for a webhook's error); a reason
  with no label leaves the parenthesis out, where the English sentence used to show.
  Each action reads « Envoyer un texto : OK », with French typography's space before the
  colon and OK in capitals. English is unchanged.
- In high contrast, a message this workspace sent keeps an edge, as received ones do.
- French: the voice audition is called « aperçu » in both its sentences (« L'aperçu est
  terminé. »).
- The shared core is district-core-rust 5.0.0, which keeps a French call length whole
  (« 1 min 5 s », every space no-break), gives a webhook's new signing secret its own
  warning, says in French that another contact already holds a number or address (the
  service's 409) and offers no retry for it, keeps a ticket's row in the queue in step
  with a reply or a status change, and clears a booking form's complaint as soon as
  the value is changed.

### Changed

- The Inbox page is headed "Inbox" (« Boîte de réception »), as its entry in the pane
  is, instead of "Conversations".
- Help desk has its own icon in the pane, a headset, instead of a question mark like
  Support's.
- The ring length slider in Call handling shows its value ("20 seconds") under it as it
  moves.
- Booking pages, Team: someone who left with bookings still assigned is a warning
  InfoBar instead of a card with red text.

## [3.0.1] - 2026-10-15

### Fixed

- A call ringing on this computer stops as soon as the service says its ring ended,
  instead of ringing on for up to thirty seconds. Answered on another device (your
  other computer or phone, or a colleague's), the banner reads "Answered on another
  device" and "That call was answered on another device."; a caller who hangs up
  ends it as before; a ring the service gave up on is a missed call, as at the
  deadline. The ringtone stops, Answer and Decline go, and the call's notification
  is taken away. The word comes over the live connection and, in the Microsoft Store
  build, as a Windows push (`call_ring_cancelled`), so it also stops a ring a push
  started, and a pushed call whose ring has ended before the app is ready never
  rings. A call answered on this computer is never touched, and the local
  thirty-second deadline stays as the fallback.
- Call routing rules: the caller detail and comparison pickers, and the line under
  each rule, show the web portal's labels in English and Canadian French ("Caller
  type (business/consumer)", "Valeur estimée", "Égal à"), not the stored key
  reworded in English. A detail or comparison the builder does not offer still shows
  as stored.
- The sideload test build's `sideload-dependencies.zip` carries the x86 Windows App
  Runtime beside the x64 one, of the same version. Without it a fresh Windows Server
  2025 refused to install the test build (0x80073CF9).

- Phone numbers: a number's monthly price is written as every other price in the app,
  with two decimals and its currency (`$2.50 a month`, `2,50 $ par mois`, `1,15 $ US
  par mois`), where it read `2.5 a month` with no currency.
- The dialler's example number no longer breaks after `+1`.
- Booking pages, Working hours: the app no longer closes now and then while the date
  overrides' editor is open (seen when it opened again, after a delete and after Add
  override, in any theme and language, and in 3.0.0 too). Its list followed the
  overrides as they changed, inside the redraw, and could fail there while the dialog
  was opening or laying out; it now shows a copy of them, set once the dialog has
  drawn, and a closed editor's list follows nothing.
- Booking pages: when the working hours' editors, an event type's hosts dialog or a
  webhook's deliveries cannot be read, the failure now offers Try again, which reads
  them again (the people who could be added as hosts too, while the hosts stay
  editable). It was only shown before, and the dialog had to be closed.
- Support: a request's status, in the list and on the request, is shown in the app's
  language ("In progress", « En cours »), not in the support desk's own word.
- Analytics: the caller sentiment bands keep their colours and patterns in French; a
  band's tone now follows the service's name for it, never its translated label.
- Screens fit large text and narrow windows better: cards take fewer, wider columns
  as the text grows, a day and its buttons share a line while they fit, a dialog's
  button labels wrap instead of being cut, and tab strips show their tab again when
  their page returns.
- Call routing rules: the keys a rule keeps beyond the builder's are named exactly as
  stored (`action, match, target`), not reworded in English.

### Changed

- Checkout and Manage billing open a page only through the service's browser-bound
  hand-off (security sweep S33). The checkout window opens the service's start page,
  hands its `districtai://handoff` answer to the app, and only then asks for the
  checkout or billing link, bound to that answer's nonce; when the app has to use your
  browser instead, the answer comes back through the `districtai:` link. When no
  answer arrives within thirty seconds, Billing now says "Your browser didn't respond to
  District AI in time, so the page wasn't opened. Try again, and let your browser
  open District AI if it asks." instead of opening a link bound to no browser.
- The shared core is district-core-rust 4.0.2, which reads the service's
  `call_ring_cancelled`, binds every hand-off link to a browser, writes the
  dialler's hint with no-break spaces, labels support statuses in both languages,
  names each sentiment band, and offers Try again for the booking pages' dialog reads.
- An exception that would end the app is first written to its trace, with its type,
  HResult, message, stack and inner exceptions (a run started with a scripted scene
  keeps the trace in a file), and the UI tests read a crash's dump for it.

## [3.0.0] - 2026-10-15

### Added

- District AI speaks Canadian French (fr-CA): the app's screens, dialogs and
  notifications, and the words the shared core writes. A computer whose first English or
  French Windows display language is French, in any region (fr-CA, fr-FR, fr-BE, fr-CH),
  gets the app in Canadian French; any other gets English. Dates, times, call lengths,
  prices and numbers read the French way (`15 août 2026`, `1 min 5 s`, `249,00 $ US`).
  Text the service writes, such as AI summaries, stays as it was written. The package
  declares fr-CA, with its description in French.
- Start a new conversation from the Inbox: "New message" picks a recent contact or takes
  a number or address, chooses text message or email (with a subject), and opens the
  conversation once it is sent.
- Manage your workspace's phone numbers: reapply a number's call routing, release a
  number (asked first), and run a paid number lookup (asked first). A new Carrier tab
  shows the carrier accounts, the SIP trunks (and creates one), turns one-time passcodes
  on or off, and files the A2P 10DLC and toll-free registrations. Buying a number stays on
  the web.
- The Microsoft Store build registers for Windows push notifications, so that calls can
  ring and messages arrive while the app is closed. Delivery to a closed app is not
  confirmed yet. The GitHub build rings only while it runs.
- Run your booking pages from the app: every section of the scheduler's administration
  is native, under Booking pages, as in District AI for iPhone.
  - Overview: the booking desk at a glance and what is coming up.
  - Event types: create one, edit its details, turn it on or off or archive it, send
    test emails, choose its hosts and how bookings are routed among them, and edit its
    booking questions. A delete is asked first.
  - Working hours: the weekly hours and the date overrides (a day off or custom hours).
  - Bookings: upcoming, past and cancelled, a page at a time; cancel one with a reason,
    move it to a free time, or change its host, each confirmed in its own dialog.
  - Calendar: the connected calendars, which are checked for conflicts and which one
    receives new bookings, connecting a CalDAV calendar, and disconnecting one (asked
    first). Connecting Google or Microsoft finishes in your browser.
  - Team: the members and where they stand with the scheduler, the teams, their names
    and hosts, and archiving an account once nothing stands in the way. Removals and
    deletes are asked first.
  - Settings: the booking page (business name, logo and banner, links, language), the
    booking assistant, your profile and picture, and your email notifications. Images
    save as soon as they are chosen; removing one is asked first.
  - Developer: API keys (each shown once), connected apps, and webhooks with their
    deliveries and signing secret (shown once). Revoking and deleting are asked first.

### Changed

- The shared core is district-core-rust 4.0.1, which keeps every word it shows in a
  catalog, in English and Canadian French. Every request names the app's language
  (`Accept-Language: fr-CA` or `en`), so what the service writes in an answer is in it,
  and after each sign-in and at start-up the account is told the app's language.
- A carrier account's balance reads as money (`Balance $12.50`, was `Balance 12.50 USD`),
  and a SIP trunk's status by its label (`Active`, was `active`).
- A booking webhook offers the four booking events the web portal offers (created,
  cancelled, rescheduled, reminder). The recording, transcript and notes events are no
  longer offered, since no meeting is recorded; a webhook that already sends one keeps it
  when saved. A delivery whose status this version does not know reads "Other", not the
  stored word.
- Reporting AI-generated content goes through the shared core, so the Windows and Linux
  apps send the same report. The dialog and what the support desk receives are unchanged.
- A call's details word two values as the web portal does: a negative sentiment reads
  "Friction", and a transfer that went through reads "Transferred".
- Booking pages no longer offer "Manage on the web": everything they manage is in the
  app now.

### Fixed

- Buttons inside some lists did nothing when pressed: the call-handling modes, a
  messaging account's Make default, Edit and Remove, a channel's sender, a workflow's
  runs, its on and off switch and "More runs", and Voice Studio's "Use default".

## [2.0.1] - 2026-10-13

### Changed

- The shared core is district-core-rust 3.1.1.

### Fixed

- The Billing page names your plan ("Voice Pro") instead of showing its internal key
  ("VoicePro").

## [2.0.0] - 2026-10-12

### Added

- The window offers every area of District AI: District HQ, Analytics, Workflows, Booking
  pages, Help desk, Support, Meeting rooms, Phone numbers, Billing and Workspace settings
  join Overview, Inbox, Calls, Contacts and Account. Each area is offered only to the
  roles that may use it, and a viewer sees no control that would change anything.
- Inbox, the reply box: reply to a conversation from the app, with text and up to five
  images (JPEG, PNG, GIF or WebP, up to 5 MB each; images only on text-message
  conversations). Ctrl+Enter sends. "Draft a reply with AI" (billed, and it says so)
  writes a suggested reply into the box for you to read and edit before sending, marked
  "AI draft", with Report beside it. An unsent reply is kept and comes back when the
  conversation is opened again. A viewer, or a conversation with no address to reply
  to, gets no box and a line saying why.
- Calls, the live transcript: during a call, a "Live transcript" panel under the call
  strip shows what each side says as it is said, and the full transcript once the call
  ends. It follows new lines while you are at the end and stays put when you scroll up,
  and Narrator reads each finished line once. A call with no live transcript says that
  its transcript is in the call log afterwards.
- Contacts: add a contact (a name with a phone number or an email address), edit one,
  delete one, and block or unblock a caller. "Run research" (billed, and it says so)
  starts the AI research behind a contact's caller profile, and "Clear research" removes
  it. Delete, Block, Unblock and Clear research each ask first.
- The blocked callers list, from Contacts: who is blocked, with the number and when, and
  Unblock, asked first. A viewer reads the contacts and the list and changes nothing.
- District HQ: ask the workspace assistant in plain words. Answers show as formatted text
  (headings, lists, emphasis and links; only web links open, in your browser). A change
  the assistant proposes shows as a card that changes nothing until you press Confirm,
  and Dismiss drops it. Report on any answer. A viewer can ask, but is never offered
  Confirm.
- Analytics: the call figures for the last 7, 30 or 90 days with the change against the
  period before, the calls per day (or per week) as a chart, the call funnel, caller
  sentiment, this month's usage and the last three months' minutes and messages. Each
  chart is read by Narrator as one sentence, and the sentiment bands are told apart by
  pattern as well as colour, so they stay distinct in high contrast.
- Workflows: the workspace's workflows with their triggers and last runs, a switch to
  turn each one on or off, and each workflow's runs, page by page, with what each step
  did or why a run failed. The outbound campaign's card pauses or resumes it, asked
  first (resuming spends call and message credit, and the question says so). The
  campaign's other settings are changed on the web. A viewer reads everything and
  changes nothing.
- Booking pages: where the workspace's booking pages stand, turning them on, checking
  again while they are set up, and "Manage on the web", which opens them in your browser
  already signed in, without the app ever showing the sign-in link.
- Help desk: the queue with a status filter and counts, raising a ticket, a ticket's
  conversation with its customer and status, replying (the page says whether the
  customer was emailed) and changing the status. The desk's settings, including its
  name and its logo (PNG, JPEG or WebP, up to 5 MB, checked before anything is sent).
  A desk that is off offers to turn it on. Not offered to a viewer.
- Support: the workspace's support requests, open and resolved, each one's
  conversation, replying, and "Mark as resolved", asked first, and raising a new
  request. While a request you are writing is unsent, Report on AI content waits and says
  why, so it never replaces your draft. Not offered to a viewer.
- Meeting rooms, audio only: start or join a room by name, mute and unmute, see who is
  in it, copy a guest link for someone to join from the web (it goes to the clipboard and
  is never shown), and leave. Joining waits while a call holds the microphone. The
  Companion joins every room and writes up the minutes. The meetings list, newest first,
  with Rejoin for one still running, and each meeting's record: its minutes, action items
  and whole transcript, with Report on the minutes and on the action items. A viewer
  joins to listen and gets no guest link. The audio is not recorded; the transcript and
  the minutes are kept with the meeting.
- Phone numbers: the workspace's numbers, and a search of the numbers for sale with what
  each can do and its monthly charge as the carrier quotes it. Read only: buying,
  releasing or changing a number is done on the web, which "Open the number marketplace
  on the web" opens for a member who may.
- Billing: the workspace's plan with its minutes, and the account's plans and invoices,
  read only, as District AI for Linux shows them. And, for a member whose role can change
  the plan, choosing a plan (Voice Solo, Starter, Pro or Studio, monthly or annual, with
  an optional promotion code) and managing billing inside the app: a confirmation step
  names Stripe before checkout opens, and the service's own checkout and billing pages
  open in a checkout window of their own, signed in afresh each time through a one-time
  link, in a WebView2 profile that starts empty and is deleted afterwards. A computer
  without the WebView2 runtime opens them in the browser instead, and the page says so.
- Workspace settings: the hub lists the sections your role may open, District Studio's
  first. Leaving a section with changes not saved asks "Discard your changes?" first.
  Integrations, Video and the outbound campaign's settings stay on the web.
- Persona: the receptionist's name, greeting and personality, its language and answer
  length, and Save, which sends only what changed. "Try this receptionist" places a real
  call to the receptionist with the settings on screen, saved or not; it is billed like
  any call, and the dialog says so before anything starts.
- Voice (Voice Studio): the voice engine the receptionist speaks through. Pick a starting
  recipe on the Stable or Latest models, change each part of the signal chain (its
  model, the voice and its tuning, with the advanced settings behind a disclosure), see
  the time to first word and where the call is processed, and save. Nothing on the page
  plays audio or costs anything.
- Call handling: who answers first (the receptionist, the receptionist then your
  devices, or your devices first) and how long your devices ring (5 to 30 seconds), for
  the whole workspace, and "Ring me for calls", your own. A viewer sees what is in force
  and why they are not rung.
- Call routing rules: which callers get which voice and instruction, rule by rule, with
  Add, Remove and Save. Save replaces every rule, so it asks first.
- Transfer directory: who a live caller can be put through to, by name and number, with
  Add, Remove and Save, asked first.
- Skills: what the receptionist may do on a call, a switch per skill, and outside research
  on contacts as a switch of its own.
- Knowledge: the documents the receptionist answers from, with where each stands, adding
  one by title and text (billed by its length, and the form says so) or by reading in a
  plain text file (.txt or .md, up to 1 MB), and deleting one, asked first. Where answers
  come from: your own knowledge base, or a linked support knowledge base, which sends
  callers' questions to Atlassian outside the region and is asked about first. A viewer
  reads the documents and changes nothing.
- Messaging accounts: the carrier accounts the workspace sends from and the default
  sender, each channel's sender (SMS, Voice, WhatsApp), the numbers held for the
  workspace, and the owner's mobile number. Add or edit an account with the carrier's
  keys, check the keys against the carrier before saving, and remove an account, asked
  first (its numbers are released). Keys are typed into password boxes and never shown
  again: editing an account starts with every key box empty, and blank keeps the saved
  key. A viewer reads the accounts and changes nothing.
- Members: who belongs to the workspace and what each role may do. An agency member can
  add a member by email address with a role, change a role and remove a member (asked
  first); adding someone sends no invitation; they get access when they sign in with that
  address. The service refuses a change that would leave no agency member. Agency and
  client members can rename the workspace. Not offered to a viewer.
- Account: "Purchases on this computer", "Sign in every time" (the default) or "Off",
  which hides every purchase action.
- Create an account from the welcome screen: the browser opens the District AI sign-in
  page, which offers to create one, and the new account comes back to the app signed in.
  While it has no workspace, the overview offers the plans, as Billing does: choosing
  one opens checkout, and once the checkout window closes the app looks for the new
  workspace for about half a minute, offering no plans meanwhile so nobody pays twice,
  and opens it without a restart. A workspace that takes longer appears when the
  overview is opened again.
- With both the Microsoft Store copy and the GitHub copy installed, the sign-in page
  holds browser sign-in and account creation and explains why (the browser could hand
  the sign-in back to the other copy), and the window title names which copy this is.
- A new message gives a notification, and pressing it opens the conversation.
- The District icon in the title bar.

### Changed

- The shared core is district-core-rust 3.1.0: 3.1.0 sets up a new account's first
  workspace through checkout, 3.0.0 adds buying in the app (on only in this app), and
  2.0.0 brings the live transcript of a call, the app's platform at sign-in (so the
  sign-in page can offer to create an account), and saving a reply still waiting to be
  saved when the app quits.

### Fixed

- The program file carries the app's version. 1.1.0's said 1.0.0.0.
- The workspace picker in the navigation pane no longer draws over the "District AI"
  title; it sits on its own line below it.

## [1.1.0] - 2026-10-08

### Fixed

- The app carries its own .NET runtime, so it starts on a computer without the .NET Desktop
  Runtime. 1.0.0 needed it installed and did not start without it.

- A `districtai://` link arriving while the app runs, as the browser's sign-in hands
  back, no longer risks closing the app. The link's details were read after the
  short-lived process that delivered it could already have exited, and the failure
  ended the app.

- When Windows announces that the computer is going to sleep or hibernate, District AI
  stops ringing on it first (ending any call under way), and rings on it again when it
  wakes. Before, a sleeping computer could stay listed to ring for up to ten minutes, so a
  caller could wait for a ring nobody heard, and after waking it could take minutes to
  ring again.

### Added

- Keyboard shortcuts in a call, from anywhere in the window: Ctrl+D turns the microphone
  off or on, and Ctrl+Shift+H hangs up. The buttons' tooltips name them.

- Each release also carries the GitHub flavour of the app as an unsigned MSIX, for the
  code-signing application. It is not meant to be installed; the README says what each
  release file is for.

## [1.0.0] - 2026-10-08

The first release of District AI for Windows, for the Microsoft Store.

### Added

- Sign in with an existing District AI account (Google, Microsoft or email) in your own
  browser, so the app never sees your password. The session is kept in Windows
  Credential Manager and resumes when the app starts. Accounts are created on the web.
- The window: Overview, Inbox, Calls, Contacts and Account, with a back button, the
  workspace switcher, the unread count, and banners for notices and live updates.
- Overview: the workspace's figures, its recent calls, and a card that opens the web
  dashboard to finish setting up.
- Inbox, to read: conversations, search, and each conversation's messages and calls.
  Opening a conversation marks it read. Replies are sent from the web dashboard or the
  District AI phone apps.
- Calls: the call log, and each call's details, AI summary, analysis and transcript.
- Contacts, to read: the list and each contact's details and AI caller profile.
- Report on AI-generated content (a call's summary, a contact's profile, a call in a
  conversation): a support request that names the item by its id, with an optional note.
  Members whose role cannot raise support requests report on the web.
- Voice calls: place a call from the dialler or from a call or contact, and answer or
  decline an incoming call from the window or from its notification, with a ringtone.
  A call rings on this computer while the app is running, in the window or in the
  notification area. "Ring on this computer" is on the Account page.
- Account: the app's version, this device's and your user id, the devices signed in to
  your account (sign out one, or all of them), deleting your account on the web, and
  signing out.
- The notification area: closing the window keeps District AI running there, and its
  menu opens the window, signs out or quits.
- Start at sign-in, off until you turn it on.
- `crates/district-ffi`: the boundary the app calls, over district-core-rust 1.2.0, with
  a projection of every screen pinned by JSON snapshots, and the call engine.
- `DistrictAI.Core`: the generated C# bindings and `CoreHost`, tested on Linux and Windows.
- `DistrictAI`: the WinUI 3 app, packaged as an MSIX, with single-instance activation and
  the `districtai` protocol.
- The audio-only libwebrtc the call engine links, built from source without the H.264
  and H.265 codecs or FFmpeg, and published as a release with its digest and build
  provenance (`.github/workflows/libwebrtc-windows.yml`).
- Releases: the Store package, a sideload test package with its certificate, the Windows
  App Certification Kit's report, SHA256SUMS and build provenance attestations.
- The repository: licence, community files and the public hygiene and store-copy checks.
