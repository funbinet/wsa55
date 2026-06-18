//! Analysis category — hashcat, john, hcxpcapngtool, airdecap-ng, wireshark (tshark)

use super::types::{Category, InputKind, Mode, OutputFormat, Tool};

pub static ANALYSIS: Category = Category {
    name: "Analysis",
    tools: &[
        Tool {
            name: "hashcat",
            binary: "hashcat",
            modes: &[
                Mode { name: "Crack WPA Handshake",  cmd_template: "hashcat -m 22000 {capture_file} {wordlist} -o {output_file}", inputs: &[InputKind::CaptureFile, InputKind::Wordlist], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Crack PMKID",          cmd_template: "hashcat -m 16800 {pmkid} {wordlist} -o {output_file}", inputs: &[InputKind::Pmkid, InputKind::Wordlist], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Crack with Rules",     cmd_template: "hashcat -m 22000 {capture_file} {wordlist} -r {rule_file} -o {output_file}", inputs: &[InputKind::CaptureFile, InputKind::Wordlist, InputKind::RuleFile], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Benchmark WPA",        cmd_template: "hashcat -b -m 22000 | tee {output_file}", inputs: &[], output_format: OutputFormat::Lines, file_ext: "txt" },
            ],
        },
        Tool {
            name: "john",
            binary: "john",
            modes: &[
                Mode { name: "Crack WPA/WPA2 Hash",  cmd_template: "john --wordlist={wordlist} --format=wpapsk {capture_file} | tee {output_file}", inputs: &[InputKind::Wordlist, InputKind::CaptureFile], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Show Cracked Pass",    cmd_template: "john --show --format=wpapsk {capture_file} | tee {output_file}", inputs: &[InputKind::CaptureFile], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Crack with Rules",     cmd_template: "john --wordlist={wordlist} --rules --format=wpapsk {capture_file} | tee {output_file}", inputs: &[InputKind::Wordlist, InputKind::CaptureFile], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Benchmark WPAPSK",     cmd_template: "john --test --format=wpapsk | tee {output_file}", inputs: &[], output_format: OutputFormat::Lines, file_ext: "txt" },
            ],
        },
        Tool {
            name: "airdecap-ng",
            binary: "airdecap-ng",
            modes: &[
                Mode { name: "Decrypt WEP",          cmd_template: "airdecap-ng -w {value} {capture_file}", inputs: &[InputKind::FreeText, InputKind::CaptureFile], output_format: OutputFormat::Raw, file_ext: "txt" },
                Mode { name: "Decrypt WPA",          cmd_template: "airdecap-ng -e {essid} -p {value} {capture_file}", inputs: &[InputKind::Essid, InputKind::FreeText, InputKind::CaptureFile], output_format: OutputFormat::Raw, file_ext: "txt" },
                Mode { name: "Filter by BSSID",      cmd_template: "airdecap-ng -b {bssid} {capture_file}", inputs: &[InputKind::Bssid, InputKind::CaptureFile], output_format: OutputFormat::Raw, file_ext: "txt" },
                Mode { name: "Clean Capture",        cmd_template: "airdecap-ng -c {capture_file}", inputs: &[InputKind::CaptureFile], output_format: OutputFormat::Raw, file_ext: "txt" },
            ],
        },
        Tool {
            name: "tshark",
            binary: "tshark",
            modes: &[
                Mode { name: "Analyze HTTP Traffic", cmd_template: "tshark -r {capture_file} -Y http -V | tee {output_file}", inputs: &[InputKind::CaptureFile], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Extract Credentials",  cmd_template: "tshark -r {capture_file} -Y 'http.request.method == \"POST\"' -T fields -e text | tee {output_file}", inputs: &[InputKind::CaptureFile], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "WLAN Stats",           cmd_template: "tshark -r {capture_file} -qz wlan,stat | tee {output_file}", inputs: &[InputKind::CaptureFile], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Identify Probes",      cmd_template: "tshark -r {capture_file} -Y wlan.fc.type_subtype==4 -T fields -e wlan.sa -e wlan_mgt.ssid | sort -u | tee {output_file}", inputs: &[InputKind::CaptureFile], output_format: OutputFormat::Lines, file_ext: "txt" },
            ],
        },
    ],
};
