use ara1727::grafico::grafico_svg;
use ara1727::nucleo::{analyze, chart_bars, demo_input, parse_input};
use ara1727::web::PAGINA;

#[test]
fn demo_rotation_has_six_positions() {
    let r = analyze(&demo_input()).unwrap();
    assert_eq!(r.positions.len(), 6);
    let zones: Vec<u32> = r.positions.iter().map(|p| p.zone).collect();
    assert_eq!(zones, vec![1, 2, 3, 4, 5, 6]);
    assert_eq!(r.setter_zone, 4);
}

#[test]
fn setter_cycles_through_all_zones() {
    let mut seen = Vec::new();
    for rotation in 1..=6 {
        let mut input = demo_input();
        input.rotation = rotation;
        seen.push(analyze(&input).unwrap().setter_zone);
    }
    seen.sort_unstable();
    assert_eq!(seen, vec![1, 2, 3, 4, 5, 6]);
}

#[test]
fn libero_and_formation_raise_receive_score() {
    let with = analyze(&demo_input()).unwrap();
    let mut input = demo_input();
    input.libero = false;
    input.formation = "stack".into();
    let without = analyze(&input).unwrap();
    assert!(with.receive_score > without.receive_score);
}

#[test]
fn system_changes_front_attackers() {
    let base = analyze(&demo_input()).unwrap();
    let mut input = demo_input();
    input.system = "4-2".into();
    assert!(analyze(&input).unwrap().front_attackers <= base.front_attackers);
}

#[test]
fn invalid_inputs_are_rejected() {
    for bad in ["{\"rotation\":\"9\",\"system\":\"5-1\",\"formation\":\"w\",\"attackFocus\":\"left\",\"libero\":\"yes\"}",
                "{\"rotation\":\"2\",\"system\":\"9-9\",\"formation\":\"w\",\"attackFocus\":\"left\",\"libero\":\"yes\"}"] {
        let parsed = parse_input(bad).unwrap();
        assert!(analyze(&parsed).is_err());
    }
}

#[test]
fn chart_is_deterministic_with_accent() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("#f87171"));
    assert_eq!(chart_bars().len(), 5);
}

#[test]
fn page_is_trilingual_with_equal_keys() {
    for key in ["subtitle", "run", "demo", "result", "inputs", "note", "footer",
                "f_rotation", "f_system", "f_formation", "f_attackFocus", "f_libero"] {
        let pat = format!("\"{}\":", key);
        assert_eq!(PAGINA.matches(&pat).count(), 3, "key {} must exist in en/pt/es", key);
    }
    assert!(PAGINA.contains("localStorage"));
    assert!(PAGINA.contains("data-lang=\"pt\""));
    assert!(PAGINA.contains("|| \"en\""));
}

#[test]
fn readmes_link_each_other() {
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(name).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(text.contains(other), "{} links {}", name, other);
        }
    }
}
