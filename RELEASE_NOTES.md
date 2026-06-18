# WSA#55 Release Notes

## v1.0.0 - Initial Release (Wireless Security Assessment)

**WSA#55** is a complete structural clone of the fast, interactive, and beautifully styled REC#25 framework, specifically geared towards **Wireless Security Assessment**. We've ported the pure Rust interface, green-on-black aesthetic, asynchronous spinners, and intelligent output parsers over to an entirely new arsenal of tools.

### Highlights
- **25+ Wireless Tools Integrated**: Grouped into five distinct categories: Recon, Capture, Attack, Analysis, and Utilities.
- **Smart Command Templates**: Automatically replaces placeholders (`{interface}`, `{bssid}`, `{channel}`, `{wordlist}`, `{pmkid}`, etc.) before executing your attack or scan.
- **Unified UI**: Arrow-key navigation, vim-bindings (`j`/`k`), and fully bordered selection menus keep you focused.
- **Automated Logging & File Management**: Execution outputs are seamlessly saved into `/opt/wsa55/output` with timestamped filenames for easy recovery.
- **Safe Execution**: Spinners indicate background progress while maintaining your responsive UI.

### Categories & Tools
1. **Recon**: Kismet, airodump-ng, airmon-ng, iw, iwconfig, wavemon.
2. **Capture**: hcxdumptool, hcxpcapngtool, tcpdump, tshark, wash, airodump-ng.
3. **Attack**: aircrack-ng, reaver, bully, wifite, cowpatty.
4. **Analysis**: hashcat, john, airdecap-ng, tshark, hcxpcapngtool.
5. **Utilities**: rfkill, iwlist, nmcli, systemctl, macchanger.

### Getting Started
Simply run `sudo wsa55` after installation to enter the main menu!
