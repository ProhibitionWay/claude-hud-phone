# The phone app

The app in `android/` shows the conversations of Claude HUD on the PC and uses them. It has no Claude, no login and no history of its own: all of that stays
on the PC. It talks to the **window** of Claude HUD, so that has to be open there (it may be hidden).

## The parts
- `crates/claude-line`: the encrypted line (Noise `XKpsk0`, X25519, ChaCha20-Poly1305, SHA-256). Secure Chat uses it too.
- `crates/claude-looks`: colours and figures of the three looks. PC and phone draw with it.
- `crates/claude-phone`: both as a library for Dart (`phone_start`, `phone_news`, `phone_say`, `phone_free`, `phone_end`, `phone_colors`, `phone_figure`, `phone_drop`).
- `android/lib`: `line.dart` the library, `pc.dart` what is known of the PC, `home.dart` tabs and conversation, `items.dart` one message or step, `around.dart` status,
  questions, bars, `field.dart` the message field, `side.dart` the side panel and the lists, `swipe.dart` the swipes (to the right on the chat: "Working on", "Todos" and "Chats" as tabs; to the left: pictures and
  sounds, one column of small ones with the oldest on top, the tapped one large beside it, nothing loaded in full before the tap), `background.dart` staying connected and notifications, `pages.dart` new tab, search, changes, settings, pairing, `look.dart` the looks.
- On the PC (in Claude HUD): `phone.rs`, `app/phone.rs`, `window/phone.rs`.

## Pairing
The PC shows a code (QR or text): its addresses, its public key and a secret; valid once, for 5 minutes. Both then show a number of 12 digits, made from both
keys. Only after a yes on both sides each keeps the other: the PC with DPAPI, the phone with the Android Keystore. "Remove" on the PC cuts a phone off at once.

The phone tries **the same network, Tailscale, then the relay**, in this order (`Route` in `claude-line`; Tailscale is left out if the phone or the PC is not in it),
and says that the PC can't be reached only when all have failed, with what each said. A line that breaks is called again at once.

A phone can know several PCs and goes from one to the other (side panel, settings); the names are those the PCs tell.

## The network
The phone calls; the PC listens on port 47830, only on its addresses in the home network and in Tailscale, never on a public one. No router has to be opened.
If the owner switches it on, the PC also waits at a relay, a server that joins both and can't read them: `docs/RELAY.md`. Whoever has no key gets no answer. Without the service below Android cuts the line some seconds after the app goes to the background: the app then connects again.

## In the background
`background.dart`, `MainActivity.kt`, `StayService.kt`; the setting is `stay` in `pc.dart`. A foreground service of the type `remoteMessaging` keeps the line; it starts when the app
loses the focus (from the background Android refuses it) and ends when it comes back, is swiped away or its activity ends. After a minute the phone says `see{key:null}`, so only `hub` still
comes. A tab with the sign `asks` is told at once, saved questions only when Claude has stopped for 5 seconds. If no way works, it calls again every 2 minutes.
A sleeping phone has a clock that stands still, so it answers each `ping` of the PC with one of its own (`claude-line`, `serve`). There is no wake lock (owner, 2026-12-29: battery);
if questions come late on a real phone, that is the next thing to try. Tried in the emulator, also with Doze forced; an emulator does not stop its processor, though.

## The messages (JSON)
PC to phone, only what has changed: `hello{address}`, `hub{set:{tabs[{key,name,sign,admin,chat,questions,chats?[{at,on,title,sign,questions}]}],news[{number,title,text}],look,version,pc,address,global:null|{new}}}`, `tab{key,set}`,
`items{first,from,list}`, `live{add?,text,thinking}`, `back{text,pictures}`, `closed{key}`, `answer{n,v|error}`.

Phone to PC, `{"n","do","key",…}`, each gets an `answer`: see, projects, open, chat, close{sure}, say{text,pictures}, stop, go_on, answer{id,value,reason,answers}, new_chat, new_tab, end_chat{at,sure},
resume, unpark, model, effort, mode, auto, detail{value}, settings{look}, set{id,value}, agents{on}, send_now, take_back, stop_task, ask_idle (an `answer` whose id is `later:<question>` answers one for later before it is asked), timed{text,when|idle}, timed_now, timed_drop, timed_up, timed_down,
work (answers `{tasks[{text,done}],now,steps,asking}`, asked only while the "Working on" tab is open), compact, global{mark,more}, global_join{name}, global_say{text,post?}, global_react{post,emoji}, global_vote{post}, todo{group,title,line,tidy,quick}, todo_make{over}, cleanup, rewind{item}, rewind_choose, earlier, more{what,item,nth,small}, files, assets, diff, search{text,all}, upload{name,data}.

`more` with `small`: a picture as a thumbnail (400 pixels, some kilobytes; `claude_media::thumbnail`). The app shows only these in the conversation and gets the whole picture after a tap.
A video Claude has sent: `more{what:file,small}` gives a frame of it as a thumbnail, and `more{what:file,from}` gives `{size,data}`, 2 MB from that place on.
The app (`video.dart`) collects the pieces in its cache, only the watched video stays, 500 MB at most, and `VideoScreen.kt` plays it.
No field of a request may be called `n` or `do`: up to app v0.5.0 the place of a picture was sent as `n`, over the number of the request, so its answer found nobody.

Global Chat (`docs/GLOBAL-CHAT.md`): `global` answers `{name,state,tone,mark,posts?,earlier?}` and marks the chat as seen;
`posts[{post,name,mine,made,edited,text,reactions[{emoji,count,own}],votes,voted}]` only when `mark` is another one than the
phone's, the last 60 and 60 more with each `more`. `global_say` with `post` edits that message, with an empty `text` deletes it.

Times (`since`) are Unix seconds of the PC.

## Settings of a project
"Project settings" in the side panel. `settings` answers with `{reading,groups:[{title,about,rows:[{id,name,about,value,choices}|{id,name,about,text,hint}]}]}`, `set` changes one and
answers the same; an empty value is "App default". All names come from the PC (`app/phone/choices.rs`), so a new setting needs no new app. `reading`: the PC still asks Claude for the
skills; the app asks again each second. Left out on purpose: admin rights, permission rules, MCP servers (they give Claude more power), Remote Control.

## What a phone can never do
Switch on admin rights, change permission rules or MCP servers. Commands behind `!`, "Always allow", a permission mode that asks less than the present one, open a folder that is not in the list of projects, read a file by its
path, terminal screens, forms of MCP servers. The PC refuses these, whatever the app says. AC-AutoPilot is the exception (owner OmicronVega,
2026-12-31): a phone may switch it on, and the app asks "Are you sure?" first; that is the app's question, the PC takes the request without it. The PC writes a list of what each phone has done (`phones.log`).

## Updates
`update.dart`, `Updates.kt`. As on the PC: while the app is in front it asks GitHub for the newest release of `claude-hud-phone`, every 10 minutes at first (Settings, VERSION: 2 minutes to only at the start), and shows a bar if it is newer than
`VERSION` of the build, with "Get it now!", "What is new (GitHub)" and "Hide until the next one". The two arrows at the top of the side panel look at once and get what they find. On the tap the PC checks it first (below). Only then it downloads that APK, checks size and SHA-256 as GitHub lists them, and hands it to Android, which asks the owner and refuses another
signing key. The first time the owner also has to allow the app to install apps. Switched off under Settings, VERSION. A build without a version never looks.

**The check (owner OmicronVega, 2026-12-30: the same as before a new Claude HUD).** No new version is installed before a locked Claude (Sonnet, no tools) on the
connected PC has read everything that changed in the published sources since the version on the phone (`review/phone.rs`, `check_update`). It gives back the
SHA-256 of the one file that may be installed. A no, or a PC that can't be reached or has no git, means no update. It reads the source only: that the published
APK was built from it is not checked. And it is the app's own rule: a file installed by hand goes past it. Needs Claude HUD with `check_update` on the PC.

## Build
`pwsh -File tools/phone.ps1 -Apk` (`-All` also for the emulator). Needs Rust with the target `aarch64-linux-android`, Flutter, the Android SDK and its NDK 28.2.13676358.
Tests: `cargo test -p claude-line -p claude-looks -p claude-phone`; then `cargo build -p claude-phone` and `flutter test` in `android/`.
On Windows the app is built from a drive letter of its own (`subst`), as Dart writes the folder into it.

**The key:** `Keys\claude-hud-phone` in the user's folder of the owner's PC (`key.properties` and the `.p12`). It is in no repository. Without it an installed app can't be
updated, so it needs a backup.

## Try
In a debug build of Claude HUD the environment variable `CLAUDE_HUD_PHONE_TRY=<file>` switches the page on, listens only on this PC, under the address by which
the Android emulator finds it (10.0.2.2), and writes the code into that file. Start it with `--home <empty folder>`. The emulator without a window needs `-gpu host`:
with `swiftshader_indirect` it ended by itself, twice (2026-12-28).

## Publish
`pwsh -File tools/phone-publish.ps1` (from the repository of Claude HUD; `-DryRun` only builds and checks) puts the sources and the signed APK on
https://github.com/ProhibitionWay/claude-hud-phone. Raise `version` in `android/pubspec.yaml` first, both numbers (`0.1.1+2`). It stops if somebody has
changed something there: take that over into this repository, then `-Taken`.
