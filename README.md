# mdwatch (Markdown Watcher CLI)

<a href="https://repology.org/project/mdwatch/versions">
    <img src="https://repology.org/badge/vertical-allrepos/mdwatch.svg" alt="Packaging status" align="right">
</a>

[![Release](https://github.com/vimlinuz/mdwatch/actions/workflows/cd.yml/badge.svg)](https://github.com/vimlinuz/mdwatch/actions/workflows/cd.yml)

mdwatch opens a local Markdown preview in your browser and updates it every time you save.

![mdwatch in dark mode showing headings, inline code, links, and a footnote](docs/images/showcase-dark.png)

[View quotes and alerts in light mode](docs/images/alerts-light.png)

## Try the demo

From the repository root, run the bundled [Markdown showcase](examples/showcase.md) with Cargo.

```bash
cargo run -- examples/showcase.md
```

Edit the file and save it to see the preview update. Use the theme button in the top right to switch between light and dark mode.

## Features

- Serve a Markdown file as HTML via a local web server
- Automatically open the preview in your default web browser
- Auto reload on save
- Supports specifying the file path, server IP, and port via command-line arguments
- Warns when binding to `0.0.0.0` to expose the server to the network
- Sanitizes rendered HTML to prevent injection of unsafe content

# Installation

You have three options: via Cargo, via prebuilt script, or manual install.

### 1. Easiest: Install via Cargo (Recommended)

If you have Rust installed, you can install directly from [crates.io](https://crates.io):

```bash
cargo install mdwatch
```

This is the most "Rusty" and portable way.  
It automatically downloads, compiles, and installs the latest version to your `$HOME/.cargo/bin`.

---

### 2. Quick Install via Script

**Alternative:** Installs the latest release binary to your user PATH (no sudo).

```bash
curl -sSfL https://raw.githubusercontent.com/vimlinuz/mdwatch/main/scripts/install.sh | bash
```

You can customize the install location (default is `~/.local/bin`):

```bash
curl -sSfL https://raw.githubusercontent.com/vimlinuz/mdwatch/main/scripts/install.sh | INSTALL_DIR=~/.local/bin bash
```

- This script will:
  1. Download the latest prebuilt Linux x86_64 or aarch64-apple-darwin release binary.
  2. Install it to `~/.local/bin` (or `$INSTALL_DIR`).
  3. Make it executable.

> **Note:** Builds/compilation have only been tested on my Linux x86_64 machine so far.

---

### 3. Manual Build & Install

If you prefer full control or want to customize the build:

1. **Clone the repository:**

   ```bash
   git clone https://github.com/vimlinuz/mdwatch.git
   cd mdwatch
   ```

2. **Build the Release Binary:**

   ```bash
   cargo build --release
   ```

   This places the binary at `target/release/mdwatch`.

3. **Copy to a PATH directory (e.g., `~/.local/bin`):**

   ```bash
    cp target/release/mdwatch ~/.local/bin/mdwatch
   ```

4. **(Optional) Ensure executable permission:**

   ```bash
    chmod +x ~/.local/bin/mdwatch
   ```

5. **Run from anywhere:**

   ```bash
   mdwatch
   ```

---

## Using with Nix

mdwatch is packaged in [nixpkgs](https://github.com/NixOS/nixpkgs) so you can install it by adding `pkgs.mdwatch` to your
`environment.systemPackages`.

Additionally, you can try it in a temporary shell using `nix shell`:

```bash
nix shell nixpkgs#mdwatch
```

After entering the shell, run `mdwatch` normally:

```bash
mdwatch README.md [--ip 127.0.0.1] [--port 3000]
```

If you prefer one-off execution without entering a shell, use `nix run`:

```bash
nix run . -- README.md [--ip 127.0.0.1] [--port 3000]
```

#### Directly from GitHub (no clone required)

You can also run the latest version of `mdwatch` directly from GitHub, without cloning the repository:

```bash
nix run github:vimlinuz/mdwatch -- README.md [--ip 127.0.0.1] [--port 3000]
```

This will fetch, build, and run `mdwatch` from the official repository. You can pass any arguments after the `--` as usual.

### Enter a development environment

If you want to contribute or develop, enter a shell with all dependencies (Rust, cargo, etc) using:

```bash
nix develop
```

This gives you a reproducible environment with everything needed to build, test, and run `mdwatch`.

> **Note:**
>
> - You need Nix 2.4+ with flakes enabled. See the [Nix Flakes documentation](https://nixos.wiki/wiki/Flakes) for setup help.
> - On NixOS, flakes are usually enabled by default. On other systems, you may need to add `experimental-features = nix-command flakes` to your `~/.config/nix/nix.conf`.

---

## Uninstallation

You can uninstall using the provided script or manually:

### 1. Quick Uninstall via Script

```bash
curl -sSfL https://raw.githubusercontent.com/vimlinuz/mdwatch/main/scripts/uninstall.sh | bash
```

### 2. Manual Uninstall

Remove the binary from your PATH:

```bash
rm ~/.local/bin/mdwatch
```

or the directory you installed to.

If you also want to remove your cloned repository:

```bash
rm -rf ~/mdwatch
```

If installed with Cargo:

```bash
cargo uninstall mdwatch
```

---

## Usage

Run the tool with the required and optional arguments:

```bash
mdwatch README.md [--ip 127.0.0.1] [--public] [--port 3000]
```

- `file`: Path to the Markdown file to preview (required)

- `--ip`: IP address to bind the server to (default: 127.0.0.1). Cannot be used with `--public`.

- `--public`: Bind to all interfaces (0.0.0.0). Use this to make the preview reachable from other devices on your network.

- `--port`: Port number for the server (If not provided, a random port will be used)

---

> [!NOTE]
> If you bind to `0.0.0.0`, the tool will warn you because this exposes the server to you local network.
> When binding to `0.0.0.0`, the preview URL opened in your browser will use `localhost` as the hostname.

---

# Example

```bash
mdwatch notes.md --public --port 8080
```

This will serve the Markdown file accessible on all network interfaces and open the preview at
`http://localhost:8080` in your browser.

---

# Security

- The rendered HTML is sanitized to prevent injection of unsafe content.
- Use caution when binding to `0.0.0.0` or any public-facing IP.
- This tool is intended for local development and preview purpose only.

---

## License

The project is made available under the MIT license. See the [MIT License](LICENSE) file for more information.
