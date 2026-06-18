# WSA#55
**Wireless Security Assessment Framework**

A fast, interactive, fully menu-driven terminal framework for wireless security testing. Written in pure Rust, WSA#55 wraps 25+ external wireless security tools into a single, beautifully styled CLI environment with a hacker aesthetic (Green & Black theme).

## 🚀 Features
- **Zero Config Menu System**: No need to memorize complex tool flags. Arrow keys and simple prompts handle everything.
- **Smart Validation**: Inputs like BSSID, Interface, and Channels are automatically validated before commands run.
- **Unified Outputs**: Automatically parses tool outputs (Nmap, JSON, lines, CSV, Pcap, Kismet) into structured summaries.
- **Automated Network Safety**: After running commands that affect the network state, the framework auto-offers to restore connectivity.
- **Workflow Logging**: Every command and output path is logged automatically.
- **Perfect Aesthetic**: Clean ASCII boxes, pure green-on-black interface, intuitive indicators.

## 📦 Installation

### Prerequisites
- `cargo` (Rust toolchain)
- Wireless penetration tools (e.g., `airodump-ng`, `aircrack-ng`, `hashcat`, etc.) depending on what you want to use. The framework will tell you what package to install if a tool is missing!

### Install via Script
The easiest way to install. It compiles the binary and sets up the workspace at `/opt/wsa55`.

```bash
git clone https://github.com/funbinet/wsa55.git
# OR
git clone https://codeberg.org/funbinet/wsa55.git

cd wsa55
chmod +x install.sh
sudo ./install.sh
```

## 🎮 Usage

1. **Run the tool** from anywhere:
   ```bash
   sudo wsa55
   ```
   *(Note: Most wireless tools require root privileges to manage network interfaces or capture packets, so running `wsa55` with `sudo` is highly recommended).*

2. **Navigate** the menus using the arrow keys (`Up` / `Down`) or Vim bindings (`j` / `k`).
3. Press `Enter` to select an option.
4. Provide any required input when prompted (e.g. `Interface`, `BSSID`, `Channel`).
5. Wait for the tool to execute.
6. The output will be parsed, displayed, and saved in `/opt/wsa55/output`.
7. Press `q` or `Esc` to go back.

## ⚠️ Network Safety & Recovery

Many tools in this framework (like `airmon-ng`, `kismet`, and `hcxdumptool`) operate by putting your wireless interface into **monitor mode**. This process automatically kills `NetworkManager` and drops your internet connection.

WSA#55 includes a robust, built-in **Network Recovery** module.
- **Auto-Recovery**: If you run a command that uses your wireless interface, the framework will ask you if you want to run Network Recovery when it finishes.
- **Manual Recovery**: You can press `R` from the Main Menu at any time to initiate recovery.

*Recovery does the following: finds and stops all monitor interfaces, unblocks RFKill, and restarts NetworkManager.*

## 📂 Tool Categories

1. **Recon**: Kismet, airodump-ng, airmon-ng, iw, iwconfig, wavemon
2. **Capture**: hcxdumptool, hcxpcapngtool, tcpdump, tshark, wash, airodump-ng
3. **Attack**: aircrack-ng, reaver, bully, wifite, cowpatty
4. **Analysis**: hashcat, john, airdecap-ng, tshark, hcxpcapngtool
5. **Utilities**: rfkill, iwlist, nmcli, systemctl, macchanger

## ⚙️ Configuration
WSA#55 saves its settings in `/opt/wsa55/config/config.toml`.
You can change the output and log directories, or configure default behavior.

## 📜 Logs and Output
- **Outputs**: `/opt/wsa55/output/` (files are named like `airodump_ng_capture_handshake_20241025.cap`)
- **Logs**: `/opt/wsa55/logs/wsa55.log`
