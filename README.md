# TabSweep

**Swipe on the tablet. Continue on the laptop.**

TabSweep hands whatever you are looking at on an Android tablet to your Linux laptop, over your own Wi-Fi. It sends the thing itself, not a picture of your screen: links and YouTube videos open in your default browser, and PDFs arrive as real files.

> **Status: early development.** The laptop command that opens links and PDFs comes first. The network receiver and the tablet app are not built yet, so nothing travels between devices today.

## How it will work

```mermaid
flowchart LR
    A[Swipe or Share] --> B[Tablet app<br/>Kotlin]
    B -->|HTTPS over local Wi-Fi| C[Laptop service<br/>Rust]
    C --> D[Default browser]
    C --> E[Save window, then PDF app]
```

- **Two programs, one contract.** The apps share only a small, versioned message format, so either side can change without the other.
- **Private by design.** Devices pair once by QR code. After that, the laptop accepts only your tablet, and nothing passes through a cloud service.
- **No surprises.** If the laptop is unreachable, the tablet says so and drops the item. Nothing is queued to pop open later.
- **Replaceable parts.** Browsers, content types and desktop integration each sit behind a small interface.

## Roadmap

1. **Opener:** open a link or PDF from the command line *(in progress)*
2. **Receiver:** accept a link over the network
3. **Share:** send links and YouTube videos from the tablet's Share menu
4. **Pairing and HTTPS:** refuse every device except the paired tablet
5. **PDFs:** stream files, verify checksums, show the save window
6. **Discovery:** find the laptop without typing an address
7. **Swipe:** Brave and Chrome first, then YouTube and PDF apps
8. **Daily use:** start at login and survive sleep, reboots and Wi-Fi changes

Version 1 targets a Xiaomi Pad 8 (HyperOS 3) and Fedora 44 with GNOME 50. Other devices may work, but are not tested.
