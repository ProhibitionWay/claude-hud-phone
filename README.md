# Claude HUD for Android

Your conversations with Claude Code, from your PC, on your phone. The app shows what [Claude HUD](https://github.com/ProhibitionWay/claude-hud) on your Windows PC shows,
in the same three looks: read along live, write, answer questions and permission requests, start chats with or without a project, see changes, the usage bars,
the TODO list and timed messages.

Claude, your projects and your login stay on the PC. So **the PC has to be on, with Claude HUD open** (minimized is fine). Unofficial; not made by Anthropic.

## Install

1. **On the PC:** Claude HUD v0.84.0 or newer. In it: **Settings > Phone > Let my phone connect**. If Windows asks about the network, allow private networks.
2. **On the phone** (Android 9 or newer, 64-bit): open the [newest release](https://github.com/ProhibitionWay/claude-hud-phone/releases/latest) and download the `.apk` file. Open it;
   Android asks once whether your browser may install apps: allow it, then "Install". Play Protect may say that it does not know the app.
3. **Add the phone:** on the PC press **Add a phone**; in the app **Scan the code**. Compare the number on both screens and say yes on both.

At home both have to be in the same network. On the way it works with [Tailscale](https://tailscale.com) (free) on the PC and the phone, signed in to the same account.
Nothing has to be opened in the router. Claude HUD versions after v0.87.0 can also use a relay, a server that joins both
(**Settings > Phone > From everywhere**): then the phone needs no Tailscale.

**Several PCs:** in the app **Settings > Add another PC**. Tap a name in the side panel or in the settings to go over to that PC.

**Update:** install the newer `.apk` over the old one; the phone stays added.

## Safety

- Nothing on the PC listens until you switch it on, and only phones you have added get an answer. All traffic is encrypted between phone and PC. No server is between,
  unless you switch on the relay; it passes the traffic on and can't read it.
- The app asks for your fingerprint or PIN when it opens.
- From the phone you can allow a step once, never "always", and never switch Claude to a mode in which it asks less.
- Phone lost? On the PC: **Settings > Phone > Remove**.

## Not in the app

Terminal screens, plugins and sign-in, admin rights, notifications. The app shows what is there when you open it.

## For developers

How it works and how it is built: [docs/PHONE.md](docs/PHONE.md). This repository is published from the one of Claude HUD, where the app and its PC side are made together.
Changes that are made here are taken over there before the next version.
