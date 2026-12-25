# Cross-Device Handoff: Project Description Document

*Tablet (Xiaomi Pad 8) to laptop (Fedora Linux). Draft v1, 25 December 2026.*

## 1. Overview

While using a tablet, it is common to find something (a web page, a PDF, a YouTube video) that is better viewed on a laptop. Today that means opening the same thing again on the laptop from scratch. This project builds a lightweight handoff system: the user performs a gesture (or uses the Share menu) on the tablet, and whatever they were looking at opens on the laptop, in the right application.

This is not screen sharing. The system transfers the *thing itself*, not pixels:

- A browser link opens in the laptop’s browser.
- A PDF is transferred as a file and opens in the laptop’s PDF viewer.
- A YouTube video opens in the laptop’s browser, ideally at the same timestamp.

A helpful analogy for the whole system is a courier service. Something on the tablet is noticed, packed into a parcel, addressed, delivered across the home network, and unpacked by a receptionist on the laptop who hands it to the right person (application).

## 2. Goals and Non-Goals

### Goals

- One quick action on the tablet sends the current link, PDF or YouTube video to the laptop.
- The laptop opens it automatically in the correct application.
- Both sides run as lightweight background programs with no noticeable CPU or memory cost.
- Transfers are authenticated and encrypted, so only the paired tablet can send things to the laptop.
- The design is extendible: adding a new content type (images, documents, maps and so on) should mean adding a new handler, not redesigning the system.

### Non-Goals (for now)

- Screen mirroring or remote control.
- Laptop-to-tablet transfer (can be added later).
- Syncing over the internet. v1 works on the same local Wi-Fi network only.
- Support for devices other than the Xiaomi Pad 8 and one Fedora laptop.
- Rooting the tablet or modifying the system.

## 3. Target Environment

| Item | Detail |
| --- | --- |
| Tablet | Xiaomi Pad 8 |
| Tablet OS | HyperOS 3.0.303, based on Android 16 |
| Laptop | Fedora Linux (Wayland/GNOME assumed, to be confirmed) |
| Network | Home Wi-Fi, both devices on the same network |
| Tablet language | Kotlin |
| Laptop language | Rust |

**Note on OS updates:** HyperOS 4, which is based on Android 17, has begun rolling out to the Pad 8 series. If the tablet is updated, Android 17 adds a local-network permission that apps targeting that version must request. This is not a concern on Android 16 but should be revisited after any update.

## 4. Feasibility: What Android Allows

The transfer itself is the easy part. The hard part is that Android does not let one app see what another app is showing. It is like a courier who is not allowed inside your house: you must hand the parcel over at the door.

| Content | Best method | Difficulty |
| --- | --- | --- |
| Browser link | Accessibility service reads Chrome’s address bar, or the Share menu supplies the link directly | Medium. Reading the address bar is fragile, because Chrome’s layout can change. |
| YouTube video | Share menu supplies the link. The YouTube app does not show its link on screen. | Medium. The Share route is reliable; screen-reading is not. |
| PDF | The viewer app hands the file over through Share or “Open with” | Higher. Another app’s file cannot simply be grabbed without that handover. |
| Gesture | A thin swipe handle drawn at the screen edge using overlay permission | Medium. A normal app cannot detect swipes across the whole screen. |

**Key design decision:** Build the Share menu version first (Share, then “Send to laptop”). It is reliable for all three content types. Add the gesture afterwards as a convenience layer on top, using the edge handle. Where the gesture cannot read the content (YouTube, PDFs), it can prompt the user to use the Share route.

## 5. System Architecture

The system has two programs and one shared agreement.

### 5.1 Tablet app (Kotlin)

- **Share target:** appears in the Android share sheet as “Send to laptop” and receives links and files.
- **Edge swipe handle:** a small overlay strip at the screen edge that detects the handoff gesture.
- **Screen reader (accessibility service):** reads the current Chrome address bar when the gesture is used on a web page.
- **Sender:** packages the content using the message format and transmits it to the laptop.
- **Discovery client:** finds the laptop on the network automatically.
- **Foreground service:** keeps the app alive in the background, shown as a small notification.

### 5.2 Laptop receiver (Rust)

- **Network listener:** accepts connections from the tablet.
- **Authenticator:** rejects anything from unpaired devices.
- **Dispatcher:** reads the content type and passes the item to the right handler.
- **Handlers:** one each for links, PDFs and YouTube. Each opens the item with the system’s default application.
- **Discovery announcer:** tells the network “the laptop receiver is here”.
- **System service:** runs automatically at login and restarts if it crashes.

### 5.3 The message format (the contract)

This is the shipping label that both programs agree on, and it should be designed first. Each message carries:

- A **version** number, so the format can change safely later.
- A **type**: link, PDF or YouTube (extendible).
- The **content**: the URL, or the file’s name and size followed by the file data.
- Optional **extras**, such as the YouTube timestamp.

Adding a new content type later means defining a new type value and a new handler on the laptop. The rest of the system stays unchanged.

### 5.4 Flow of a handoff

1. The user performs the gesture or taps Share on the tablet.
2. The tablet app identifies the content (a link, or a PDF handed over through Share).
3. The app finds the laptop on the network.
4. It opens an encrypted, authenticated connection and sends the message.
5. The laptop verifies the sender, reads the type and passes it to the matching handler.
6. The handler opens the item with the default application. For a PDF, the file is first saved to a temporary location.

## 6. Technical Concepts to Learn

### 6.1 Android (tablet side)

- **App fundamentals, activities and lifecycle:** like a shop’s opening, break and closing routine. Android decides when your app is running or paused, and you must respond properly.
- **Intents and the share sheet:** the way apps pass things to each other, like a note handed across a counter.
- **Content URIs:** a cloakroom ticket that grants access to a file without revealing where it is stored. Needed for receiving PDFs.
- **Foreground services:** a night guard with a visible badge. They allow background work, but must show a notification.
- **Accessibility services:** a master key that allows reading the screen. Powerful and tightly controlled, so it should be used narrowly.
- **Overlay permission:** lets the app draw the edge handle above other apps.
- **HyperOS background limits:** Xiaomi’s system aggressively stops background apps, like an office that switches off lights in “empty” rooms. The app needs battery set to “No restrictions” and autostart enabled.
- **Restricted settings:** apps installed outside the Play Store may need extra approval before the accessibility service can be enabled.

### 6.2 Networking

- **IP addresses and ports:** the building address and the flat number.
- **Service discovery (mDNS):** the tablet shouting “who’s here?” across the Wi-Fi and the laptop answering. It removes the need to type an IP address.
- **TCP, HTTP and WebSockets:** delivery methods. HTTP is posting a parcel. A WebSocket is keeping a phone line open.
- **File streaming:** sending a large PDF in pieces, like moving a library box by box, with a checksum to confirm nothing was lost.

### 6.3 Security

- **Pairing:** a one-time secret handshake after which the laptop trusts the tablet.
- **TLS encryption:** a sealed envelope instead of a postcard, so other devices on the Wi-Fi cannot read the contents.
- **Input validation:** checking every parcel before opening it. Without this, anyone on the network could make the laptop open harmful links or files.

### 6.4 Linux (laptop side)

- **systemd user services:** start the receiver at login and restart it if it fails.
- **`xdg-open` and MIME types:** the receptionist that decides which application opens which kind of item.
- **firewalld:** the doorman. The chosen port may need to be allowed.
- **Wayland and D-Bus:** affect notifications and window focus. A newly opened tab might not jump to the front, so this needs testing.

### 6.5 Rust

- Ownership and borrowing, like lending a library book with strict rules about who may write in it.
- Enums, pattern matching, error handling and traits.
- Async programming with Tokio: one waiter serving many tables instead of one waiter per table.
- Libraries to explore: `axum` (server), `serde` (message format), `rustls` (encryption), `mdns-sd` (discovery), `tracing` (logging).

### 6.6 Kotlin

- Kotlin language basics, then Android development with Jetpack Compose for any screens.
- Coroutines for background work.
- OkHttp for network requests.
- `NsdManager` for discovery on Android.

## 7. Language Choices and Performance

**Tablet: Kotlin.** Android’s share sheet, services and permissions are designed around Kotlin and Java, and are far easier to use from Kotlin.

**Laptop: Rust.** It produces a single, fast program with very low idle memory use and no runtime to install. It is harder to learn than Python or Go, but it suits a small always-running background program well.

In practice, performance depends more on design than language. The programs should wait for events instead of repeatedly checking, and files should be streamed instead of loaded entirely into memory. Done this way, neither device should notice the cost.

**Optional later:** UniFFI can let Kotlin call Rust code, which is useful for sharing logic across more devices. It is deliberately left out of v1, since it adds complexity before the basics work.

## 8. Testing Strategy

Use the **real tablet**, connected over USB or wireless debugging. The Android Studio emulator is fine for screens and basic logic, but it cannot reproduce HyperOS’s background limits or the feel of the gesture, and local network discovery behaves differently inside it.

Tests to run:

- Each content type end to end: Chrome link, YouTube link, PDF.
- Behaviour after tablet sleep, laptop sleep, reboot and Wi-Fi changes.
- Rejection of unpaired devices.
- Large PDFs, to confirm memory use stays low.
- Laptop behaviour with the browser already open and not open.

A normal app needs no root access and can be uninstalled cleanly, so experimenting on the real tablet is low risk.

## 9. Existing Alternatives

**KDE Connect** already supports sending links and files from Android to Linux and works on Fedora. It should be tried first. It shows what the Share-based approach looks like in practice and sets a benchmark. This project goes further by adding the gesture, reading what is on screen and tailoring the behaviour for YouTube timestamps and PDFs.

## 10. Roadmap (about 16 weeks at 8 to 10 hours per week)

### Phase 1: Rust basics (weeks 1 to 3)

Read *The Rust Programming Language* alongside the Rustlings exercises. Focus on ownership, enums, error handling and traits.

**Milestone:** a command-line tool that takes a link or file path and opens it using `xdg-open`.

### Phase 2: Laptop receiver (weeks 4 to 6)

Learn Tokio, `axum` and `serde`. Write the message format down first.

**Milestone:** a test request sent from another device makes a link open on the laptop.

### Phase 3: Kotlin and Android (weeks 7 to 9)

Work through Kotlin Koans and Google’s Android Basics with Compose course, skipping what is not needed. Learn coroutines and OkHttp.

**Milestone:** Share, then “Send to laptop”, works for Chrome and YouTube links using a typed-in IP address. This is the first genuinely useful version.

### Phase 4: PDFs, discovery and security (weeks 10 to 12)

Add streaming file transfer, automatic discovery (`mdns-sd` on Rust, `NsdManager` on Android), pairing and TLS with `rustls`.

**Milestone:** a shared PDF arrives intact and opens, and the laptop rejects unpaired devices. Do not use this on shared Wi-Fi before this phase is finished.

### Phase 5: Gesture (weeks 13 to 15)

Build the edge handle with overlay permission, then add the accessibility service to read Chrome’s address bar. Keep the Share route for YouTube and PDFs.

**Milestone:** swiping the handle on a Chrome page opens it on the laptop.

### Phase 6: Make it dependable (week 16 onwards)

Run the receiver as a systemd user service, add logging with `tracing`, set battery and autostart options on the tablet, and test across sleep, reboot and network changes.

**Milestone:** the system works day after day without manual restarts.

## 11. Risks and Mitigations

| Risk | Mitigation |
| --- | --- |
| HyperOS stops the background service | Set battery to “No restrictions”, enable autostart, and use a foreground service with a notification. |
| Chrome’s layout changes and address-bar reading breaks | Keep the Share route as a dependable fallback. |
| PDFs cannot be read straight from another app | Rely on the Share or “Open with” handover. |
| YouTube link is not visible on screen | Use Share. Optionally read the playing title and position as extras. |
| Anyone on the Wi-Fi could send content to the laptop | Pairing, TLS and strict validation before opening anything. |
| Laptop window does not come to the front on Wayland | Test early and adjust how the handlers open items. |
| Accessibility service blocked for apps installed outside the Play Store | Allow restricted settings, or install via a debugging connection. |
| OS update changes permissions (for example local network access on Android 17) | Retest after updates and request the new permission if required. |
| Learning two languages at once is slow | Ship the laptop side first, then the tablet side, with a working milestone at each phase. |

## 12. Future Extensions

- Laptop-to-tablet transfer.
- More content types: images, documents, maps, shopping pages.
- Sending the YouTube timestamp and resuming playback at the same point.
- More paired devices, such as a phone.
- Shared Rust logic across platforms using UniFFI.
- Optional clipboard sync.

## 13. Glossary

- **Intent:** Android’s way of passing a request or content from one app to another.
- **Content URI:** a reference that grants temporary access to a file owned by another app.
- **Foreground service:** a background task that shows a persistent notification so Android keeps it alive.
- **Accessibility service:** a privileged component that can read on-screen content.
- **mDNS:** a way for devices to announce and find each other on a local network without a central server.
- **TLS:** the encryption used to protect data in transit.
- **MIME type:** a label describing what kind of file something is.
- **systemd:** Linux’s system for starting and supervising background programs.
- **Tokio:** Rust’s library for asynchronous programming.
- **UniFFI:** a tool that lets Kotlin call Rust code.

## 14. Summary of Key Decisions

- Rust on the laptop, Kotlin on the tablet.
- Share menu first, gesture second.
- Real tablet for testing, not an emulator.
- Local Wi-Fi only, with pairing and encryption from the start.
- A single versioned message format that makes new content types easy to add.
- Try KDE Connect first as a benchmark.
