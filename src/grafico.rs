use crate::nucleo::{analyze, Project};

/// Health bars per project (lowest first), deterministic byte-for-byte.
pub fn chart_svg(projects: &[Project]) -> String {
    let s = analyze(projects).expect("demo projects are valid");
    let color = |st: &str| match st {
        "over_budget" => "#f87171",
        "at_risk" => "#fbbf24",
        "done" => "#38bdf8",
        _ => "#34d399",
    };
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 460\" role=\"img\" aria-label=\"Project health\">\n");
    out.push_str("<rect width=\"880\" height=\"460\" fill=\"#0d0d24\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#eef0ff\">ARA 1287 — Project health (0-100, attention first)</text>\n");
    for (i, a) in s.ranking.iter().enumerate() {
        let y = 86 + i * 64;
        let w = a.health / 100.0 * 460.0;
        out.push_str(&format!("<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#c7d2fe\">{}</text>", y + 22, a.name));
        out.push_str(&format!("<rect x=\"260\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"9\" fill=\"{}\"/>", y, w, color(a.status)));
        out.push_str(&format!("<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{:.1} {}</text>\n", 272.0 + w, y + 22, a.health, a.status));
    }
    out.push_str("</svg>\n");
    out
}
