//! Core of ARA 1287 Commercial Projects Dashboard: portfolio numbers and goals.

#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    pub name: String,
    pub budget: f64,
    pub spent: f64,
    pub progress: f64, // 0..100
    pub target: f64,   // revenue goal
    pub earned: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Assessment {
    pub name: String,
    pub budget: f64,
    pub spent: f64,
    pub progress: f64,
    pub target: f64,
    pub earned: f64,
    pub budget_use_pct: f64,
    pub forecast: f64,
    pub remaining: f64,
    pub margin: f64,
    pub goal_pct: f64,
    pub health: f64,
    pub status: &'static str, // on_track|at_risk|over_budget|done
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub total_budget: f64,
    pub total_spent: f64,
    pub total_target: f64,
    pub total_earned: f64,
    pub weighted_progress: f64,
    pub goal_pct: f64,
    pub attention: usize,
    pub ranking: Vec<Assessment>, // lowest health first: needs attention
}

fn round1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }
fn round2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }

pub fn forecast(p: &Project) -> f64 {
    if p.progress > 0.0 { round2(p.spent / (p.progress / 100.0)) } else { round2(p.spent) }
}

pub fn health(p: &Project) -> f64 {
    let burn_gap = (p.spent / p.budget * 100.0 - p.progress).max(0.0);
    let overrun = (forecast(p) / p.budget - 1.0).max(0.0);
    let goal_pct = if p.target > 0.0 { p.earned / p.target * 100.0 } else { p.progress };
    let goal_gap = (p.progress - goal_pct).max(0.0);
    round1((100.0 - burn_gap * 1.2 - overrun * 60.0 - goal_gap * 0.3).clamp(0.0, 100.0))
}

pub fn status(p: &Project) -> &'static str {
    if p.spent > p.budget {
        "over_budget"
    } else if p.progress >= 100.0 {
        "done"
    } else if forecast(p) > p.budget * 1.05 || p.spent / p.budget * 100.0 - p.progress > 20.0 {
        "at_risk"
    } else {
        "on_track"
    }
}

pub fn analyze(projects: &[Project]) -> Result<Summary, String> {
    if projects.is_empty() { return Err("no projects".into()); }
    let mut ranking = Vec::new();
    for p in projects {
        if p.name.is_empty() { return Err("project without name".into()); }
        if p.budget <= 0.0 { return Err(format!("budget must be > 0 in {}", p.name)); }
        if p.spent < 0.0 || p.target < 0.0 || p.earned < 0.0 {
            return Err(format!("negative value in {}", p.name));
        }
        if !(0.0..=100.0).contains(&p.progress) {
            return Err(format!("progress out of 0..100 in {}", p.name));
        }
        ranking.push(Assessment {
            name: p.name.clone(), budget: p.budget, spent: p.spent, progress: p.progress,
            target: p.target, earned: p.earned,
            budget_use_pct: round1(p.spent / p.budget * 100.0),
            forecast: forecast(p),
            remaining: round2(p.budget - p.spent),
            margin: round2(p.earned - p.spent),
            goal_pct: if p.target > 0.0 { round1(p.earned / p.target * 100.0) } else { 0.0 },
            health: health(p),
            status: status(p),
        });
    }
    ranking.sort_by(|a, b| a.health.partial_cmp(&b.health).unwrap());
    let total_budget: f64 = ranking.iter().map(|a| a.budget).sum();
    let total_target: f64 = ranking.iter().map(|a| a.target).sum();
    let total_earned: f64 = ranking.iter().map(|a| a.earned).sum();
    Ok(Summary {
        count: ranking.len(),
        total_budget: round2(total_budget),
        total_spent: round2(ranking.iter().map(|a| a.spent).sum()),
        total_target: round2(total_target),
        total_earned: round2(total_earned),
        weighted_progress: round1(ranking.iter().map(|a| a.budget * a.progress).sum::<f64>() / total_budget),
        goal_pct: if total_target > 0.0 { round1(total_earned / total_target * 100.0) } else { 0.0 },
        attention: ranking.iter().filter(|a| a.status == "at_risk" || a.status == "over_budget").count(),
        ranking,
    })
}

pub fn demo_projects() -> Vec<Project> {
    vec![
        Project { name: "Aurora Storefront".into(), budget: 120000.0, spent: 68400.0, progress: 62.0, target: 210000.0, earned: 118000.0 },
        Project { name: "Beta Logistics Hub".into(), budget: 85000.0, spent: 61200.0, progress: 55.0, target: 140000.0, earned: 74000.0 },
        Project { name: "Cedar Rebrand".into(), budget: 42000.0, spent: 18900.0, progress: 48.0, target: 70000.0, earned: 31000.0 },
        Project { name: "Delta Checkout".into(), budget: 64000.0, spent: 71100.0, progress: 88.0, target: 150000.0, earned: 132000.0 },
        Project { name: "Echo Loyalty App".into(), budget: 98000.0, spent: 44100.0, progress: 45.0, target: 175000.0, earned: 82000.0 },
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s.ranking.iter().map(|a| format!(
        "{{\"project\":\"{}\",\"budget\":{},\"spent\":{},\"progress\":{},\"target\":{},\"earned\":{},\"budget_use_pct\":{},\"forecast\":{},\"remaining\":{},\"margin\":{},\"goal_pct\":{},\"health\":{},\"status\":\"{}\"}}",
        crate::json::escape(&a.name), a.budget, a.spent, a.progress, a.target, a.earned,
        a.budget_use_pct, a.forecast, a.remaining, a.margin, a.goal_pct, a.health, a.status
    )).collect();
    format!(
        "{{\"agent\":\"ara1287\",\"date\":\"2026-12-17\",\"count\":{},\"total_budget\":{},\"total_spent\":{},\"total_target\":{},\"total_earned\":{},\"weighted_progress\":{},\"goal_pct\":{},\"attention\":{},\"ranking\":[{}]}}",
        s.count, s.total_budget, s.total_spent, s.total_target, s.total_earned,
        s.weighted_progress, s.goal_pct, s.attention, items.join(",")
    )
}
