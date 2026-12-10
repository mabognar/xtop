# xtop
System monitor for the terminal. Sort processes by id, name, cpu usage, and memory usage. Kill processes. Search/filter by process name or id. Theme support, network switching, update notifications. Works in Linux, macOS, Windows, and BSD.
<img width="854" height="635" alt="Screenshot 2026-12-07 at 10 49 22 AM" src="https://github.com/user-attachments/assets/d1668b1c-6b27-474a-8516-e30044d2d9e7" />
<img width="854" height="635" alt="Screenshot 2026-12-07 at 10 49 53 AM" src="https://github.com/user-attachments/assets/7e9db16e-4023-4da8-8686-9a71c458f66f" />

# Installation Options

## 1. Download Binaries
For macOS and Linux (.deb, .rpm) binaries, go to
<pre><code><a href="https://github.com/mabognar/xtop/releases/latest">https://github.com/mabognar/xtop/releases/latest</a></code></pre>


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

### Installing Homebrew (if needed)

0. **Windows Subsystem for Linux (WSL 2) -**
    If needed, install WSL 2 on your Windows 11 machine:
   ```bash
   wsl --install
   ``` 
   Reboot, then install a distribution. 
   ```bash
   wsl --list --online
   wsl install ubuntu  #for example
   ```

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
 

## 3. Build from Source
If you have Rust/Cargo installed, 
```bash
cargo install xtop
xtop
```
