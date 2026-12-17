use ara1391::grafico::chart_svg;
use ara1391::json::parse_scenarios;
use ara1391::nucleo::{band, demo_scenarios, guide, richness, summary_json, tension, Scenario};
use ara1391::web::PAGE;

fn base() -> Scenario {
    Scenario {
        title: "Test".into(), year: 2030, theme: "energy".into(), driver: "solar".into(),
        uncertainty: 6.0, impact: 7.0,
        signals: vec!["a".into(), "b".into()], actors: vec!["x".into()],
    }
}

#[test]
fn demo_ordered_by_year_with_summary() {
    let s = guide(&demo_scenarios()).unwrap();
    assert_eq!(s.count, 5);
    let years: Vec<i32> = s.chapters.iter().map(|c| c.year).collect();
    assert_eq!(years, vec![2028, 2032, 2038, 2045, 2055]);
    assert_eq!(s.chapters[0].chapter, 1);
    assert_eq!(s.chapters[4].chapter, 5);
    assert_eq!(s.farthest_year, 2055);
    assert_eq!(s.farthest_title, "Archive of Tomorrows");
    assert!(s.mean_tension > 0.0 && s.mean_tension <= 10.0);
    assert!(s.mean_richness > 0.0 && s.mean_richness <= 10.0);
}

#[test]
fn tension_formula() {
    assert_eq!(tension(&base()), 4.2);
    let mut s = base();
    s.uncertainty = 10.0;
    s.impact = 10.0;
    assert_eq!(tension(&s), 10.0);
    s.impact = 0.0;
    assert_eq!(tension(&s), 0.0);
}

#[test]
fn richness_formula_and_caps() {
    // 2 signals -> 1.6, 1 actor -> 0.75, driver 1.5, theme 1.5
    assert_eq!(richness(&base()), 5.35);
    let mut s = base();
    s.signals = (0..9).map(|i| i.to_string()).collect();
    s.actors = (0..9).map(|i| i.to_string()).collect();
    assert_eq!(richness(&s), 10.0);
    s.theme.clear();
    s.driver.clear();
    s.signals.clear();
    s.actors.clear();
    assert_eq!(richness(&s), 0.0);
}

#[test]
fn horizon_bands() {
    assert_eq!(band(2026), "near");
    assert_eq!(band(2031), "near");
    assert_eq!(band(2032), "mid");
    assert_eq!(band(2041), "mid");
    assert_eq!(band(2042), "far");
    let s = guide(&demo_scenarios()).unwrap();
    assert_eq!(s.chapters[0].band, "near");
    assert_eq!(s.chapters[1].band, "mid");
    assert_eq!(s.chapters[4].band, "far");
}

#[test]
fn errors_are_clear() {
    assert!(guide(&[]).unwrap_err().contains("no scenarios"));
    let mut s = base();
    s.uncertainty = 11.0;
    assert!(guide(&[s.clone()]).unwrap_err().contains("uncertainty out of 0..10"));
    s.uncertainty = 5.0;
    s.impact = -1.0;
    assert!(guide(&[s.clone()]).unwrap_err().contains("impact out of 0..10"));
    s.impact = 5.0;
    s.year = 2020;
    assert!(guide(&[s.clone()]).unwrap_err().contains("invalid year"));
    s.year = 2200;
    assert!(guide(&[s.clone()]).unwrap_err().contains("invalid year"));
    s.year = 2030;
    s.title.clear();
    assert!(guide(&[s]).unwrap_err().contains("without title"));
    assert!(parse_scenarios("{}").is_err());
    assert!(parse_scenarios("{\"scenarios\":[]}").is_err());
    assert!(parse_scenarios("not json").is_err());
    assert!(parse_scenarios("{\"scenarios\":[{\"title\":\"x\",\"year\":2030.5,\"uncertainty\":1,\"impact\":1}]}").is_err());
    assert!(parse_scenarios("{\"scenarios\":[{\"title\":\"x\",\"year\":2030}]}").is_err());
}

#[test]
fn parse_example_sorts_and_keeps_lists() {
    let raw = std::fs::read_to_string("exemplo/cenarios.json").unwrap();
    let scenarios = parse_scenarios(&raw).unwrap();
    assert_eq!(scenarios.len(), 3);
    let s = guide(&scenarios).unwrap();
    assert_eq!(s.chapters[0].title, "The Quiet Grid");
    assert_eq!(s.chapters[2].title, "Ocean Ledgers");
    assert_eq!(s.chapters[2].signals.len(), 5);
    assert_eq!(s.chapters[2].actors.len(), 4);
    let json = summary_json(&s);
    assert!(json.contains("\"agent\":\"ara1391\""));
    assert!(json.contains("\"farthest_year\":2045"));
    assert!(json.contains("\"band\":\"far\""));
}

#[test]
fn parse_escapes_and_bare_array() {
    let raw = "[{\"title\":\"A \\\"quoted\\\" future\",\"year\":2030,\"theme\":\"t\",\"driver\":\"d\",\"uncertainty\":5,\"impact\":5,\"signals\":[\"s\\u00e3o\"],\"actors\":[]}]";
    let scenarios = parse_scenarios(raw).unwrap();
    assert_eq!(scenarios[0].title, "A \"quoted\" future");
    assert_eq!(scenarios[0].signals[0], "são");
    assert!(summary_json(&guide(&scenarios).unwrap()).contains("\\\"quoted\\\""));
}

#[test]
fn chart_deterministic_with_both_bars() {
    let a = chart_svg(&demo_scenarios());
    assert_eq!(a, chart_svg(&demo_scenarios()));
    for needle in ["The Quiet Grid", "Archive of Tomorrows", "tension", "richness", "#8b5cf6", "#e879f9"] {
        assert!(a.contains(needle), "chart missing {needle}");
    }
    assert_eq!(a.matches("<rect").count(), 1 + 2 + 5 * 2);
}

#[test]
fn trilingual_page_same_keys() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1391-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "document.documentElement.lang", "NOT predictions",
                   "NÃO são previsões", "NO son predicciones"] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    for key in ["title", "subtitle", "timeline", "chapters", "chapter", "summary",
                "count", "mean_tension", "mean_richness", "farthest", "tension",
                "richness", "near", "mid", "far", "theme", "driver", "signals",
                "actors", "year", "uncertainty", "impact", "try", "tryhint",
                "guide_btn", "ok", "err", "limits"] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key} must exist in en/pt/es");
    }
}

#[test]
fn readmes_trilingual_linked_with_honest_limits() {
    let limits = [
        ("README.md", "NOT predictions"),
        ("README.pt-BR.md", "NÃO são previsões"),
        ("README.es.md", "NO son predicciones"),
    ];
    for (f, phrase) in limits {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md",
                     "assets/demo.gif", "assets/print.png", "assets/grafico.svg",
                     "assets/logo.svg", "/api/guide", "13910", phrase] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
