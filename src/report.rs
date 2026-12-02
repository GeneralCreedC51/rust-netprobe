use std::time::{SystemTime, UNIX_EPOCH};

use crate::probe::{ProbeResult, ProbeStatus};

pub fn render_table(results: &[ProbeResult]) -> String {
    let headers = ["HOST", "PORT", "ADDRESS", "STATUS", "LATENCY"];
    let rows: Vec<[String; 5]> = results
        .iter()
        .map(|result| {
            [
                result.host.clone(),
                result.port.to_string(),
                result
                    .address
                    .map(|address| address.to_string())
                    .unwrap_or_else(|| "-".to_string()),
                result.status.label().to_string(),
                format!("{} ms", result.latency.as_millis()),
            ]
        })
        .collect();

    let mut widths = headers.map(str::len);
    for row in &rows {
        for (index, cell) in row.iter().enumerate() {
            widths[index] = widths[index].max(cell.len());
        }
    }

    let format_row = |row: &[String; 5]| -> String {
        row.iter()
            .enumerate()
            .map(|(index, cell)| format!("{:<width$}", cell, width = widths[index]))
            .collect::<Vec<_>>()
            .join("  ")
    };

    let mut lines = vec![format_row(&headers.map(String::from))
        .trim_end()
        .to_string()];
    lines.push(
        widths
            .iter()
            .map(|width| "-".repeat(*width))
            .collect::<Vec<_>>()
            .join("  "),
    );
    lines.extend(
        rows.iter()
            .map(|row| format_row(row).trim_end().to_string()),
    );

    let open = results.iter().filter(|result| result.is_open()).count();
    lines.push(String::new());
    lines.push(format!("{open}/{} ports open", results.len()));

    lines.join("\n")
}

pub fn render_json(results: &[ProbeResult]) -> String {
    let open = results.iter().filter(|result| result.is_open()).count();
    let closed = results
        .iter()
        .filter(|result| result.status == ProbeStatus::Closed)
        .count();
    let timeout = results
        .iter()
        .filter(|result| result.status == ProbeStatus::Timeout)
        .count();
    let error = results
        .iter()
        .filter(|result| result.status == ProbeStatus::Error)
        .count();
    let generated = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);

    let items = results
        .iter()
        .map(|result| {
            format!(
                "    {{\n      \"host\": {},\n      \"port\": {},\n      \"address\": {},\n      \"status\": {},\n      \"latencyMs\": {},\n      \"error\": {}\n    }}",
                json_string(&result.host),
                result.port,
                result
                    .address
                    .map(|address| json_string(&address.to_string()))
                    .unwrap_or_else(|| "null".to_string()),
                json_string(result.status.label()),
                result.latency.as_millis(),
                result
                    .error
                    .as_deref()
                    .map(json_string)
                    .unwrap_or_else(|| "null".to_string())
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");

    format!(
        "{{\n  \"generatedAtUnix\": {generated},\n  \"summary\": {{\"total\": {}, \"open\": {open}, \"closed\": {closed}, \"timeout\": {timeout}, \"error\": {error}}},\n  \"results\": [\n{items}\n  ]\n}}",
        results.len()
    )
}

fn json_string(value: &str) -> String {
    let mut output = String::with_capacity(value.len() + 2);
    output.push('"');

    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character < ' ' => {
                output.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => output.push(character),
        }
    }

    output.push('"');
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::ProbeStatus;
    use std::net::SocketAddr;
    use std::time::Duration;

    fn sample(status: ProbeStatus) -> ProbeResult {
        ProbeResult {
            host: "10.0.0.1".to_string(),
            port: 443,
            address: "10.0.0.1:443".parse::<SocketAddr>().ok(),
            status,
            latency: Duration::from_millis(12),
            error: None,
        }
    }

    #[test]
    fn table_contains_status_and_summary() {
        let table = render_table(&[sample(ProbeStatus::Open)]);

        assert!(table.contains("10.0.0.1"));
        assert!(table.contains("OPEN"));
        assert!(table.contains("1/1 ports open"));
    }

    #[test]
    fn json_contains_summary_and_result() {
        let json = render_json(&[sample(ProbeStatus::Open), sample(ProbeStatus::Closed)]);

        assert!(json.contains("\"total\": 2"));
        assert!(json.contains("\"open\": 1"));
        assert!(json.contains("\"closed\": 1"));
        assert!(json.contains("\"status\": \"OPEN\""));
    }

    #[test]
    fn json_escapes_special_characters() {
        assert_eq!(json_string("a\"b\\c\n"), "\"a\\\"b\\\\c\\n\"");
    }
}
