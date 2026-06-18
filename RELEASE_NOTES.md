# WSA#55 Release Notes

## v1.1.0 - Network Recovery & Validation (Current)

This release focuses entirely on safety, reliability, and ensuring the framework acts safely around Linux network stacks.

### Highlights
- **Network Recovery Module**: Added a powerful new recovery system. If tools like `airmon-ng` or `kismet` leave your adapters in monitor mode (which kills your internet), pressing `[R]` in the main menu will automatically stop monitor mode, unblock RFKill, and restart NetworkManager to instantly restore internet access.
- **Auto-Recovery Hook**: After executing *any* command that touches a network interface, the framework will now proactively ask if you'd like to restore the network to a clean state.
- **Wireless Input Validation**: No more failing commands due to typos. Inputs are now rigorously validated:
  - **BSSID**: Enforces standard MAC format (`00:11:22:33:44:55`).
  - **Interfaces**: Validates format (e.g. `wlan0`, `wlan0mon`).
  - **Channels**: Enforces 1-14 (2.4GHz) and 36-196 (5GHz) bounds.
  - **Files**: `CaptureFile`, `Wordlist`, `Pmkid`, and `RuleFile` kinds now strictly enforce file existence before the command launches.
- **Systemctl Utilities**: Added `systemctl` to the Utilities menu to easily restart, stop, or check the status of NetworkManager manually.
- **Executor Hints**: Fixed the binary missing hints so they now accurately point to the correct apt/pip packages for wireless tools (e.g., `airodump-ng -> aircrack-ng`).

## v1.0.0 - Initial Release (Wireless Security Assessment)

**WSA#55** is a fast, interactive, and beautifully styled framework geared towards **Wireless Security Assessment**.

### Highlights
- **25+ Wireless Tools Integrated**: Grouped into five distinct categories: Recon, Capture, Attack, Analysis, and Utilities.
- **Smart Command Templates**: Automatically replaces placeholders (`{interface}`, `{bssid}`, `{channel}`, `{wordlist}`, `{pmkid}`, etc.) before executing your attack or scan.
- **Unified UI**: Arrow-key navigation, vim-bindings (`j`/`k`), and fully bordered selection menus keep you focused.
- **Automated Logging & File Management**: Execution outputs are seamlessly saved into `/opt/wsa55/output` with timestamped filenames for easy recovery.
- **Safe Execution**: Spinners indicate background progress while maintaining your responsive UI.
