//! Core of ARA 1391 Guide to Possible Futures: scenario storylines.
//! Scenarios are stories/scripts of possible futures, NOT predictions.

pub const REFERENCE_YEAR: i32 = 2026;
pub const MAX_YEAR: i32 = 2100;

#[derive(Debug, Clone, PartialEq)]
pub struct Scenario {
    pub title: String,
    pub year: i32,
    pub theme: String,
    pub driver: String,
    pub uncertainty: f64,
    pub impact: f64,
    pub signals: Vec<String>,
    pub actors: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Chapter {
    pub chapter: usize,
    pub title: String,
    pub year: i32,
    pub theme: String,
    pub driver: String,
    pub uncertainty: f64,
    pub impact: f64,
    pub tension: f64,
    pub richness: f64,
    pub band: &'static str, // near|mid|far
    pub signals: Vec<String>,
    pub actors: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub mean_tension: f64,
    pub mean_richness: f64,
    pub farthest_year: i32,
    pub farthest_title: String,
    pub chapters: Vec<Chapter>,
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Narrative tension: uncertainty x impact, scaled to 0..10.
pub fn tension(s: &Scenario) -> f64 {
    round2(s.uncertainty * s.impact / 10.0)
}

/// Narrative richness 0..10: signals (up to 4) + actors (up to 3)
/// + a named driver (1.5) + a named theme (1.5).
pub fn richness(s: &Scenario) -> f64 {
    let signals = s.signals.iter().filter(|x| !x.trim().is_empty()).count();
    let actors = s.actors.iter().filter(|x| !x.trim().is_empty()).count();
    let mut score = (signals.min(5) as f64) / 5.0 * 4.0 + (actors.min(4) as f64) / 4.0 * 3.0;
    if !s.driver.trim().is_empty() {
        score += 1.5;
    }
    if !s.theme.trim().is_empty() {
        score += 1.5;
    }
    round2(score)
}

/// Horizon band from the reference year 2026: near <=5y, mid <=15y, else far.
pub fn band(year: i32) -> &'static str {
    if year <= REFERENCE_YEAR + 5 {
        "near"
    } else if year <= REFERENCE_YEAR + 15 {
        "mid"
    } else {
        "far"
    }
}

pub fn guide(scenarios: &[Scenario]) -> Result<Summary, String> {
    if scenarios.is_empty() {
        return Err("no scenarios: provide at least one scenario".into());
    }
    for s in scenarios {
        if s.title.trim().is_empty() {
            return Err("scenario without title".into());
        }
        if !(REFERENCE_YEAR..=MAX_YEAR).contains(&s.year) {
            return Err(format!(
                "invalid year {} in '{}': expected {}..={}",
                s.year, s.title, REFERENCE_YEAR, MAX_YEAR
            ));
        }
        for (label, v) in [("uncertainty", s.uncertainty), ("impact", s.impact)] {
            if !(0.0..=10.0).contains(&v) {
                return Err(format!("{} out of 0..10 in '{}': {}", label, s.title, v));
            }
        }
    }
    let mut sorted: Vec<&Scenario> = scenarios.iter().collect();
    sorted.sort_by(|a, b| a.year.cmp(&b.year).then_with(|| a.title.cmp(&b.title)));
    let chapters: Vec<Chapter> = sorted
        .iter()
        .enumerate()
        .map(|(i, s)| Chapter {
            chapter: i + 1,
            title: s.title.clone(),
            year: s.year,
            theme: s.theme.clone(),
            driver: s.driver.clone(),
            uncertainty: s.uncertainty,
            impact: s.impact,
            tension: tension(s),
            richness: richness(s),
            band: band(s.year),
            signals: s.signals.clone(),
            actors: s.actors.clone(),
        })
        .collect();
    let n = chapters.len() as f64;
    let farthest = chapters.last().unwrap();
    Ok(Summary {
        count: chapters.len(),
        mean_tension: round2(chapters.iter().map(|c| c.tension).sum::<f64>() / n),
        mean_richness: round2(chapters.iter().map(|c| c.richness).sum::<f64>() / n),
        farthest_year: farthest.year,
        farthest_title: farthest.title.clone(),
        chapters,
    })
}

fn sc(
    title: &str,
    year: i32,
    theme: &str,
    driver: &str,
    uncertainty: f64,
    impact: f64,
    signals: &[&str],
    actors: &[&str],
) -> Scenario {
    Scenario {
        title: title.into(),
        year,
        theme: theme.into(),
        driver: driver.into(),
        uncertainty,
        impact,
        signals: signals.iter().map(|s| s.to_string()).collect(),
        actors: actors.iter().map(|s| s.to_string()).collect(),
    }
}

/// Deterministic offline demo: five fictional scenarios (reference 2026-12-17).
pub fn demo_scenarios() -> Vec<Scenario> {
    vec![
        sc("The Quiet Grid", 2028, "energy", "community solar cooperatives", 6.0, 7.0,
           &["rooftop auctions", "battery sharing", "evening price dips"],
           &["neighborhoods", "grid operators", "installers"]),
        sc("Cities That Breathe", 2032, "cities", "green corridors", 7.0, 8.0,
           &["shaded avenues", "river parks", "night markets", "cooling refuges"],
           &["mayors", "gardeners", "bus drivers", "architects"]),
        sc("The Long Classroom", 2038, "learning", "lifelong mentors", 8.0, 6.0,
           &["micro-degrees at 50", "library studios", "mentor exchanges"],
           &["teachers", "retirees"]),
        sc("Ocean Ledgers", 2045, "oceans", "coastal cooperatives", 9.0, 9.0,
           &["mangrove credits", "shared cold chains", "tide calendars", "reef nurseries", "harbor assemblies"],
           &["fishers", "cooperatives", "biologists", "ports"]),
        sc("Archive of Tomorrows", 2055, "memory", "open archives", 5.0, 6.0,
           &["family time capsules", "public story vaults"],
           &["archivists", "grandparents", "students"]),
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let esc = crate::json::escape;
    let list = |v: &[String]| -> String {
        v.iter().map(|x| format!("\"{}\"", esc(x))).collect::<Vec<_>>().join(",")
    };
    let items: Vec<String> = s
        .chapters
        .iter()
        .map(|c| {
            format!(
                "{{\"chapter\":{},\"title\":\"{}\",\"year\":{},\"theme\":\"{}\",\"driver\":\"{}\",\"uncertainty\":{},\"impact\":{},\"tension\":{},\"richness\":{},\"band\":\"{}\",\"signals\":[{}],\"actors\":[{}]}}",
                c.chapter, esc(&c.title), c.year, esc(&c.theme), esc(&c.driver),
                c.uncertainty, c.impact, c.tension, c.richness, c.band,
                list(&c.signals), list(&c.actors)
            )
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1391\",\"date\":\"2026-12-17\",\"count\":{},\"mean_tension\":{},\"mean_richness\":{},\"farthest_year\":{},\"farthest_title\":\"{}\",\"chapters\":[{}]}}",
        s.count, s.mean_tension, s.mean_richness, s.farthest_year,
        esc(&s.farthest_title), items.join(",")
    )
}
