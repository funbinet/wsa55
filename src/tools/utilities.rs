//! Utilities category — rfkill, iwlist, nmcli, macchanger, systemctl

use super::types::{Category, InputKind, Mode, OutputFormat, Tool};

pub static UTILITIES: Category = Category {
    name: "Utilities",
    tools: &[
        // ── rfkill ────────────────────────────────────────────────────────
        Tool {
            name: "rfkill",
            binary: "rfkill",
            modes: &[
                Mode { name: "List Wireless Devices",  cmd_template: "rfkill list | tee {output_file}",        inputs: &[],                      output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Unblock All Devices",    cmd_template: "rfkill unblock all | tee {output_file}", inputs: &[],                      output_format: OutputFormat::Raw,   file_ext: "txt" },
                Mode { name: "Block All Devices",      cmd_template: "rfkill block all | tee {output_file}",   inputs: &[],                      output_format: OutputFormat::Raw,   file_ext: "txt" },
                Mode { name: "Unblock WiFi",           cmd_template: "rfkill unblock wifi | tee {output_file}", inputs: &[],                     output_format: OutputFormat::Raw,   file_ext: "txt" },
            ],
        },
        // ── iwlist ────────────────────────────────────────────────────────
        Tool {
            name: "iwlist",
            binary: "iwlist",
            modes: &[
                Mode { name: "Scan WiFi Networks",     cmd_template: "iwlist {interface} scan | tee {output_file}",      inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Show Frequencies",       cmd_template: "iwlist {interface} freq | tee {output_file}",      inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Show TX Power",          cmd_template: "iwlist {interface} txpower | tee {output_file}",   inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Show Bitrates",          cmd_template: "iwlist {interface} bitrate | tee {output_file}",   inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
            ],
        },
        // ── nmcli ─────────────────────────────────────────────────────────
        Tool {
            name: "nmcli",
            binary: "nmcli",
            modes: &[
                Mode { name: "List WiFi Networks",     cmd_template: "nmcli device wifi list | tee {output_file}",               inputs: &[],                      output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Show Devices Status",    cmd_template: "nmcli device status | tee {output_file}",                  inputs: &[],                      output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Restart Network",        cmd_template: "nmcli networking off && sleep 1 && nmcli networking on | tee {output_file}", inputs: &[], output_format: OutputFormat::Raw, file_ext: "txt" },
                Mode { name: "Disconnect Interface",   cmd_template: "nmcli device disconnect {interface} | tee {output_file}",  inputs: &[InputKind::Interface],  output_format: OutputFormat::Raw,   file_ext: "txt" },
            ],
        },
        // ── macchanger ────────────────────────────────────────────────────
        Tool {
            name: "macchanger",
            binary: "macchanger",
            modes: &[
                Mode { name: "Show Current MAC",       cmd_template: "macchanger -s {interface} | tee {output_file}",                                                      inputs: &[InputKind::Interface],                      output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Random MAC Address",     cmd_template: "ip link set {interface} down && macchanger -r {interface} && ip link set {interface} up | tee {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Restore Original MAC",   cmd_template: "ip link set {interface} down && macchanger -p {interface} && ip link set {interface} up | tee {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Set Specific MAC",       cmd_template: "ip link set {interface} down && macchanger -m {value} {interface} && ip link set {interface} up | tee {output_file}", inputs: &[InputKind::Interface, InputKind::FreeText], output_format: OutputFormat::Lines, file_ext: "txt" },
            ],
        },
        // ── systemctl (NetworkManager service control) ────────────────────
        Tool {
            name: "systemctl",
            binary: "systemctl",
            modes: &[
                Mode { name: "NetworkManager Status",  cmd_template: "systemctl status NetworkManager | tee {output_file}",                       inputs: &[], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Restart NetworkManager", cmd_template: "systemctl restart NetworkManager && echo 'NetworkManager restarted OK' | tee {output_file}", inputs: &[], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Stop NetworkManager",    cmd_template: "systemctl stop NetworkManager && echo 'NetworkManager stopped' | tee {output_file}",    inputs: &[], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Start NetworkManager",   cmd_template: "systemctl start NetworkManager && echo 'NetworkManager started OK' | tee {output_file}", inputs: &[], output_format: OutputFormat::Lines, file_ext: "txt" },
            ],
        },
    ],
};
