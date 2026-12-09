<p align="center">
  <img src="assets/icon.png" width="96" alt="Skynr Keep icon">
</p>

<h1 align="center">Skynr Keep</h1>

<p align="center">
  A free, encrypted handover kit for the people you trust.<br>
  List your accounts, logins and what to do with each one, so your family can carry on if something happens to you.
</p>

---

## What it is

Skynr Keep is a small desktop app that keeps a list of your accounts in one locked file:

- **What each account is for**, the login, the password and any 2FA or recovery notes
- **What to do with it**: keep it running, transfer it, cancel it, close it, or archive it
- **What it costs**, so the bills that need cancelling are easy to find
- **Linked accounts**, such as "GitHub signs in with my Gmail", so it's clear which account to get into first
- **An Instructions page** with first steps and who to call for help

It was built for indie developers whose apps, domains and store accounts would otherwise be lost, but it works for anyone.

## How it keeps things safe

- Everything is encrypted with one master password. The vault file holds no readable account names, logins or passwords.
- The key comes from your master password via **Argon2id** (64 MiB, 3 passes), and the data is sealed with **XChaCha20-Poly1305**. Any change to the file is detected.
- There's no cloud, no account and no network access. The vault is a single file, `skynr-keep.vault`, next to the program, so the whole thing fits on a USB stick.
- The only readable part of the file is an optional password hint you choose.
- The app locks itself after 10 minutes without use.

> [!WARNING]
> **There is no password reset.** If the master password is lost, the vault can't be opened by anyone. Make sure the person it's for knows the password or where to find it.

Skynr Keep isn't a replacement for a full password manager like Bitwarden or 1Password. It's a handover kit: one file that explains your digital life to someone else.

## Download

Get the latest Windows build from the [Releases](../../releases) page. It's a single `.exe` with nothing to install. Double-click it to run. Mac and Linux users can build from source (see below).

Windows may show a SmartScreen warning the first time, because the app isn't code-signed. Click **More info → Run anyway**.

## Using it

1. Run the app and set up your vault: your name, who it's for, a master password and an optional hint.
2. Optionally start with a list of common accounts (email, bank, phone, subscriptions, developer accounts), then fill in the details.
3. Add, edit and link accounts from the **Accounts** tab. Everything saves automatically.
4. Keep the program and `skynr-keep.vault` together, and tell the person it's for where they are.

A backup of the previous save is kept as `skynr-keep.vault.bak`.

## Building from source

You need [Rust](https://rustup.rs) (stable).

```sh
git clone https://github.com/skynrlabs/SkynrKeep.git
cd SkynrKeep
cargo build --release
```

The program is at `target/release/skynr-keep` (`skynr-keep.exe` on Windows).

Run the tests with `cargo test`.

### Pre-filling a vault from a file

To start a new vault with your own accounts already listed, put a `skynr-keep-starter.json` file next to the program before the first run. Setup picks it up and adds its accounts. It holds names and accounts only, with no passwords:

```json
{
  "start": { "owner_name": "Sam", "for_name": "Alex" },
  "accounts": [
    { "id": 1, "category": "Email", "service": "Gmail", "purpose": "Main email", "login": "sam@example.com" },
    { "id": 2, "category": "Developer", "service": "GitHub", "purpose": "Source code", "linked": [1] }
  ]
}
```

`linked` lists the `id`s of accounts this one depends on. Delete the starter file once your vault is set up.

## Built with

[egui / eframe](https://github.com/emilk/egui), [RustCrypto](https://github.com/RustCrypto) (`argon2`, `chacha20poly1305`) and [serde](https://serde.rs).

## License

[MIT](LICENSE) © Skynr Labs. Provided as is, with no warranty. See the licence for details.
