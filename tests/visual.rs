use depgraph::graph::traverse;
use depgraph::testrepo::parse_text;
use depgraph::visual::{ascii_tree, plantuml};

#[test]
fn graph_keeps_shared_edges_cycles_and_isolated_nodes() {
    let data = parse_text("A: B C\nB: D\nC: D\nD: A").unwrap();
    let (order, parents) = traverse(&data, "A", "", false);
    let text = plantuml(&data, &order);
    for edge in [
        "n0 --> n1",
        "n0 --> n2",
        "n1 --> n3",
        "n2 --> n3",
        "n3 --> n0",
    ] {
        assert!(text.contains(edge));
    }
    assert_eq!(ascii_tree(&order, &parents), "A\n|-- B\n|   `-- D\n`-- C\n");
    let filtered = traverse(&data, "A", "C", false).0;
    assert!(!plantuml(&data, &filtered).contains("\"C\""));
    let leaf = parse_text("A:").unwrap();
    assert!(plantuml(&leaf, &["A".into()]).contains("rectangle \"A\""));
}

#[test]
fn renderer_writes_png_and_reports_bad_paths() {
    let path = std::env::temp_dir().join(format!("visual-{}.png", std::process::id()));
    depgraph::visual::render("@startuml\nrectangle A\n@enduml\n", path.to_str().unwrap()).unwrap();
    assert!(std::fs::read(&path)
        .unwrap()
        .starts_with(b"\x89PNG\r\n\x1a\n"));
    assert!(path.with_extension("puml").exists());
    assert!(depgraph::visual::render("", "bad.svg").is_err());
    assert!(depgraph::visual::render("", "/no/such/folder/image.png").is_err());
    std::fs::remove_file(path.with_extension("puml")).unwrap();
    std::fs::remove_file(path).unwrap();
}
