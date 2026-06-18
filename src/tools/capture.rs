//! Capture category — hcxdumptool, hcxpcapngtool, tcpdump, tshark, wash, airodump-ng

use super::types::{Category, InputKind, Mode, OutputFormat, Tool};

pub static CAPTURE: Category = Category {
    name: "Capture",
    tools: &[
        Tool {
            name: "hcxdumptool",
            binary: "hcxdumptool",
            modes: &[
                Mode { name: "Capture PMKID",        cmd_template: "hcxdumptool -i {interface} -o {output_file}.pcapng", inputs: &[InputKind::Interface], output_format: OutputFormat::Pcapng, file_ext: "pcapng" },
                Mode { name: "Capture with Filter",  cmd_template: "hcxdumptool -i {interface} -o {output_file}.pcapng --enable_status=1", inputs: &[InputKind::Interface], output_format: OutputFormat::Pcapng, file_ext: "pcapng" },
                Mode { name: "Capture on Channel",   cmd_template: "hcxdumptool -i {interface} -o {output_file}.pcapng -c {channel}", inputs: &[InputKind::Interface, InputKind::Channel], output_format: OutputFormat::Pcapng, file_ext: "pcapng" },
                Mode { name: "Convert to Hashcat",   cmd_template: "hcxpcapngtool -o {output_file}.hc22000 {capture_file}", inputs: &[InputKind::CaptureFile], output_format: OutputFormat::Hashcat, file_ext: "hc22000" },
            ],
        },
        Tool {
            name: "hcxpcapngtool",
            binary: "hcxpcapngtool",
            modes: &[
                Mode { name: "Extract PMKID",        cmd_template: "hcxpcapngtool -o {output_file}.hc22000 {capture_file}", inputs: &[InputKind::CaptureFile], output_format: OutputFormat::Hashcat, file_ext: "hc22000" },
                Mode { name: "Extract EAPOL",        cmd_template: "hcxpcapngtool -E {output_file}.essid {capture_file}", inputs: &[InputKind::CaptureFile], output_format: OutputFormat::Raw, file_ext: "essid" },
                Mode { name: "Extract BSSIDs",       cmd_template: "hcxpcapngtool -I {output_file}.bssid {capture_file}", inputs: &[InputKind::CaptureFile], output_format: OutputFormat::Lines, file_ext: "bssid" },
                Mode { name: "Extract Stations",     cmd_template: "hcxpcapngtool -U {output_file}.station {capture_file}", inputs: &[InputKind::CaptureFile], output_format: OutputFormat::Lines, file_ext: "station" },
            ],
        },
        Tool {
            name: "tcpdump",
            binary: "tcpdump",
            modes: &[
                Mode { name: "Capture All Traffic",  cmd_template: "tcpdump -i {interface} -w {output_file}.pcap", inputs: &[InputKind::Interface], output_format: OutputFormat::Pcapng, file_ext: "pcap" },
                Mode { name: "Capture Beacon Frames",cmd_template: "tcpdump -i {interface} type mgt subtype beacon -w {output_file}.pcap", inputs: &[InputKind::Interface], output_format: OutputFormat::Pcapng, file_ext: "pcap" },
                Mode { name: "Capture BSSID",        cmd_template: "tcpdump -i {interface} ether host {bssid} -w {output_file}.pcap", inputs: &[InputKind::Interface, InputKind::Bssid], output_format: OutputFormat::Pcapng, file_ext: "pcap" },
                Mode { name: "Verbose Live View",    cmd_template: "tcpdump -i {interface} -v -c 100 | tee {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
            ],
        },
        Tool {
            name: "tshark",
            binary: "tshark",
            modes: &[
                Mode { name: "Live Packet Capture",  cmd_template: "tshark -i {interface} -w {output_file}.pcap", inputs: &[InputKind::Interface], output_format: OutputFormat::Pcapng, file_ext: "pcap" },
                Mode { name: "Read PCAP File",       cmd_template: "tshark -r {capture_file} | tee {output_file}", inputs: &[InputKind::CaptureFile], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Filter EAPOL Packets", cmd_template: "tshark -r {capture_file} -Y eapol -w {output_file}.pcap", inputs: &[InputKind::CaptureFile], output_format: OutputFormat::Pcapng, file_ext: "pcap" },
                Mode { name: "Export BSSIDs",        cmd_template: "tshark -r {capture_file} -T fields -e wlan.bssid | sort -u | tee {output_file}", inputs: &[InputKind::CaptureFile], output_format: OutputFormat::Lines, file_ext: "txt" },
            ],
        },
        Tool {
            name: "wash",
            binary: "wash",
            modes: &[
                Mode { name: "Scan for WPS",         cmd_template: "wash -i {interface} -o {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "Scan on Channel",      cmd_template: "wash -i {interface} -c {channel} -o {output_file}", inputs: &[InputKind::Interface, InputKind::Channel], output_format: OutputFormat::Lines, file_ext: "txt" },
                Mode { name: "JSON Output",          cmd_template: "wash -i {interface} -j -o {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Json, file_ext: "json" },
                Mode { name: "Ignore WPS Locks",     cmd_template: "wash -i {interface} --ignore-locks -o {output_file}", inputs: &[InputKind::Interface], output_format: OutputFormat::Lines, file_ext: "txt" },
            ],
        },
        Tool {
            name: "airodump-ng",
            binary: "airodump-ng",
            modes: &[
                Mode { name: "Capture All Data",     cmd_template: "airodump-ng -w {output_file} {interface}", inputs: &[InputKind::Interface], output_format: OutputFormat::Pcapng, file_ext: "cap" },
                Mode { name: "Capture Handshake",    cmd_template: "airodump-ng -c {channel} --bssid {bssid} -w {output_file} {interface}", inputs: &[InputKind::Channel, InputKind::Bssid, InputKind::Interface], output_format: OutputFormat::Pcapng, file_ext: "cap" },
                Mode { name: "Capture by ESSID",     cmd_template: "airodump-ng --essid {essid} -w {output_file} {interface}", inputs: &[InputKind::Essid, InputKind::Interface], output_format: OutputFormat::Pcapng, file_ext: "cap" },
                Mode { name: "Capture WPA Only",     cmd_template: "airodump-ng --encrypt wpa -w {output_file} {interface}", inputs: &[InputKind::Interface], output_format: OutputFormat::Pcapng, file_ext: "cap" },
            ],
        },
    ],
};
