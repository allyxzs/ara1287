use ara1287::grafico::chart_svg;
use ara1287::json::parse_projects;
use ara1287::nucleo::{analyze, demo_projects, forecast, health, status, summary_json, Project};
use ara1287::web::PAGE;

fn proj(spent: f64, progress: f64) -> Project {
    Project { name: "x".into(), budget: 1000.0, spent, progress, target: 2000.0, earned: 500.0 }
}

#[test]
fn demo_portfolio() {
    let s = analyze(&demo_projects()).unwrap();
    assert_eq!(s.count, 5);
    assert_eq!(s.total_budget, 409000.0);
    assert_eq!(s.ranking[0].name, "Delta Checkout"); // lowest health first
    assert_eq!(s.ranking[0].status, "over_budget");
    assert!(s.attention >= 1);
    assert!(s.weighted_progress > 50.0 && s.weighted_progress < 70.0);
}

#[test]
fn forecast_and_health() {
    assert_eq!(forecast(&proj(500.0, 50.0)), 1000.0);
    assert_eq!(forecast(&proj(500.0, 0.0)), 500.0);
    assert_eq!(health(&proj(500.0, 50.0)), 92.5); // goal pace lags progress
    assert!(health(&proj(900.0, 50.0)) < 60.0);
}

#[test]
fn statuses() {
    assert_eq!(status(&proj(1100.0, 90.0)), "over_budget");
    assert_eq!(status(&proj(900.0, 100.0)), "done");
    assert_eq!(status(&proj(800.0, 50.0)), "at_risk");
    assert_eq!(status(&proj(400.0, 50.0)), "on_track");
}

#[test]
fn errors() {
    assert!(analyze(&[]).is_err());
    let mut bad = proj(0.0, 101.0);
    assert!(analyze(&[bad.clone()]).is_err());
    bad.progress = 10.0; bad.budget = 0.0;
    assert!(analyze(&[bad]).is_err());
    assert!(parse_projects("{}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/projetos.json").unwrap();
    let projects = parse_projects(&raw).unwrap();
    assert_eq!(projects.len(), 5);
    let s = analyze(&projects).unwrap();
    assert!(summary_json(&s).contains("\"agent\":\"ara1287\""));
    assert!(summary_json(&s).contains("Delta Checkout"));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_projects()), chart_svg(&demo_projects()));
    assert!(chart_svg(&demo_projects()).contains("Delta Checkout"));
}

#[test]
fn trilingual_page() {
    for needle in ["\"en\":{", "\"pt\":{", "\"es\":{", "localStorage", "ara1287-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "||\"en\""] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    for key in ["title", "subtitle", "portfolio", "forecast", "analyze", "limits", "health", "on_track"] {
        let n = PAGE.matches(&format!("\"{key}\":\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif", "127.0.0.1:12870"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
