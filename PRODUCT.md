# Product

<!-- impeccable:product-schema 1 -->

## Platform

adaptive

One product that speaks each platform's design language: WinUI 3 on Windows, Jetpack Compose (Material 3) on Android, then SwiftUI on macOS and iOS. A shared engine keeps behaviour identical. The surfaces stay native.

## Users

A broad audience, with privacy first:

- **Knowledge workers** who write all day (email, chat, docs) and would rather speak than type, on a laptop and a phone.
- **Privacy-minded power users** and open-source users who want speech on the device and their own choice of cleanup model.
- **People for whom typing is slow or painful** (RSI, motor or visual impairment), who need large targets and full screen-reader support.

The job: put spoken words into the field they are already writing in, without leaving that app.

## Product Purpose

Push-to-talk dictation. Hold a hotkey (Windows) or the floating button (Android), speak, release, and the text lands in the focused field. Success means the take feels instant, the text is right, and nothing about the user's audio or screen leaves the device unless they chose that.

## Positioning

J.O.T sits among on-device, open-source dictation tools (OpenWhispr, OpenVoiceFlow) and paid cloud ones (Wispr Flow, Typeless). The user does not need one unique claim. J.O.T stands on three things together: it is private by construction, it is open (AGPL-3.0), and the surface is fast and stays small. Never claim to be the only private or the only open option.

## Operating Context

- Used mid-task, inside other apps. The dictation surface (the pill) appears over someone else's UI for a few seconds at a time and must not steal focus or hide the caret.
- Windows: global hotkey (F8 today), WASAPI capture, a WinUI pill, and a separate Library window.
- Android: an accessibility-overlay floating button that shows only while a text field is focused. A disclosure screen comes before the service can be turned on.
- The Library (history, dictionary, snippets, per-app style, meetings, settings) is a separate window or app. It is not part of the dictation surface.
- Meetings are a separate, explicit recording mode with a visible recording state the whole time.

## Capabilities and Constraints

- Take phases: idle, listening, transcribing, resolving, delivering. Surface states: Idle, Listening (partials), Holding (text kept for Copy), HeardNothing.
- Errors the surface must show: microphone denied (link to settings), empty transcript, speech model missing (first-launch download), insert failed (Copy), Android service off (reopen the disclosure), cleanup skipped (failed, timed out, or unavailable), and a new take cancelling the current one.
- Cleanup is optional and receives text, never audio: local, cloud preset, self-hosted, enterprise, or bring-your-own-key. It is off until chosen.
- History is written only after insert or explicit Copy. A cancelled or empty take is never stored.
- Out of the first build: accounts, sync, analytics, a shared cross-platform widget toolkit, and an iOS overlay over other apps.
- Name: on screen it is **J.O.T**. Code and packages use `jot`.

## Brand Commitments

- On-screen name "J.O.T". No logo exists yet.
- Voice: plain, short, literal sentences that state what happens ("Heard nothing", "Allow the microphone in J.O.T", "It does not read what is already on the screen"). No hype, no exclamation marks.
- The user asked to evolve OpenVoiceFlow's design language (`d:\Projects\J.O.T\native\Sources\OpenVoiceFlow\DesignTokens.swift`) with Wispr Flow and Typeless as category references, aiming for a better palette and finish. Their marks and exact visuals are not to be copied.

## Evidence on Hand

- Product contract: `docs/SPEC.md`, `docs/ARCHITECTURE.md`, `docs/PRIVACY.md`, `docs/THREAT_MODEL.md`.
- Predecessor design tokens and HUD behaviour: the OpenVoiceFlow `DesignTokens.swift` and `HUDController.swift`.
- No testimonials, user counts, benchmarks or press exist. Do not invent any.

## Product Principles

1. **The surface answers on press.** The listening state is visible before any text exists, and motion starts from the current value so a second press can interrupt it.
2. **Small and out of the way.** The pill is a receipt, not a banner. It never steals focus or covers the insertion point.
3. **Privacy is shown, not claimed.** Every place data could leave the device says so in plain words, at the moment of choice.
4. **Never lose words.** If insert fails, the text stays with Copy. Nothing is stored that wasn't delivered.
5. **Native on each platform.** The same states and rules, drawn in each OS's own idiom.

## Accessibility & Inclusion

WCAG 2.2 AA contrast in light and dark. Touch targets ≥ 48dp on Android. Every pill state has a screen-reader announcement (TalkBack, Narrator). Reduced-motion is respected. Push-to-talk works without fine pointer control.
