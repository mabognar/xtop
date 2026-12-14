# xtop
Terminal system monitor built for user efficiency. Lightweight Rust binary, clean uncluttered layout, adaptive multi-core view, consistent behavior across platforms.
<img width="854" height="635" alt="Screenshot 2026-12-07 at 10 49 22 AM" src="https://github.com/user-attachments/assets/d1668b1c-6b27-474a-8516-e30044d2d9e7" />
<img width="854" height="635" alt="Screenshot 2026-12-07 at 10 49 53 AM" src="https://github.com/user-attachments/assets/7e9db16e-4023-4da8-8686-9a71c458f66f" />

[//]: # (Sort processes by id, name, cpu usage, and memory usage. Kill processes. Search/filter by process name or id. Theme support, network switching, update notifications. Works in Linux, macOS, Windows, and BSD.)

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
xtop
```

[//]: # (# Installation Options)

[//]: # ()
[//]: # (## 1. Download Binaries)

[//]: # (For macOS and Linux &#40;.deb, .rpm&#41; binaries, go to)

[//]: # (<pre><code><a href="https://github.com/mabognar/xtop/releases/latest">https://github.com/mabognar/xtop/releases/latest</a></code></pre>)

[//]: # ()
[//]: # ()
[//]: # (## 2. Install with Homebrew &#40;macOS, Linux, and WSL 2&#41;)

[//]: # ()
[//]: # (If you already have Homebrew installed, run:)

[//]: # ()
[//]: # (```bash)

[//]: # (brew install mabognar/tap/xtop)

[//]: # (```)

[//]: # ()
[//]: # (To upgrade later:)

[//]: # ()
[//]: # (```bash)

[//]: # (brew update && brew upgrade xtop)

[//]: # (```)

[//]: # ()
[//]: # (> **Note:** macOS builds require Apple Silicon &#40;arm64&#41;. On Windows, Homebrew requires **WSL 2** &#40;x86_64 or arm64&#41;.)

[//]: # ()
[//]: # (### Installing Homebrew &#40;if needed&#41;)

[//]: # ()
[//]: # (0. **Windows Subsystem for Linux &#40;WSL 2&#41; -**)

[//]: # (    If needed, install WSL 2 on your Windows 11 machine:)

[//]: # (   ```bash)

[//]: # (   wsl --install)

[//]: # (   ``` )

[//]: # (   Reboot, then install a distribution. )

[//]: # (   ```bash)

[//]: # (   wsl --list --online)

[//]: # (   wsl --install Ubuntu  #for example)

[//]: # (   ```)

[//]: # ()
[//]: # (1. **Linux and WSL 2 prerequisites** *&#40;macOS users skip to Step 2&#41;* — install the required build and utility tools for your distribution:)

[//]: # ()
[//]: # (   ```bash)

[//]: # (   # Debian / Ubuntu / WSL 2)

[//]: # (   sudo apt-get update && sudo apt-get install build-essential procps curl file git)

[//]: # (   ```)

[//]: # (   ```bash)

[//]: # (   # Fedora)

[//]: # (   sudo dnf group install development-tools && sudo dnf install procps-ng curl file)

[//]: # (   ```)

[//]: # (   ```bash)

[//]: # (   # Arch Linux)

[//]: # (   sudo pacman -S base-devel procps-ng curl file git)

[//]: # (   ```)

[//]: # ()
[//]: # (2. **Run the official Homebrew installer** &#40;macOS, Linux, and WSL 2&#41;:)

[//]: # ()
[//]: # (   ```bash)

[//]: # (   /bin/bash -c "$&#40;curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh&#41;")

[//]: # (   ```)

[//]: # ()
[//]: # (3. **Add Homebrew to your `PATH`:**)

[//]: # ()
[//]: # (   On **macOS &#40;Apple Silicon / zsh&#41;**:)

[//]: # (   ```bash)

[//]: # (   echo 'eval "$&#40;/opt/homebrew/bin/brew shellenv&#41;"' >> ~/.zprofile)

[//]: # (   eval "$&#40;/opt/homebrew/bin/brew shellenv&#41;")

[//]: # (   ```)

[//]: # ()
[//]: # (   On **Linux and WSL 2 &#40;Bash&#41;**:)

[//]: # (   ```bash)

[//]: # (   echo 'eval "$&#40;/home/linuxbrew/.linuxbrew/bin/brew shellenv&#41;"' >> ~/.bashrc)

[//]: # (   eval "$&#40;/home/linuxbrew/.linuxbrew/bin/brew shellenv&#41;")

[//]: # (   ```)

[//]: # (   *&#40;If you use `zsh` on Linux or WSL 2, replace `~/.bashrc` with `~/.zshrc`.&#41;*)

[//]: # ()
[//]: # ()
[//]: # (4. **Verify Homebrew and install `xtop`:**)

[//]: # ()
[//]: # (   ```bash)

[//]: # (   brew --version)

[//]: # (   brew install mabognar/tap/xtop)

[//]: # (   xtop)

[//]: # (   ```)

[//]: # ( )
[//]: # ()
[//]: # (## 3. Build from Source)

[//]: # (If you have Rust/Cargo installed, )

[//]: # (```bash)

[//]: # (cargo install xtop)

[//]: # (xtop)

[//]: # (```)
