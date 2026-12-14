# xtop
Terminal system monitor built for user efficiency. Lightweight Rust binary, clean uncluttered layout, adaptive multi-core view, consistent behavior across platforms. Includes network switching, update notifications. Works in Linux, macOS, WSL 2, and BSD.

<img width="740" height="588" alt="t-rec_3_loop" src="https://github.com/user-attachments/assets/b5466120-c103-49a2-aa8c-5cd817920d96" />

# Installation Options

## 1. Download Binaries

Download prebuilt macOS and Linux (`.deb`, `.rpm`) binaries from [GitHub Releases](https://github.com/mabognar/xtop/releases/latest).

## 2. Install with Homebrew (macOS, Linux, and WSL 2)

If you already have Homebrew installed, run:

```bash
brew install mabognar/tap/xtop
```

To upgrade later:

```bash
brew update && brew upgrade xtop
```

> **Note:** macOS builds require Apple Silicon (arm64). On Windows, Homebrew requires **WSL 2** (x86_64 or arm64).


<details>
<summary><strong>Don't have Homebrew installed?</strong></summary>

1. **Linux and WSL 2 prerequisites** *(macOS users skip to Step 2)* — install the required build and utility tools for your distribution:

   ```bash
   # Debian / Ubuntu / WSL 2
   sudo apt-get update && sudo apt-get install build-essential procps curl file git
   ```

   ```bash
   # Fedora
   sudo dnf group install development-tools && sudo dnf install procps-ng curl file
   ```

   ```bash
   # Arch Linux
   sudo pacman -S base-devel procps-ng curl file git
   ```

2. **Run the official Homebrew installer** (macOS, Linux, and WSL 2):

   ```bash
   /bin/bash -c "$(curl -fsSL [https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh](https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh))"
   ```

3. **Add Homebrew to your `PATH`:**

   On **macOS (Apple Silicon / zsh)**:
   ```bash
   echo 'eval "$(/opt/homebrew/bin/brew shellenv)"' >> ~/.zprofile
   eval "$(/opt/homebrew/bin/brew shellenv)"
   ```

   On **Linux and WSL 2 (Bash)**:
   ```bash
   echo 'eval "$(/home/linuxbrew/.linuxbrew/bin/brew shellenv)"' >> ~/.bashrc
   eval "$(/home/linuxbrew/.linuxbrew/bin/brew shellenv)"
   ```
   *(If you use `zsh` on Linux or WSL 2, replace `~/.bashrc` with `~/.zshrc`.)*

4. **Verify Homebrew and install `xtop`:**

   ```bash
   brew --version
   brew install mabognar/tap/xtop
   xtop
   ```

</details>

<details>
<summary><strong>Need to install WSL 2 on Windows 11 first?</strong></summary>

1. Open PowerShell or Command Prompt as Administrator and run:
   ```powershell
   wsl --install
   ```
2. Reboot your machine, then list and install a Linux distribution (Ubuntu is installed by default, or pick another):
   ```powershell
   wsl --list --online
   wsl --install -d Ubuntu
   ```
3. Open your new Linux terminal and follow the **Don't have Homebrew installed?** steps above.

</details>

## 3. Build from Source

If you have Rust and Cargo installed:

```bash
cargo install xtop
```


# Running `xtop`

Once installed, launch `xtop` from any terminal (or your WSL 2 terminal on Windows):

```bash
xtop
```

`xtop` starts immediately with no configuration required.
