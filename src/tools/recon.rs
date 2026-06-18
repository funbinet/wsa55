//! Recon category — Kismet, airodump-ng, airmon-ng, iw, iwconfig, wavemon

use super::types::{Category, InputKind, Mode, OutputFormat, Tool};

pub static RECON: Category = Category {
    name: "Recon",
    tools: &[
        Tool {
            name: "Kismet",
            binary: "kismet",
            modes: &[
                Mode { name: "Start Kismet Server",  cmd_template: "kismet -c {interface}", inputs: &[InputKind::Interface], output_format: OutputFormat::Raw, file_ext: "txt" },
                Mode { name: "Capture Packets",      cmd_template: "kismet -c {interface} -o {output_file}.kismet", inputs: &[InputKind::Interface], output_format: OutputFormat::Kismet, file_ext: "kismet" },
                Mode { name: "List Networks",        cmd_template: "kismet -c {interface} --show-networks | tee {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Export Data to CSV",   cmd_template: "kismet -c {interface} -o {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Csv, file_ext: "csv" },
            ],
        },
        Tool {
            name: "airodump-ng",
            binary: "airodump-ng",
            modes: &[
                Mode { name: "Scan Networks",        cmd_template: "airodump-ng {interface} | tee {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Raw, file_ext: "txt" },
                Mode { name: "Scan on Channel",      cmd_template: "airodump-ng -c {channel} {interface} | tee {output_file}", inputs: &[InputKind::Channel, InputKind::Interface], output_format: OutputFormat::Raw, file_ext: "txt" },
                Mode { name: "Filter by BSSID",      cmd_template: "airodump-ng --bssid {bssid} {interface} | tee {output_file}", inputs: &[InputKind::Bssid, InputKind::Interface], output_format: OutputFormat::Raw, file_ext: "txt" },
                Mode { name: "Output to CSV",        cmd_template: "airodump-ng -w {output_file} {interface}", inputs: &[InputKind::Interface], output_format: OutputFormat::Csv, file_ext: "csv" },
            ],
        },
        Tool {
            name: "airmon-ng",
            binary: "airmon-ng",
            modes: &[
                Mode { name: "Check Interface",      cmd_template: "airmon-ng | tee {output_file}", inputs: &[], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Check Interfering",    cmd_template: "airmon-ng check | tee {output_file}", inputs: &[], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Kill Interfering",     cmd_template: "airmon-ng check kill | tee {output_file}", inputs: &[], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Start Monitor Mode",   cmd_template: "airmon-ng start {interface} | tee {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Stop Monitor Mode",    cmd_template: "airmon-ng stop {interface} | tee {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
            ],
        },
        Tool {
            name: "iw",
            binary: "iw",
            modes: &[
                Mode { name: "List Interfaces",      cmd_template: "iw dev | tee {output_file}", inputs: &[], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Interface Info",       cmd_template: "iw dev {interface} info | tee {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Scan Networks",        cmd_template: "iw dev {interface} scan | tee {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Show Supported Freqs", cmd_template: "iw list | tee {output_file}", inputs: &[], output_format: OutputFormat::Lines, file_ext: "txt" },
            ],
        },
        Tool {
            name: "iwconfig",
            binary: "iwconfig",
            modes: &[
                Mode { name: "Show All Config",      cmd_template: "iwconfig | tee {output_file}", inputs: &[], output_format: OutputFormat::Raw, file_ext: "txt" },
                Mode { name: "Interface Config",     cmd_template: "iwconfig {interface} | tee {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Raw, file_ext: "txt" },
                Mode { name: "Set Channel",          cmd_template: "iwconfig {interface} channel {channel} | tee {output_file}", inputs: &[InputKind::Interface, InputKind::Channel], output_format: OutputFormat::Raw, file_ext: "txt" },
                Mode { name: "Set TX Power",         cmd_template: "iwconfig {interface} txpower {value} | tee {output_file}", inputs: &[InputKind::Interface, InputKind::FreeText], output_format: OutputFormat::Raw, file_ext: "txt" },
            ],
        },
        Tool {
            name: "wavemon",
            binary: "wavemon",
            modes: &[
                Mode { name: "Launch Interactive UI", cmd_template: "wavemon -i {interface}", inputs: &[InputKind::Interface], output_format: OutputFormat::Raw, file_ext: "txt" },
                Mode { name: "Dump Info to Screen",   cmd_template: "wavemon -i {interface} -d | tee {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Raw, file_ext: "txt" },
                Mode { name: "List Access Points",    cmd_template: "wavemon -i {interface} -a | tee {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Log Frequencies",       cmd_template: "wavemon -i {interface} -f | tee {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
            ],
        },
    ],
};
