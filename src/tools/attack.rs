//! Attack category — aircrack-ng, reaver, bully, wifite, cowpatty

use super::types::{Category, InputKind, Mode, OutputFormat, Tool};

pub static ATTACK: Category = Category {
    name: "Attack",
    tools: &[
        Tool {
            name: "aircrack-ng",
            binary: "aircrack-ng",
            modes: &[
                Mode { name: "WEP Crack",            cmd_template: "aircrack-ng {capture_file} -e {essid} | tee {output_file}", inputs: &[InputKind::CaptureFile, InputKind::Essid], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "WPA Crack with Dict",  cmd_template: "aircrack-ng -w {wordlist} {capture_file} | tee {output_file}", inputs: &[InputKind::Wordlist, InputKind::CaptureFile], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "WPA Crack with PMKID", cmd_template: "aircrack-ng {capture_file} -w {wordlist} --pmkid {pmkid} | tee {output_file}", inputs: &[InputKind::CaptureFile, InputKind::Wordlist, InputKind::Pmkid], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Validate Handshake",   cmd_template: "aircrack-ng {capture_file} -e {essid} -a 2 | tee {output_file}", inputs: &[InputKind::CaptureFile, InputKind::Essid], output_format: OutputFormat::Lines, file_ext: "txt" },
            ],
        },
        Tool {
            name: "reaver",
            binary: "reaver",
            modes: &[
                Mode { name: "WPS PIN Attack",       cmd_template: "reaver -i {interface} -b {bssid} -vv | tee {output_file}", inputs: &[InputKind::Interface, InputKind::Bssid], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "WPS Attack (Pixie)",   cmd_template: "reaver -i {interface} -b {bssid} -K 1 -vv | tee {output_file}", inputs: &[InputKind::Interface, InputKind::Bssid], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "WPS with Channel",     cmd_template: "reaver -i {interface} -b {bssid} -c {channel} -vv | tee {output_file}", inputs: &[InputKind::Interface, InputKind::Bssid, InputKind::Channel], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "WPS Session Resume",   cmd_template: "reaver -i {interface} -b {bssid} -s {file} -vv | tee {output_file}", inputs: &[InputKind::Interface, InputKind::Bssid, InputKind::File], output_format: OutputFormat::Lines, file_ext: "txt" },
            ],
        },
        Tool {
            name: "bully",
            binary: "bully",
            modes: &[
                Mode { name: "WPS Brute Force",      cmd_template: "bully {interface} -b {bssid} -v 3 | tee {output_file}", inputs: &[InputKind::Interface, InputKind::Bssid], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "WPS Pixie Dust",       cmd_template: "bully {interface} -b {bssid} -d -v 3 | tee {output_file}", inputs: &[InputKind::Interface, InputKind::Bssid], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "WPS Channel Lock",     cmd_template: "bully {interface} -b {bssid} -c {channel} -v 3 | tee {output_file}", inputs: &[InputKind::Interface, InputKind::Bssid, InputKind::Channel], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "WPS Set Starting PIN", cmd_template: "bully {interface} -b {bssid} -p {value} -v 3 | tee {output_file}", inputs: &[InputKind::Interface, InputKind::Bssid, InputKind::FreeText], output_format: OutputFormat::Lines, file_ext: "txt" },
            ],
        },
        Tool {
            name: "wifite",
            binary: "wifite",
            modes: &[
                Mode { name: "Auto Attack All",      cmd_template: "wifite -i {interface}", inputs: &[InputKind::Interface], output_format: OutputFormat::Raw, file_ext: "txt" },
                Mode { name: "Target specific BSSID",cmd_template: "wifite -i {interface} -b {bssid}", inputs: &[InputKind::Interface, InputKind::Bssid], output_format: OutputFormat::Raw, file_ext: "txt" },
                Mode { name: "WPS Attacks Only",     cmd_template: "wifite -i {interface} --wps", inputs: &[InputKind::Interface], output_format: OutputFormat::Raw, file_ext: "txt" },
                Mode { name: "WPA Handshake Only",   cmd_template: "wifite -i {interface} --wpa", inputs: &[InputKind::Interface], output_format: OutputFormat::Raw, file_ext: "txt" },
            ],
        },
        Tool {
            name: "cowpatty",
            binary: "cowpatty",
            modes: &[
                Mode { name: "WPA Dict Attack",      cmd_template: "cowpatty -r {capture_file} -f {wordlist} -s {essid} | tee {output_file}", inputs: &[InputKind::CaptureFile, InputKind::Wordlist, InputKind::Essid], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "WPA Hash Table",       cmd_template: "cowpatty -r {capture_file} -d {file} -s {essid} | tee {output_file}", inputs: &[InputKind::CaptureFile, InputKind::File, InputKind::Essid], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Check Capture File",   cmd_template: "cowpatty -c -r {capture_file} | tee {output_file}", inputs: &[InputKind::CaptureFile], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Verbose Attack",       cmd_template: "cowpatty -r {capture_file} -f {wordlist} -s {essid} -v | tee {output_file}", inputs: &[InputKind::CaptureFile, InputKind::Wordlist, InputKind::Essid], output_format: OutputFormat::Lines, file_ext: "txt" },
            ],
        },
    ],
};
