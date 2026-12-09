# <img src="assets/icon.png" alt="" width="48" align="center"> Skynr Keep

[![Build](https://img.shields.io/github/actions/workflow/status/skynrlabs/SkynrKeep/build.yml?branch=main&style=flat-square&label=build)](https://github.com/skynrlabs/SkynrKeep/actions/workflows/build.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=flat-square)](LICENSE)
![Price](https://img.shields.io/badge/price-free_forever-2EA44F?style=flat-square)
![Version](https://img.shields.io/badge/version-1.0.1-34C4B0?style=flat-square)
![Platform](https://img.shields.io/badge/platform-Windows-0078D6?style=flat-square&logo=windows&logoColor=white)
![Built with Rust](https://img.shields.io/badge/built_with-Rust-B7410E?style=flat-square&logo=rust&logoColor=white)
![No cloud](https://img.shields.io/badge/cloud-none-555555?style=flat-square)
![Encryption](https://img.shields.io/badge/encryption-Argon2id_%2B_XChaCha20-8B5CF6?style=flat-square)

> A free, encrypted handover kit for the people you trust.  
> Your accounts, logins and what to do with each one, in one locked file, so your family can carry on if something happens to you.

![Skynr Keep: an account with the accounts that depend on it](docs/gmail.png)

**Download:** [Latest release](https://github.com/skynrlabs/SkynrKeep/releases/latest) &nbsp;·&nbsp; [Build from source](#build) &nbsp;·&nbsp; [Report a bug](https://github.com/skynrlabs/SkynrKeep/issues) &nbsp;·&nbsp; [More from Skynr Labs](https://skynrlabs.com)

---

## What Is Skynr Keep?

Skynr Keep is a small desktop app that writes down your digital life for someone else. Every account gets a card: what it's for, how to sign in, how 2FA and recovery work, what it costs, and the one thing that matters most to the person reading it later: **what to do with it**.

Keep it running. Transfer it. Cancel it. Close it. Archive it and walk away.

It's one `.exe` and one vault file, side by side. No installer, no account, no cloud, no internet. Put both on a USB stick, tell your family where it is, and you're done.

---

## 💬 Why Skynr Keep?

If something happened to you tomorrow, would anyone know which email unlocks everything else? Which subscriptions to cancel? That the domain renews in March, and if it lapses the website and the app privacy pages go down with it?

Password managers are great at storing passwords. They're not great at explaining to a grieving family member *why* an account exists and what to do about it. Skynr Keep was built for indie developers, whose apps, store accounts and domains would otherwise quietly disappear, but it works for anyone with a digital life.

---

## ✨ Features

- 📋 **Instructions page**: first steps, who to call for technical help, and when the vault was last updated. Edits save when you click **Save**, so nothing half-typed slips in
- 🗂️ **Every account on its own card**: what it's for, login, password, 2FA and recovery notes, cost and notes, grouped by category
- 🎯 **What to do, in colour**: *Keep running*, *Transfer*, *Cancel*, *Close account* or *Archive only*, so the reader knows the plan at a glance
- 🔗 **Linked accounts**: "GitHub signs in with Gmail" becomes a link both ways. Each account shows what it depends on and what depends on it, so it's obvious which account to get into first
- 💸 **Costs up front**: see what each account bills, so the money leaks are easy to stop
- 📎 **Copy and reveal**: copy logins and passwords with one click; passwords stay hidden until you press **Show**
- 🔍 **Search**: find an account by name, category, what it's for, login or notes
- 🧾 **Starter list**: begin with common accounts (email, bank, phone, subscriptions, developer accounts) and fill in the blanks, or pre-fill your own from a file
- 🔒 **Locks itself** after 10 minutes without use
- 💾 **Backup on every save**: the previous version is kept as `skynr-keep.vault.bak`
- 🛟 **Damage-proof**: if the vault file is ever damaged, Skynr Keep sets it and its backup aside instead of writing over them, and tells you how to get them back
- 🌙 **Easy on the eyes**: a calm dark theme with large, readable text

---

## 🔐 How It Keeps Things Safe

- Everything is encrypted with one master password. The vault file holds no readable account names, logins or passwords.
- The key comes from your master password with **Argon2id** (64 MiB of memory, 3 passes), which makes guessing slow and expensive. The data is sealed with **XChaCha20-Poly1305**, so any change to the file is detected.
- No cloud, no account, no network access. The vault is a single file, `skynr-keep.vault`, next to the program.
- The only readable part of the file is the optional password hint you choose.

> [!WARNING]
> **There is no password reset.** If the master password is lost, nobody can open the vault, not even us. Make sure the person it's for knows the password, or where to find it.

Skynr Keep isn't a replacement for a full password manager like Bitwarden or 1Password. It's a handover kit: one file that explains your digital life to someone else.

---

## 📸 Screenshots

<table>
<tr><td width="50%"><img src="docs/instructions.png" alt="The Instructions page"><br><sub>The Instructions page: first steps and who to call</sub></td><td width="50%"><img src="docs/github.png" alt="An account card"><br><sub>An account card, with what to do and what it's linked to</sub></td></tr>
<tr><td width="50%"><img src="docs/form.png" alt="Editing an account"><br><sub>Editing an account and picking its linked accounts</sub></td><td width="50%"><img src="docs/unlock.png" alt="The lock screen"><br><sub>Locked, with your password hint</sub></td></tr>
</table>

---

## 🚀 Getting Started

1. Download `skynr-keep.exe` from the [latest release](https://github.com/skynrlabs/SkynrKeep/releases/latest). There's nothing to install.
2. Put it in its own folder (or on a USB stick) and double-click it.
3. Set up your vault: your name, who it's for, a master password and an optional hint. Tick **Start with a list of common accounts** for a head start.
4. Fill in the **Instructions** page and click **Save**.
5. Add and edit accounts on the **Accounts** tab. Each one saves when you click **Save**.
6. Keep `skynr-keep.exe` and `skynr-keep.vault` together, and tell the person it's for where they are.

> [!NOTE]
> Windows may show a SmartScreen warning the first time, because the app isn't code-signed. Click **More info → Run anyway**.

![Setting up a vault](docs/setup.png)

---

<a id="build"></a>

## 🛠️ Building from Source

You need [Rust](https://rustup.rs) (stable). Windows is the main platform; Mac and Linux build from source too.

```sh
git clone https://github.com/skynrlabs/SkynrKeep.git
cd SkynrKeep
cargo build --release
```

The program is at `target/release/skynr-keep` (`skynr-keep.exe` on Windows).

Before sending a pull request, run the same checks as CI:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

### Pre-filling a vault from a file

To start a new vault with your own accounts already listed, put a `skynr-keep-starter.json` file next to the program before the first run. Setup picks it up and adds its accounts. Keep it to names and accounts, and type the passwords into the app:

```json
{
  "start": { "owner_name": "Sam", "for_name": "Alex" },
  "accounts": [
    { "id": 1, "category": "Email", "service": "Gmail", "purpose": "Main email", "login": "sam@example.com" },
    { "id": 2, "category": "Developer", "service": "GitHub", "purpose": "Source code", "linked": [1] }
  ]
}
```

`linked` lists the `id`s of accounts this one depends on. Delete the starter file once your vault is set up. It isn't encrypted.

---

## 🧱 Built With

- 🎨 [egui / eframe](https://github.com/emilk/egui) for the window, with an OpenGL-first start-up that falls back to the other renderer if a graphics driver crashes
- 🔑 [RustCrypto](https://github.com/RustCrypto): `argon2` and `chacha20poly1305`
- 📦 [serde](https://serde.rs) for the vault format

---

## 📄 License

[MIT](LICENSE) © Skynr Labs. Free to use, share and change. Provided as is, with no warranty.

<p align="center"><sub>Made by <a href="https://skynrlabs.com">Skynr Labs</a></sub></p>
