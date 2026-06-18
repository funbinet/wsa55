//! Utilities category — rfkill, iwlist, nmcli, systemctl, airmon-ng, macchanger

use super::types::{Category, InputKind, Mode, OutputFormat, Tool};

pub static UTILITIES: Category = Category {
    name: "Utilities",
    tools: &[
        Tool {
            name: "rfkill",
            binary: "rfkill",
            modes: &[
                Mode { name: "List Wireless Devices", cmd_template: "rfkill list | tee {output_file}", inputs: &[], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Unblock All Devices",   cmd_template: "rfkill unblock all", inputs: &[], output_format: OutputFormat::Raw, file_ext: "txt" },
                Mode { name: "Block All Devices",     cmd_template: "rfkill block all", inputs: &[], output_format: OutputFormat::Raw, file_ext: "txt" },
                Mode { name: "Unblock WiFi",          cmd_template: "rfkill unblock wifi", inputs: &[], output_format: OutputFormat::Raw, file_ext: "txt" },
            ],
        },
        Tool {
            name: "iwlist",
            binary: "iwlist",
            modes: &[
                Mode { name: "Scan WiFi Networks",    cmd_template: "iwlist {interface} scan | tee {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Show Frequencies",      cmd_template: "iwlist {interface} freq | tee {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Show TX Power",         cmd_template: "iwlist {interface} txpower | tee {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Show Bitrates",         cmd_template: "iwlist {interface} bitrate | tee {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
            ],
        },
        Tool {
            name: "nmcli",
            binary: "nmcli",
            modes: &[
                Mode { name: "List WiFi Networks",    cmd_template: "nmcli device wifi list | tee {output_file}", inputs: &[], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Show Devices Status",   cmd_template: "nmcli device status | tee {output_file}", inputs: &[], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Restart Network",       cmd_template: "nmcli networking off && sleep 1 && nmcli networking on", inputs: &[], output_format: OutputFormat::Raw, file_ext: "txt" },
                Mode { name: "Disconnect Interface",  cmd_template: "nmcli device disconnect {interface}", inputs: &[InputKind::Interface], output_format: OutputFormat::Raw, file_ext: "txt" },
            ],
        },
        Tool {
            name: "macchanger",
            binary: "macchanger",
            modes: &[
                Mode { name: "Show Current MAC",      cmd_template: "macchanger -s {interface} | tee {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Random MAC Address",    cmd_template: "ifconfig {interface} down && macchanger -r {interface} && ifconfig {interface} up | tee {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Restore Original MAC",  cmd_template: "ifconfig {interface} down && macchanger -p {interface} && ifconfig {interface} up | tee {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Set Specific MAC",      cmd_template: "ifconfig {interface} down && macchanger -m {value} {interface} && ifconfig {interface} up | tee {output_file}", inputs: &[InputKind::Interface, InputKind::FreeText], output_format: OutputFormat::Lines, file_ext: "txt" },
            ],
        },
    ],
};
