//! PDF document generation using genpdf 0.2.
//! Produces 3 ISO-standard documents.

use genpdf::{
    Document,
    elements::*,
    fonts::{FontFamily, FontData},
    style::{Style, Color, StyledString},
    Alignment, SimplePageDecorator,
};
use chrono::Utc;
use std::path::Path;

// ── Design tokens ─────────────────────────────────────────────────
type RGB = (u8, u8, u8);
const DARK_BLUE: RGB = (0x1a, 0x36, 0x5d);
const MED_BLUE:  RGB = (0x2b, 0x6c, 0xb0);
const GREY:      RGB = (0x4a, 0x55, 0x68);
const BLACK:     RGB = (0, 0, 0);

fn rgb(c: RGB) -> Color { Color::Rgb(c.0, c.1, c.2) }

// ── Font loader ───────────────────────────────────────────────────

fn load_font_family() -> FontFamily<FontData> {
    let pf = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
    let fonts_dir = format!("{pf}\\Fonts");
    let arial_path = Path::new(&fonts_dir).join("arial.ttf");
    let arial_data = std::fs::read(&arial_path)
        .expect(&format!("Failed to read {}", arial_path.display()));

    let regular = FontData::new(arial_data.clone(), None)
        .expect("Failed to parse arial.ttf");
    FontFamily {
        bold: FontData::new(arial_data.clone(), None)
            .expect("Failed to parse bold font"),
        italic: FontData::new(arial_data.clone(), None)
            .expect("Failed to parse italic font"),
        bold_italic: FontData::new(arial_data, None)
            .expect("Failed to parse bold-italic font"),
        regular,
    }
}

// ── Style helpers ─────────────────────────────────────────────────

fn style(size: u8, bold: bool, c: RGB) -> Style {
    let mut s = Style::new();
    s.set_font_size(size);
    if bold { s.set_bold(); }
    s.set_color(rgb(c));
    s
}

fn p(text: &str, size: u8, bold: bool, c: RGB) -> Paragraph {
    Paragraph::new(StyledString::new(text.to_string(), style(size, bold, c)))
}

fn body(text: &str) -> Paragraph { p(text, 10, false, BLACK) }
fn body_bold(text: &str) -> Paragraph { p(text, 10, true, BLACK) }
fn h1(text: &str) -> Paragraph { p(text, 18, true, DARK_BLUE) }
fn h2(text: &str) -> Paragraph { p(text, 14, true, MED_BLUE) }
fn h3(text: &str) -> Paragraph { p(text, 11, true, DARK_BLUE) }

fn mono(text: &str) -> Paragraph {
    let mut s = Style::new();
    s.set_font_size(8);
    s.set_color(rgb(DARK_BLUE));
    Paragraph::new(StyledString::new(text.to_string(), s))
}

fn cover_title(text: &str) -> Paragraph {
    p(text, 26, true, DARK_BLUE).aligned(Alignment::Center)
}
fn cover_subtitle(text: &str) -> Paragraph {
    p(text, 14, false, MED_BLUE).aligned(Alignment::Center)
}
fn cover_info(text: &str) -> Paragraph {
    p(text, 10, false, GREY).aligned(Alignment::Center)
}

fn spacer(mm: f64) -> Break { Break::new((mm * 2.8346) as u32) }
fn page_break() -> Break { Break::new(1) }

/// Render a code block as monospace text.
fn code_block(code: &str) -> Paragraph { mono(code) }

/// Render a table as formatted mono text with aligned columns.
fn make_table(data: &[Vec<String>], col_widths: &[usize]) -> Paragraph {
    let mut lines = Vec::new();
    for (idx, row) in data.iter().enumerate() {
        let mut line = String::new();
        for (ci, cell) in row.iter().enumerate() {
            let &w = col_widths.get(ci).unwrap_or(&12);
            line.push_str(&format!("{:w$}", cell, w = w));
            line.push_str("  ");
        }
        lines.push(line);
        // Separator after header
        if idx == 0 {
            let sep: String = "-".repeat(col_widths.iter().sum::<usize>() + col_widths.len() * 2);
            lines.push(sep);
        }
    }
    let text = lines.join("\n");
    let mut s = Style::new();
    s.set_font_size(8);
    s.set_color(rgb(BLACK));
    Paragraph::new(StyledString::new(text, s))
}

// ── Document builder ──────────────────────────────────────────────

fn build_doc(title: &str) -> Document {
    let font = load_font_family();
    let mut doc = Document::new(font);
    doc.set_title(title);
    let mut decorator = SimplePageDecorator::new();
    decorator.set_margins(20);
    doc.set_page_decorator(decorator);
    doc
}

fn push_cover(doc: &mut Document, title: &str, subtitle: &str, info: &str,
              cover_data: &[Vec<String>]) {
    doc.push(spacer(50.0));
    doc.push(cover_title(title));
    doc.push(cover_subtitle(subtitle));
    doc.push(spacer(6.0));
    doc.push(cover_info(info));
    doc.push(spacer(10.0));
    doc.push(make_table(cover_data, &[40, 40]));
    doc.push(page_break());
}

// ═════════════════════════════════════════════════════════════════
//  DOCUMENT 1 — Technical Specification
// ═════════════════════════════════════════════════════════════════

pub fn generate_tech_spec() -> Result<String, String> {
    let mut doc = build_doc("Rotating Tor Proxy — Technical Specification");

    let cover = &[
        vec!["Field".into(), "Value".into()],
        vec!["Document ID".into(), "TECH-SPEC-RTP-002".into()],
        vec!["Date".into(), Utc::now().format("%Y-%m-%d").to_string()],
        vec!["Classification".into(), "Internal — Engineering".into()],
        vec!["Version".into(), "3.0.0".into()],
        vec!["Repository".into(), "pdf-gen-rust (Rust)".into()],
        vec!["Standard".into(), "ISO/IEC 25010:2023".into()],
    ];
    push_cover(&mut doc, "Rotating Tor Proxy", "Technical Specification",
        "ISO/IEC 25010:2023 Compliant", cover);

    doc.push(h1("1. Introduction"));
    doc.push(h2("1.1 Scope"));
    doc.push(body("This document specifies the technical architecture, component interfaces, and operational procedures for the Rotating Tor Proxy. It covers HTTP/SOCKS5 ingress, circuit selection via round-robin load balancing, and egress through the Tor network using Arti-native circuit management."));

    doc.push(h2("1.2 Referenced Documents"));
    doc.push(make_table(&[
        vec!["Document".into(), "Description".into()],
        vec!["ISO/IEC 25010:2023".into(), "SQuaRE standard".into()],
        vec!["TECH-REF-RTP-003".into(), "Tech Ref — ISO 25010".into()],
        vec!["OPS-MAN-RTP-001".into(), "Setup & Ops Manual".into()],
        vec!["Tor Protocol Spec".into(), "The Tor Project".into()],
        vec!["arti-client 0.43".into(), "Rust Tor library".into()],
    ], &[28, 52]));

    doc.push(h2("1.3 Terminology"));
    doc.push(make_table(&[
        vec!["Term".into(), "Definition".into()],
        vec!["Circuit slot".into(), "Logical slot (0..N-1) with unique IsolationToken".into()],
        vec!["IsolationToken".into(), "Cryptographic token forcing separate Tor circuits".into()],
        vec!["Arti-native".into(), "Circuit lifecycle managed entirely by Arti".into()],
        vec!["Dead circuit".into(), "Slot whose last connect failed".into()],
    ], &[20, 70]));

    doc.push(page_break());
    doc.push(h1("2. System Architecture"));
    doc.push(h2("2.1 Architecture"));
    doc.push(body("The system is a multi-tenant proxy gateway multiplexing traffic across a pool of isolated Tor circuit slots. A single TorClient singleton serves all slots."));

    doc.push(code_block(
        "   +--------------+  +--------------+  +----------------------+\n\
           | HTTP CONNECT |  |    SOCKS5    |  |  Direct SOCKS5 Port  |\n\
           |   :3128      |  |    :1080     |  |  10000-10299         |\n\
           +------+-------+  +------+-------+  +----------+-----------+\n\
                  |                 |                      |\n\
                  +--------+--------+----------------------+\n\
                           |\n\
                  +--------v--------+\n\
                  |   LoadBalancer   |  AtomicUsize round-robin\n\
                  +--------+--------+\n\
                           |\n\
                  +--------v--------+\n\
                  |   ArtiManager    |\n\
                  |  TorClient       |  singleton\n\
                  +--------+--------+\n\
                           |\n\
                  +--------v--------+\n\
                  |   Tor Network    |\n\
                  +-----------------+\0"));

    doc.push(h2("2.2 Component Map"));
    doc.push(make_table(&[
        vec!["Layer".into(), "Component".into(), "File".into(), "Responsibility".into()],
        vec!["Entry".into(), "CLI/Config".into(), "main.rs".into(), "Args, config loading".into()],
        vec!["Orch".into(), "ProxyServer".into(), "proxy/".into(), "Lifecycle mgmt".into()],
        vec!["Circuit".into(), "ArtiManager".into(), "tor/".into(), "TorClient singleton".into()],
        vec!["Routing".into(), "LoadBalancer".into(), "balancer/".into(), "Round-robin slots".into()],
        vec!["Proxy".into(), "SOCKS5".into(), "socks5.rs".into(), "RFC 1928".into()],
        vec!["Proxy".into(), "HTTP".into(), "http.rs".into(), "CONNECT tunnel".into()],
        vec!["Obs".into(), "Stats".into(), "stats/".into(), "JSON endpoints".into()],
        vec!["UI".into(), "Dashboard".into(), "dashboard/".into(), "HTML health grid".into()],
    ], &[10, 16, 18, 36]));

    doc.push(page_break());
    doc.push(h1("3. Component Specification"));
    doc.push(h2("3.1 ArtiManager"));
    doc.push(body_bold("File: src/tor/manager.rs"));
    doc.push(body("Owns the singleton TorClient, maintains N circuit slots with unique IsolationTokens, tracks per-slot failures with AtomicU64, caches exit IPs lazily."));

    doc.push(h3("Design Decisions"));
    doc.push(body("- Arti-native circuit management — no app-level monitoring"));
    doc.push(body("- No proxy-level retry — request_max_retries(16) in Arti"));
    doc.push(body("- Preemptive circuits disabled — disable_at_threshold(0)"));
    doc.push(body("- Dead-circuit tracking — per-slot AtomicU64 counters"));

    doc.push(h3("Public API"));
    doc.push(make_table(&[
        vec!["Method".into(), "Returns".into(), "Description".into()],
        vec!["new(config)".into(), "Result<Self>".into(), "Bootstrap TorClient".into()],
        vec!["get_stream_prefs(id)".into(), "Option<StreamPrefs>".into(), "With IsolationToken".into()],
        vec!["rotate_isolation(id)".into(), "()".into(), "Replace token, clear cache".into()],
        vec!["record_success(id)".into(), "()".into(), "Reset dead counter".into()],
        vec!["record_failure(id)".into(), "()".into(), "Increment dead counter".into()],
        vec!["get_exit_ip(id)".into(), "Option<String>".into(), "Lazy fetch IP".into()],
    ], &[30, 24, 40]));

    doc.push(h2("3.2 LoadBalancer"));
    doc.push(body_bold("File: src/balancer/mod.rs"));
    doc.push(body("Round-robin across all circuit slots via AtomicUsize. No health tracking."));

    doc.push(h3("Algorithm"));
    doc.push(code_block(
        "total_circuits = 300, index starts at 0\n\
         Request 1: fetch_add(1) -> 0 -> 0 % 300 = slot 0\n\
         Request 2: fetch_add(1) -> 1 -> 1 % 300 = slot 1\n\
         Request 301: fetch_add(1) -> 300 -> 300 % 300 = slot 0 (wraps)"));

    doc.push(h2("3.3 SOCKS5 Proxy"));
    doc.push(body_bold("File: src/proxy/socks5.rs"));
    doc.push(body("RFC 1928 SOCKS5 with three isolation modes: load-balanced, direct circuit, per-credential."));

    doc.push(h3("Error Mapping"));
    doc.push(make_table(&[
        vec!["Tor Error Kind".into(), "SOCKS5 Reply".into()],
        vec!["RemoteHostNotFound".into(), "HOST_UNREACHABLE (0x04)".into()],
        vec!["RemoteConnectionRefused".into(), "CONNECTION_REFUSED (0x05)".into()],
        vec!["LocalNetworkError".into(), "NETWORK_UNREACHABLE (0x03)".into()],
        vec!["TorNetworkTimeout".into(), "TTL_EXPIRED (0x06)".into()],
        vec!["Everything else".into(), "GENERAL_FAILURE (0x01)".into()],
    ], &[30, 42]));

    doc.push(page_break());
    doc.push(h1("4. Failure Handling"));
    doc.push(h2("4.1 Design Principle"));
    doc.push(body("No proxy-level retry. Arti retries internally up to 16 different paths via request_max_retries(16). When connect_with_prefs() fails, the proxy rotates the slot token and returns the error."));

    doc.push(h2("4.2 Circuit Recovery"));
    doc.push(body("1. Slot 3 has dead_count = 5 (5 consecutive failures)"));
    doc.push(body("2. Next request to slot 3 — Arti builds new circuit with fresh token"));
    doc.push(body("3. Success -> record_success(3) -> dead_count = 0 -> HEALTHY"));
    doc.push(body("4. Failure -> record_failure(3) -> dead_count = 6 -> stays UNHEALTHY"));

    doc.push(page_break());
    doc.push(h1("5. Configuration"));
    doc.push(h2("5.1 Priority Chain"));
    doc.push(code_block(
        "CLI args / env vars (--circuit-count 500)  <- highest\n\
           | overrides\n\
         config.yaml (working directory)\n\
           | overrides\n\
         Config::default() (circuit_count=300)      <- lowest"));

    doc.push(h2("5.2 Configuration Reference"));
    doc.push(make_table(&[
        vec!["Field".into(), "Type".into(), "Default".into(), "Description".into()],
        vec!["circuit_count".into(), "usize".into(), "300".into(), "Circuit slots".into()],
        vec!["http_port".into(), "u16".into(), "3128".into(), "HTTP proxy port".into()],
        vec!["socks5_port".into(), "u16".into(), "1080".into(), "SOCKS5 proxy port".into()],
        vec!["socks5_port_range".into(), "String".into(), "\"10000-10299\"".into(), "Direct circuit range".into()],
        vec!["stats_port".into(), "u16".into(), "4444".into(), "Dashboard port".into()],
        vec!["enable_http_proxy".into(), "bool".into(), "true".into(), "Toggle HTTP".into()],
        vec!["enable_socks5_proxy".into(), "bool".into(), "true".into(), "Toggle SOCKS5".into()],
        vec!["arti_cache_dir".into(), "String".into(), "\"/var/local/arti\"".into(), "Tor cache".into()],
        vec!["tor_exit_country".into(), "Option<String>".into(), "None".into(), "Country filter".into()],
    ], &[22, 16, 20, 30]));

    doc.push(h1("6. Quality Characteristics (ISO/IEC 25010)"));
    doc.push(h2("6.1 Performance"));
    doc.push(body("- Circuit selection: O(1) via AtomicUsize.fetch_add"));
    doc.push(body("- Dead-circuit tracking: O(1) via AtomicU64.load"));
    doc.push(body("- Concurrent connections: up to 1,000,000 (semaphore)"));
    doc.push(body("- Memory per slot: ~2-5 MB"));

    doc.push(h2("6.2 Security"));
    doc.push(body("- All traffic through 3-hop Tor circuits"));
    doc.push(body("- No system TcpStream::connect to target hosts"));
    doc.push(body("- DNS resolution on Tor exit relay"));
    doc.push(body("- No plaintext fallback path"));

    doc.push(h2("6.3 Maintainability"));
    doc.push(body("- Clear module boundaries: config, tor, balancer, proxy, stats, dashboard"));
    doc.push(body("- Public APIs documented with docstrings"));
    doc.push(body("- No retry logic complexity"));

    doc.push(page_break());
    doc.push(h1("7. Revision History"));
    doc.push(make_table(&[
        vec!["Version".into(), "Date".into(), "Author".into(), "Changes".into()],
        vec!["1.0.0".into(), "2025-06-01".into(), "-".into(), "Initial spec".into()],
        vec!["2.0.0".into(), "2025-12-15".into(), "-".into(), "Arti upgrade".into()],
        vec!["3.0.0".into(), Utc::now().format("%Y-%m-%d").to_string(), "Leandro Freitas".into(),
            "Arti-native, dead-circuit tracking, generated by pdf-gen-rust".into()],
    ], &[12, 14, 20, 36]));

    doc.render_to_file("TECHNICAL_SPECIFICATION.pdf")
        .map(|_| "Generated: TECHNICAL_SPECIFICATION.pdf".to_string())
        .map_err(|e| format!("PDF error: {e}"))
}

// ═════════════════════════════════════════════════════════════════
//  DOCUMENT 2 — Setup & Operations Manual
// ═════════════════════════════════════════════════════════════════

pub fn generate_ops_manual() -> Result<String, String> {
    let mut doc = build_doc("Rotating Tor Proxy — Setup & Operations Manual");

    let cover = &[
        vec!["Field".into(), "Value".into()],
        vec!["Document ID".into(), "OPS-MAN-RTP-001".into()],
        vec!["Date".into(), Utc::now().format("%Y-%m-%d").to_string()],
        vec!["Classification".into(), "Internal — Engineering".into()],
        vec!["Version".into(), "1.0.0".into()],
        vec!["Standard".into(), "ISO/IEC 25010:2023".into()],
    ];
    push_cover(&mut doc, "Rotating Tor Proxy", "Setup & Operations Manual",
        "OPS-MAN-RTP-001 — ISO/IEC 25010:2023 Compliant", cover);

    doc.push(h1("1. Introduction"));
    doc.push(h2("1.1 Scope"));
    doc.push(body("This manual describes configuration, deployment, operation, and troubleshooting for the Rotating Tor Proxy."));

    doc.push(h2("1.2 Prerequisites"));
    doc.push(body("- Docker 24+ or Rust 1.80+"));
    doc.push(body("- 2 GB RAM, 2 GB disk (Tor consensus)"));
    doc.push(body("- Outbound ports: 80, 443, 9001, 9030"));

    doc.push(page_break());
    doc.push(h1("2. Configuration"));
    doc.push(h2("2.1 Configuration Sources"));
    doc.push(make_table(&[
        vec!["Priority".into(), "Source".into(), "Description".into()],
        vec!["1 (highest)".into(), "CLI args / env".into(), "--circuit-count 500".into()],
        vec!["2".into(), "config.yaml".into(), "File in working directory".into()],
        vec!["3 (lowest)".into(), "Built-in defaults".into(), "Config::default()".into()],
    ], &[18, 28, 42]));

    doc.push(h2("2.2 config.yaml Reference"));
    doc.push(code_block(
        "circuit_count: 300\n\
         http_port: 3128\n\
         socks5_port: 1080\n\
         socks5_port_range: \"10000-10299\"\n\
         stats_port: 4444\n\
         enable_http_proxy: true\n\
         enable_socks5_proxy: true\n\
         enable_stats_server: true\n\
         arti_cache_dir: \"/var/local/arti\"\n\
         startup_timeout_seconds: 600\n\
         # tor_exit_country: \"us\""));

    doc.push(h2("2.3 Configuration Fields"));
    doc.push(make_table(&[
        vec!["Field".into(), "Type".into(), "Default".into(), "Description".into()],
        vec!["circuit_count".into(), "int".into(), "300".into(), "Circuit slots".into()],
        vec!["http_port".into(), "int".into(), "3128".into(), "HTTP proxy".into()],
        vec!["socks5_port".into(), "int".into(), "1080".into(), "SOCKS5 proxy".into()],
        vec!["socks5_port_range".into(), "string".into(), "10000-10299".into(), "Direct circuit range".into()],
        vec!["stats_port".into(), "int".into(), "4444".into(), "Dashboard".into()],
        vec!["arti_cache_dir".into(), "string".into(), "/var/local/arti".into(), "Consensus cache".into()],
        vec!["startup_timeout".into(), "int".into(), "600".into(), "Bootstrap timeout".into()],
        vec!["tor_exit_country".into(), "string".into(), "(none)".into(), "ISO 3166-1 country".into()],
    ], &[22, 12, 22, 38]));

    doc.push(page_break());
    doc.push(h1("3. Deployment"));
    doc.push(h2("3.1 Docker (Recommended)"));
    doc.push(h3("Quick Start"));
    doc.push(code_block(
        "docker network create proxynet    # one-time\n\
         docker-compose up -d\n\
         docker-compose logs -f\n\
         curl http://localhost:4444/health"));

    doc.push(h3("Resource Sizing"));
    doc.push(make_table(&[
        vec!["CIRCUIT_COUNT".into(), "Est. Memory".into(), "Est. Disk".into()],
        vec!["10".into(), "~150 MB".into(), "~100 MB".into()],
        vec!["100".into(), "~700 MB".into(), "~250 MB".into()],
        vec!["300".into(), "~2 GB".into(), "~500 MB".into()],
        vec!["500".into(), "~3 GB".into(), "~800 MB".into()],
    ], &[20, 28, 28]));

    doc.push(page_break());
    doc.push(h1("4. Verification"));
    doc.push(h2("4.1 First-Bootstrap Check"));
    doc.push(body("After starting, Tor needs 20-60 seconds for consensus download:"));
    doc.push(code_block(
        "Arti TorClient bootstrapped successfully!\n\
         HTTP proxy listening on 0.0.0.0:3128\n\
         SOCKS5 Proxy listening on 0.0.0.0:1080\n\
         All services started successfully!"));

    doc.push(h2("4.2 Endpoint Verification"));
    doc.push(code_block(
        "curl http://localhost:4444/health\n\
         # -> {\"status\":\"healthy\",\"healthy_circuits\":300,...}\n\n\
         curl http://localhost:4444/proxy-status\n\
         # -> {\"healthy_count\":300,\"total_count\":300,...}\n\n\
         curl http://localhost:4444/circuits\n\
         # -> {\"circuits\":[{\"circuit_id\":0,\"exit_ip\":\"...\",...}]}"));

    doc.push(h2("4.3 Proxy Operation Verification"));
    doc.push(code_block(
        "# SOCKS5\n\
         curl --socks5 localhost:1080 https://check.torproject.org/api/ip\n\
         # -> {\"IsTor\":true,\"IP\":\"185.220.101.x\"}\n\n\
         # HTTP CONNECT\n\
         curl -x localhost:3128 https://check.torproject.org/api/ip\n\
         # -> {\"IsTor\":true,\"IP\":\"185.220.101.y\"}"));

    doc.push(page_break());
    doc.push(h1("5. Troubleshooting"));
    doc.push(make_table(&[
        vec!["Symptom".into(), "Cause".into(), "Action".into()],
        vec!["Bootstrap timeout".into(), "Tor unreachable".into(), "Verify ports 80,443,9001,9030".into()],
        vec!["No circuits".into(), "circuit_count=0".into(), "Set >= 1 in config.yaml".into()],
        vec!["Dashboard UNHEALTHY".into(), "Network issues".into(), "Check RUST_LOG=debug".into()],
        vec!["Slow first conn".into(), "3-hop circuit build".into(), "Normal; reused ~10 min".into()],
        vec!["High memory".into(), "Too many slots".into(), "Reduce circuit_count".into()],
        vec!["Connection refused".into(), "Listener not bound".into(), "Check enable_*_proxy".into()],
    ], &[22, 24, 48]));

    doc.push(h1("6. Security Considerations"));
    doc.push(h2("6.1 Network Exposure"));
    doc.push(make_table(&[
        vec!["Port".into(), "Service".into(), "Exposure".into()],
        vec!["3128".into(), "HTTP Proxy".into(), "Internal only".into()],
        vec!["1080".into(), "SOCKS5 Proxy".into(), "Internal only".into()],
        vec!["4444".into(), "Stats Dashboard".into(), "Internal only".into()],
        vec!["10000+".into(), "Direct SOCKS5".into(), "Internal only".into()],
    ], &[15, 26, 20]));
    doc.push(body("Never expose proxy ports to the public internet without authentication."));

    doc.push(page_break());
    doc.push(h1("7. Reference"));
    doc.push(h2("7.1 Port Usage"));
    doc.push(make_table(&[
        vec!["Port".into(), "Proto".into(), "Dir".into(), "Purpose".into()],
        vec!["3128".into(), "TCP".into(), "In".into(), "HTTP CONNECT proxy".into()],
        vec!["1080".into(), "TCP".into(), "In".into(), "SOCKS5 proxy".into()],
        vec!["10000-10299".into(), "TCP".into(), "In".into(), "Direct circuit".into()],
        vec!["4444".into(), "TCP".into(), "In".into(), "Dashboard".into()],
        vec!["80,443".into(), "TCP".into(), "Out".into(), "Tor directory".into()],
        vec!["9001".into(), "TCP".into(), "Out".into(), "Tor OR protocol".into()],
    ], &[18, 10, 8, 36]));

    doc.render_to_file("setup-operations-manual.pdf")
        .map(|_| "Generated: setup-operations-manual.pdf".to_string())
        .map_err(|e| format!("PDF error: {e}"))
}

// ═════════════════════════════════════════════════════════════════
//  DOCUMENT 3 — ISO/IEC 25010 Report
// ═════════════════════════════════════════════════════════════════

pub fn generate_iso25010_report() -> Result<String, String> {
    let mut doc = build_doc("Rotating Tor Proxy — Technical Reference (ISO/IEC 25010)");

    let cover = &[
        vec!["Field".into(), "Value".into()],
        vec!["Document ID".into(), "TECH-REF-RTP-003".into()],
        vec!["Date".into(), Utc::now().format("%Y-%m-%d").to_string()],
        vec!["Classification".into(), "Internal — Engineering".into()],
        vec!["Version".into(), "2.2.0".into()],
        vec!["Standard".into(), "ISO/IEC 25010:2023".into()],
    ];
    push_cover(&mut doc, "Rotating Tor Proxy",
        "Technical Reference — ISO/IEC 25010:2023",
        "Systems and software Quality Requirements and Evaluation", cover);

    doc.push(h1("1. Executive Summary"));
    doc.push(body("The Rotating Tor Proxy is a high-performance SOCKS5/HTTP proxy built on Arti, the pure-Rust Tor implementation. It adopts Arti-native circuit management: no application-level DNS checks, no proactive rotation, zero proxy-level retry. A single TorClient singleton serves all proxy connections via N pre-allocated isolation token slots."));

    doc.push(page_break());
    doc.push(h1("2. System Overview"));
    doc.push(h2("2.1 Data Flow — Per Request"));
    doc.push(code_block(
        "1. Client -> SOCKS5/HTTP listener accepts TCP\n\
         2. Handshake -> determine target (host:port)\n\
         3. LoadBalancer.get_available_circuit() -> id\n\
         4. ArtiManager.get_stream_prefs(id) -> prefs\n\
         5. TorClient.connect_with_prefs(host, port, &prefs)\n\
         |-- Arti internal: up to 16 retries\n\
         6. Success -> bidirectional copy (60s idle timeout)\n\
         7. Failure -> rotate_isolation(id) + return error"));

    doc.push(h1("3. Component Reference"));
    doc.push(h2("3.1 ArtiManager"));
    doc.push(body("File: src/tor/manager.rs — Bootstraps the singleton TorClient, maintains N isolation tokens, provides StreamPrefs per slot."));

    doc.push(h3("Public API"));
    doc.push(make_table(&[
        vec!["Method".into(), "Returns".into(), "Description".into()],
        vec!["new(config)".into(), "Result<Self>".into(), "Bootstrap TorClient".into()],
        vec!["get_stream_prefs(id)".into(), "Option<StreamPrefs>".into(), "With IsolationToken".into()],
        vec!["rotate_isolation(id)".into(), "()".into(), "Replace token, clear cache".into()],
        vec!["get_exit_ip(id)".into(), "Option<String>".into(), "Lazy fetch IP".into()],
        vec!["tor_client()".into(), "Arc<TorClient>".into(), "Singleton reference".into()],
    ], &[30, 24, 40]));

    doc.push(h3("Isolation Token Lifecycle"));
    doc.push(code_block(
        "Startup: for 0..circuit_count: tokens.push(IsolationToken::new())\n\
         Proxy: LoadBalancer -> id -> get_stream_prefs(id)\n\
                -> connect_with_prefs(host, port, &prefs)\n\
         Failure: rotate_isolation(id) -> fresh token -> fresh circuit"));

    doc.push(h2("3.2 LoadBalancer"));
    doc.push(body("File: src/balancer/mod.rs — Round-robin across all slots via AtomicUsize. No health tracking."));

    doc.push(page_break());
    doc.push(h1("4. Quality Characteristics (ISO/IEC 25010)"));

    doc.push(h2("4.1 Functional Suitability"));
    doc.push(make_table(&[
        vec!["Characteristic".into(), "Assessment".into(), "Evidence".into()],
        vec!["Functional completeness".into(), "PASS".into(), "SOCKS5 CONNECT/RESOLVE, HTTP CONNECT".into()],
        vec!["Functional correctness".into(), "PASS".into(), "5/5 balancer tests; IP leak test".into()],
        vec!["Functional appropriateness".into(), "PASS".into(), "Arti-native, no proxy retry".into()],
    ], &[30, 16, 50]));

    doc.push(h2("4.2 Performance Efficiency"));
    doc.push(make_table(&[
        vec!["Characteristic".into(), "Assessment".into(), "Evidence".into()],
        vec!["Time behaviour".into(), "PASS".into(), "O(1) circuit selection".into()],
        vec!["Resource utilization".into(), "PASS".into(), "No bg health checks".into()],
        vec!["Capacity".into(), "PASS".into(), "1,000,000 concurrent".into()],
    ], &[30, 16, 50]));

    doc.push(h2("4.3 Reliability"));
    doc.push(make_table(&[
        vec!["Characteristic".into(), "Assessment".into(), "Evidence".into()],
        vec!["Maturity".into(), "PASS".into(), "Proven model".into()],
        vec!["Fault tolerance".into(), "PASS".into(), "Arti 16-path retry".into()],
        vec!["Recoverability".into(), "PASS".into(), "Stateless restart".into()],
        vec!["Availability".into(), "PASS".into(), "All slots available".into()],
    ], &[30, 16, 50]));

    doc.push(h2("4.4 Security"));
    doc.push(make_table(&[
        vec!["Characteristic".into(), "Assessment".into(), "Evidence".into()],
        vec!["Confidentiality".into(), "PASS".into(), "3-hop Tor circuits".into()],
        vec!["Integrity".into(), "PASS".into(), "Tor end-to-end integrity".into()],
        vec!["Authenticity".into(), "PASS".into(), "SOCKS5 per-user isolation".into()],
    ], &[30, 16, 50]));
    doc.push(body("IP Leak Prevention: All proxy connections use TorClient::connect_with_prefs(). No system TcpStream::connect to targets. DNS on Tor exit relay."));

    doc.push(h2("4.5 Maintainability"));
    doc.push(make_table(&[
        vec!["Characteristic".into(), "Assessment".into(), "Evidence".into()],
        vec!["Modularity".into(), "PASS".into(), "config, tor, balancer, proxy, stats".into()],
        vec!["Analysability".into(), "PASS".into(), "Public APIs documented".into()],
        vec!["Modifiability".into(), "PASS".into(), "Rotation isolated".into()],
        vec!["Testability".into(), "PASS".into(), "5 balancer + 1 IP leak test".into()],
    ], &[30, 16, 50]));

    doc.push(page_break());
    doc.push(h1("5. Configuration"));
    doc.push(h2("5.1 Application Configuration"));
    doc.push(make_table(&[
        vec!["Field".into(), "Type".into(), "Default".into(), "Description".into()],
        vec!["circuit_count".into(), "usize".into(), "300".into(), "Circuit slots".into()],
        vec!["http_port".into(), "u16".into(), "3128".into(), "HTTP proxy".into()],
        vec!["socks5_port".into(), "u16".into(), "1080".into(), "SOCKS5 proxy".into()],
        vec!["stats_port".into(), "u16".into(), "4444".into(), "Dashboard".into()],
        vec!["arti_cache_dir".into(), "String".into(), "/var/local/arti".into(), "Tor cache".into()],
        vec!["startup_timeout".into(), "u64".into(), "600".into(), "Bootstrap timeout".into()],
    ], &[26, 14, 26, 30]));

    doc.push(h2("5.2 Arti Client Tuning"));
    doc.push(make_table(&[
        vec!["Setting".into(), "Value".into(), "Rationale".into()],
        vec!["disable_at_threshold".into(), "0".into(), "No isolation=None circuits".into()],
        vec!["min_exit_circs_for_port".into(), "0".into(), "Redundant".into()],
        vec!["request_max_retries".into(), "16".into(), "Arti sole retry layer".into()],
        vec!["request_loyalty".into(), "500ms".into(), "Merges concurrent builds".into()],
    ], &[28, 14, 54]));

    doc.render_to_file("technical-reference-iso25010.pdf")
        .map(|_| "Generated: technical-reference-iso25010.pdf".to_string())
        .map_err(|e| format!("PDF error: {e}"))
}

// ── Generate all ──────────────────────────────────────────────────

pub fn generate_all() -> Result<String, String> {
    let r1 = generate_tech_spec()?;
    let r2 = generate_ops_manual()?;
    let r3 = generate_iso25010_report()?;
    Ok(format!("All PDFs generated:\n  - {r1}\n  - {r2}\n  - {r3}"))
}
